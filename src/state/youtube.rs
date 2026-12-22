//! YouTube operations with the anonymous client first and the signed-in TV
//! account as a fallback.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use innertube_rs::Innertube;
use tokio_util::sync::CancellationToken;

use super::Shared;
use super::pipeline::{fmt_size, song_log};
use crate::installer;
use crate::model::{Playlist, SearchResult};
use crate::youtube::{self, DownloadStage, VideoStreams};

const SEARCH_CACHE_TTL: Duration = Duration::from_secs(300);
const SEARCH_CACHE_MAX: usize = 200;

pub(super) struct SearchCacheEntry {
    at: Instant,
    results: Vec<SearchResult>,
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

    /// Search YouTube via innertube-rs, using a short-lived in-memory cache.
    pub async fn search(self: &Arc<Self>, raw_query: &str) -> Result<Vec<SearchResult>, String> {
        let q = raw_query.trim();
        if q.is_empty() {
            return Err("กรุณาพิมพ์ชื่อเพลงที่ต้องการค้นหา".to_string());
        }
        if youtube::is_youtube_url(q) {
            return Err("นี่เป็นลิงก์ YouTube — วางในช่องแล้วกด “เพิ่มจากลิงก์” ได้เลย".to_string());
        }
        let key = q.to_lowercase();
        if let Some(cached) = self.cached_search(&key) {
            return Ok(cached);
        }
        let results = self.search_uncached(q).await?;
        let mut cache = self.search_cache.lock().unwrap();
        if cache.len() >= SEARCH_CACHE_MAX {
            cache.retain(|_, entry| entry.is_fresh());
        }
        cache.insert(
            key,
            SearchCacheEntry {
                at: Instant::now(),
                results: results.clone(),
            },
        );
        Ok(results)
    }

    /// Search uses the signed-in TV client when available (it accepts the OAuth
    /// token); otherwise — or if the account request fails — the anonymous one.
    async fn search_uncached(self: &Arc<Self>, q: &str) -> Result<Vec<SearchResult>, String> {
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

    fn cached_search(&self, key: &str) -> Option<Vec<SearchResult>> {
        let cache = self.search_cache.lock().unwrap();
        let entry = cache.get(key).filter(|entry| entry.is_fresh())?;
        Some(entry.results.clone())
    }

    /// For video modes, resolve the video that will actually be played by
    /// searching YouTube for the selected song's own title/artist with
    /// "karaoke" appended and taking the first result.
    pub async fn resolve_karaoke_meta(
        self: &Arc<Self>,
        meta: &SearchResult,
    ) -> Result<SearchResult, String> {
        let base = format!("{} {}", meta.title.trim(), meta.artist.trim());
        self.search(&karaoke_query(&base))
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| "ไม่พบวิดีโอคาราโอเกะจากผลการค้นหา".to_string())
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

    /// Download best audio for a YouTube URL into `workdir` (returns `input.wav`).
    /// When YouTube rejects the anonymous client, the signed-in one is tried.
    pub(super) async fn youtube_download_audio(
        self: &Arc<Self>,
        song_id: &str,
        url: &str,
        workdir: &Path,
        cancel: &CancellationToken,
    ) -> Result<PathBuf, String> {
        let on_stage = |stage: DownloadStage| match stage {
            DownloadStage::Downloading(p) => {
                let pct = p.total_bytes.map(|total| {
                    let pct = p.bytes.saturating_mul(100).checked_div(total);
                    pct.unwrap_or(100).min(100) as u8
                });
                self.update_song(song_id, |s| s.progress_pct = pct);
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
            DownloadStage::ConvertingWav => {
                self.update_song(song_id, |s| s.progress_pct = None);
                song_log(song_id, "↻ แปลงเสียงเป็น WAV (ffmpeg)…");
            }
            DownloadStage::Converted => {
                song_log(song_id, "✓ แปลงเสียงเป็น WAV เสร็จ");
            }
        };
        installer::ensure_ffmpeg_ready(self, cancel).await?;
        let mut config = self.config.clone();
        config.ffmpeg = self.ffmpeg_program();
        let download = async |client: Arc<Innertube>| {
            youtube::download_audio(&config, &client, url, workdir, cancel, Some(&on_stage)).await
        };

        let client = self.anonymous_client().await?;
        song_log(song_id, format!("ดึงข้อมูลวิดีโอและลิงก์ stream: {url}"));
        let mut error = match download(client).await {
            Ok(path) => return Ok(path),
            Err(e) => e,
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
                Ok(path) => return Ok(path),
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
    ) -> Result<VideoStreams, String> {
        let quality = self.video_quality();
        let resolve = async |client: &Innertube| {
            youtube::resolve_video_streams_skipping(client, video_id, quality, skip_urls).await
        };
        let client = self.anonymous_client().await?;
        let error = match resolve(&client).await {
            Ok(streams) => return Ok(streams),
            Err(e) => e,
        };
        if youtube::is_login_error(&error)
            && let Some(account) = self.account_client().await
            && let Ok(streams) = resolve(&account).await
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
}
