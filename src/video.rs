//! In-app video playback for the video modes.
//!
//! YouTube video-only streams are decoded directly from their remote URL by
//! `ffmpeg` into raw RGB frames over a pipe — no video file is written to disk.
//! The audio engine is the master clock: frames are released when the engine's
//! source position reaches their timestamp, so pitch/speed changes and seeking
//! stay in sync with the audio.

use std::io::Read;
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::audio::EngineHandle;

pub const VIDEO_WIDTH: usize = 640;
pub const VIDEO_HEIGHT: usize = 360;
const VIDEO_FPS: f64 = 30.0;
const FRAME_BYTES: usize = VIDEO_WIDTH * VIDEO_HEIGHT * 3;

#[derive(Clone, Debug)]
pub struct VideoFrame {
    pub seq: u64,
    pub width: usize,
    pub height: usize,
    pub rgb: Vec<u8>,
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

struct PlayerCtl {
    stop: Arc<AtomicBool>,
    child: Arc<Mutex<Option<Child>>>,
    thread: Option<JoinHandle<()>>,
}

impl Default for PlayerCtl {
    fn default() -> Self {
        Self {
            stop: Arc::new(AtomicBool::new(false)),
            child: Arc::new(Mutex::new(None)),
            thread: None,
        }
    }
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
    pub fn start(&self, ffmpeg: String, url: String, engine: EngineHandle) {
        self.stop();
        let stop = Arc::new(AtomicBool::new(false));
        let child = Arc::new(Mutex::new(None));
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
        let child_t = child.clone();
        let handle = thread::spawn(move || run(shared, stop_t, child_t, ffmpeg, url, engine));
        let mut ctl = self.ctl.lock().unwrap();
        ctl.stop = stop;
        ctl.child = child;
        ctl.thread = Some(handle);
    }

    /// Stop playback, kill the decoder process and clear the current frame.
    pub fn stop(&self) {
        let (stop, child, thread) = {
            let mut ctl = self.ctl.lock().unwrap();
            ctl.stop.store(true, Ordering::SeqCst);
            (
                ctl.stop.clone(),
                ctl.child.clone(),
                ctl.thread.take(),
            )
        };
        if let Ok(mut slot) = child.lock() {
            if let Some(mut c) = slot.take() {
                let _ = c.kill();
                let _ = c.wait();
            }
        }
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

fn spawn_decoder(
    ffmpeg: &str,
    url: &str,
    start_secs: f64,
) -> Result<(Child, ChildStdout), String> {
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
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "อ่านข้อมูลวิดีโอจาก ffmpeg ไม่สำเร็จ".to_string())?;
    Ok((child, stdout))
}

fn kill_child(slot: &Arc<Mutex<Option<Child>>>) {
    if let Ok(mut guard) = slot.lock() {
        if let Some(mut child) = guard.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn run(
    shared: Arc<Mutex<VideoShared>>,
    stop: Arc<AtomicBool>,
    child_slot: Arc<Mutex<Option<Child>>>,
    ffmpeg: String,
    url: String,
    engine: EngineHandle,
) {
    let mut decoder_start = 0.0f64;
    let mut frame_idx: u64 = 0;
    let mut stdout: Option<ChildStdout> = None;
    let mut buf = vec![0u8; FRAME_BYTES];

    loop {
        if stop.load(Ordering::SeqCst) {
            break;
        }
        let snap = engine.snapshot();
        if !snap.has_track || snap.ended {
            break;
        }
        if snap.paused {
            thread::sleep(Duration::from_millis(20));
            continue;
        }
        let pos = snap.position_secs.max(0.0);
        let next_t = decoder_start + frame_idx as f64 / VIDEO_FPS;

        // Seeking backwards or jumping far ahead: restart ffmpeg at the new position.
        if pos + 0.25 < decoder_start || pos > next_t + 3.0 {
            kill_child(&child_slot);
            stdout = None;
            decoder_start = pos;
            frame_idx = 0;
        }

        let next_t = decoder_start + frame_idx as f64 / VIDEO_FPS;
        if next_t > pos + 0.04 {
            thread::sleep(Duration::from_millis(8));
            continue;
        }

        if stdout.is_none() {
            match spawn_decoder(&ffmpeg, &url, decoder_start) {
                Ok((child, out)) => {
                    if stop.load(Ordering::SeqCst) {
                        if let Ok(mut guard) = child_slot.lock() {
                            *guard = Some(child);
                        }
                        kill_child(&child_slot);
                        break;
                    }
                    if let Ok(mut guard) = child_slot.lock() {
                        *guard = Some(child);
                    }
                    stdout = Some(out);
                }
                Err(e) => {
                    if !stop.load(Ordering::SeqCst) {
                        eprintln!("[video] {e}");
                        shared.lock().unwrap().error = Some(e);
                    }
                    break;
                }
            }
        }

        let mut filled = 0usize;
        let mut read_failed: Option<String> = None;
        {
            let out = stdout.as_mut().unwrap();
            while filled < FRAME_BYTES {
                match out.read(&mut buf[filled..]) {
                    Ok(0) => {
                        read_failed = Some("วิดีโอจบหรือไม่มีข้อมูลเพิ่มเติม".to_string());
                        break;
                    }
                    Ok(n) => filled += n,
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(e) => {
                        read_failed = Some(format!("อ่านข้อมูลวิดีโอไม่สำเร็จ: {e}"));
                        break;
                    }
                }
            }
        }
        if stop.load(Ordering::SeqCst) {
            break;
        }
        if filled < FRAME_BYTES {
            // If the engine is still playing, the decoder ended early / failed.
            let snap = engine.snapshot();
            if read_failed.is_some() && snap.has_track && !snap.ended && !snap.paused {
                // Wait briefly in case it is only the end of the current stream
                // (e.g. right at the last frame); only report an error if the
                // position is far from the end of the track.
                let remaining = snap.duration_secs - snap.position_secs;
                if remaining > 1.0 && snap.position_secs > 0.2 {
                    if let Some(err) = read_failed {
                        eprintln!("[video] {err}");
                        shared.lock().unwrap().error = Some(err);
                    }
                }
            }
            break;
        }

        {
            let mut sh = shared.lock().unwrap();
            sh.seq += 1;
            let seq = sh.seq;
            sh.frame = Some(VideoFrame {
                seq,
                width: VIDEO_WIDTH,
                height: VIDEO_HEIGHT,
                rgb: buf.clone(),
            });
            sh.error = None;
            sh.active = true;
        }
        frame_idx += 1;
    }

    kill_child(&child_slot);
    let mut sh = shared.lock().unwrap();
    sh.active = false;
}
