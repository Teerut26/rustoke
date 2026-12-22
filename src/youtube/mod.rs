//! YouTube operations backed by `innertube-rs` (YouTube's InnerTube API with an
//! embedded QuickJS decipher engine). Replaces the old yt-dlp pipeline, so the
//! Smart TV OAuth login can be used directly without exchanging web cookies.

mod download;
mod streams;

use std::collections::HashSet;

use innertube_rs::models::music::MusicSearchFilter;
use innertube_rs::models::video::{GetVideoInfoOptions, PlayerResponse};
use innertube_rs::{Innertube, InnertubeError, SearchResultItem};
use reqwest::Url;

use crate::config::MAX_SONG_DURATION_SECS;
use crate::model::{Playlist, SearchResult};

pub use download::{DownloadStage, download_audio, is_download_blocked_error};
pub use streams::{VideoStreams, resolve_video_streams_skipping};

pub const CANCELLED_MSG: &str = "ยกเลิกแล้ว";

const UNKNOWN_TITLE: &str = "ไม่ทราบชื่อเพลง";
const UNKNOWN_ARTIST: &str = "YouTube";

/// Explicit InnerTube clients whose player responses still expose direct stream
/// URLs with different signature/PO-token paths, in order of preference.
///
/// Always request one of these instead of making an unqualified call: the
/// default runs an internal multi-client fallback burst, which can make YouTube
/// reject the freshly issued stream URLs with HTTP 403.
const STREAM_CLIENTS: &[&str] = &["VISIONOS", "IOS", "ANDROID_VR"];

/// True when a YouTube error looks like the request needs a signed-in account
/// (bot gate, age/private/members-only gate, etc.).
pub fn is_login_error(text: &str) -> bool {
    let t = text.to_lowercase();
    const NEEDLES: &[&str] = &[
        "sign in to confirm",
        "not a bot",
        "login_required",
        "login required",
        "login details are needed",
        "authentication is required",
        "requires login",
        "log in to",
        "sign in to",
        "confirm your age",
        "age-restricted",
        "age restricted",
        "this video is private",
        "private video",
        "members-only",
        "members only",
        "join this channel",
        "use --cookies",
        "--cookies-from-browser",
    ];
    NEEDLES.iter().any(|needle| t.contains(needle))
}

pub fn map_innertube_error(err: InnertubeError) -> String {
    match err {
        InnertubeError::Network(e) => format!("เชื่อมต่อ YouTube ไม่สำเร็จ: {e}"),
        InnertubeError::Restricted(reason) | InnertubeError::AuthenticationRequired(reason) => {
            format!("YouTube ไม่ให้เล่นวิดีโอนี้: {reason}")
        }
        InnertubeError::OAuth2(m) => format!("ล็อกอิน YouTube มีปัญหา: {m}"),
        other => format!("YouTube ทำงานไม่สำเร็จ: {other}"),
    }
}

/// Parse `raw` as a web URL on one of YouTube's own hosts.
fn parse_youtube_url(raw: &str) -> Option<Url> {
    let url = Url::parse(raw.trim()).ok()?;
    let is_web = matches!(url.scheme(), "http" | "https");
    let host = url.host_str()?;
    let is_youtube = host == "youtu.be"
        || ["youtube.com", "youtube-nocookie.com"]
            .iter()
            .any(|domain| {
                host.strip_suffix(domain)
                    .is_some_and(|sub| sub.is_empty() || sub.ends_with('.'))
            });
    (is_web && is_youtube).then_some(url)
}

/// Returns true for youtube.com / youtu.be / music.youtube.com style links.
pub fn is_youtube_url(raw: &str) -> bool {
    parse_youtube_url(raw).is_some()
}

/// True for plausible video ids (used to validate client input).
pub fn is_valid_video_id(id: &str) -> bool {
    (5..=32).contains(&id.len())
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Error for songs over the length limit, `None` when the duration is fine.
pub fn too_long_error(duration_secs: Option<f64>) -> Option<String> {
    duration_secs
        .filter(|d| d.is_finite() && *d > MAX_SONG_DURATION_SECS + 1.0)
        .map(|d| {
            format!(
                "เพลงนี้ยาวเกินไป ({:.1} นาที) — รองรับสูงสุด {} นาที",
                d / 60.0,
                (MAX_SONG_DURATION_SECS / 60.0) as u32
            )
        })
}

/// Trimmed text, or `fallback` when blank.
fn text_or(raw: &str, fallback: &str) -> String {
    match raw.trim() {
        "" => fallback.to_string(),
        text => text.to_string(),
    }
}

/// Extract the 11-character video id from common YouTube URL shapes.
pub fn video_id_from_url(raw: &str) -> Option<String> {
    let url = parse_youtube_url(raw)?;
    let segments: Vec<&str> = url
        .path_segments()
        .map(|s| s.filter(|p| !p.is_empty()).collect())
        .unwrap_or_default();
    let candidate = if url.host_str() == Some("youtu.be") {
        segments.first().map(|s| s.to_string())
    } else if url.path().starts_with("/watch") {
        url.query_pairs()
            .find(|(k, _)| k == "v")
            .map(|(_, v)| v.into_owned())
    } else {
        match segments[..] {
            ["shorts" | "live" | "embed" | "v", id, ..] => Some(id.to_string()),
            _ => None,
        }
    };
    candidate.filter(|id| id.len() == 11 && is_valid_video_id(id))
}

/// The `list` id of a YouTube link that points into a playlist.
pub fn playlist_id_from_url(raw: &str) -> Option<String> {
    let url = parse_youtube_url(raw)?;
    let id = url.query_pairs().find(|(k, _)| k == "list")?.1.into_owned();
    let plausible = (2..=128).contains(&id.len())
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    plausible.then_some(id)
}

/// Most songs listed from one playlist.
pub const MAX_PLAYLIST_SONGS: usize = 200;

const NO_SONGS: &str = "ไม่พบเพลงใน playlist นี้ (อาจเป็นส่วนตัวหรือถูกลบแล้ว)";

/// A Mix (`RD…`) is generated around a video and has no playlist page; its songs
/// come from the watch page, without durations.
async fn mix(client: &Innertube, playlist_id: &str, seed: &str) -> Result<Playlist, String> {
    let next = client
        .get_playlist_watch_next(seed, playlist_id, None)
        .await
        .map_err(map_innertube_error)?;
    let mut seen = HashSet::new();
    let songs: Vec<SearchResult> = next
        .playlist_items
        .into_iter()
        .filter(|v| is_valid_video_id(&v.video_id) && seen.insert(v.video_id.clone()))
        .take(MAX_PLAYLIST_SONGS)
        .map(|v| SearchResult {
            title: text_or(&v.title, UNKNOWN_TITLE),
            artist: text_or(&v.author, UNKNOWN_ARTIST),
            duration_secs: None,
            video_id: v.video_id,
        })
        .collect();
    if songs.is_empty() {
        return Err(NO_SONGS.to_string());
    }
    Ok(Playlist {
        title: "YouTube Mix".to_string(),
        songs,
        truncated: false,
    })
}

/// List a playlist's playable songs, following pages up to [`MAX_PLAYLIST_SONGS`].
/// `seed` is the video the link was opened on, needed for Mixes.
pub async fn playlist(
    client: &Innertube,
    playlist_id: &str,
    seed: Option<&str>,
) -> Result<Playlist, String> {
    if let Some(rest) = playlist_id.strip_prefix("RD")
        && let Some(seed) = seed.or_else(|| (rest.len() == 11).then_some(rest))
    {
        return mix(client, playlist_id, seed).await;
    }
    let view = client
        .get_playlist(playlist_id)
        .await
        .map_err(map_innertube_error)?;
    let mut found = Playlist {
        title: text_or(&view.title, "Playlist"),
        songs: Vec::new(),
        truncated: false,
    };
    let mut seen = HashSet::new();
    let mut videos = view.videos;
    let mut next = view.continuation_token;
    loop {
        for video in videos {
            if !video.is_playable || !is_valid_video_id(&video.id) || !seen.insert(video.id.clone())
            {
                continue;
            }
            if found.songs.len() == MAX_PLAYLIST_SONGS {
                found.truncated = true;
                return Ok(found);
            }
            found.songs.push(SearchResult {
                title: text_or(&video.title, UNKNOWN_TITLE),
                artist: text_or(&video.author, UNKNOWN_ARTIST),
                duration_secs: video
                    .duration_ms
                    .map(|ms| ms as f64 / 1000.0)
                    .or_else(|| parse_duration_text(video.duration.as_deref())),
                video_id: video.id,
            });
        }
        let Some(token) = next.take() else { break };
        // A failed later page still leaves a usable list.
        let Ok(page) = client.get_playlist_continuation(&token).await else {
            found.truncated = true;
            break;
        };
        if page.videos.is_empty() {
            break;
        }
        videos = page.videos;
        next = page.continuation_token;
    }
    if found.songs.is_empty() {
        return Err(NO_SONGS.to_string());
    }
    Ok(found)
}

/// Parse YouTube duration text such as `3:34` or `1:02:03` into seconds.
fn parse_duration_text(raw: Option<&str>) -> Option<f64> {
    let total = raw?.trim().split(':').try_fold(0u64, |total, part| {
        let part = part.trim();
        if !part.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        total.checked_mul(60)?.checked_add(part.parse().ok()?)
    })?;
    Some(total as f64)
}

pub async fn search(
    client: &Innertube,
    query: &str,
    limit: usize,
) -> Result<Vec<SearchResult>, String> {
    let query = query.trim();
    if query.is_empty() {
        return Err("กรุณาพิมพ์ชื่อเพลงที่ต้องการค้นหา".to_string());
    }
    let results = client
        .search(query, None)
        .await
        .map_err(map_innertube_error)?;
    let found: Vec<SearchResult> = results
        .items
        .into_iter()
        .filter_map(|item| match item {
            SearchResultItem::Video(v) => Some(v),
            _ => None,
        })
        .filter(|v| !v.video_id.is_empty() && !v.title.trim().is_empty())
        .take(limit.max(1))
        .map(|v| SearchResult {
            title: v.title.trim().to_string(),
            artist: text_or(&v.author, UNKNOWN_ARTIST),
            duration_secs: parse_duration_text(v.duration.as_deref()),
            video_id: v.video_id,
        })
        .collect();
    if found.is_empty() {
        return Err("ไม่พบผลการค้นหา ลองค้นหาด้วยคำอื่น".to_string());
    }
    Ok(found)
}

/// Search YouTube Music's "Songs" shelf: released tracks only, no videos.
pub async fn search_songs(
    client: &Innertube,
    query: &str,
    limit: usize,
) -> Result<Vec<SearchResult>, String> {
    let results = client
        .search_music(query.trim(), Some(MusicSearchFilter::Songs))
        .await
        .map_err(map_innertube_error)?;
    let found: Vec<SearchResult> = results
        .songs
        .into_iter()
        .filter(|s| is_valid_video_id(&s.video_id) && !s.title.trim().is_empty())
        .take(limit.max(1))
        .map(|s| {
            let artists: Vec<&str> = s.artists.iter().map(|a| a.name.trim()).collect();
            SearchResult {
                title: s.title.trim().to_string(),
                artist: text_or(&artists.join(", "), UNKNOWN_ARTIST),
                duration_secs: s
                    .duration_ms
                    .map(|ms| ms as f64 / 1000.0)
                    .or_else(|| parse_duration_text(s.duration.as_deref())),
                video_id: s.video_id,
            }
        })
        .collect();
    if found.is_empty() {
        return Err("ไม่พบเพลง ลองค้นหาด้วยคำอื่น".to_string());
    }
    Ok(found)
}

/// Ask a specific InnerTube client for the player response of a video.
async fn fetch_player_response(
    client: &Innertube,
    video_id: &str,
    client_name: &str,
) -> Result<PlayerResponse, String> {
    let options = GetVideoInfoOptions {
        client: Some(client_name.to_string()),
        ..Default::default()
    };
    client
        .get_basic_info(video_id, Some(&options))
        .await
        .map(|info| info.player_response)
        .map_err(map_innertube_error)
}

/// Check that a video is playable and extract its metadata.
fn video_metadata(video_id: &str, info: &PlayerResponse) -> Result<SearchResult, String> {
    let playability = &info.playability_status;
    if playability.status != "OK" {
        let reason = playability
            .reason
            .as_deref()
            .filter(|r| !r.trim().is_empty())
            .unwrap_or(&playability.status);
        return Err(format!("YouTube ไม่ให้เล่นวิดีโอนี้: {reason}"));
    }
    let details = info
        .video_details
        .as_ref()
        .ok_or_else(|| "ไม่พบข้อมูลวิดีโอ YouTube".to_string())?;
    if details.is_live == Some(true) || details.is_live_content == Some(true) {
        return Err("ไม่รองรับลิงก์ไลฟ์สดหรือพรีเมียร์รอเริ่ม".to_string());
    }
    Ok(SearchResult {
        video_id: text_or(&details.video_id, video_id),
        title: text_or(&details.title, UNKNOWN_TITLE),
        artist: text_or(&details.author, UNKNOWN_ARTIST),
        duration_secs: details
            .length_seconds
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|d| d.is_finite() && *d > 0.0),
    })
}

/// Fetch a playable player response, trying each client until one works. Also
/// returns the name of that client.
async fn fetch_video(
    client: &Innertube,
    video_id: &str,
) -> Result<(PlayerResponse, SearchResult, &'static str), String> {
    let mut last_err = "ไม่พบข้อมูลวิดีโอ YouTube".to_string();
    for client_name in STREAM_CLIENTS {
        let result = fetch_player_response(client, video_id, client_name)
            .await
            .and_then(|info| {
                video_metadata(video_id, &info).map(|meta| (info, meta, *client_name))
            });
        match result {
            Ok(found) => return Ok(found),
            // Other anonymous clients hit the same gate.
            Err(e) if is_login_error(&e) => return Err(e),
            Err(e) => last_err = e,
        }
    }
    Err(last_err)
}

pub async fn resolve_url(client: &Innertube, url: &str) -> Result<SearchResult, String> {
    let video_id = video_id_from_url(url)
        .ok_or_else(|| "รองรับเฉพาะลิงก์ YouTube (youtube.com / youtu.be) เท่านั้น".to_string())?;
    let (_, meta, _) = fetch_video(client, &video_id).await?;
    Ok(meta)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio_util::sync::CancellationToken;

    use crate::config::Config;

    #[test]
    fn extracts_video_ids_from_urls() {
        assert_eq!(
            video_id_from_url("https://www.youtube.com/watch?v=dQw4w9WgXcQ"),
            Some("dQw4w9WgXcQ".into())
        );
        assert_eq!(
            video_id_from_url("https://youtu.be/dQw4w9WgXcQ?t=42"),
            Some("dQw4w9WgXcQ".into())
        );
        assert_eq!(
            video_id_from_url("https://music.youtube.com/watch?v=dQw4w9WgXcQ&list=RDAMVM"),
            Some("dQw4w9WgXcQ".into())
        );
        assert_eq!(
            video_id_from_url("https://www.youtube.com/shorts/dQw4w9WgXcQ"),
            Some("dQw4w9WgXcQ".into())
        );
        assert_eq!(
            video_id_from_url("https://www.youtube.com/live/dQw4w9WgXcQ?feature=share"),
            Some("dQw4w9WgXcQ".into())
        );
        assert_eq!(video_id_from_url("https://vimeo.com/123456"), None);
        assert_eq!(
            video_id_from_url("https://www.youtube.com/watch?v=short"),
            None
        );
        assert_eq!(video_id_from_url("not a url"), None);
    }

    #[test]
    fn extracts_playlist_ids_from_urls() {
        let id = |url| playlist_id_from_url(url);
        assert_eq!(
            id("https://www.youtube.com/playlist?list=PL123_-ab").as_deref(),
            Some("PL123_-ab")
        );
        assert_eq!(
            id("https://youtu.be/jNQXAC9IVRw?list=RDabc").as_deref(),
            Some("RDabc")
        );
        assert_eq!(id("https://www.youtube.com/watch?v=jNQXAC9IVRw"), None);
        assert_eq!(id("https://www.youtube.com/playlist?list=a%20b"), None);
        assert_eq!(id("https://vimeo.com/playlist?list=PL123"), None);
    }

    #[tokio::test]
    #[ignore = "needs network"]
    async fn live_playlist_lists_songs() {
        let client = Innertube::new().await.unwrap();
        for id in ["PLFgquLnL59alCl_2TQvOiD5Vgm1hCaGSI", "RDdQw4w9WgXcQ"] {
            match playlist(&client, id, None).await {
                Ok(found) => println!(
                    "{id}: {} — {} songs, truncated={}, first={:?}",
                    found.title,
                    found.songs.len(),
                    found.truncated,
                    found.songs.first()
                ),
                Err(e) => println!("{id}: ERROR {e}"),
            }
        }
    }

    #[test]
    fn youtube_url_detection() {
        assert!(is_youtube_url("https://www.youtube.com/watch?v=abc"));
        assert!(is_youtube_url("https://youtu.be/abc"));
        assert!(is_youtube_url("https://music.youtube.com/watch?v=abc"));
        assert!(is_youtube_url("http://m.youtube.com/watch?v=abc"));
        assert!(!is_youtube_url("https://vimeo.com/123"));
        assert!(!is_youtube_url("youtube.com/watch?v=abc"));
        assert!(!is_youtube_url("hello yellow"));
        assert!(!is_youtube_url("https://notyoutube.com/watch?v=abc"));
    }

    #[test]
    fn parses_duration_text() {
        assert_eq!(parse_duration_text(Some("3:34")), Some(214.0));
        assert_eq!(parse_duration_text(Some("1:02:03")), Some(3723.0));
        assert_eq!(parse_duration_text(Some("59")), Some(59.0));
        assert_eq!(parse_duration_text(Some("")), None);
        assert_eq!(parse_duration_text(Some("LIVE")), None);
        assert_eq!(parse_duration_text(None), None);
    }

    #[test]
    fn detects_login_errors() {
        assert!(is_login_error(
            "YouTube ไม่ให้เล่นวิดีโอนี้: Video is not playable: LOGIN_REQUIRED (Sign in to confirm you’re not a bot)"
        ));
        assert!(is_login_error(
            "YouTube ไม่ให้เล่นวิดีโอนี้: Video is not playable: LOGIN_REQUIRED (Sign in to confirm your age)"
        ));
        assert!(is_login_error(
            "Private video. Sign in if you've been granted access"
        ));
        assert!(!is_login_error("เชื่อมต่อ YouTube ไม่สำเร็จ: network timeout"));
        assert!(!is_login_error("YouTube ทำงานไม่สำเร็จ"));
    }

    #[tokio::test]
    #[ignore = "hits live YouTube network"]
    async fn live_search_resolve_and_download_audio() {
        let client = Innertube::new().await.expect("create innertube client");
        let results = search(&client, "rick astley never gonna give you up", 3)
            .await
            .expect("search");
        assert!(!results.is_empty());
        let meta = resolve_url(&client, "https://www.youtube.com/watch?v=jNQXAC9IVRw")
            .await
            .expect("resolve");
        assert!(!meta.title.is_empty());
        assert!(meta.duration_secs.unwrap_or(0.0) > 0.0);

        let dir = std::env::temp_dir().join(format!("rustoke-yt-live-{}", uuid::Uuid::new_v4()));
        let cfg = Config::default();
        let cancel = CancellationToken::new();
        let wav = download_audio(
            &cfg,
            &client,
            "https://www.youtube.com/watch?v=jNQXAC9IVRw",
            &dir,
            &cancel,
            None,
        )
        .await
        .expect("download audio");
        assert!(wav.is_file());
        let duration = crate::media::wav_duration_secs(&wav).unwrap_or(0.0);
        assert!(duration > 5.0, "wav duration {duration}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    #[ignore = "hits live YouTube network, needs ffprobe"]
    async fn live_video_stream_follows_quality() {
        use crate::video::VideoQuality;
        let client = Innertube::new().await.expect("create innertube client");
        for quality in VideoQuality::ALL {
            let streams = resolve_video_streams_skipping(&client, "dQw4w9WgXcQ", quality, &[])
                .await
                .expect("resolve streams");
            let out = tokio::process::Command::new("ffprobe")
                .args(["-v", "error", "-user_agent", &streams.user_agent])
                .args(["-show_entries", "stream=codec_name,height,color_space"])
                .args(["-of", "csv=p=0", &streams.video_url])
                .output()
                .await
                .expect("run ffprobe");
            let text = String::from_utf8_lossy(&out.stdout);
            println!("{quality:?}: {}", text.trim());
            assert!(text.contains(&quality.height().to_string()), "{text}");
        }
    }
}
