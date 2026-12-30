//! YouTube operations with the anonymous client first and the signed-in TV
//! account as a fallback. Karaoke mode goes through `crate::ytm` instead.

use std::sync::Arc;
use std::time::{Duration, Instant};

use innertube_rs::Innertube;
use tokio_util::sync::CancellationToken;

use super::Shared;
use super::pipeline::{fmt_size, song_log};
use crate::lyrics::matching::{self, Query};
use crate::model::{PlayMode, Playlist, SearchKind, SearchPage, SearchResult};
use crate::sing::Stems;
use crate::youtube::{self, DownloadProgress, VideoStreams};

const SEARCH_CACHE_TTL: Duration = Duration::from_secs(300);
const SEARCH_CACHE_MAX: usize = 200;
/// How long to keep trying new sessions for a song YouTube refuses to stream.
pub(super) const REFUSED_RETRY_WINDOW: Duration = Duration::from_secs(30);
const NEW_SESSION_DELAY: Duration = Duration::from_secs(1);

pub(super) struct SearchCacheEntry {
    at: Instant,
    page: SearchPage,
}

impl SearchCacheEntry {
    fn is_fresh(&self) -> bool {
        self.at.elapsed() < SEARCH_CACHE_TTL
    }
}

/// YouTube search query used by the video modes ("<base> karaoke").
fn karaoke_query(base: &str) -> String {
    let base = base.trim();
    if base.to_ascii_lowercase().contains("karaoke") {
        base.to_string()
    } else {
        format!("{base} karaoke").trim_start().to_string()
    }
}

/// The parts of a video title that may each be the song's name.
fn title_parts(raw: &str) -> impl Iterator<Item = String> {
    raw.split(|c| "-–—|｜:/()[]（）【】「」\"“”".contains(c))
        .map(matching::normalize)
        .filter(|part| !part.contains("official") && !part.contains("lyric"))
        .map(|part| part.strip_prefix("mv ").map(str::to_string).unwrap_or(part))
        .filter(|part| !part.is_empty())
}

/// The entry of `songs` that is the same song as `video`, if any.
fn pick_song(video: &SearchResult, mut songs: Vec<SearchResult>) -> Option<SearchResult> {
    if let Some(index) = songs.iter().position(|s| s.video_id == video.video_id) {
        return Some(songs.swap_remove(index));
    }
    // Another take of the song is wanted only when the video says it is one.
    let wanted = video.title.to_lowercase();
    songs.retain(|s| {
        let title = s.title.to_lowercase();
        ["cover", "instrumental", "karaoke"]
            .iter()
            .all(|take| !title.contains(take) || wanted.contains(take))
    });
    let query = Query::from_video(&video.title, &video.artist, video.duration_secs);
    let ranked = matching::shortlist(&query, songs.clone(), 1, |s| {
        (s.title.clone(), s.artist.clone(), s.duration_secs)
    });
    // Uploads often spell the artist differently from YouTube Music, or have no
    // separator to split on: a song named in the title is then good enough.
    let parts: Vec<String> = title_parts(&video.title).collect();
    let named = matching::normalize(&format!("{} {}", video.title, video.artist));
    ranked.into_iter().next().or_else(|| {
        songs
            .into_iter()
            .filter_map(|s| {
                let title = matching::normalize(&matching::strip_brackets(&s.title));
                let artist = matching::normalize(&s.artist);
                let by_artist = !artist.is_empty() && named.contains(&artist);
                let found = !title.is_empty()
                    && (parts.contains(&title) || (by_artist && named.contains(&title)));
                let same_length = video
                    .duration_secs
                    .zip(s.duration_secs)
                    .is_some_and(|(a, b)| (a - b).abs() <= 10.0);
                found.then_some(((by_artist, same_length), s))
            })
            // Ties keep the search's own order.
            .rev()
            .max_by_key(|(rank, _)| *rank)
            .map(|(_, s)| s)
    })
}

impl Shared {
    /// Signed-in client, when the user has logged in and it is usable.
    async fn account_client(self: &Arc<Self>) -> Option<Arc<Innertube>> {
        if !self.youtube_is_logged_in() {
            return None;
        }
        self.youtube_account_client().await.ok()
    }

    async fn anonymous_client(self: &Arc<Self>) -> Result<Arc<Innertube>, String> {
        self.youtube_client()
            .await
            .map_err(|e| self.decorate_youtube_error(e))
    }

    /// A new session to try again with, when `error` says YouTube refused the
    /// streams of `client` and there is time left until `deadline`.
    async fn next_session(
        &self,
        client: &Arc<Innertube>,
        error: &str,
        deadline: Instant,
    ) -> Option<Arc<Innertube>> {
        if !youtube::is_download_blocked_error(error) || Instant::now() >= deadline {
            return None;
        }
        eprintln!("[youtube] YouTube ปฏิเสธเซสชันนี้ — เริ่มเซสชันใหม่แล้วลองอีกครั้ง");
        tokio::time::sleep(NEW_SESSION_DELAY).await;
        self.renew_youtube_client(client)
            .await
            .inspect_err(|e| eprintln!("[youtube] เริ่มเซสชันใหม่ไม่สำเร็จ: {e}"))
            .ok()
    }

    /// Search what `mode` lists — songs (or `kind`) for karaoke, videos otherwise —
    /// using a short-lived in-memory cache.
    pub async fn search(
        self: &Arc<Self>,
        raw_query: &str,
        mode: PlayMode,
        kind: SearchKind,
    ) -> Result<SearchPage, String> {
        if mode == PlayMode::Midi {
            return self.search_midi(raw_query);
        }
        let q = raw_query.trim();
        if q.is_empty() {
            return Err("กรุณาพิมพ์ชื่อเพลงที่ต้องการค้นหา".to_string());
        }
        if youtube::is_youtube_url(q) {
            return Err("นี่เป็นลิงก์ YouTube — วางในช่องแล้วกด “เพิ่มจากลิงก์” ได้เลย".to_string());
        }
        let karaoke = mode == PlayMode::Karaoke;
        let listed = karaoke.then_some(kind);
        let key = format!("{listed:?}:{}", q.to_lowercase());
        if let Some(cached) = self.cached_search(&key) {
            return Ok(cached);
        }
        let page = if karaoke {
            self.ytm.search(q, kind).await?
        } else {
            SearchPage {
                results: self.search_videos(q).await?,
                ..SearchPage::default()
            }
        };
        let mut cache = self.search_cache.lock().unwrap();
        if cache.len() >= SEARCH_CACHE_MAX {
            cache.retain(|_, entry| entry.is_fresh());
        }
        cache.insert(
            key,
            SearchCacheEntry {
                at: Instant::now(),
                page: page.clone(),
            },
        );
        Ok(page)
    }

    /// Popular searches to complete `raw_query` with, for the modes that search YouTube.
    pub async fn suggest(&self, raw_query: &str) -> Result<Vec<String>, String> {
        const MAX_QUERY: usize = 100;
        let q = raw_query.trim();
        if q.is_empty() || q.chars().count() > MAX_QUERY || youtube::is_youtube_url(q) {
            return Ok(Vec::new());
        }
        self.ytm.suggest(q).await
    }

    /// The page after `token` of a karaoke search for `kind`.
    pub async fn search_more(&self, token: &str, kind: SearchKind) -> Result<SearchPage, String> {
        const MAX_TOKEN: usize = 8 * 1024;
        if token.is_empty() || token.len() > MAX_TOKEN {
            return Err("โหลดผลลัพธ์เพิ่มไม่ได้ ลองค้นหาใหม่อีกครั้ง".to_string());
        }
        if Self::is_midi_page(token) {
            return self.search_midi_more(token);
        }
        self.ytm.search_more(token, kind).await
    }

    /// The songs of an album, artist or playlist found by a karaoke search.
    pub async fn open_collection(&self, kind: SearchKind, id: &str) -> Result<Playlist, String> {
        let plausible = (2..=128).contains(&id.len())
            && id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !plausible {
            return Err("เปิดรายการนี้ไม่ได้".to_string());
        }
        self.ytm.open(kind, id).await
    }

    /// Video search uses the signed-in TV client when available (it accepts the OAuth
    /// token); otherwise — or if the account request fails — the anonymous one.
    async fn search_videos(self: &Arc<Self>, q: &str) -> Result<Vec<SearchResult>, String> {
        let limit = self.config.search_limit;
        if let Some(account) = self.account_client().await
            && let Ok(found) = youtube::search(&account, q, limit).await
        {
            return Ok(found);
        }
        let client = self.anonymous_client().await?;
        youtube::search(&client, q, limit)
            .await
            .map_err(|e| self.decorate_youtube_error(e))
    }

    fn cached_search(&self, key: &str) -> Option<SearchPage> {
        let cache = self.search_cache.lock().unwrap();
        let entry = cache.get(key).filter(|entry| entry.is_fresh())?;
        Some(entry.page.clone())
    }

    /// For video modes, resolve the video that will actually be played by
    /// searching YouTube for the selected song's own title/artist with
    /// "karaoke" appended and taking the first result.
    pub async fn resolve_karaoke_meta(
        self: &Arc<Self>,
        meta: &SearchResult,
    ) -> Result<SearchResult, String> {
        let base = format!("{} {}", meta.title.trim(), meta.artist.trim());
        self.search(
            &karaoke_query(&base),
            PlayMode::Video,
            SearchKind::default(),
        )
        .await?
        .results
        .into_iter()
        .next()
        .ok_or_else(|| "ไม่พบวิดีโอคาราโอเกะจากผลการค้นหา".to_string())
    }

    /// The song to queue in karaoke mode in place of a pasted or playlist video.
    /// What is a song already stays.
    pub async fn song_for(self: &Arc<Self>, video: &SearchResult) -> Result<SearchResult, String> {
        if video.song {
            return Ok(video.clone());
        }
        let query = Query::from_video(&video.title, &video.artist, video.duration_secs);
        // Cleaning can drop the song's name (「…」), so the whole title is next.
        for keywords in [query.keywords(), video.title.clone()] {
            match self
                .search(&keywords, PlayMode::Karaoke, SearchKind::Songs)
                .await
            {
                Ok(page) => {
                    if let Some(song) = pick_song(video, page.results.clone()) {
                        return Ok(song);
                    }
                    // The video may carry the song's name in English instead.
                    let english = self.ytm.search_in_english(&keywords, SearchKind::Songs);
                    if let Ok(plain) = english.await
                        && let Some(song) = pick_song(video, plain.results)
                    {
                        let mut listed = page.results.into_iter();
                        let in_thai = listed.find(|s| s.video_id == song.video_id);
                        return Ok(in_thai.unwrap_or(song));
                    }
                }
                Err(err) if !err.starts_with("ไม่พบ") => return Err(err),
                Err(_) => {}
            }
        }
        Err(format!("ไม่พบเพลงที่ตรงกับ “{}”", video.title))
    }

    /// Resolve a pasted YouTube link into metadata.
    pub async fn resolve_link(self: &Arc<Self>, url: &str) -> Result<SearchResult, String> {
        if !youtube::is_youtube_url(url) {
            return Err("รองรับเฉพาะลิงก์ YouTube (youtube.com / youtu.be) เท่านั้น".to_string());
        }
        let client = self.anonymous_client().await?;
        let error = match youtube::resolve_url(&client, url).await {
            Ok(meta) => return Ok(meta),
            Err(e) => e,
        };
        // TVHTML5 player responses omit title/author, so look the video up
        // through the signed-in TV search instead.
        if youtube::is_login_error(&error)
            && let Some(video_id) = youtube::video_id_from_url(url)
            && let Some(account) = self.account_client().await
            && let Ok(found) = youtube::search(&account, &video_id, 5).await
            && let Some(meta) = found.into_iter().find(|r| r.video_id == video_id)
        {
            return Ok(meta);
        }
        Err(self.decorate_youtube_error(error))
    }

    /// List the songs of a pasted playlist link. The signed-in account is tried
    /// when the anonymous client cannot see the playlist.
    pub async fn resolve_playlist(self: &Arc<Self>, url: &str) -> Result<Playlist, String> {
        let id = youtube::playlist_id_from_url(url)
            .ok_or_else(|| "ลิงก์นี้ไม่ใช่ playlist ของ YouTube".to_string())?;
        let seed = youtube::video_id_from_url(url);
        let client = self.anonymous_client().await?;
        let error = match youtube::playlist(&client, &id, seed.as_deref()).await {
            Ok(found) => return Ok(found),
            Err(e) => e,
        };
        if let Some(account) = self.account_client().await
            && let Ok(found) = youtube::playlist(&account, &id, seed.as_deref()).await
        {
            return Ok(found);
        }
        Err(self.decorate_youtube_error(error))
    }

    /// When not logged in, login-related YouTube failures point the user to
    /// the TV login in Settings.
    fn decorate_youtube_error(&self, message: String) -> String {
        let logged_in = self.youtube_is_logged_in();
        if !logged_in && youtube::is_login_error(&message) {
            format!("{message} · ต้องล็อกอิน YouTube: เปิด ตั้งค่า → ล็อกอิน YouTube (แบบ Smart TV)")
        } else if !logged_in && youtube::is_download_blocked_error(&message) {
            format!("{message} · อาจต้องล็อกอิน YouTube: เปิด ตั้งค่า → ล็อกอิน YouTube (แบบ Smart TV)")
        } else if logged_in && youtube::is_download_blocked_error(&message) {
            format!(
                "{message} · ถ้ายังใช้ไม่ได้ ให้ล็อกอิน YouTube ใหม่ที่ ตั้งค่า → ล็อกอิน YouTube (แบบ Smart TV)"
            )
        } else {
            message
        }
    }

    fn report_download(&self, song_id: &str, p: DownloadProgress) {
        let pct = p.total_bytes.map(|total| {
            let pct = p.bytes.saturating_mul(100).checked_div(total);
            pct.unwrap_or(100).min(100) as u8
        });
        self.update_song(song_id, |s| {
            if !s.status.is_ready() {
                s.progress_pct = pct;
            }
        });
        let total = p
            .total_bytes
            .map(fmt_size)
            .unwrap_or_else(|| "?".to_string());
        song_log(
            song_id,
            format!(
                "↓ ดาวน์โหลด {} ({}/{}) · {}/s",
                pct.map(|v| format!("{v}%")).unwrap_or_else(|| "?".into()),
                fmt_size(p.bytes),
                total,
                fmt_size(p.bytes_per_sec as u64)
            ),
        );
    }

    /// Download a karaoke song's audio into `stems` through YouTube Music's
    /// players. Needs no login and never uses one.
    pub(super) async fn download_song(
        self: &Arc<Self>,
        song_id: &str,
        url: &str,
        stems: &Arc<Stems>,
        cancel: &CancellationToken,
    ) -> Result<(), String> {
        let video_id =
            youtube::video_id_from_url(url).ok_or_else(|| "ลิงก์ YouTube ไม่ถูกต้อง".to_string())?;
        song_log(song_id, format!("ดึงเสียงเพลงจาก YouTube Music: {url}"));
        let on_progress = |p| self.report_download(song_id, p);
        self.ytm
            .download_audio(&video_id, stems, cancel, Some(&on_progress))
            .await
    }

    /// Download best audio for a YouTube URL into `stems`.
    /// When YouTube rejects the anonymous client, the signed-in one is tried.
    pub(super) async fn youtube_download_audio(
        self: &Arc<Self>,
        song_id: &str,
        url: &str,
        stems: &Arc<Stems>,
        cancel: &CancellationToken,
    ) -> Result<(), String> {
        let on_progress = |p| self.report_download(song_id, p);
        let download = async |client: Arc<Innertube>| {
            youtube::download_audio(&client, url, stems, cancel, Some(&on_progress)).await
        };

        song_log(song_id, format!("ดึงข้อมูลวิดีโอและลิงก์ stream: {url}"));
        let deadline = Instant::now() + REFUSED_RETRY_WINDOW;
        let mut client = self.anonymous_client().await?;
        let mut error = loop {
            let error = match download(client.clone()).await {
                Ok(()) => return Ok(()),
                Err(e) => e,
            };
            match self.next_session(&client, &error, deadline).await {
                Some(next) if !cancel.is_cancelled() => client = next,
                _ => break error,
            }
        };
        let needs_account =
            youtube::is_login_error(&error) || youtube::is_download_blocked_error(&error);
        if needs_account
            && !cancel.is_cancelled()
            && let Some(account) = self.account_client().await
        {
            song_log(
                song_id,
                format!("ดาวน์โหลดแบบไม่ล็อกอินไม่สำเร็จ ({error}) — ลองใหม่ด้วยบัญชี YouTube ที่ล็อกอินไว้"),
            );
            self.update_song(song_id, |s| s.progress_pct = None);
            error = match download(account).await {
                Ok(()) => return Ok(()),
                Err(e) => e,
            };
            song_log(song_id, format!("ดาวน์โหลดด้วยบัญชีที่ล็อกอินล้มเหลว: {error}"));
        }
        Err(self.decorate_youtube_error(error))
    }

    pub(super) async fn resolve_video_streams_for_song(
        self: &Arc<Self>,
        video_id: &str,
        skip_urls: &[String],
        deadline: Instant,
    ) -> Result<VideoStreams, String> {
        let quality = self.video_quality();
        let resolve = async |client: Arc<Innertube>| {
            youtube::resolve_video_streams_skipping(&client, video_id, quality, skip_urls).await
        };
        let mut client = self.anonymous_client().await?;
        let error = loop {
            let error = match resolve(client.clone()).await {
                Ok(streams) => return Ok(streams),
                Err(e) => e,
            };
            match self.next_session(&client, &error, deadline).await {
                Some(next) => client = next,
                None => break error,
            }
        };
        if youtube::is_login_error(&error)
            && let Some(account) = self.account_client().await
            && let Ok(streams) = resolve(account).await
        {
            return Ok(streams);
        }
        Err(self.decorate_youtube_error(error))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn karaoke_query_appends_suffix_once() {
        assert_eq!(karaoke_query("เพลงรัก"), "เพลงรัก karaoke");
        assert_eq!(karaoke_query("  รัก  "), "รัก karaoke");
        assert_eq!(karaoke_query("karaoke รัก"), "karaoke รัก");
        assert_eq!(karaoke_query("KARAOKE"), "KARAOKE");
        assert_eq!(karaoke_query(""), "karaoke");
    }

    fn result(video_id: &str, title: &str, artist: &str) -> SearchResult {
        SearchResult {
            video_id: video_id.to_string(),
            title: title.to_string(),
            artist: artist.to_string(),
            duration_secs: None,
            song: false,
        }
    }

    #[test]
    fn videos_are_swapped_only_for_the_same_song() {
        let songs = vec![
            result("song1", "กลัว", "Palmy"),
            result("song2", "ซ่อนกลิ่น", "Palmy"),
        ];
        let pick =
            |id, title| pick_song(&result(id, title, "genie"), songs.clone()).map(|s| s.video_id);
        assert_eq!(
            pick("mv", "PALMY - ซ่อนกลิ่น [Official MV]").as_deref(),
            Some("song2")
        );
        assert_eq!(
            pick("mv", "PALMY ซ่อนกลิ่น Official Music Video").as_deref(),
            Some("song2")
        );
        assert_eq!(pick("song1", "อะไรก็ได้").as_deref(), Some("song1"));
        assert_eq!(
            pick("mv", "ซ่อนกลิ่น - ปาล์มมี่ 【OFFICIAL MV】").as_deref(),
            Some("song2")
        );
        assert_eq!(pick("mv", "MV กลัว - ปาล์มมี่").as_deref(), Some("song1"));
        assert_eq!(pick("mv", "กลัวความสูง - vlog"), None);
        assert_eq!(pick("mv", "Vlog เที่ยวทะเล"), None);
        let cover = vec![result("song3", "Yellow (cover)", "Someone")];
        assert_eq!(
            pick_song(&result("mv", "Coldplay - Yellow", ""), cover).map(|s| s.video_id),
            None
        );
    }

    #[tokio::test]
    #[ignore = "hits live YouTube network"]
    async fn live_karaoke_lists_songs_that_load() {
        let dir = std::env::temp_dir().join(format!("rustoke-song-{}", uuid::Uuid::new_v4()));
        let config = crate::config::Config {
            cache_root: dir.clone(),
            ..Default::default()
        };
        let (engine, _host) = crate::audio::init_null_audio(None);
        let shared = Shared::new(config, engine, tokio::sync::mpsc::unbounded_channel().0);
        let found = shared
            .search("ซ่อนกลิ่น ปาล์มมี่", PlayMode::Karaoke, SearchKind::Songs)
            .await
            .unwrap()
            .results;
        println!("songs: {:?}", &found[..3.min(found.len())]);
        for url in [
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
            "https://www.youtube.com/watch?v=x8VYWazR5mE",
        ] {
            let video = shared.resolve_link(url).await.unwrap();
            let song = shared.song_for(&video).await;
            println!("{video:?}\n  -> {song:?}");
        }
        let url = format!("https://www.youtube.com/watch?v={}", found[0].video_id);
        std::fs::create_dir_all(&dir).unwrap();
        let stems = Arc::new(Stems::new(&dir, 44_100));
        shared
            .download_song("t", &url, &stems, &CancellationToken::new())
            .await
            .unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Songs that YouTube refuses to many sessions must still load.
    #[tokio::test]
    #[ignore = "hits live YouTube network"]
    async fn live_refused_sessions_are_replaced() {
        let dir = std::env::temp_dir().join(format!("rustoke-live-{}", uuid::Uuid::new_v4()));
        let config = crate::config::Config {
            cache_root: dir.clone(),
            ..Default::default()
        };
        let (engine, _host) = crate::audio::init_null_audio(None);
        let shared = Shared::new(config, engine, tokio::sync::mpsc::unbounded_channel().0);
        *shared.youtube_auth.lock().unwrap() = Default::default();
        let cancel = CancellationToken::new();
        for round in 0..3 {
            for id in ["_e2zsZGYQ_g", "KprwPtwmnKA"] {
                *shared.yt_client.lock().await = None;
                let started = Instant::now();
                let url = format!("https://www.youtube.com/watch?v={id}");
                let workdir = dir.join(format!("{id}-{round}"));
                std::fs::create_dir_all(&workdir).unwrap();
                let stems = Arc::new(Stems::new(&workdir, 44_100));
                let done = shared
                    .youtube_download_audio(id, &url, &stems, &cancel)
                    .await;
                println!("audio {id}: {done:?} in {:.1?}", started.elapsed());
                let seconds = stems.duration_secs();
                assert!(seconds > 120.0, "{seconds}");

                *shared.yt_client.lock().await = None;
                let started = Instant::now();
                let deadline = started + REFUSED_RETRY_WINDOW;
                let streams = shared
                    .resolve_video_streams_for_song(id, &[], deadline)
                    .await;
                println!(
                    "video {id}: ok={} in {:.1?}",
                    streams.is_ok(),
                    started.elapsed()
                );
                streams.unwrap();
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
