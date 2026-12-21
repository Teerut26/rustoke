//! In-app video playback for the video modes.
//!
//! YouTube video-only streams are decoded directly from their remote URL by
//! `ffmpeg` into raw RGB frames over a pipe — no video file is written to disk.
//! The audio engine is the master clock: decoded frames are buffered ahead of
//! time by a reader thread and released when the engine's interpolated position
//! reaches their timestamp, so pitch/speed changes and seeking stay in sync
//! with the audio while ignoring network/decode jitter.

use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::audio::EngineHandle;

pub const VIDEO_WIDTH: usize = 640;
pub const VIDEO_HEIGHT: usize = 360;
const VIDEO_FPS: f64 = 30.0;
const FRAME_BYTES: usize = VIDEO_WIDTH * VIDEO_HEIGHT * 3;
/// Decoded frames buffered ahead of the audio clock to absorb network/decode jitter.
const DECODE_BUFFER_FRAMES: usize = 8;
/// A frame is shown once its timestamp is within this window of the audio clock.
const FRAME_EARLY_TOLERANCE: f64 = 0.03;
/// Frames older than this (relative to the clock) are dropped instead of shown.
const FRAME_LATE_TOLERANCE: f64 = 0.06;
/// Seeking backwards by more than this restarts ffmpeg at the new position.
const SEEK_BACK_TOLERANCE: f64 = 0.20;
/// Seeking forwards by more than this restarts ffmpeg instead of decoding through.
const SEEK_FORWARD_RESTART: f64 = 1.0;

#[derive(Clone, Debug)]
pub struct VideoFrame {
    pub seq: u64,
    pub width: usize,
    pub height: usize,
    pub rgb: Arc<Vec<u8>>,
}

#[derive(Default)]
struct VideoShared {
    frame: Option<VideoFrame>,
    seq: u64,
    error: Option<String>,
    active: bool,
    width: usize,
    height: usize,
}

#[derive(Default)]
struct PlayerCtl {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

pub struct VideoPlayer {
    shared: Arc<Mutex<VideoShared>>,
    ctl: Mutex<PlayerCtl>,
}

impl Default for VideoPlayer {
    fn default() -> Self {
        Self::new()
    }
}

impl VideoPlayer {
    pub fn new() -> Self {
        Self {
            shared: Arc::new(Mutex::new(VideoShared {
                width: VIDEO_WIDTH,
                height: VIDEO_HEIGHT,
                ..Default::default()
            })),
            ctl: Mutex::new(PlayerCtl::default()),
        }
    }

    /// Start streaming a video URL and syncing frames to `engine`'s position.
    /// Stops any previous video first.
    pub fn start(
        &self,
        ffmpeg: String,
        url: String,
        user_agent: String,
        engine: EngineHandle,
    ) {
        self.stop();
        let stop = Arc::new(AtomicBool::new(false));
        {
            let mut sh = self.shared.lock().unwrap();
            sh.frame = None;
            sh.seq = 0;
            sh.error = None;
            sh.active = true;
            sh.width = VIDEO_WIDTH;
            sh.height = VIDEO_HEIGHT;
        }
        let shared = self.shared.clone();
        let stop_t = stop.clone();
        let handle = thread::Builder::new()
            .name("rustoke-video".to_string())
            .spawn(move || run(shared, stop_t, ffmpeg, url, user_agent, engine))
            .expect("spawn video thread");
        let mut ctl = self.ctl.lock().unwrap();
        ctl.stop = stop;
        ctl.thread = Some(handle);
    }

    /// Stop playback, kill the decoder process and clear the current frame.
    pub fn stop(&self) {
        let (stop, thread) = {
            let mut ctl = self.ctl.lock().unwrap();
            ctl.stop.store(true, Ordering::SeqCst);
            (ctl.stop.clone(), ctl.thread.take())
        };
        if let Some(handle) = thread {
            let _ = handle.join();
        }
        stop.store(true, Ordering::SeqCst);
        let mut sh = self.shared.lock().unwrap();
        sh.active = false;
        sh.frame = None;
        sh.error = None;
    }

    /// Returns the newest frame when its sequence differs from `last_seq`.
    pub fn take_frame_if_new(&self, last_seq: u64) -> Option<VideoFrame> {
        let sh = self.shared.lock().unwrap();
        let frame = sh.frame.as_ref()?;
        if frame.seq == last_seq {
            None
        } else {
            Some(frame.clone())
        }
    }

    pub fn error(&self) -> Option<String> {
        self.shared.lock().unwrap().error.clone()
    }
}

/// A running ffmpeg decoder plus its background reader thread. Frames are read
/// from the pipe on the reader thread, so the sync loop never blocks on network
/// I/O and can react to seeks immediately by stopping/replacing the decoder.
struct Decoder {
    child: Child,
    rx: Receiver<Vec<u8>>,
    thread: Option<JoinHandle<()>>,
}

impl Decoder {
    fn try_recv(&self) -> Result<Vec<u8>, TryRecvError> {
        self.rx.try_recv()
    }

    fn stop(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        // Dropping the receiver unblocks the reader if it is waiting on send.
        drop(self.rx);
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}

fn spawn_decoder(
    ffmpeg: &str,
    url: &str,
    user_agent: &str,
    start_secs: f64,
) -> Result<Decoder, String> {
    let vf = format!(
        "scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2",
        w = VIDEO_WIDTH,
        h = VIDEO_HEIGHT
    );
    let mut cmd = Command::new(ffmpeg);
    cmd.arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-nostdin")
        .arg("-user_agent")
        .arg(user_agent)
        .arg("-ss")
        .arg(format!("{:.3}", start_secs.max(0.0)))
        .arg("-i")
        .arg(url)
        .arg("-an")
        .arg("-vf")
        .arg(vf)
        .arg("-r")
        .arg("30")
        .arg("-f")
        .arg("rawvideo")
        .arg("-pix_fmt")
        .arg("rgb24")
        .arg("pipe:1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("เริ่มตัวเล่นวิดีโอ (ffmpeg) ไม่สำเร็จ: {e}"))?;
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| "อ่านข้อมูลวิดีโอจาก ffmpeg ไม่สำเร็จ".to_string())?;
    let (tx, rx) = mpsc::sync_channel::<Vec<u8>>(DECODE_BUFFER_FRAMES);
    let handle = match thread::Builder::new()
        .name("rustoke-video-decoder".to_string())
        .spawn(move || {
            loop {
                let mut buf = vec![0u8; FRAME_BYTES];
                let mut filled = 0usize;
                while filled < FRAME_BYTES {
                    match stdout.read(&mut buf[filled..]) {
                        Ok(0) => return,
                        Ok(n) => filled += n,
                        Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                        Err(_) => return,
                    }
                }
                if tx.send(buf).is_err() {
                    return;
                }
            }
        }) {
        Ok(handle) => handle,
        Err(e) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("เริ่มเธรดอ่านวิดีโอไม่สำเร็จ: {e}"));
        }
    };
    Ok(Decoder {
        child,
        rx,
        thread: Some(handle),
    })
}

fn publish_frame(shared: &Arc<Mutex<VideoShared>>, data: Vec<u8>) {
    if let Ok(mut sh) = shared.lock() {
        sh.seq += 1;
        let seq = sh.seq;
        sh.frame = Some(VideoFrame {
            seq,
            width: VIDEO_WIDTH,
            height: VIDEO_HEIGHT,
            rgb: Arc::new(data),
        });
        sh.error = None;
        sh.active = true;
    }
}

fn run(
    shared: Arc<Mutex<VideoShared>>,
    stop: Arc<AtomicBool>,
    ffmpeg: String,
    url: String,
    user_agent: String,
    engine: EngineHandle,
) {
    let mut decoder: Option<Decoder> = None;
    let mut decoder_start = 0.0f64;
    let mut recv_idx: u64 = 0;
    let mut pending: Option<(f64, Vec<u8>)> = None;

    while !stop.load(Ordering::SeqCst) {
        let snap = engine.snapshot();
        if !snap.has_track || snap.ended {
            break;
        }
        let pos = snap.position_secs.max(0.0);

        // Detect seeks (or falling behind the audio clock) and restart ffmpeg
        // at the new source position. Backward jumps always need a new decoder;
        // large forward jumps are faster to seek than to decode through.
        if decoder.is_some() {
            let next_pull_time = decoder_start + recv_idx as f64 / VIDEO_FPS;
            let backward = pos + SEEK_BACK_TOLERANCE < next_pull_time;
            let forward = pos > next_pull_time + SEEK_FORWARD_RESTART;
            if backward || forward {
                if let Some(dec) = decoder.take() {
                    dec.stop();
                }
                pending = None;
                decoder_start = pos;
                recv_idx = 0;
            }
        }

        let mut wait_ms: u64 = if snap.paused { 12 } else { 5 };
        let mut guard_iters = 0usize;
        loop {
            if stop.load(Ordering::SeqCst) {
                break;
            }
            if let Some((due, _)) = pending.as_ref() {
                let due = *due;
                if due < pos - FRAME_LATE_TOLERANCE {
                    // Too old (seek / decode lag): drop it and catch up quickly.
                    pending = None;
                    continue;
                }
                if due <= pos + FRAME_EARLY_TOLERANCE {
                    let (_, data) = pending.take().unwrap();
                    publish_frame(&shared, data);
                    guard_iters += 1;
                    if guard_iters > 90 {
                        break;
                    }
                    continue;
                }
                // Frame is due in the future: wait near its timestamp.
                let remaining = due - pos;
                wait_ms = if snap.paused {
                    12
                } else {
                    ((remaining * 1000.0).clamp(2.0, 6.0)).round() as u64
                };
                break;
            }

            if decoder.is_none() {
                decoder_start = pos;
                recv_idx = 0;
                match spawn_decoder(&ffmpeg, &url, &user_agent, decoder_start) {
                    Ok(dec) => decoder = Some(dec),
                    Err(e) => {
                        if !stop.load(Ordering::SeqCst) {
                            eprintln!("[video] {e}");
                            shared.lock().unwrap().error = Some(e);
                        }
                        return;
                    }
                }
            }

            let next = decoder.as_ref().unwrap().try_recv();
            match next {
                Ok(data) => {
                    let due = decoder_start + recv_idx as f64 / VIDEO_FPS;
                    recv_idx += 1;
                    pending = Some((due, data));
                    guard_iters += 1;
                    if guard_iters > 90 {
                        break;
                    }
                    continue;
                }
                Err(TryRecvError::Empty) => {
                    wait_ms = if snap.paused { 12 } else { 5 };
                    break;
                }
                Err(TryRecvError::Disconnected) => {
                    // Decoder reached EOF or died. Report an error only if the
                    // track still has a substantial way to go.
                    let remaining = snap.duration_secs - snap.position_secs;
                    let unexpected =
                        snap.playing && remaining > 1.0 && snap.position_secs > 0.2;
                    if let Some(dec) = decoder.take() {
                        dec.stop();
                    }
                    if unexpected {
                        let msg = "วิดีโอจบหรือไม่มีข้อมูลเพิ่มเติม".to_string();
                        eprintln!("[video] {msg}");
                        let mut sh = shared.lock().unwrap();
                        sh.error = Some(msg);
                        sh.active = false;
                    } else {
                        let mut sh = shared.lock().unwrap();
                        sh.active = false;
                    }
                    return;
                }
            }
        }

        if stop.load(Ordering::SeqCst) {
            break;
        }
        // React to seek/pause quickly while waiting for the next frame.
        thread::sleep(Duration::from_millis(wait_ms));
    }

    if let Some(dec) = decoder.take() {
        dec.stop();
    }
    let mut sh = shared.lock().unwrap();
    sh.active = false;
}
