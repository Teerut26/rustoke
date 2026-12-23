//! Audio download: ranged/parallel HTTP transfer with retries, then WAV conversion.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use innertube_rs::Innertube;
use tokio::fs::{self, File};
use tokio::io::AsyncWriteExt;
use tokio::task::JoinSet;
use tokio_util::sync::CancellationToken;

use super::streams::resolve_audio_stream;
use super::{
    CANCELLED_MSG, STREAM_CLIENTS, fetch_player_response, fetch_video, too_long_error,
    video_id_from_url,
};
use crate::config::Config;
use crate::media::{CmdError, run_command};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);
const CHUNK_TIMEOUT: Duration = Duration::from_secs(60);
const WAV_CONVERT_TIMEOUT: Duration = Duration::from_secs(180);
const MAX_AUDIO_BYTES: u64 = 500 * 1024 * 1024;
const PROGRESS_INTERVAL: Duration = Duration::from_millis(800);
/// Files at least this large are downloaded in parallel byte ranges.
const PARALLEL_MIN_BYTES: u64 = 256 * 1024;
/// Maximum number of simultaneous range connections. Kept low because
/// googlevideo can answer HTTP 403 when too many ranges are requested at once.
const PARALLEL_CONNECTIONS: u64 = 4;
/// Smallest chunk to split the file into when downloading in parallel.
const PART_MIN_BYTES: u64 = 64 * 1024;
const PART_ATTEMPTS: u32 = 4;
/// Probe attempts before abandoning a stream URL.
const PROBE_ATTEMPTS: u32 = 3;
/// Single-connection download attempts before abandoning a stream URL.
const SINGLE_ATTEMPTS: u32 = 4;
/// Base delay between retries after a blocked/transient response.
const RETRY_BASE_DELAY: Duration = Duration::from_millis(600);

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

/// Callback receiving throttled progress updates and conversion stage events.
pub type StageCallback<'a> = &'a (dyn Fn(DownloadStage) + Send + Sync);

/// True when a download failure means YouTube refused the stream request
/// (HTTP 403/429) rather than a local problem.
pub fn is_download_blocked_error(text: &str) -> bool {
    let t = text.to_lowercase();
    [
        "http 403",
        "http 429",
        "403 forbidden",
        "ปฏิเสธการดาวน์โหลดเสียง",
    ]
    .iter()
    .any(|needle| t.contains(needle))
}

fn is_retryable_download_error(text: &str) -> bool {
    let t = text.to_lowercase();
    is_download_blocked_error(text)
        || [
            "http 500",
            "http 502",
            "http 503",
            "http 504",
            "ใช้เวลานานเกินไป",
            "ขาดกลางทาง",
            "เชื่อมต่อ",
            "ดาวน์โหลดเสียงจาก youtube ไม่สำเร็จ",
        ]
        .iter()
        .any(|needle| t.contains(needle))
}

fn check_cancelled(cancel: &CancellationToken) -> Result<(), String> {
    if cancel.is_cancelled() {
        Err(CANCELLED_MSG.to_string())
    } else {
        Ok(())
    }
}

/// Wait `RETRY_BASE_DELAY × attempt`, or fail when cancelled.
async fn backoff(cancel: &CancellationToken, attempt: u32) -> Result<(), String> {
    or_cancelled(cancel, tokio::time::sleep(RETRY_BASE_DELAY * attempt)).await
}

async fn or_cancelled<T>(
    cancel: &CancellationToken,
    fut: impl Future<Output = T>,
) -> Result<T, String> {
    tokio::select! {
        _ = cancel.cancelled() => Err(CANCELLED_MSG.to_string()),
        res = fut => Ok(res),
    }
}

/// One audio transfer: shared HTTP client, destination folder and reporting.
struct Transfer<'a> {
    http: &'a reqwest::Client,
    url: &'a str,
    raw_path: PathBuf,
    cancel: &'a CancellationToken,
    on_stage: Option<StageCallback<'a>>,
    started: Instant,
}

impl Transfer<'_> {
    fn report(&self, bytes: u64, total_bytes: Option<u64>) {
        if let Some(cb) = self.on_stage {
            cb(DownloadStage::Downloading(DownloadProgress {
                bytes,
                total_bytes,
                bytes_per_sec: bytes as f64 / self.started.elapsed().as_secs_f64().max(0.001),
            }));
        }
    }

    /// Validate the URL, use parallel ranges when possible, then fall back to a
    /// retrying single-connection download.
    async fn run(&self) -> Result<(), String> {
        let _ = fs::remove_file(&self.raw_path).await;
        let size = probe_stream(self.http, self.url, 0, self.cancel).await?;
        // A refused session still serves about the first 1 MiB, so only the last
        // byte tells whether the whole file can be read.
        if let Some(last) = size.and_then(|size| size.checked_sub(1))
            && let Err(e) = probe_stream(self.http, self.url, last, self.cancel).await
            && is_download_blocked_error(&e)
        {
            return Err(e);
        }
        if let Some(size) = size.filter(|s| (PARALLEL_MIN_BYTES..=MAX_AUDIO_BYTES).contains(s)) {
            match self.download_parallel(size).await {
                Ok(()) => return Ok(()),
                Err(e) if e == CANCELLED_MSG => return Err(e),
                Err(e) => {
                    eprintln!("[youtube] ดาวน์โหลดแบบแบ่งช่วงใช้ไม่ได้ ({e}) — กลับไปดาวน์โหลดแบบปกติ");
                    // Give the server a moment before reconnecting on one stream.
                    backoff(self.cancel, 1).await?;
                }
            }
        }
        self.download_single().await
    }

    async fn download_parallel(&self, total: u64) -> Result<(), String> {
        let parts = (total / PART_MIN_BYTES).clamp(1, PARALLEL_CONNECTIONS);
        let part_size = total.div_ceil(parts);
        eprintln!("[youtube] ดาวน์โหลดแบบแบ่งช่วงขนาน: {parts} ท่อนพร้อมกัน ({total} ไบต์)");
        self.report(0, Some(total));
        let parts: Vec<RangePart> = (0..parts)
            .map(|i| RangePart {
                start: i * part_size,
                end: ((i + 1) * part_size).min(total) - 1,
                path: self.raw_path.with_added_extension(format!("part{i}")),
                received: Arc::default(),
            })
            .collect();

        let result = match self.fetch_parts(&parts, total).await {
            Ok(()) => join_parts(&parts, &self.raw_path, total).await,
            Err(e) => Err(e),
        };
        for part in &parts {
            let _ = fs::remove_file(&part.path).await;
        }
        match result {
            Ok(()) => self.report(total, Some(total)),
            Err(_) => drop(fs::remove_file(&self.raw_path).await),
        }
        result
    }

    /// Download all parts at once, reporting combined progress. When one part
    /// fails for good the others are aborted.
    async fn fetch_parts(&self, parts: &[RangePart], total: u64) -> Result<(), String> {
        let mut tasks = JoinSet::new();
        for part in parts {
            tasks.spawn(part.clone().download(
                self.http.clone(),
                self.url.to_string(),
                self.cancel.clone(),
            ));
        }
        let mut ticker = tokio::time::interval(PROGRESS_INTERVAL);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        ticker.tick().await;
        let result = loop {
            tokio::select! {
                _ = self.cancel.cancelled() => break Err(CANCELLED_MSG.to_string()),
                res = tasks.join_next() => match res {
                    Some(Ok(Ok(()))) => {}
                    Some(Ok(Err(e))) => break Err(e),
                    Some(Err(e)) => break Err(format!("งานดาวน์โหลดท่อนหยุดผิดปกติ: {e}")),
                    None => break Ok(()),
                },
                _ = ticker.tick() => {
                    let done: u64 = parts.iter().map(|p| p.received.load(Ordering::Relaxed)).sum();
                    self.report(done.min(total), Some(total));
                }
            }
        };
        tasks.shutdown().await;
        result
    }

    async fn download_single(&self) -> Result<(), String> {
        let mut attempt = 1;
        loop {
            match self.download_single_once().await {
                Err(e)
                    if e != CANCELLED_MSG
                        && attempt < SINGLE_ATTEMPTS
                        && is_retryable_download_error(&e) =>
                {
                    eprintln!(
                        "[youtube] ดาวน์โหลดแบบปกติไม่สำเร็จ ({e}) — ลองใหม่ครั้งที่ {}",
                        attempt + 1
                    );
                    backoff(self.cancel, attempt).await?;
                    attempt += 1;
                }
                result => return result,
            }
        }
    }

    async fn download_single_once(&self) -> Result<(), String> {
        let request = self.http.get(self.url);
        let resp = send(request, CONNECT_TIMEOUT, self.cancel).await?;
        if !resp.status().is_success() {
            return Err(format!(
                "YouTube ปฏิเสธการดาวน์โหลดเสียง (HTTP {})",
                resp.status().as_u16()
            ));
        }
        let total_bytes = resp.content_length();
        self.report(0, total_bytes);
        let mut last_report = Instant::now();
        let written = save_body(resp, &self.raw_path, self.cancel, |bytes| {
            if bytes > MAX_AUDIO_BYTES {
                return Err("ไฟล์เสียงที่ดาวน์โหลดมีขนาดใหญ่เกินไป".to_string());
            }
            if last_report.elapsed() >= PROGRESS_INTERVAL {
                self.report(bytes, total_bytes);
                last_report = Instant::now();
            }
            Ok(())
        })
        .await?;
        if written == 0 {
            let _ = fs::remove_file(&self.raw_path).await;
            return Err("YouTube ส่งไฟล์เสียงว่างเปล่ากลับมา".to_string());
        }
        self.report(written, total_bytes);
        Ok(())
    }
}

/// An inclusive byte range downloaded into its own file.
#[derive(Clone)]
struct RangePart {
    start: u64,
    end: u64,
    path: PathBuf,
    received: Arc<AtomicU64>,
}

impl RangePart {
    async fn download(
        self,
        http: reqwest::Client,
        url: String,
        cancel: CancellationToken,
    ) -> Result<(), String> {
        let mut attempt = 1;
        loop {
            match self.download_once(&http, &url, &cancel).await {
                Ok(()) => return Ok(()),
                Err(e) if e == CANCELLED_MSG => return Err(e),
                Err(_) if attempt < PART_ATTEMPTS => {
                    backoff(&cancel, attempt).await?;
                    attempt += 1;
                }
                Err(e) => {
                    return Err(format!(
                        "ดาวน์โหลดท่อนที่ {}–{} ล้มเหลว: {e}",
                        self.start + 1,
                        self.end + 1
                    ));
                }
            }
        }
    }

    async fn download_once(
        &self,
        http: &reqwest::Client,
        url: &str,
        cancel: &CancellationToken,
    ) -> Result<(), String> {
        let range = format!("bytes={}-{}", self.start, self.end);
        let resp = send(http.get(url).header("Range", range), CHUNK_TIMEOUT, cancel).await?;
        if resp.status().as_u16() != 206 {
            return Err(format!(
                "เซิร์ฟเวอร์ไม่รองรับการดาวน์โหลดแบบแบ่งช่วง (HTTP {})",
                resp.status().as_u16()
            ));
        }
        self.received.store(0, Ordering::Relaxed);
        let expected = self.end - self.start + 1;
        let written = save_body(resp, &self.path, cancel, |bytes| {
            if bytes > expected {
                return Err("ข้อมูลเสียงที่ดาวน์โหลดไม่ตรงกับช่วงที่ขอ".to_string());
            }
            self.received.store(bytes, Ordering::Relaxed);
            Ok(())
        })
        .await?;
        if written != expected {
            return Err(format!("ดาวน์โหลดเสียงไม่ครบ ({written}/{expected} ไบต์)"));
        }
        Ok(())
    }
}

async fn send(
    request: reqwest::RequestBuilder,
    timeout: Duration,
    cancel: &CancellationToken,
) -> Result<reqwest::Response, String> {
    match or_cancelled(cancel, tokio::time::timeout(timeout, request.send())).await? {
        Ok(Ok(resp)) => Ok(resp),
        Ok(Err(e)) => Err(format!("ดาวน์โหลดเสียงจาก YouTube ไม่สำเร็จ: {e}")),
        Err(_) => Err("ดาวน์โหลดเสียงจาก YouTube ใช้เวลานานเกินไป".to_string()),
    }
}

/// Stream a response body into `path` and return its size. `on_bytes` sees the
/// running total and may abort. The partial file is removed on failure.
async fn save_body(
    resp: reqwest::Response,
    path: &Path,
    cancel: &CancellationToken,
    on_bytes: impl FnMut(u64) -> Result<(), String>,
) -> Result<u64, String> {
    let result = write_body(resp, path, cancel, on_bytes).await;
    if result.is_err() {
        let _ = fs::remove_file(path).await;
    }
    result
}

async fn write_body(
    mut resp: reqwest::Response,
    path: &Path,
    cancel: &CancellationToken,
    mut on_bytes: impl FnMut(u64) -> Result<(), String>,
) -> Result<u64, String> {
    let write_error = |e| format!("บันทึกไฟล์เสียงชั่วคราวไม่สำเร็จ: {e}");
    let mut file = File::create(path).await.map_err(create_error)?;
    let mut written = 0u64;
    loop {
        let chunk = or_cancelled(cancel, tokio::time::timeout(CHUNK_TIMEOUT, resp.chunk()))
            .await?
            .map_err(|_| "ดาวน์โหลดเสียงจาก YouTube ใช้เวลานานเกินไป".to_string())?
            .map_err(|e| format!("ดาวน์โหลดเสียงจาก YouTube ขาดกลางทาง: {e}"))?;
        let Some(chunk) = chunk else { break };
        written += chunk.len() as u64;
        on_bytes(written)?;
        file.write_all(&chunk).await.map_err(write_error)?;
    }
    file.flush().await.map_err(write_error)?;
    Ok(written)
}

fn create_error(e: std::io::Error) -> String {
    format!("สร้างไฟล์เสียงชั่วคราวไม่สำเร็จ: {e}")
}

async fn join_parts(parts: &[RangePart], dest: &Path, total: u64) -> Result<(), String> {
    let mut out = File::create(dest).await.map_err(create_error)?;
    let mut written = 0u64;
    for part in parts {
        let mut file = File::open(&part.path)
            .await
            .map_err(|e| format!("เปิดไฟล์เสียงชั่วคราวไม่สำเร็จ: {e}"))?;
        written += tokio::io::copy(&mut file, &mut out)
            .await
            .map_err(|e| format!("รวมไฟล์เสียงชั่วคราวไม่สำเร็จ: {e}"))?;
    }
    out.flush()
        .await
        .map_err(|e| format!("บันทึกไฟล์เสียงชั่วคราวไม่สำเร็จ: {e}"))?;
    if written != total {
        return Err(format!("รวมไฟล์เสียงได้ {written}/{total} ไบต์"));
    }
    Ok(())
}

fn parse_total_from_content_range(headers: &reqwest::header::HeaderMap) -> Option<u64> {
    let value = headers.get("content-range")?.to_str().ok()?;
    value.rsplit('/').next()?.trim().parse().ok()
}

/// Probe a stream URL with a 1-byte range request at `offset`.
/// Returns `Ok(Some(total))` when byte ranges are supported, `Ok(None)` when
/// the server ignores ranges, and `Err` when it refuses (HTTP 403, which does
/// not change on a retry) or keeps failing.
async fn probe_stream(
    http: &reqwest::Client,
    url: &str,
    offset: u64,
    cancel: &CancellationToken,
) -> Result<Option<u64>, String> {
    let mut attempt = 1;
    loop {
        let range = format!("bytes={offset}-{offset}");
        let request = http.get(url).header("Range", range).send();
        let response = or_cancelled(cancel, tokio::time::timeout(CONNECT_TIMEOUT, request)).await?;
        let error = match response {
            Ok(Ok(resp)) => match resp.status().as_u16() {
                206 => return Ok(parse_total_from_content_range(resp.headers())),
                200 => return Ok(None),
                403 => return Err("YouTube ปฏิเสธการดาวน์โหลดเสียง (HTTP 403)".to_string()),
                429 => "YouTube ปฏิเสธการดาวน์โหลดเสียง (HTTP 429)".to_string(),
                status => {
                    let error = format!("ตรวจสอบลิงก์เสียง YouTube ไม่สำเร็จ (HTTP {status})");
                    if status < 500 {
                        return Err(error);
                    }
                    error
                }
            },
            Ok(Err(e)) => format!("เชื่อมต่อเซิร์ฟเวอร์เสียง YouTube ไม่สำเร็จ: {e}"),
            Err(_) => "เชื่อมต่อเซิร์ฟเวอร์เสียง YouTube ใช้เวลานานเกินไป".to_string(),
        };
        if attempt == PROBE_ATTEMPTS {
            return Err(error);
        }
        eprintln!(
            "[youtube] ตรวจสอบลิงก์เสียงไม่สำเร็จ ({error}) — ลองใหม่ครั้งที่ {}",
            attempt + 1
        );
        backoff(cancel, attempt).await?;
        attempt += 1;
    }
}

/// Download the best audio-only stream for a YouTube URL, convert it to WAV
/// (for vocal separation) and return the path to `input.wav` in `workdir`.
pub async fn download_audio(
    cfg: &Config,
    client: &Innertube,
    url: &str,
    workdir: &Path,
    cancel: &CancellationToken,
    on_stage: Option<StageCallback<'_>>,
) -> Result<PathBuf, String> {
    let video_id = video_id_from_url(url).ok_or_else(|| "ลิงก์ YouTube ไม่ถูกต้อง".to_string())?;
    fs::create_dir_all(workdir)
        .await
        .map_err(|e| format!("สร้างโฟลเดอร์ชั่วคราวไม่สำเร็จ: {e}"))?;
    check_cancelled(cancel)?;

    let raw_path = download_raw_audio(client, &video_id, workdir, cancel, on_stage).await?;
    finish_wav(cfg, &raw_path, workdir, cancel, on_stage).await
}

/// Convert a downloaded file to `input.wav` in `workdir` and remove it.
pub async fn finish_wav(
    cfg: &Config,
    raw_path: &Path,
    workdir: &Path,
    cancel: &CancellationToken,
    on_stage: Option<StageCallback<'_>>,
) -> Result<PathBuf, String> {
    let notify = |stage| {
        if let Some(cb) = on_stage {
            cb(stage);
        }
    };
    notify(DownloadStage::ConvertingWav);
    let wav = workdir.join("input.wav");
    let converted = convert_to_wav(cfg, raw_path, &wav, cancel).await;
    let _ = fs::remove_file(raw_path).await;
    converted?;
    notify(DownloadStage::Converted);
    Ok(wav)
}

/// Download a whole file from `url` to `raw_path`.
pub async fn fetch_file(
    http: &reqwest::Client,
    url: &str,
    raw_path: &Path,
    cancel: &CancellationToken,
    on_stage: Option<StageCallback<'_>>,
) -> Result<(), String> {
    let transfer = Transfer {
        http,
        url,
        raw_path: raw_path.to_path_buf(),
        cancel,
        on_stage,
        started: Instant::now(),
    };
    transfer.run().await
}

/// Download the segments of a stream and join what `unwrap` keeps of each into
/// `raw_path`. A segment is its URL and, when known, the same one on another
/// host. `total` is about how many bytes they hold.
pub async fn fetch_segments(
    http: &reqwest::Client,
    segments: Vec<(String, Option<String>)>,
    total: Option<u64>,
    unwrap: fn(&[u8]) -> &[u8],
    raw_path: &Path,
    cancel: &CancellationToken,
    on_stage: Option<StageCallback<'_>>,
) -> Result<(), String> {
    let write_error = |e| format!("บันทึกไฟล์เสียงชั่วคราวไม่สำเร็จ: {e}");
    let transfer = Transfer {
        http,
        url: "",
        raw_path: raw_path.to_path_buf(),
        cancel,
        on_stage,
        started: Instant::now(),
    };
    let mut file = File::create(raw_path).await.map_err(create_error)?;
    let mut waiting = segments.into_iter();
    // In order, so the oldest is written as soon as it arrives. Aborted on drop.
    let mut running = std::collections::VecDeque::new();
    let mut written = 0u64;
    let mut last_report: Option<Instant> = None;
    loop {
        while running.len() < PARALLEL_CONNECTIONS as usize
            && let Some((url, other_host)) = waiting.next()
        {
            let task = fetch_segment(http.clone(), url, other_host, cancel.clone());
            running.push_back(tokio_util::task::AbortOnDropHandle::new(tokio::spawn(task)));
        }
        let Some(next) = running.pop_front() else {
            break;
        };
        let data = next
            .await
            .map_err(|e| format!("งานดาวน์โหลดท่อนหยุดผิดปกติ: {e}"))??;
        let data = unwrap(&data);
        written += data.len() as u64;
        if written > MAX_AUDIO_BYTES {
            return Err("ไฟล์เสียงที่ดาวน์โหลดมีขนาดใหญ่เกินไป".to_string());
        }
        file.write_all(data).await.map_err(write_error)?;
        if last_report.is_none_or(|at| at.elapsed() >= PROGRESS_INTERVAL) {
            transfer.report(written, total);
            last_report = Some(Instant::now());
        }
    }
    file.flush().await.map_err(write_error)?;
    if written == 0 {
        return Err("YouTube ส่งไฟล์เสียงว่างเปล่ากลับมา".to_string());
    }
    transfer.report(written, Some(written));
    Ok(())
}

async fn fetch_segment(
    http: reqwest::Client,
    url: String,
    other_host: Option<String>,
    cancel: CancellationToken,
) -> Result<Vec<u8>, String> {
    let mut attempt = 1;
    loop {
        // Every second try goes to the other host.
        let url = other_host
            .as_ref()
            .filter(|_| attempt % 2 == 0)
            .unwrap_or(&url);
        let error = match send(http.get(url), CONNECT_TIMEOUT, &cancel).await {
            Ok(resp) if resp.status().is_success() => {
                match or_cancelled(&cancel, tokio::time::timeout(CHUNK_TIMEOUT, resp.bytes()))
                    .await?
                {
                    Ok(Ok(bytes)) => return Ok(bytes.into()),
                    Ok(Err(e)) => {
                        format!("ดาวน์โหลดเสียงจาก YouTube ขาดกลางทาง: {}", e.without_url())
                    }
                    Err(_) => "ดาวน์โหลดเสียงจาก YouTube ใช้เวลานานเกินไป".to_string(),
                }
            }
            Ok(resp) => format!(
                "YouTube ปฏิเสธการดาวน์โหลดเสียง (HTTP {})",
                resp.status().as_u16()
            ),
            Err(e) => e,
        };
        if error == CANCELLED_MSG || attempt == PART_ATTEMPTS {
            return Err(error);
        }
        backoff(&cancel, attempt).await?;
        attempt += 1;
    }
}

/// Download the raw audio stream, moving on to the next InnerTube client when
/// YouTube refuses the URL issued to the previous one.
async fn download_raw_audio(
    client: &Innertube,
    video_id: &str,
    workdir: &Path,
    cancel: &CancellationToken,
    on_stage: Option<StageCallback<'_>>,
) -> Result<PathBuf, String> {
    let (info, meta, used_client) = fetch_video(client, video_id).await?;
    if let Some(error) = too_long_error(meta.duration_secs) {
        return Err(error);
    }

    let mut source = resolve_audio_stream(client, &info);
    let mut fallbacks = STREAM_CLIENTS.iter().filter(|name| **name != used_client);
    // Reported in preference to later errors: it is the one a new session fixes.
    let mut refused = None;
    loop {
        check_cancelled(cancel)?;
        let error = match source {
            Ok((url, ext)) => {
                let transfer = Transfer {
                    http: &client.session.http_client,
                    url: &url,
                    raw_path: workdir.join(format!("input-raw.{ext}")),
                    cancel,
                    on_stage,
                    started: Instant::now(),
                };
                match transfer.run().await {
                    Ok(()) => return Ok(transfer.raw_path),
                    Err(e) if e == CANCELLED_MSG || !is_retryable_download_error(&e) => {
                        return Err(e);
                    }
                    Err(e) => e,
                }
            }
            Err(e) => e,
        };
        eprintln!("[youtube] ใช้ลิงก์เสียงนี้ไม่ได้: {error}");
        if refused.is_none() && is_download_blocked_error(&error) {
            refused = Some(error.clone());
        }
        let Some(client_name) = fallbacks.next() else {
            return Err(refused.unwrap_or(error));
        };
        eprintln!("[youtube] ลองดึงลิงก์เสียงด้วยไคลเอนต์ {client_name}");
        source = fetch_player_response(client, video_id, client_name)
            .await
            .and_then(|info| resolve_audio_stream(client, &info));
    }
}

async fn convert_to_wav(
    cfg: &Config,
    raw: &Path,
    wav: &Path,
    cancel: &CancellationToken,
) -> Result<(), String> {
    let raw = raw.to_string_lossy();
    let out = wav.to_string_lossy();
    let args = [
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-i",
        &raw,
        "-vn",
        "-ac",
        "2",
        "-ar",
        &cfg.audio_rate.to_string(),
        "-f",
        "wav",
        &out,
    ]
    .map(str::to_string);
    match run_command(&cfg.ffmpeg, &args, WAV_CONVERT_TIMEOUT, cancel).await {
        Ok(_) if wav.is_file() => Ok(()),
        Ok(_) => Err("แปลงเสียงเป็น WAV แล้วไม่พบไฟล์ input.wav".to_string()),
        Err(CmdError::Cancelled) => Err(CANCELLED_MSG.to_string()),
        Err(e) => Err(e.message("ffmpeg (แปลงเสียงเป็น WAV)")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::Router;
    use axum::body::Body;
    use axum::http::{HeaderMap, StatusCode};
    use axum::response::{IntoResponse, Response};
    use axum::routing::get;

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
        assert!(is_download_blocked_error(
            "Error opening input: Server returned 403 Forbidden (access denied)"
        ));
        assert!(!is_download_blocked_error("YouTube ส่งไฟล์เสียงว่างเปล่ากลับมา"));
        assert!(is_retryable_download_error(
            "ดาวน์โหลดเสียงจาก YouTube ใช้เวลานานเกินไป"
        ));
        assert!(!is_retryable_download_error(
            "สร้างไฟล์เสียงชั่วคราวไม่สำเร็จ: permission denied"
        ));
    }

    fn payload() -> Vec<u8> {
        (0..700_001u32).map(|i| (i % 251) as u8).collect()
    }

    /// Serves `payload`, honouring `Range: bytes=a-b` like googlevideo does.
    async fn ranged(headers: HeaderMap) -> Response {
        let data = payload();
        let range = headers.get("range").and_then(|v| {
            let (a, b) = v.to_str().ok()?.strip_prefix("bytes=")?.split_once('-')?;
            Some((a.parse::<usize>().ok()?, b.parse::<usize>().ok()?))
        });
        match range {
            Some((a, b)) => (
                StatusCode::PARTIAL_CONTENT,
                [("content-range", format!("bytes {a}-{b}/{}", data.len()))],
                data[a..=b].to_vec(),
            )
                .into_response(),
            None => Body::from(data).into_response(),
        }
    }

    /// Ignores ranges entirely.
    async fn plain() -> Vec<u8> {
        payload()
    }

    /// Accepts the probe but refuses real ranges, so only one stream works.
    async fn probe_only(headers: HeaderMap) -> Response {
        match headers.get("range").and_then(|v| v.to_str().ok()) {
            Some("bytes=0-0") => ranged(headers).await,
            Some(_) => StatusCode::NOT_FOUND.into_response(),
            None => ranged(headers).await,
        }
    }

    /// Serves only the start of the file, like YouTube does for refused sessions.
    async fn gated(headers: HeaderMap) -> Response {
        match headers.get("range").and_then(|v| v.to_str().ok()) {
            Some("bytes=0-0") => ranged(headers).await,
            _ => StatusCode::FORBIDDEN.into_response(),
        }
    }

    #[tokio::test]
    async fn gated_stream_is_refused_before_downloading() {
        let app = Router::new().route("/gated", get(gated));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move { axum::serve(listener, app).await });
        let started = std::sync::atomic::AtomicBool::new(false);
        let on_stage = |_| started.store(true, Ordering::Relaxed);
        let transfer = Transfer {
            http: &reqwest::Client::new(),
            url: &format!("http://{addr}/gated"),
            raw_path: std::env::temp_dir().join(format!("rustoke-{}", uuid::Uuid::new_v4())),
            cancel: &CancellationToken::new(),
            on_stage: Some(&on_stage),
            started: Instant::now(),
        };
        assert!(is_download_blocked_error(
            &transfer.run().await.unwrap_err()
        ));
        assert!(!started.load(Ordering::Relaxed));
        server.abort();
    }

    #[tokio::test]
    async fn transfers_are_complete_with_and_without_ranges() {
        let app = Router::new()
            .route("/ranged", get(ranged))
            .route("/plain", get(plain))
            .route("/probe-only", get(probe_only));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move { axum::serve(listener, app).await });

        let dir = std::env::temp_dir().join(format!("rustoke-dl-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let http = reqwest::Client::new();
        for route in ["ranged", "plain", "probe-only"] {
            let cancel = CancellationToken::new();
            let last = std::sync::Mutex::new(0);
            let on_stage = |stage| {
                if let DownloadStage::Downloading(p) = stage {
                    *last.lock().unwrap() = p.bytes;
                }
            };
            let transfer = Transfer {
                http: &http,
                url: &format!("http://{addr}/{route}"),
                raw_path: dir.join("input-raw.webm"),
                cancel: &cancel,
                on_stage: Some(&on_stage),
                started: Instant::now(),
            };
            transfer.run().await.unwrap();
            assert!(
                std::fs::read(&transfer.raw_path).unwrap() == payload(),
                "{route}"
            );
            assert_eq!(*last.lock().unwrap(), payload().len() as u64);
            let files = std::fs::read_dir(&dir).unwrap().count();
            assert_eq!(files, 1, "{route} should not leave part files behind");

            cancel.cancel();
            assert_eq!(transfer.run().await.unwrap_err(), CANCELLED_MSG);
        }
        server.abort();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
