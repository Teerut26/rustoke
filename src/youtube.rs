//! YouTube operations backed by `innertube-rs` (YouTube's InnerTube API with an
//! embedded QuickJS decipher engine). Replaces the old yt-dlp pipeline, so the
//! Smart TV OAuth login can be used directly without exchanging web cookies.

use std::path::{Path, PathBuf};
use std::time::Duration;

use innertube_rs::endpoints::player::{resolve_stream_url_full, select_format};
use innertube_rs::{
    FormatFilter, FormatType, Innertube, InnertubeError, QualityPreference, SearchResultItem,
};
use tokio::io::AsyncWriteExt;
use tokio_util::sync::CancellationToken;

use crate::config::{Config, MAX_SONG_DURATION_SECS};
use crate::media::{run_command, CmdError};
use crate::model::SearchResult;

pub const CANCELLED_MSG: &str = "ยกเลิกแล้ว";
const CHUNK_TIMEOUT: Duration = Duration::from_secs(60);
const WAV_CONVERT_TIMEOUT: Duration = Duration::from_secs(180);
const MAX_AUDIO_BYTES: u64 = 500 * 1024 * 1024;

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

/// Extract the 11-character video id from common YouTube URL shapes.
pub fn video_id_from_url(raw: &str) -> Option<String> {
    let url = reqwest::Url::parse(raw.trim()).ok()?;
    let host = url.host_str()?.to_ascii_lowercase();
    let host_ok = host == "youtu.be"
        || host == "youtube.com"
        || host.ends_with(".youtube.com")
        || host.ends_with(".youtube-nocookie.com")
        || host == "youtube-nocookie.com";
    if !host_ok {
        return None;
    }
    let segments: Vec<&str> = url
        .path_segments()
        .map(|s| s.filter(|p| !p.is_empty()).collect())
        .unwrap_or_default();
    let candidate: Option<String> = if host == "youtu.be" {
        segments.first().map(|s| s.to_string())
    } else if url.path() == "/watch" || url.path().starts_with("/watch") {
        url.query_pairs()
            .find(|(k, _)| k == "v")
            .map(|(_, v)| v.into_owned())
    } else {
        match segments.first().copied() {
            Some(first) if matches!(first, "shorts" | "live" | "embed" | "v") => {
                segments.get(1).map(|s| s.to_string())
            }
            _ => None,
        }
    };
    let id = candidate?;
    if id.len() == 11
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        Some(id)
    } else {
        None
    }
}

/// Parse YouTube duration text such as `3:34` or `1:02:03` into seconds.
pub fn parse_duration_text(raw: Option<&str>) -> Option<f64> {
    let s = raw?.trim();
    if s.is_empty() {
        return None;
    }
    let mut total: u64 = 0;
    let mut parts = 0usize;
    for part in s.split(':') {
        let part = part.trim();
        if part.is_empty() || !part.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let value: u64 = part.parse().ok()?;
        total = total.checked_mul(60)?.checked_add(value)?;
        parts += 1;
    }
    if parts == 0 {
        None
    } else {
        Some(total as f64)
    }
}

fn audio_ext_for_mime(mime: &str) -> &'static str {
    let m = mime.to_ascii_lowercase();
    if m.contains("webm") {
        "webm"
    } else if m.contains("mp4") {
        "m4a"
    } else if m.contains("3gpp") {
        "3gp"
    } else if m.contains("mpeg") {
        "mp3"
    } else {
        "bin"
    }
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
    let limit = limit.max(1);
    let results = client.search(query, None).await.map_err(map_innertube_error)?;
    let mut out = Vec::new();
    for item in results.items {
        let SearchResultItem::Video(v) = item else {
            continue;
        };
        let title = v.title.trim().to_string();
        if v.video_id.is_empty() || title.is_empty() {
            continue;
        }
        let artist = if v.author.trim().is_empty() {
            "YouTube".to_string()
        } else {
            v.author.trim().to_string()
        };
        out.push(SearchResult {
            video_id: v.video_id,
            title,
            artist,
            duration_secs: parse_duration_text(v.duration.as_deref()),
        });
        if out.len() >= limit {
            break;
        }
    }
    if out.is_empty() {
        return Err("ไม่พบผลการค้นหา ลองค้นหาด้วยคำอื่น".to_string());
    }
    Ok(out)
}

async fn fetch_video(
    client: &Innertube,
    video_id: &str,
) -> Result<(innertube_rs::models::video::PlayerResponse, SearchResult), String> {
    let info = client
        .get_video_info(video_id)
        .await
        .map_err(map_innertube_error)?;
    if info.playability_status.status != "OK" {
        let reason = info
            .playability_status
            .reason
            .clone()
            .filter(|r| !r.trim().is_empty())
            .unwrap_or_else(|| info.playability_status.status.clone());
        return Err(format!("YouTube ไม่ให้เล่นวิดีโอนี้: {reason}"));
    }
    let details = info
        .video_details
        .clone()
        .ok_or_else(|| "ไม่พบข้อมูลวิดีโอ YouTube".to_string())?;
    if details.is_live == Some(true) || details.is_live_content == Some(true) {
        return Err("ไม่รองรับลิงก์ไลฟ์สดหรือพรีเมียร์รอเริ่ม".to_string());
    }
    let title = if details.title.trim().is_empty() {
        "ไม่ทราบชื่อเพลง".to_string()
    } else {
        details.title.trim().to_string()
    };
    let artist = if details.author.trim().is_empty() {
        "YouTube".to_string()
    } else {
        details.author.trim().to_string()
    };
    let duration_secs = details
        .length_seconds
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|d| d.is_finite() && *d > 0.0);
    let id = if details.video_id.trim().is_empty() {
        video_id.to_string()
    } else {
        details.video_id.trim().to_string()
    };
    Ok((
        info,
        SearchResult {
            video_id: id,
            title,
            artist,
            duration_secs,
        },
    ))
}

pub async fn resolve_url(client: &Innertube, url: &str) -> Result<SearchResult, String> {
    let video_id = video_id_from_url(url)
        .ok_or_else(|| "รองรับเฉพาะลิงก์ YouTube (youtube.com / youtu.be) เท่านั้น".to_string())?;
    let (_, meta) = fetch_video(client, &video_id).await?;
    Ok(meta)
}

/// Download the best audio-only stream for a YouTube URL, convert it to WAV
/// (for Demucs) and return the path to `input.wav` in `workdir`.
pub async fn download_audio(
    cfg: &Config,
    client: &Innertube,
    url: &str,
    workdir: &Path,
    cancel: &CancellationToken,
) -> Result<PathBuf, String> {
    let video_id = video_id_from_url(url)
        .ok_or_else(|| "ลิงก์ YouTube ไม่ถูกต้อง".to_string())?;
    std::fs::create_dir_all(workdir)
        .map_err(|e| format!("สร้างโฟลเดอร์ชั่วคราวไม่สำเร็จ: {e}"))?;
    if cancel.is_cancelled() {
        return Err(CANCELLED_MSG.to_string());
    }

    let (info, meta) = fetch_video(client, &video_id).await?;
    if let Some(d) = meta.duration_secs {
        if d > MAX_SONG_DURATION_SECS + 1.0 {
            return Err(format!(
                "เพลงนี้ยาวเกินไป ({:.1} นาที) — รองรับสูงสุด {} นาที",
                d / 60.0,
                (MAX_SONG_DURATION_SECS / 60.0) as u32
            ));
        }
    }

    let filter = FormatFilter {
        format_type: FormatType::AudioOnly,
        quality: QualityPreference::Highest,
        container: None,
    };
    let format = select_format(&info, &filter)
        .map_err(|e| format!("ไม่พบฟอร์แมตเสียงจาก YouTube: {e}"))?;
    let ext = audio_ext_for_mime(&format.mime_type);
    let stream_url = resolve_stream_url_full(
        format,
        &client.player.decipherer,
        client.session.po_token.as_deref(),
        None,
    )
    .map_err(map_innertube_error)?;

    let raw_path = workdir.join(format!("input-raw.{ext}"));
    let resp = client
        .session
        .http_client
        .get(&stream_url)
        .send()
        .await
        .map_err(|e| format!("ดาวน์โหลดเสียงจาก YouTube ไม่สำเร็จ: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!(
            "YouTube ปฏิเสธการดาวน์โหลดเสียง (HTTP {})",
            resp.status().as_u16()
        ));
    }
    let mut file = tokio::fs::File::create(&raw_path)
        .await
        .map_err(|e| format!("สร้างไฟล์เสียงชั่วคราวไม่สำเร็จ: {e}"))?;
    let mut resp = resp;
    let mut total: u64 = 0;
    loop {
        if cancel.is_cancelled() {
            let _ = tokio::fs::remove_file(&raw_path).await;
            return Err(CANCELLED_MSG.to_string());
        }
        let chunk = tokio::select! {
            _ = cancel.cancelled() => {
                let _ = tokio::fs::remove_file(&raw_path).await;
                return Err(CANCELLED_MSG.to_string());
            }
            res = tokio::time::timeout(CHUNK_TIMEOUT, resp.chunk()) => match res {
                Ok(Ok(chunk)) => chunk,
                Ok(Err(e)) => {
                    let _ = tokio::fs::remove_file(&raw_path).await;
                    return Err(format!("ดาวน์โหลดเสียงจาก YouTube ขาดกลางทาง: {e}"));
                }
                Err(_) => {
                    let _ = tokio::fs::remove_file(&raw_path).await;
                    return Err("ดาวน์โหลดเสียงจาก YouTube ใช้เวลานานเกินไป".to_string());
                }
            }
        };
        let Some(chunk) = chunk else { break };
        if chunk.is_empty() {
            continue;
        }
        total = total.saturating_add(chunk.len() as u64);
        if total > MAX_AUDIO_BYTES {
            let _ = tokio::fs::remove_file(&raw_path).await;
            return Err("ไฟล์เสียงที่ดาวน์โหลดมีขนาดใหญ่เกินไป".to_string());
        }
        if let Err(e) = file.write_all(&chunk).await {
            let _ = tokio::fs::remove_file(&raw_path).await;
            return Err(format!("บันทึกไฟล์เสียงชั่วคราวไม่สำเร็จ: {e}"));
        }
    }
    if let Err(e) = file.flush().await {
        let _ = tokio::fs::remove_file(&raw_path).await;
        return Err(format!("บันทึกไฟล์เสียงชั่วคราวไม่สำเร็จ: {e}"));
    }
    drop(file);
    if total == 0 {
        let _ = tokio::fs::remove_file(&raw_path).await;
        return Err("YouTube ส่งไฟล์เสียงว่างเปล่ากลับมา".to_string());
    }

    let wav = workdir.join("input.wav");
    let args: Vec<String> = vec![
        "-y".into(),
        "-hide_banner".into(),
        "-loglevel".into(),
        "error".into(),
        "-i".into(),
        raw_path.to_string_lossy().into_owned(),
        "-vn".into(),
        "-ac".into(),
        "2".into(),
        "-ar".into(),
        "44100".into(),
        "-f".into(),
        "wav".into(),
        wav.to_string_lossy().into_owned(),
    ];
    let converted = run_command(&cfg.ffmpeg, &args, WAV_CONVERT_TIMEOUT, cancel).await;
    let _ = std::fs::remove_file(&raw_path);
    match converted {
        Ok(_) => {}
        Err(CmdError::Cancelled) => return Err(CANCELLED_MSG.to_string()),
        Err(e) => return Err(e.message("ffmpeg (แปลงเสียงเป็น WAV)")),
    }
    if !wav.is_file() {
        return Err("แปลงเสียงเป็น WAV แล้วไม่พบไฟล์ input.wav".to_string());
    }
    Ok(wav)
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(video_id_from_url("https://www.youtube.com/watch?v=short"), None);
        assert_eq!(video_id_from_url("not a url"), None);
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
        assert!(is_login_error("Private video. Sign in if you've been granted access"));
        assert!(!is_login_error("เชื่อมต่อ YouTube ไม่สำเร็จ: network timeout"));
        assert!(!is_login_error("YouTube ทำงานไม่สำเร็จ"));
    }

    #[test]
    fn picks_audio_extension() {
        assert_eq!(audio_ext_for_mime("audio/webm; codecs=\"opus\""), "webm");
        assert_eq!(audio_ext_for_mime("audio/mp4; codecs=\"mp4a.40.2\""), "m4a");
        assert_eq!(audio_ext_for_mime("audio/mpeg"), "mp3");
        assert_eq!(audio_ext_for_mime("application/octet-stream"), "bin");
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
        )
        .await
        .expect("download audio");
        assert!(wav.is_file());
        let duration = crate::media::wav_duration_secs(&wav).unwrap_or(0.0);
        assert!(duration > 5.0, "wav duration {duration}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
