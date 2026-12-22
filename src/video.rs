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

const VIDEO_FPS: f64 = 30.0;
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

/// Picture size chosen in the settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VideoQuality {
    #[default]
    P360,
    P720,
}

impl VideoQuality {
    pub const ALL: [Self; 2] = [Self::P360, Self::P720];

    pub fn height(self) -> u32 {
        match self {
            Self::P360 => 360,
            Self::P720 => 720,
        }
    }

    pub fn from_height(height: u32) -> Option<Self> {
        Self::ALL.into_iter().find(|q| q.height() == height)
    }

    fn frame_size(self) -> [usize; 2] {
        let height = self.height() as usize;
        [height * 16 / 9, height]
    }
}

/// Planar YUV 4:2:0 (BT.709, limited range) exactly as ffmpeg writes it.
pub struct YuvFrame {
    pub size: [usize; 2],
    data: Vec<u8>,
}

impl YuvFrame {
    /// Sizes of the Y, U and V planes. Frame sizes are always even.
    pub fn plane_sizes([width, height]: [usize; 2]) -> [[usize; 2]; 3] {
        let chroma = [width / 2, height / 2];
        [[width, height], chroma, chroma]
    }

    #[cfg(test)]
    pub fn solid(size: [usize; 2], yuv: [u8; 3]) -> Self {
        let planes = Self::plane_sizes(size).into_iter().zip(yuv);
        let data = planes.flat_map(|([w, h], value)| vec![value; w * h]);
        Self {
            size,
            data: data.collect(),
        }
    }

    /// Each plane's bytes and size.
    pub fn planes(&self) -> [(&[u8], [usize; 2]); 3] {
        let mut rest = self.data.as_slice();
        Self::plane_sizes(self.size).map(|size| {
            let (plane, tail) = rest.split_at(size[0] * size[1]);
            rest = tail;
            (plane, size)
        })
    }
}

/// Ready for upload, so the UI thread never touches pixels.
#[derive(Clone)]
pub enum Picture {
    /// Converted to RGB on the GPU.
    Yuv(Arc<YuvFrame>),
    /// For the OpenGL fallback.
    Rgb(Arc<ColorImage>),
}

/// What ffmpeg is asked to write.
#[derive(Clone, Copy)]
struct FrameFormat {
    size: [usize; 2],
    yuv: bool,
}

impl FrameFormat {
    fn bytes(self) -> usize {
        let pixels = self.size[0] * self.size[1];
        if self.yuv { pixels * 3 / 2 } else { pixels * 3 }
    }

    fn read(self, input: &mut impl Read) -> std::io::Result<Picture> {
        let mut data = vec![0u8; self.bytes()];
        input.read_exact(&mut data)?;
        Ok(if self.yuv {
            Picture::Yuv(Arc::new(YuvFrame {
                size: self.size,
                data,
            }))
        } else {
            Picture::Rgb(Arc::new(ColorImage::from_rgb(self.size, &data)))
        })
    }

    /// Fit the picture into the frame, in the colours the shader expects.
    fn filter(self) -> String {
        let [w, h] = self.size;
        let colors = if self.yuv {
            ":out_color_matrix=bt709:out_range=tv"
        } else {
            ""
        };
        format!(
            "scale={w}:{h}:force_original_aspect_ratio=decrease{colors},pad={w}:{h}:(ow-iw)/2:(oh-ih)/2"
        )
    }
}

#[derive(Clone)]
pub struct VideoFrame {
    pub seq: u64,
    pub picture: Picture,
}

/// Where a video comes from.
pub struct VideoSource {
    pub url: String,
    pub user_agent: String,
    pub quality: VideoQuality,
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
    yuv: AtomicBool,
    ctl: Mutex<PlayerCtl>,
}

impl VideoPlayer {
    /// Register a callback invoked whenever a new frame is ready, so the UI can
    /// repaint exactly then instead of polling.
    pub fn set_frame_waker(&self, waker: impl Fn() + Send + Sync + 'static) {
        let _ = self.waker.set(Box::new(waker));
    }

    /// Whether the UI can show YUV frames. Applies to the next video.
    pub fn set_yuv(&self, yuv: bool) {
        self.yuv.store(yuv, Ordering::Relaxed);
    }

    /// Start streaming a video and syncing frames to `engine`'s position.
    /// Stops any previous video first.
    pub fn start(&self, ffmpeg: String, source: VideoSource, engine: EngineHandle) {
        self.stop();
        let stop = Arc::new(AtomicBool::new(false));
        let session = Session {
            shared: self.shared.clone(),
            waker: self.waker.clone(),
            stop: stop.clone(),
            ffmpeg,
            format: FrameFormat {
                size: source.quality.frame_size(),
                yuv: self.yuv.load(Ordering::Relaxed),
            },
            source,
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
    rx: Receiver<Picture>,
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
    source: &VideoSource,
    format: FrameFormat,
    start_secs: f64,
    hardware: bool,
) -> Result<Decoder, String> {
    let mut cmd = Command::new(ffmpeg);
    cmd.args(["-hide_banner", "-loglevel", "error", "-nostdin"]);
    if hardware {
        // ffmpeg decodes in software by itself when nothing suitable is found.
        cmd.args(["-hwaccel", "auto"]);
    }
    let pix_fmt = if format.yuv { "yuv420p" } else { "rgb24" };
    cmd.args(["-user_agent", &source.user_agent])
        .args(["-ss", &format!("{:.3}", start_secs.max(0.0))])
        .args(["-i", &source.url, "-an", "-vf", &format.filter()])
        .args(["-r", &VIDEO_FPS.to_string()])
        .args(["-f", "rawvideo", "-pix_fmt", pix_fmt, "pipe:1"])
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
    let (tx, rx) = mpsc::sync_channel::<Picture>(DECODE_BUFFER_FRAMES);
    let handle = match thread::Builder::new()
        .name("rustoke-video-decoder".to_string())
        .spawn(move || {
            // Ends on EOF, a dead decoder, or when the receiver is dropped.
            while let Ok(picture) = format.read(&mut stdout) {
                if tx.send(picture).is_err() {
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
    source: VideoSource,
    format: FrameFormat,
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

    fn publish_frame(&self, picture: Picture) {
        {
            let mut sh = self.shared.lock().unwrap();
            sh.seq += 1;
            sh.frame = Some(VideoFrame {
                seq: sh.seq,
                picture,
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
        let mut pending: Option<(f64, Picture)> = None;
        // Turned off if the graphics driver cannot decode this video.
        let mut hardware = true;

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
                if let Some((due, picture)) = pending.take() {
                    if due > pos + FRAME_EARLY_TOLERANCE {
                        // Due in the future: wait near its timestamp.
                        if !snap.paused {
                            wait = Duration::from_secs_f64((due - pos).clamp(0.002, 0.006));
                        }
                        pending = Some((due, picture));
                        break;
                    }
                    // Frames that are too old (seek / decode lag) are dropped to
                    // catch up quickly.
                    if due >= pos - FRAME_LATE_TOLERANCE {
                        self.publish_frame(picture);
                    }
                    continue;
                }

                let dec = match &mut active {
                    Some(dec) => dec,
                    None => {
                        match spawn_decoder(&self.ffmpeg, &self.source, self.format, pos, hardware)
                        {
                            Ok(decoder) => active.insert(ActiveDecoder {
                                decoder,
                                start_secs: pos,
                                received: 0,
                            }),
                            Err(e) => {
                                self.report_error(e);
                                return;
                            }
                        }
                    }
                };
                match dec.decoder.rx.try_recv() {
                    Ok(picture) => {
                        pending = Some((dec.next_frame_time(), picture));
                        dec.received += 1;
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) if hardware && dec.received == 0 => {
                        hardware = false;
                        if let Some(dec) = active.take() {
                            dec.decoder.stop();
                        }
                    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yuv_frames_split_into_planes() {
        let format = FrameFormat {
            size: [4, 2],
            yuv: true,
        };
        let bytes: Vec<u8> = (0..12).collect();
        let Ok(Picture::Yuv(frame)) = format.read(&mut bytes.as_slice()) else {
            panic!("expected a YUV frame");
        };
        let [y, u, v] = frame.planes();
        assert_eq!(y, (&bytes[..8], [4, 2]));
        assert_eq!(u, (&bytes[8..10], [2, 1]));
        assert_eq!(v, (&bytes[10..], [2, 1]));
        // A cut-off frame is the end of the video.
        assert!(format.read(&mut &bytes[..11]).is_err());
    }

    #[test]
    fn quality_round_trips_through_its_height() {
        for quality in VideoQuality::ALL {
            assert_eq!(VideoQuality::from_height(quality.height()), Some(quality));
        }
        assert_eq!(VideoQuality::from_height(480), None);
        assert_eq!(VideoQuality::P720.frame_size(), [1280, 720]);
    }
}
