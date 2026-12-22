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
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use eframe::egui::ColorImage;

use crate::audio::EngineHandle;

const VIDEO_WIDTH: usize = 640;
const VIDEO_HEIGHT: usize = 360;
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
const POLL_WAIT: Duration = Duration::from_millis(5);
const PAUSED_WAIT: Duration = Duration::from_millis(12);
/// Work limit before the audio clock is sampled again.
const MAX_FRAMES_PER_TICK: usize = 90;

#[derive(Clone)]
pub struct VideoFrame {
    pub seq: u64,
    /// Already converted for upload, so the UI thread never touches pixels.
    pub image: Arc<ColorImage>,
}

#[derive(Default)]
struct VideoShared {
    frame: Option<VideoFrame>,
    seq: u64,
    error: Option<String>,
}

type FrameWaker = Box<dyn Fn() + Send + Sync>;

#[derive(Default)]
struct PlayerCtl {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

#[derive(Default)]
pub struct VideoPlayer {
    shared: Arc<Mutex<VideoShared>>,
    waker: Arc<OnceLock<FrameWaker>>,
    ctl: Mutex<PlayerCtl>,
}

impl VideoPlayer {
    /// Register a callback invoked whenever a new frame is ready, so the UI can
    /// repaint exactly then instead of polling.
    pub fn set_frame_waker(&self, waker: impl Fn() + Send + Sync + 'static) {
        let _ = self.waker.set(Box::new(waker));
    }

    /// Start streaming a video URL and syncing frames to `engine`'s position.
    /// Stops any previous video first.
    pub fn start(&self, ffmpeg: String, url: String, user_agent: String, engine: EngineHandle) {
        self.stop();
        let stop = Arc::new(AtomicBool::new(false));
        let session = Session {
            shared: self.shared.clone(),
            waker: self.waker.clone(),
            stop: stop.clone(),
            ffmpeg,
            url,
            user_agent,
            engine,
        };
        let handle = thread::Builder::new()
            .name("rustoke-video".to_string())
            .spawn(move || session.run())
            .expect("spawn video thread");
        let mut ctl = self.ctl.lock().unwrap();
        ctl.stop = stop;
        ctl.thread = Some(handle);
    }

    /// Stop playback, kill the decoder process and clear the current frame.
    pub fn stop(&self) {
        let thread = {
            let mut ctl = self.ctl.lock().unwrap();
            ctl.stop.store(true, Ordering::SeqCst);
            ctl.thread.take()
        };
        if let Some(handle) = thread {
            let _ = handle.join();
        }
        *self.shared.lock().unwrap() = VideoShared::default();
    }

    /// Returns the newest frame when its sequence differs from `last_seq`.
    pub fn take_frame_if_new(&self, last_seq: u64) -> Option<VideoFrame> {
        let sh = self.shared.lock().unwrap();
        sh.frame.as_ref().filter(|f| f.seq != last_seq).cloned()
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
    rx: Receiver<ColorImage>,
    thread: Option<JoinHandle<()>>,
}

impl Decoder {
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
    cmd.args(["-hide_banner", "-loglevel", "error", "-nostdin"])
        .args(["-user_agent", user_agent])
        .args(["-ss", &format!("{:.3}", start_secs.max(0.0))])
        .args(["-i", url, "-an", "-vf", &vf])
        .args(["-r", &VIDEO_FPS.to_string()])
        .args(["-f", "rawvideo", "-pix_fmt", "rgb24", "pipe:1"])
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
    let (tx, rx) = mpsc::sync_channel::<ColorImage>(DECODE_BUFFER_FRAMES);
    let handle = match thread::Builder::new()
        .name("rustoke-video-decoder".to_string())
        .spawn(move || {
            let mut buf = vec![0u8; FRAME_BYTES];
            // Ends on EOF, a dead decoder, or when the receiver is dropped.
            while stdout.read_exact(&mut buf).is_ok() {
                let image = ColorImage::from_rgb([VIDEO_WIDTH, VIDEO_HEIGHT], &buf);
                if tx.send(image).is_err() {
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

/// Everything the sync thread needs to play one video.
struct Session {
    shared: Arc<Mutex<VideoShared>>,
    waker: Arc<OnceLock<FrameWaker>>,
    stop: Arc<AtomicBool>,
    ffmpeg: String,
    url: String,
    user_agent: String,
    engine: EngineHandle,
}

/// A decoder plus the source time of the next frame it will deliver.
struct ActiveDecoder {
    decoder: Decoder,
    start_secs: f64,
    received: u64,
}

impl ActiveDecoder {
    fn next_frame_time(&self) -> f64 {
        self.start_secs + self.received as f64 / VIDEO_FPS
    }
}

impl Session {
    fn stopped(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }

    fn publish_frame(&self, image: ColorImage) {
        {
            let mut sh = self.shared.lock().unwrap();
            sh.seq += 1;
            sh.frame = Some(VideoFrame {
                seq: sh.seq,
                image: Arc::new(image),
            });
            sh.error = None;
        }
        self.wake_ui();
    }

    fn report_error(&self, message: String) {
        eprintln!("[video] {message}");
        self.shared.lock().unwrap().error = Some(message);
        self.wake_ui();
    }

    fn wake_ui(&self) {
        if let Some(wake) = self.waker.get() {
            wake();
        }
    }

    fn run(self) {
        let mut active: Option<ActiveDecoder> = None;
        // Decoded frame waiting for the audio clock to reach its timestamp.
        let mut pending: Option<(f64, ColorImage)> = None;

        while !self.stopped() {
            let snap = self.engine.snapshot();
            if !snap.has_track || snap.ended {
                break;
            }
            let pos = snap.position_secs.max(0.0);

            // Detect seeks (or falling behind the audio clock) and restart ffmpeg
            // at the new source position. Backward jumps always need a new decoder;
            // large forward jumps are faster to seek than to decode through.
            if let Some(dec) = active.take_if(|dec| {
                let next = dec.next_frame_time();
                pos + SEEK_BACK_TOLERANCE < next || pos > next + SEEK_FORWARD_RESTART
            }) {
                dec.decoder.stop();
                pending = None;
            }

            let mut wait = if snap.paused { PAUSED_WAIT } else { POLL_WAIT };
            for _ in 0..MAX_FRAMES_PER_TICK {
                if self.stopped() {
                    break;
                }
                if let Some((due, image)) = pending.take() {
                    if due > pos + FRAME_EARLY_TOLERANCE {
                        // Due in the future: wait near its timestamp.
                        if !snap.paused {
                            wait = Duration::from_secs_f64((due - pos).clamp(0.002, 0.006));
                        }
                        pending = Some((due, image));
                        break;
                    }
                    // Frames that are too old (seek / decode lag) are dropped to
                    // catch up quickly.
                    if due >= pos - FRAME_LATE_TOLERANCE {
                        self.publish_frame(image);
                    }
                    continue;
                }

                let dec = match &mut active {
                    Some(dec) => dec,
                    None => match spawn_decoder(&self.ffmpeg, &self.url, &self.user_agent, pos) {
                        Ok(decoder) => active.insert(ActiveDecoder {
                            decoder,
                            start_secs: pos,
                            received: 0,
                        }),
                        Err(e) => {
                            self.report_error(e);
                            return;
                        }
                    },
                };
                match dec.decoder.rx.try_recv() {
                    Ok(image) => {
                        pending = Some((dec.next_frame_time(), image));
                        dec.received += 1;
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        // Decoder reached EOF or died. Report an error only if the
                        // track still has a substantial way to go.
                        let remaining = snap.duration_secs - snap.position_secs;
                        if snap.playing && remaining > 1.0 && snap.position_secs > 0.2 {
                            self.report_error("วิดีโอจบหรือไม่มีข้อมูลเพิ่มเติม".to_string());
                        }
                        if let Some(dec) = active.take() {
                            dec.decoder.stop();
                        }
                        return;
                    }
                }
            }

            // React to seek/pause quickly while waiting for the next frame.
            if !self.stopped() {
                thread::sleep(wait);
            }
        }

        if let Some(dec) = active {
            dec.decoder.stop();
        }
    }
}
