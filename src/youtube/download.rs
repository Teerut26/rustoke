//! Audio download: ranged/parallel HTTP transfer with retries, decoded while it
//! arrives.

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use innertube_rs::Innertube;
use tokio::task::{JoinSet, spawn_blocking};
use tokio_util::sync::CancellationToken;

use super::incoming::{Incoming, IncomingReader};
use super::streams::resolve_song_stream;
use super::{
    CANCELLED_MSG, STREAM_CLIENTS, fetch_player_response, fetch_video, too_long_error,
    video_id_from_url,
};
use crate::audio::decode_stream;
use crate::sing::Stems;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);
const CHUNK_TIMEOUT: Duration = Duration::from_secs(60);
/// Kept in memory while it is downloaded; the longest song allowed needs about 25 MB.
const MAX_AUDIO_BYTES: u64 = 100 * 1024 * 1024;
const PROGRESS_INTERVAL: Duration = Duration::from_millis(800);
/// Files at least this large are downloaded in parallel byte ranges.
const PARALLEL_MIN_BYTES: u64 = 256 * 1024;
/// Maximum number of simultaneous range connections. Kept low because
/// googlevideo can answer HTTP 403 when too many ranges are requested at once.
const PARALLEL_CONNECTIONS: usize = 4;
/// Ranges are asked for in order, so that the start of the song comes first.
const PART_BYTES: u64 = 256 * 1024;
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

/// Callback receiving throttled progress updates.
pub type ProgressCallback<'a> = &'a (dyn Fn(DownloadProgress) + Send + Sync);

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

/// One audio transfer: shared HTTP client, destination and reporting.
struct Transfer<'a> {
    http: &'a reqwest::Client,
    url: &'a str,
    file: &'a Arc<Incoming>,
    cancel: &'a CancellationToken,
    on_progress: Option<ProgressCallback<'a>>,
    started: Instant,
}

impl Transfer<'_> {
    fn report(&self, bytes: u64, total_bytes: Option<u64>) {
        if let Some(cb) = self.on_progress {
            cb(DownloadProgress {
                bytes,
                total_bytes,
                bytes_per_sec: bytes as f64 / self.started.elapsed().as_secs_f64().max(0.001),
            });
        }
    }

    /// Validate the URL, use parallel ranges when possible, then fall back to a
    /// retrying single-connection download.
    async fn run(&self) -> Result<(), String> {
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

    /// Download the file in ranges, a few at a time, reporting combined progress.
    /// When one part fails for good the others are aborted.
    async fn download_parallel(&self, total: u64) -> Result<(), String> {
        let count = total.div_ceil(PART_BYTES);
        eprintln!("[youtube] ดาวน์โหลดแบบแบ่งช่วงขนาน: {count} ท่อน ({total} ไบต์)");
        self.report(0, Some(total));
        let received = Arc::new(AtomicU64::new(0));
        let mut waiting = (0..count).map(|i| RangePart {
            start: i * PART_BYTES,
            end: ((i + 1) * PART_BYTES).min(total) - 1,
            file: self.file.clone(),
            received: received.clone(),
        });
        let mut tasks = JoinSet::new();
        let mut ticker = tokio::time::interval(PROGRESS_INTERVAL);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        ticker.tick().await;
        let result = loop {
            while tasks.len() < PARALLEL_CONNECTIONS
                && let Some(part) = waiting.next()
            {
                tasks.spawn(part.download(
                    self.http.clone(),
                    self.url.to_string(),
                    self.cancel.clone(),
                ));
            }
            tokio::select! {
                _ = self.cancel.cancelled() => break Err(CANCELLED_MSG.to_string()),
                res = tasks.join_next() => match res {
                    Some(Ok(Ok(()))) => {}
                    Some(Ok(Err(e))) => break Err(e),
                    Some(Err(e)) => break Err(format!("งานดาวน์โหลดท่อนหยุดผิดปกติ: {e}")),
                    None => break Ok(()),
                },
                _ = ticker.tick() => {
                    self.report(received.load(Ordering::Relaxed).min(total), Some(total));
                }
            }
        };
        tasks.shutdown().await;
        if result.is_ok() {
            self.report(total, Some(total));
        }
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
        let mut written = 0;
        read_body(resp, self.cancel, |chunk| {
            let at = written;
            written += chunk.len() as u64;
            if written > MAX_AUDIO_BYTES {
                return Err("ไฟล์เสียงที่ดาวน์โหลดมีขนาดใหญ่เกินไป".to_string());
            }
            self.file.write(at as usize, chunk);
            if last_report.elapsed() >= PROGRESS_INTERVAL {
                self.report(written, total_bytes);
                last_report = Instant::now();
            }
            Ok(())
        })
        .await?;
        if written == 0 {
            return Err("YouTube ส่งไฟล์เสียงว่างเปล่ากลับมา".to_string());
        }
        self.report(written, total_bytes);
        Ok(())
    }
}

/// An inclusive byte range of the file. `start` moves on as it arrives, so a
/// retry asks only for the rest.
struct RangePart {
    start: u64,
    end: u64,
    file: Arc<Incoming>,
    /// Bytes received by all parts together.
    received: Arc<AtomicU64>,
}

impl RangePart {
    async fn download(
        mut self,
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
        &mut self,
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
        read_body(resp, cancel, |chunk| {
            if chunk.len() as u64 > self.end + 1 - self.start {
                return Err("ข้อมูลเสียงที่ดาวน์โหลดไม่ตรงกับช่วงที่ขอ".to_string());
            }
            self.file.write(self.start as usize, chunk);
            self.start += chunk.len() as u64;
            self.received
                .fetch_add(chunk.len() as u64, Ordering::Relaxed);
            Ok(())
        })
        .await?;
        if self.start <= self.end {
            let missing = self.end + 1 - self.start;
            return Err(format!("ดาวน์โหลดเสียงไม่ครบ (ขาด {missing} ไบต์)"));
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
        Ok(Err(e)) => Err(format!(
            "ดาวน์โหลดเสียงจาก YouTube ไม่สำเร็จ: {}",
            e.without_url()
        )),
        Err(_) => Err("ดาวน์โหลดเสียงจาก YouTube ใช้เวลานานเกินไป".to_string()),
    }
}

/// Hand a response body to `on_chunk` as it arrives, which may abort it.
async fn read_body(
    mut resp: reqwest::Response,
    cancel: &CancellationToken,
    mut on_chunk: impl FnMut(&[u8]) -> Result<(), String>,
) -> Result<(), String> {
    loop {
        let chunk = or_cancelled(cancel, tokio::time::timeout(CHUNK_TIMEOUT, resp.chunk()))
            .await?
            .map_err(|_| "ดาวน์โหลดเสียงจาก YouTube ใช้เวลานานเกินไป".to_string())?
            .map_err(|e| format!("ดาวน์โหลดเสียงจาก YouTube ขาดกลางทาง: {}", e.without_url()))?;
        match chunk {
            Some(chunk) => on_chunk(&chunk)?,
            None => return Ok(()),
        }
    }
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
            Ok(Err(e)) => format!("เชื่อมต่อเซิร์ฟเวอร์เสียง YouTube ไม่สำเร็จ: {}", e.without_url()),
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

/// Download the best audio-only stream of a YouTube URL into `stems`.
pub async fn download_audio(
    client: &Innertube,
    url: &str,
    stems: &Arc<Stems>,
    cancel: &CancellationToken,
    on_progress: Option<ProgressCallback<'_>>,
) -> Result<(), String> {
    let video_id = video_id_from_url(url).ok_or_else(|| "ลิงก์ YouTube ไม่ถูกต้อง".to_string())?;
    check_cancelled(cancel)?;
    download_from_any(client, &video_id, stems, cancel, on_progress).await?;
    stems.finish()
}

/// Run `download`, which writes a file, and decode that file into `stems` while
/// it arrives. Starting over with another file continues where this one ended.
pub async fn receive(
    stems: &Arc<Stems>,
    download: impl AsyncFnOnce(&Arc<Incoming>) -> Result<(), String>,
) -> Result<(), String> {
    /// Lets the decoder end when this is given up halfway.
    struct CloseOnDrop(Arc<Incoming>);
    impl Drop for CloseOnDrop {
        fn drop(&mut self) {
            self.0.fail();
        }
    }

    let file = CloseOnDrop(Arc::default());
    let (input, sound) = (file.0.reader(), stems.clone());
    let mut decoder = spawn_blocking(move || decode_into(&sound, input));
    let decoded = tokio::select! {
        biased;
        downloaded = download(&file.0) => {
            downloaded?;
            file.0.finish();
            decoder.await
        }
        // It has all the sound before the end of the file, or cannot read it.
        decoded = &mut decoder => decoded,
    };
    decoded.unwrap_or_else(|e| Err(format!("งานถอดรหัสเสียงหยุดผิดปกติ: {e}")))
}

fn decode_into(stems: &Stems, input: IncomingReader) -> Result<(), String> {
    // Added a quarter of a second at a time.
    let batch = stems.rate as usize / 4;
    let (mut at, mut waiting) = (0, Vec::new());
    let mut push = |waiting: &mut Vec<_>| {
        stems.push(at, waiting)?;
        at += waiting.len();
        waiting.clear();
        Ok::<_, String>(at)
    };
    decode_stream(input, stems.rate, |sound| {
        waiting.extend_from_slice(sound);
        if waiting.len() >= batch {
            push(&mut waiting)?;
        }
        Ok(())
    })?;
    match push(&mut waiting)? {
        0 => Err("ไฟล์เสียงไม่มีข้อมูล".to_string()),
        _ => Ok(()),
    }
}

/// Download a whole file from `url` into `file`.
pub async fn fetch_file(
    http: &reqwest::Client,
    url: &str,
    file: &Arc<Incoming>,
    cancel: &CancellationToken,
    on_progress: Option<ProgressCallback<'_>>,
) -> Result<(), String> {
    let transfer = Transfer {
        http,
        url,
        file,
        cancel,
        on_progress,
        started: Instant::now(),
    };
    transfer.run().await
}

/// Download the segments of a stream and join what `unwrap` keeps of each in
/// `file`. A segment is its URL and, when known, the same one on another
/// host. `total` is about how many bytes they hold.
pub async fn fetch_segments(
    http: &reqwest::Client,
    segments: Vec<(String, Option<String>)>,
    total: Option<u64>,
    unwrap: fn(&[u8]) -> &[u8],
    file: &Arc<Incoming>,
    cancel: &CancellationToken,
    on_progress: Option<ProgressCallback<'_>>,
) -> Result<(), String> {
    let transfer = Transfer {
        http,
        url: "",
        file,
        cancel,
        on_progress,
        started: Instant::now(),
    };
    let mut waiting = segments.into_iter();
    // In order, so the oldest is written as soon as it arrives. Aborted on drop.
    let mut running = VecDeque::new();
    let mut written = 0u64;
    let mut last_report: Option<Instant> = None;
    loop {
        while running.len() < PARALLEL_CONNECTIONS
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
        file.write(written as usize, data);
        written += data.len() as u64;
        if written > MAX_AUDIO_BYTES {
            return Err("ไฟล์เสียงที่ดาวน์โหลดมีขนาดใหญ่เกินไป".to_string());
        }
        if last_report.is_none_or(|at| at.elapsed() >= PROGRESS_INTERVAL) {
            transfer.report(written, total);
            last_report = Some(Instant::now());
        }
    }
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

/// Download the audio stream, moving on to the next InnerTube client when
/// YouTube refuses the URL issued to the previous one.
async fn download_from_any(
    client: &Innertube,
    video_id: &str,
    stems: &Arc<Stems>,
    cancel: &CancellationToken,
    on_progress: Option<ProgressCallback<'_>>,
) -> Result<(), String> {
    let (info, meta, used_client) = fetch_video(client, video_id).await?;
    if let Some(error) = too_long_error(meta.duration_secs) {
        return Err(error);
    }
    if let Some(secs) = meta.duration_secs {
        stems.expect_secs(secs);
    }

    let mut source = resolve_song_stream(client, &info);
    let mut fallbacks = STREAM_CLIENTS.iter().filter(|name| **name != used_client);
    // Reported in preference to later errors: it is the one a new session fixes.
    let mut refused = None;
    loop {
        check_cancelled(cancel)?;
        let error = match source {
            Ok(url) => {
                let http = &client.session.http_client;
                let result = receive(stems, async |file| {
                    fetch_file(http, &url, file, cancel, on_progress).await
                });
                match result.await {
                    Ok(()) => return Ok(()),
                    Err(e) if e == CANCELLED_MSG => return Err(e),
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
            .and_then(|info| resolve_song_stream(client, &info));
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
        let on_progress = |_| started.store(true, Ordering::Relaxed);
        let transfer = Transfer {
            http: &reqwest::Client::new(),
            url: &format!("http://{addr}/gated"),
            file: &Arc::default(),
            cancel: &CancellationToken::new(),
            on_progress: Some(&on_progress),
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

        let http = reqwest::Client::new();
        for route in ["ranged", "plain", "probe-only"] {
            let cancel = CancellationToken::new();
            let last = std::sync::Mutex::new(0);
            let on_progress = |p: DownloadProgress| *last.lock().unwrap() = p.bytes;
            let file = Arc::default();
            let transfer = Transfer {
                http: &http,
                url: &format!("http://{addr}/{route}"),
                file: &file,
                cancel: &cancel,
                on_progress: Some(&on_progress),
                started: Instant::now(),
            };
            transfer.run().await.unwrap();
            assert!(file.bytes() == payload(), "{route}");
            assert_eq!(*last.lock().unwrap(), payload().len() as u64);

            cancel.cancel();
            assert_eq!(transfer.run().await.unwrap_err(), CANCELLED_MSG);
        }
        server.abort();
    }

    /// Answers the first try of every range with only half of it.
    #[tokio::test]
    async fn an_interrupted_range_goes_on_where_it_stopped() {
        use std::collections::HashSet;
        use std::sync::Mutex;
        static ASKED: Mutex<Vec<String>> = Mutex::new(Vec::new());
        async fn flaky(headers: HeaderMap) -> Response {
            let range = headers["range"].to_str().unwrap().to_string();
            let ends = |r: &str| r.rsplit('-').next().unwrap().to_string();
            let again = {
                let mut asked = ASKED.lock().unwrap();
                let again = asked.iter().any(|r| ends(r) == ends(&range));
                asked.push(range.clone());
                again
            };
            let whole = ranged(headers).await;
            if again || range == "bytes=0-0" || range == "bytes=700000-700000" {
                return whole;
            }
            let (parts, body) = whole.into_parts();
            let bytes = axum::body::to_bytes(body, usize::MAX).await.unwrap();
            Response::from_parts(parts, Body::from(bytes.slice(..bytes.len() / 2)))
        }
        let app = Router::new().route("/flaky", get(flaky));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move { axum::serve(listener, app).await });
        let file = Arc::default();
        fetch_file(
            &reqwest::Client::new(),
            &format!("http://{addr}/flaky"),
            &file,
            &CancellationToken::new(),
            None,
        )
        .await
        .unwrap();
        assert!(file.bytes() == payload());
        let asked = ASKED.lock().unwrap();
        assert_eq!(asked.iter().collect::<HashSet<_>>().len(), asked.len());
        assert!(
            asked.contains(&"bytes=131072-262143".to_string()),
            "{asked:?}"
        );
        server.abort();
    }

    #[tokio::test]
    async fn an_unreadable_file_ends_the_download() {
        let dir = std::env::temp_dir().join(format!("rustoke-dl-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let stems = Arc::new(Stems::new(&dir, 44_100));
        // The rest never comes, but what is there already cannot be decoded.
        let unreadable = receive(&stems, async |file| {
            file.write(0, b"\0\0\0\x04ftyp");
            file.write(8, &[0; 1 << 16]);
            std::future::pending().await
        });
        let result = tokio::time::timeout(Duration::from_secs(5), unreadable).await;
        assert!(result.unwrap().unwrap_err().contains("ถอดรหัส"));
        let refused = receive(&stems, async |_| Err("HTTP 403".to_string())).await;
        assert_eq!(refused.unwrap_err(), "HTTP 403");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
