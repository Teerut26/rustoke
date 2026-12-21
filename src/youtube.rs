//! YouTube operations backed by `innertube-rs` (YouTube's InnerTube API with an
//! embedded QuickJS decipher engine). Replaces the old yt-dlp pipeline, so the
//! Smart TV OAuth login can be used directly without exchanging web cookies.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use innertube_rs::endpoints::player::{resolve_stream_url_full, select_format};
use innertube_rs::{
    FormatFilter, FormatType, Innertube, InnertubeError, QualityPreference, SearchResultItem,
    StreamingFormat,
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

fn parse_video_response(
    video_id: &str,
    info: innertube_rs::models::video::PlayerResponse,
) -> Result<(innertube_rs::models::video::PlayerResponse, SearchResult), String> {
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

async fn fetch_video(
    client: &Innertube,
    video_id: &str,
) -> Result<(innertube_rs::models::video::PlayerResponse, SearchResult), String> {
    // Request an explicit client (instead of the unqualified default call, which
    // triggers an internal multi-client fallback burst and can make YouTube
    // reject the freshly issued stream URLs with HTTP 403).
    let mut last_err = String::new();
    for client_name in STREAM_FALLBACK_CLIENTS {
        let options = innertube_rs::models::video::GetVideoInfoOptions {
            client: Some((*client_name).to_string()),
            ..Default::default()
        };
        match client.get_basic_info(video_id, Some(&options)).await {
            Ok(info) => match parse_video_response(video_id, info.player_response) {
                Ok(pair) => return Ok(pair),
                Err(e) => {
                    if is_login_error(&e) {
                        return Err(e);
                    }
                    last_err = e;
                }
            },
            Err(e) => {
                let msg = map_innertube_error(e);
                if is_login_error(&msg) {
                    return Err(msg);
                }
                last_err = msg;
            }
        }
    }
    if last_err.is_empty() {
        last_err = "ไม่พบข้อมูลวิดีโอ YouTube".to_string();
    }
    Err(last_err)
}

pub async fn resolve_url(client: &Innertube, url: &str) -> Result<SearchResult, String> {
    let video_id = video_id_from_url(url)
        .ok_or_else(|| "รองรับเฉพาะลิงก์ YouTube (youtube.com / youtu.be) เท่านั้น".to_string())?;
    let (_, meta) = fetch_video(client, &video_id).await?;
    Ok(meta)
}

/// Progress snapshot reported while downloading the audio stream.
#[derive(Clone, Copy, Debug)]
pub struct DownloadProgress {
    pub bytes: u64,
    pub total_bytes: Option<u64>,
    pub bytes_per_sec: f64,
}

/// Stage events emitted during `download_audio` (download + WAV conversion).
#[derive(Clone, Copy, Debug)]
pub enum DownloadStage {
    Downloading(DownloadProgress),
    ConvertingWav,
    Converted,
}

const PROGRESS_LOG_INTERVAL: Duration = Duration::from_millis(800);
/// Files at least this large are downloaded in parallel byte ranges.
const PARALLEL_MIN_BYTES: u64 = 256 * 1024;
/// Maximum number of simultaneous range connections. Kept low because
/// googlevideo can answer HTTP 403 when too many ranges are requested at once.
const PARALLEL_CONNECTIONS: usize = 4;
/// Smallest chunk to split the file into when downloading in parallel.
const PART_MIN_BYTES: u64 = 64 * 1024;
const PART_RETRIES: usize = 4;
/// Probe attempts before abandoning a stream URL.
const PROBE_ATTEMPTS: usize = 3;
/// Single-connection download attempts before abandoning a stream URL.
const SINGLE_ATTEMPTS: usize = 4;
/// Base delay between retries after a blocked/transient response.
const RETRY_BASE_DELAY: Duration = Duration::from_millis(600);
/// Explicit InnerTube clients whose player responses still expose direct
/// stream URLs with a different signature/PO-token path (used when the default
/// client's URL is rejected with 403).
const STREAM_FALLBACK_CLIENTS: &[&str] = &["VISIONOS", "IOS", "ANDROID_VR"];

/// True when a download failure means YouTube refused the stream request
/// (HTTP 403/429) rather than a local problem.
pub fn is_download_blocked_error(text: &str) -> bool {
    let t = text.to_lowercase();
    t.contains("http 403")
        || t.contains("http 429")
        || t.contains("ปฏิเสธการดาวน์โหลดเสียง")
}

fn is_retryable_download_error(text: &str) -> bool {
    let t = text.to_lowercase();
    is_download_blocked_error(text)
        || t.contains("http 500")
        || t.contains("http 502")
        || t.contains("http 503")
        || t.contains("http 504")
        || t.contains("ใช้เวลานานเกินไป")
        || t.contains("ขาดกลางทาง")
        || t.contains("เชื่อมต่อ")
        || t.contains("ดาวน์โหลดเสียงจาก youtube ไม่สำเร็จ")
}

async fn sleep_or_cancel(cancel: &CancellationToken, delay: Duration) -> Result<(), String> {
    tokio::select! {
        _ = cancel.cancelled() => Err(CANCELLED_MSG.to_string()),
        _ = tokio::time::sleep(delay) => Ok(()),
    }
}

fn parse_total_from_content_range(headers: &reqwest::header::HeaderMap) -> Option<u64> {
    let value = headers.get("content-range")?.to_str().ok()?;
    value.rsplit('/').next()?.trim().parse().ok()
}

async fn download_range_once(
    http: &reqwest::Client,
    url: &str,
    start: u64,
    end: u64,
    path: &Path,
    counter: &std::sync::atomic::AtomicU64,
    cancel: &CancellationToken,
) -> Result<u64, String> {
    use std::sync::atomic::Ordering;
    let resp = tokio::select! {
        _ = cancel.cancelled() => return Err(CANCELLED_MSG.to_string()),
        res = tokio::time::timeout(
            CHUNK_TIMEOUT,
            http.get(url)
                .header("Range", format!("bytes={start}-{end}"))
                .send(),
        ) => match res {
            Ok(Ok(r)) => r,
            Ok(Err(e)) => return Err(format!("ดาวน์โหลดเสียงจาก YouTube ไม่สำเร็จ: {e}")),
            Err(_) => return Err("ดาวน์โหลดเสียงจาก YouTube ใช้เวลานานเกินไป".to_string()),
        }
    };
    if resp.status().as_u16() != 206 {
        return Err(format!(
            "เซิร์ฟเวอร์ไม่รองรับการดาวน์โหลดแบบแบ่งช่วง (HTTP {})",
            resp.status().as_u16()
        ));
    }
    let mut file = tokio::fs::File::create(path)
        .await
        .map_err(|e| format!("สร้างไฟล์เสียงชั่วคราวไม่สำเร็จ: {e}"))?;
    let mut resp = resp;
    let expected = end - start + 1;
    let mut got = 0u64;
    counter.store(0, Ordering::Relaxed);
    loop {
        if cancel.is_cancelled() {
            let _ = tokio::fs::remove_file(path).await;
            return Err(CANCELLED_MSG.to_string());
        }
        let chunk = tokio::select! {
            _ = cancel.cancelled() => {
                let _ = tokio::fs::remove_file(path).await;
                return Err(CANCELLED_MSG.to_string());
            }
            res = tokio::time::timeout(CHUNK_TIMEOUT, resp.chunk()) => match res {
                Ok(Ok(chunk)) => chunk,
                Ok(Err(e)) => {
                    let _ = tokio::fs::remove_file(path).await;
                    return Err(format!("ดาวน์โหลดเสียงจาก YouTube ขาดกลางทาง: {e}"));
                }
                Err(_) => {
                    let _ = tokio::fs::remove_file(path).await;
                    return Err("ดาวน์โหลดเสียงจาก YouTube ใช้เวลานานเกินไป".to_string());
                }
            }
        };
        let Some(chunk) = chunk else { break };
        if chunk.is_empty() {
            continue;
        }
        got = got.saturating_add(chunk.len() as u64);
        if got > expected {
            let _ = tokio::fs::remove_file(path).await;
            return Err("ข้อมูลเสียงที่ดาวน์โหลดไม่ตรงกับช่วงที่ขอ".to_string());
        }
        file.write_all(&chunk)
            .await
            .map_err(|e| format!("บันทึกไฟล์เสียงชั่วคราวไม่สำเร็จ: {e}"))?;
        counter.store(got, Ordering::Relaxed);
    }
    file.flush()
        .await
        .map_err(|e| format!("บันทึกไฟล์เสียงชั่วคราวไม่สำเร็จ: {e}"))?;
    if got != expected {
        let _ = tokio::fs::remove_file(path).await;
        return Err(format!("ดาวน์โหลดเสียงไม่ครบ ({got}/{expected} ไบต์)"));
    }
    Ok(got)
}

async fn download_ranges_parallel(
    http: &reqwest::Client,
    url: &str,
    total: u64,
    ext: &str,
    workdir: &Path,
    raw_path: &Path,
    cancel: &CancellationToken,
    on_stage: Option<&(dyn Fn(DownloadStage) + Send + Sync)>,
) -> Result<u64, String> {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Arc;
    let parts = (total / PART_MIN_BYTES).clamp(1, PARALLEL_CONNECTIONS as u64) as usize;
    let part_size = total.div_ceil(parts as u64);
    eprintln!("[youtube] ดาวน์โหลดแบบแบ่งช่วงขนาน: {parts} ท่อนพร้อมกัน ({total} ไบต์)");
    let download_started = Instant::now();
    if let Some(cb) = on_stage {
        cb(DownloadStage::Downloading(DownloadProgress {
            bytes: 0,
            total_bytes: Some(total),
            bytes_per_sec: 0.0,
        }));
    }
    let counters: Vec<Arc<AtomicU64>> = (0..parts).map(|_| Arc::new(AtomicU64::new(0))).collect();
    let mut set = tokio::task::JoinSet::new();
    let mut part_paths = Vec::with_capacity(parts);
    for i in 0..parts {
        let start = i as u64 * part_size;
        if start >= total {
            break;
        }
        let end = ((i as u64 + 1) * part_size - 1).min(total - 1);
        let path = workdir.join(format!("input-raw.{ext}.part{i}"));
        part_paths.push(path.clone());
        let http = http.clone();
        let url = url.to_string();
        let counter = counters[i].clone();
        let cancel = cancel.clone();
        set.spawn(async move {
            let mut last_err = String::new();
            for attempt in 1..=PART_RETRIES {
                if cancel.is_cancelled() {
                    return Err(CANCELLED_MSG.to_string());
                }
                match download_range_once(&http, &url, start, end, &path, &counter, &cancel).await {
                    Ok(n) => return Ok(n),
                    Err(e) if e == CANCELLED_MSG => return Err(e),
                    Err(e) => {
                        last_err = e;
                        if attempt < PART_RETRIES {
                            let delay = RETRY_BASE_DELAY * attempt as u32;
                            tokio::select! {
                                _ = cancel.cancelled() => return Err(CANCELLED_MSG.to_string()),
                                _ = tokio::time::sleep(delay) => {}
                            }
                        }
                    }
                }
            }
            Err(format!(
                "ดาวน์โหลดท่อนที่ {}–{} ล้มเหลว: {last_err}",
                start + 1,
                end + 1
            ))
        });
    }
    let expected_parts = part_paths.len();
    let mut completed_parts = 0usize;
    let mut result: Result<(), String> = Ok(());
    let mut ticker = tokio::time::interval(PROGRESS_LOG_INTERVAL);
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    ticker.tick().await;
    while completed_parts < expected_parts {
        tokio::select! {
            _ = cancel.cancelled() => {
                result = Err(CANCELLED_MSG.to_string());
                break;
            }
            res = set.join_next() => {
                match res {
                    Some(Ok(Ok(_))) => completed_parts += 1,
                    Some(Ok(Err(e))) => {
                        result = Err(e);
                        break;
                    }
                    Some(Err(join_err)) => {
                        result = Err(format!("งานดาวน์โหลดท่อนหยุดผิดปกติ: {join_err}"));
                        break;
                    }
                    None => break,
                }
            }
            _ = ticker.tick() => {
                if let Some(cb) = on_stage {
                    let done: u64 = counters.iter().map(|c| c.load(Ordering::Relaxed)).sum();
                    let elapsed_secs = download_started.elapsed().as_secs_f64().max(0.001);
                    cb(DownloadStage::Downloading(DownloadProgress {
                        bytes: done.min(total),
                        total_bytes: Some(total),
                        bytes_per_sec: done as f64 / elapsed_secs,
                    }));
                }
            }
        }
    }
    if result.is_ok() && completed_parts < expected_parts {
        result = Err("ดาวน์โหลดเสียงไม่ครบทุกท่อน".to_string());
    }
    if let Err(e) = result {
        set.abort_all();
        while set.join_next().await.is_some() {}
        for p in &part_paths {
            let _ = tokio::fs::remove_file(p).await;
        }
        let _ = tokio::fs::remove_file(raw_path).await;
        return Err(e);
    }
    let concat_result: Result<u64, String> = async {
        let mut out = tokio::fs::File::create(raw_path)
            .await
            .map_err(|e| format!("สร้างไฟล์เสียงชั่วคราวไม่สำเร็จ: {e}"))?;
        let mut written = 0u64;
        for p in &part_paths {
            let mut f = tokio::fs::File::open(p)
                .await
                .map_err(|e| format!("เปิดไฟล์เสียงชั่วคราวไม่สำเร็จ: {e}"))?;
            written += tokio::io::copy(&mut f, &mut out)
                .await
                .map_err(|e| format!("รวมไฟล์เสียงชั่วคราวไม่สำเร็จ: {e}"))?;
        }
        out.flush()
            .await
            .map_err(|e| format!("บันทึกไฟล์เสียงชั่วคราวไม่สำเร็จ: {e}"))?;
        Ok(written)
    }
    .await;
    for p in &part_paths {
        let _ = tokio::fs::remove_file(p).await;
    }
    let written = concat_result?;
    if written != total {
        let _ = tokio::fs::remove_file(raw_path).await;
        return Err(format!("รวมไฟล์เสียงได้ {written}/{total} ไบต์"));
    }
    let elapsed_secs = download_started.elapsed().as_secs_f64().max(0.001);
    if let Some(cb) = on_stage {
        cb(DownloadStage::Downloading(DownloadProgress {
            bytes: total,
            total_bytes: Some(total),
            bytes_per_sec: total as f64 / elapsed_secs,
        }));
    }
    Ok(total)
}

/// Resolve a playable audio stream URL + container extension from a player response.
fn resolve_audio_stream(
    client: &Innertube,
    info: &innertube_rs::models::video::PlayerResponse,
) -> Result<(String, &'static str), String> {
    let filter = FormatFilter {
        format_type: FormatType::AudioOnly,
        quality: QualityPreference::Highest,
        container: None,
    };
    let format = select_format(info, &filter)
        .map_err(|e| format!("ไม่พบฟอร์แมตเสียงจาก YouTube: {e}"))?;
    let ext = audio_ext_for_mime(&format.mime_type);
    let stream_url = resolve_stream_url_full(
        format,
        &client.player.decipherer,
        client.session.po_token.as_deref(),
        None,
    )
    .map_err(map_innertube_error)?;
    Ok((stream_url, ext))
}

/// Ask a specific InnerTube client for a direct audio stream URL.
async fn fetch_audio_stream_for_client(
    client: &Innertube,
    video_id: &str,
    client_name: &str,
) -> Result<(String, &'static str), String> {
    let options = innertube_rs::models::video::GetVideoInfoOptions {
        client: Some(client_name.to_string()),
        ..Default::default()
    };
    let info = client
        .get_basic_info(video_id, Some(&options))
        .await
        .map_err(map_innertube_error)?;
    resolve_audio_stream(client, &info.player_response)
}

/// Direct stream URLs for video playback (never written to disk).
#[derive(Clone, Debug)]
pub struct VideoStreams {
    pub audio_url: String,
    pub video_url: String,
    /// User-Agent of the InnerTube client that issued the stream URLs.
    pub user_agent: String,
}

/// InnerTube puts the issuing client into the `c=` query parameter. Signed
/// googlevideo URLs can be bound to that client/UA, so ffmpeg should identify
/// itself the same way.
pub fn user_agent_for_stream_url(url: &str) -> &'static str {
    use innertube_rs::constants::clients;
    if let Ok(parsed) = reqwest::Url::parse(url) {
        for (key, value) in parsed.query_pairs() {
            if key == "c" {
                return match value.to_ascii_uppercase().as_str() {
                    "VISIONOS" => clients::VISIONOS_USER_AGENT,
                    "ANDROID_VR" => clients::ANDROID_VR_USER_AGENT,
                    "IOS" => clients::IOS_USER_AGENT,
                    "ANDROID" => clients::ANDROID_USER_AGENT,
                    "MWEB" => clients::MWEB_USER_AGENT,
                    "WEB" => clients::WEB_USER_AGENT,
                    "TVHTML5" => clients::TV_USER_AGENT,
                    _ => innertube_rs::constants::DEFAULT_USER_AGENT,
                };
            }
        }
    }
    innertube_rs::constants::DEFAULT_USER_AGENT
}

/// Pick a video-only stream suitable for in-app playback (H.264/MP4, <= 720p preferred).
fn select_video_format<'a>(
    info: &'a innertube_rs::models::video::PlayerResponse,
) -> Result<&'a StreamingFormat, String> {
    let streaming_data = info
        .streaming_data
        .as_ref()
        .ok_or_else(|| "ไม่พบข้อมูลสตรีมวิดีโอจาก YouTube".to_string())?;
    let is_mp4_video = |f: &&StreamingFormat| f.is_video_only() && f.mime_type.contains("video/mp4");
    let is_video = |f: &&StreamingFormat| f.is_video_only();
    let is_any_video = |f: &&StreamingFormat| f.mime_type.starts_with("video/");

    let mut candidates: Vec<&StreamingFormat> = streaming_data
        .adaptive_formats
        .iter()
        .filter(is_mp4_video)
        .collect();
    if candidates.is_empty() {
        candidates = streaming_data.adaptive_formats.iter().filter(is_video).collect();
    }
    if candidates.is_empty() {
        candidates = streaming_data.adaptive_formats.iter().filter(is_any_video).collect();
    }
    if candidates.is_empty() {
        candidates = streaming_data.formats.iter().filter(is_any_video).collect();
    }
    if candidates.is_empty() {
        return Err("ไม่พบฟอร์แมตวิดีโอจาก YouTube".to_string());
    }
    // Prefer 720p or lower (fast to decode) and the highest available up to 720p.
    let capped = candidates
        .iter()
        .copied()
        .filter(|f| f.height.unwrap_or(0) <= 720)
        .max_by_key(|f| (f.height.unwrap_or(0), f.bitrate));
    if let Some(found) = capped {
        return Ok(found);
    }
    candidates
        .into_iter()
        .min_by_key(|f| (f.height.unwrap_or(u32::MAX), f.bitrate))
        .ok_or_else(|| "ไม่พบฟอร์แมตวิดีโอจาก YouTube".to_string())
}

fn resolve_video_streams_from_response(
    client: &Innertube,
    info: &innertube_rs::models::video::PlayerResponse,
) -> Result<VideoStreams, String> {
    let (audio_url, _ext) = resolve_audio_stream(client, info)?;
    let video_format = select_video_format(info)?;
    let video_url = resolve_stream_url_full(
        video_format,
        &client.player.decipherer,
        client.session.po_token.as_deref(),
        None,
    )
    .map_err(map_innertube_error)?;
    let user_agent = user_agent_for_stream_url(&audio_url).to_string();
    Ok(VideoStreams {
        audio_url,
        video_url,
        user_agent,
    })
}

async fn fetch_streams_for_client(
    client: &Innertube,
    video_id: &str,
    client_name: Option<&str>,
) -> Result<VideoStreams, String> {
    let options = client_name.map(|name| innertube_rs::models::video::GetVideoInfoOptions {
        client: Some(name.to_string()),
        ..Default::default()
    });
    let info = client
        .get_basic_info(video_id, options.as_ref())
        .await
        .map_err(map_innertube_error)?;
    resolve_video_streams_from_response(client, &info.player_response)
}

/// Check whether a googlevideo URL accepts ffmpeg's default open-ended stream
/// request (`Range: bytes=0-`). YouTube now serves some client URLs only for
/// bounded ranges (e.g. ~1 MiB chunks) and rejects plain/open-ended requests
/// with HTTP 403, which breaks ffmpeg's HTTP input. Such URLs are skipped in
/// favour of the next client.
async fn probe_open_range(http: &reqwest::Client, url: &str) -> bool {
    for attempt in 0..2 {
        let result = tokio::time::timeout(
            Duration::from_secs(8),
            http.get(url).header("Range", "bytes=0-").send(),
        )
        .await;
        match result {
            Ok(Ok(resp)) => {
                let status = resp.status().as_u16();
                if status == 200 || status == 206 {
                    return true;
                }
                if status != 403 && status != 429 && status < 500 {
                    return false;
                }
            }
            _ => {}
        }
        if attempt == 0 {
            tokio::time::sleep(Duration::from_millis(700)).await;
        }
    }
    false
}

/// Resolve fresh direct audio + video stream URLs for a video ID. Tries the
/// default client first and falls back to the alternate clients that expose
/// direct stream URLs when YouTube rejects the default response. Candidates
/// that are range-gated (rejected when opened without a bounded Range, as
/// ffmpeg does) are skipped. URLs listed in `skip_urls` are ignored so callers
/// can retry with a fresh client after a playback error.
pub async fn resolve_video_streams_skipping(
    client: &Innertube,
    video_id: &str,
    skip_urls: &[String],
) -> Result<VideoStreams, String> {
    let mut last_err = String::new();
    let mut untested_fallback: Option<VideoStreams> = None;
    // Always request an explicit client. The default (unqualified) player call
    // runs an internal multi-client fallback burst, which can make YouTube flag
    // the freshly issued stream URLs with HTTP 403.
    for (attempt, client_name) in STREAM_FALLBACK_CLIENTS.iter().enumerate() {
        let client_name = Some(*client_name);
        match fetch_streams_for_client(client, video_id, client_name).await {
            Ok(streams) => {
                if skip_urls
                    .iter()
                    .any(|u| u == &streams.audio_url || u == &streams.video_url)
                {
                    last_err = "ลิงก์สตรีมที่ได้ถูกใช้ไปแล้ว".to_string();
                    continue;
                }
                let http = client.session.http_client.clone();
                let (audio_ok, video_ok) = tokio::join!(
                    probe_open_range(&http, &streams.audio_url),
                    probe_open_range(&http, &streams.video_url),
                );
                if audio_ok && video_ok {
                    return Ok(streams);
                }
                eprintln!(
                    "[youtube] ลิงก์สตรีมจากไคลเอนต์ {} ไม่รับการเปิดแบบสตรีมต่อเนื่อง — ลองไคลเอนต์ถัดไป",
                    client_name.unwrap_or("default")
                );
                last_err = "YouTube ปฏิเสธการเปิดลิงก์สตรีม (HTTP 403)".to_string();
                if untested_fallback.is_none() {
                    untested_fallback = Some(streams);
                }
            }
            Err(e) => {
                eprintln!(
                    "[youtube] ดึงลิงก์สตรีมวิดีโอไม่สำเร็จ (attempt {attempt}): {e}"
                );
                last_err = e;
            }
        }
    }
    // No candidate passed the probe (e.g. probe was transiently blocked). Return
    // the first resolved candidate so the caller can still try and recover.
    if let Some(streams) = untested_fallback {
        return Ok(streams);
    }
    Err(last_err)
}

/// Probe a stream URL with a 1-byte range request.
/// Returns `Ok(Some(total))` when byte ranges are supported, `Ok(None)` when
/// the server ignores ranges, and `Err` after repeated rejections.
async fn probe_stream(
    http: &reqwest::Client,
    url: &str,
    cancel: &CancellationToken,
) -> Result<Option<u64>, String> {
    let mut last_err = String::new();
    for attempt in 0..PROBE_ATTEMPTS {
        if cancel.is_cancelled() {
            return Err(CANCELLED_MSG.to_string());
        }
        let response = tokio::select! {
            _ = cancel.cancelled() => return Err(CANCELLED_MSG.to_string()),
            res = tokio::time::timeout(
                Duration::from_secs(20),
                http.get(url).header("Range", "bytes=0-0").send(),
            ) => match res {
                Ok(Ok(resp)) => Ok(resp),
                Ok(Err(e)) => Err(format!("เชื่อมต่อเซิร์ฟเวอร์เสียง YouTube ไม่สำเร็จ: {e}")),
                Err(_) => Err("เชื่อมต่อเซิร์ฟเวอร์เสียง YouTube ใช้เวลานานเกินไป".to_string()),
            }
        };
        match response {
            Ok(resp) => {
                let status = resp.status().as_u16();
                if status == 206 {
                    return Ok(parse_total_from_content_range(resp.headers()));
                }
                if status == 200 {
                    return Ok(None);
                }
                last_err = if status == 403 || status == 429 {
                    format!("YouTube ปฏิเสธการดาวน์โหลดเสียง (HTTP {status})")
                } else {
                    format!("ตรวจสอบลิงก์เสียง YouTube ไม่สำเร็จ (HTTP {status})")
                };
                if !(status == 403 || status == 429 || status >= 500) {
                    return Err(last_err);
                }
            }
            Err(e) => last_err = e,
        }
        if attempt + 1 < PROBE_ATTEMPTS {
            eprintln!(
                "[youtube] ตรวจสอบลิงก์เสียงไม่สำเร็จ ({last_err}) — ลองใหม่ครั้งที่ {}",
                attempt + 2
            );
            sleep_or_cancel(cancel, RETRY_BASE_DELAY * (attempt as u32 + 1)).await?;
        }
    }
    Err(last_err)
}

/// Download a stream URL over a single connection (with retries on 403/429/network errors).
async fn download_single_once(
    http: &reqwest::Client,
    url: &str,
    raw_path: &Path,
    cancel: &CancellationToken,
    download_started: Instant,
    on_stage: Option<&(dyn Fn(DownloadStage) + Send + Sync)>,
) -> Result<u64, String> {
    let resp = tokio::select! {
        _ = cancel.cancelled() => return Err(CANCELLED_MSG.to_string()),
        res = tokio::time::timeout(
            Duration::from_secs(20),
            http.get(url).send(),
        ) => match res {
            Ok(Ok(r)) => r,
            Ok(Err(e)) => return Err(format!("ดาวน์โหลดเสียงจาก YouTube ไม่สำเร็จ: {e}")),
            Err(_) => return Err("ดาวน์โหลดเสียงจาก YouTube ใช้เวลานานเกินไป".to_string()),
        }
    };
    if !resp.status().is_success() {
        return Err(format!(
            "YouTube ปฏิเสธการดาวน์โหลดเสียง (HTTP {})",
            resp.status().as_u16()
        ));
    }
    let mut file = tokio::fs::File::create(raw_path)
        .await
        .map_err(|e| format!("สร้างไฟล์เสียงชั่วคราวไม่สำเร็จ: {e}"))?;
    let mut resp = resp;
    let total_bytes = resp.content_length();
    let mut total: u64 = 0;
    let mut last_report = Instant::now();
    if let Some(cb) = on_stage {
        cb(DownloadStage::Downloading(DownloadProgress {
            bytes: 0,
            total_bytes,
            bytes_per_sec: 0.0,
        }));
    }
    loop {
        if cancel.is_cancelled() {
            let _ = tokio::fs::remove_file(raw_path).await;
            return Err(CANCELLED_MSG.to_string());
        }
        let chunk = tokio::select! {
            _ = cancel.cancelled() => {
                let _ = tokio::fs::remove_file(raw_path).await;
                return Err(CANCELLED_MSG.to_string());
            }
            res = tokio::time::timeout(CHUNK_TIMEOUT, resp.chunk()) => match res {
                Ok(Ok(chunk)) => chunk,
                Ok(Err(e)) => {
                    let _ = tokio::fs::remove_file(raw_path).await;
                    return Err(format!("ดาวน์โหลดเสียงจาก YouTube ขาดกลางทาง: {e}"));
                }
                Err(_) => {
                    let _ = tokio::fs::remove_file(raw_path).await;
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
            let _ = tokio::fs::remove_file(raw_path).await;
            return Err("ไฟล์เสียงที่ดาวน์โหลดมีขนาดใหญ่เกินไป".to_string());
        }
        if let Err(e) = file.write_all(&chunk).await {
            let _ = tokio::fs::remove_file(raw_path).await;
            return Err(format!("บันทึกไฟล์เสียงชั่วคราวไม่สำเร็จ: {e}"));
        }
        if let Some(cb) = on_stage {
            if last_report.elapsed() >= PROGRESS_LOG_INTERVAL {
                let elapsed_secs = download_started.elapsed().as_secs_f64().max(0.001);
                cb(DownloadStage::Downloading(DownloadProgress {
                    bytes: total,
                    total_bytes,
                    bytes_per_sec: total as f64 / elapsed_secs,
                }));
                last_report = Instant::now();
            }
        }
    }
    if let Some(cb) = on_stage {
        let elapsed_secs = download_started.elapsed().as_secs_f64().max(0.001);
        cb(DownloadStage::Downloading(DownloadProgress {
            bytes: total,
            total_bytes,
            bytes_per_sec: total as f64 / elapsed_secs,
        }));
    }
    if let Err(e) = file.flush().await {
        let _ = tokio::fs::remove_file(raw_path).await;
        return Err(format!("บันทึกไฟล์เสียงชั่วคราวไม่สำเร็จ: {e}"));
    }
    drop(file);
    if total == 0 {
        let _ = tokio::fs::remove_file(raw_path).await;
        return Err("YouTube ส่งไฟล์เสียงว่างเปล่ากลับมา".to_string());
    }
    Ok(total)
}

async fn download_single_with_retries(
    http: &reqwest::Client,
    url: &str,
    raw_path: &Path,
    cancel: &CancellationToken,
    download_started: Instant,
    on_stage: Option<&(dyn Fn(DownloadStage) + Send + Sync)>,
) -> Result<u64, String> {
    let mut last_err = String::new();
    for attempt in 0..SINGLE_ATTEMPTS {
        if cancel.is_cancelled() {
            return Err(CANCELLED_MSG.to_string());
        }
        match download_single_once(http, url, raw_path, cancel, download_started, on_stage).await {
            Ok(n) => return Ok(n),
            Err(e) if e == CANCELLED_MSG => return Err(e),
            Err(e) => {
                let _ = tokio::fs::remove_file(raw_path).await;
                let retryable = is_retryable_download_error(&e);
                last_err = e;
                if attempt + 1 < SINGLE_ATTEMPTS && retryable {
                    eprintln!(
                        "[youtube] ดาวน์โหลดแบบปกติไม่สำเร็จ ({last_err}) — ลองใหม่ครั้งที่ {}",
                        attempt + 2
                    );
                    sleep_or_cancel(cancel, RETRY_BASE_DELAY * (attempt as u32 + 1)).await?;
                    continue;
                }
                return Err(last_err);
            }
        }
    }
    Err(last_err)
}

/// Try one resolved stream URL: validate it, use parallel ranges when possible,
/// then fall back to a retrying single-connection download.
async fn download_stream_url(
    http: &reqwest::Client,
    url: &str,
    ext: &str,
    workdir: &Path,
    cancel: &CancellationToken,
    on_stage: Option<&(dyn Fn(DownloadStage) + Send + Sync)>,
) -> Result<PathBuf, String> {
    let raw_path = workdir.join(format!("input-raw.{ext}"));
    let _ = tokio::fs::remove_file(&raw_path).await;
    let download_started = Instant::now();
    let probe_total = probe_stream(http, url, cancel).await?;
    let mut used_parallel = false;

    if let Some(size) = probe_total {
        if size >= PARALLEL_MIN_BYTES && size <= MAX_AUDIO_BYTES {
            match download_ranges_parallel(
                http,
                url,
                size,
                ext,
                workdir,
                &raw_path,
                cancel,
                on_stage,
            )
            .await
            {
                Ok(_) => used_parallel = true,
                Err(e) if e == CANCELLED_MSG => return Err(e),
                Err(e) => {
                    eprintln!(
                        "[youtube] ดาวน์โหลดแบบแบ่งช่วงใช้ไม่ได้ ({e}) — กลับไปดาวน์โหลดแบบปกติ"
                    );
                    let _ = tokio::fs::remove_file(&raw_path).await;
                    if cancel.is_cancelled() {
                        return Err(CANCELLED_MSG.to_string());
                    }
                    // Give the server a moment before reconnecting on one stream.
                    sleep_or_cancel(cancel, Duration::from_millis(700)).await?;
                }
            }
        }
    }

    if !used_parallel {
        download_single_with_retries(http, url, &raw_path, cancel, download_started, on_stage)
            .await?;
    }
    Ok(raw_path)
}

/// Download the best audio-only stream for a YouTube URL, convert it to WAV
/// (for Demucs) and return the path to `input.wav` in `workdir`.
///
/// `on_stage` receives throttled progress updates and conversion stage events.
pub async fn download_audio(
    cfg: &Config,
    client: &Innertube,
    url: &str,
    workdir: &Path,
    cancel: &CancellationToken,
    on_stage: Option<&(dyn Fn(DownloadStage) + Send + Sync)>,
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

    let http = client.session.http_client.clone();
    let mut last_err = String::new();
    let mut downloaded_raw: Option<PathBuf> = None;

    let mut first_source = match resolve_audio_stream(client, &info) {
        Ok(source) => Some(source),
        Err(e) => {
            eprintln!("[youtube] ดึงลิงก์เสียงด้วยไคลเอนต์เริ่มต้นไม่ได้: {e}");
            last_err = e;
            None
        }
    };

    let total_attempts = 1 + STREAM_FALLBACK_CLIENTS.len();
    for attempt in 0..total_attempts {
        if cancel.is_cancelled() {
            return Err(CANCELLED_MSG.to_string());
        }
        let source = if attempt == 0 {
            match first_source.take() {
                Some(source) => source,
                None => continue,
            }
        } else {
            let client_name = STREAM_FALLBACK_CLIENTS[attempt - 1];
            eprintln!("[youtube] ลองดึงลิงก์เสียงด้วยไคลเอนต์ {client_name}");
            match fetch_audio_stream_for_client(client, &video_id, client_name).await {
                Ok(source) => source,
                Err(e) => {
                    eprintln!("[youtube] ไคลเอนต์ {client_name} ใช้ไม่ได้: {e}");
                    last_err = e;
                    continue;
                }
            }
        };

        let (stream_url, ext) = source;
        match download_stream_url(&http, &stream_url, ext, workdir, cancel, on_stage).await {
            Ok(raw) => {
                downloaded_raw = Some(raw);
                break;
            }
            Err(e) if e == CANCELLED_MSG => return Err(e),
            Err(e) => {
                eprintln!("[youtube] ดาวน์โหลดด้วยลิงก์เสียงนี้ไม่สำเร็จ: {e}");
                last_err = e;
                if !is_retryable_download_error(&last_err) {
                    return Err(last_err);
                }
            }
        }
    }

    let raw_path = match downloaded_raw {
        Some(path) => path,
        None => return Err(last_err),
    };

    if let Some(cb) = on_stage {
        cb(DownloadStage::ConvertingWav);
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
    if let Some(cb) = on_stage {
        cb(DownloadStage::Converted);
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
    fn detects_download_blocked_errors() {
        assert!(is_download_blocked_error(
            "YouTube ปฏิเสธการดาวน์โหลดเสียง (HTTP 403)"
        ));
        assert!(is_download_blocked_error(
            "เซิร์ฟเวอร์ไม่รองรับการดาวน์โหลดแบบแบ่งช่วง (HTTP 403)"
        ));
        assert!(is_download_blocked_error(
            "YouTube ปฏิเสธการดาวน์โหลดเสียง (HTTP 429)"
        ));
        assert!(!is_download_blocked_error(
            "YouTube ส่งไฟล์เสียงว่างเปล่ากลับมา"
        ));
        assert!(is_retryable_download_error(
            "ดาวน์โหลดเสียงจาก YouTube ใช้เวลานานเกินไป"
        ));
        assert!(!is_retryable_download_error(
            "สร้างไฟล์เสียงชั่วคราวไม่สำเร็จ: permission denied"
        ));
    }

    #[test]
    fn picks_audio_extension() {
        assert_eq!(audio_ext_for_mime("audio/webm; codecs=\"opus\""), "webm");
        assert_eq!(audio_ext_for_mime("audio/mp4; codecs=\"mp4a.40.2\""), "m4a");
        assert_eq!(audio_ext_for_mime("audio/mpeg"), "mp3");
        assert_eq!(audio_ext_for_mime("application/octet-stream"), "bin");
    }

    #[test]
    fn maps_stream_url_client_to_user_agent() {
        assert_eq!(
            user_agent_for_stream_url("https://rr1---sn.googlevideo.com/videoplayback?c=VISIONOS&itag=251"),
            innertube_rs::constants::clients::VISIONOS_USER_AGENT
        );
        assert_eq!(
            user_agent_for_stream_url("https://rr1---sn.googlevideo.com/videoplayback?c=IOS&itag=140"),
            innertube_rs::constants::clients::IOS_USER_AGENT
        );
        assert_eq!(
            user_agent_for_stream_url("https://rr1---sn.googlevideo.com/videoplayback?itag=140"),
            innertube_rs::constants::DEFAULT_USER_AGENT
        );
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
}
