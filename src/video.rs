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
use std::time::{Duration, Instant};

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
/// Guess for how long a stream takes to open, until one has been measured.
const DEFAULT_OPEN_SECS: f64 = 0.5;
const MAX_LEAD_SECS: f64 = 5.0;
/// Do not aim ahead of the clock this close to the end of the song.
const END_MARGIN_SECS: f64 = 2.0;
/// A decoder that opened late must gain at least this much per second.
const CATCH_UP_RATE: f64 = 0.5;
/// A connection without any data for this long counts as broken (microseconds).
const NETWORK_TIMEOUT_US: &str = "15000000";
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

    /// Begin opening a video from its start, without showing it yet.
    pub fn open(&self, ffmpeg: String, source: VideoSource) -> Result<OpeningVideo, String> {
        let format = FrameFormat {
            size: source.quality.frame_size(),
            yuv: self.yuv.load(Ordering::Relaxed),
        };
        let decoder = spawn_decoder(&ffmpeg, &source, format, 0.0, true)?;
        Ok(OpeningVideo {
            ffmpeg,
            source,
            format,
            fast: true,
            decoder,
            first: None,
        })
    }

    /// Show an opened video and sync its frames to `engine`'s position.
    /// Stops any previous video first.
    pub fn start(&self, video: OpeningVideo, engine: EngineHandle) {
        self.stop();
        let stop = Arc::new(AtomicBool::new(false));
        let session = Session {
            shared: self.shared.clone(),
            waker: self.waker.clone(),
            stop: stop.clone(),
            ffmpeg: video.ffmpeg,
            format: video.format,
            source: video.source,
            engine,
        };
        let mut active = ActiveDecoder::new(video.decoder, 0.0, 0.0);
        if let Some(picture) = video.first {
            active.receive(0.0);
            session.publish_frame(picture);
        }
        let fast = video.fast;
        let handle = thread::Builder::new()
            .name("rustoke-video".to_string())
            .spawn(move || session.run(active, fast))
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

    /// Stop playback and show why there is no picture.
    pub fn fail(&self, message: String) {
        self.stop();
        eprintln!("[video] {message}");
        self.shared.lock().unwrap().error = Some(message);
        if let Some(wake) = self.waker.get() {
            wake();
        }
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

/// A video whose first picture may still be on its way.
pub struct OpeningVideo {
    ffmpeg: String,
    source: VideoSource,
    format: FrameFormat,
    fast: bool,
    decoder: Decoder,
    first: Option<Picture>,
}

impl OpeningVideo {
    /// Whether the first picture has arrived. Fails when it never will.
    pub fn poll_ready(&mut self) -> Result<bool, String> {
        if self.first.is_some() {
            return Ok(true);
        }
        match self.decoder.rx.try_recv() {
            Ok(picture) => {
                self.first = Some(picture);
                Ok(true)
            }
            Err(TryRecvError::Empty) => Ok(false),
            Err(TryRecvError::Disconnected) if self.fast => {
                self.fast = false;
                self.decoder = spawn_decoder(&self.ffmpeg, &self.source, self.format, 0.0, false)?;
                Ok(false)
            }
            Err(TryRecvError::Disconnected) => Err("เปิดวิดีโอจาก YouTube ไม่สำเร็จ".to_string()),
        }
    }
}

/// A running ffmpeg decoder plus its background reader thread. Frames are read
/// from the pipe on the reader thread, so the sync loop never blocks on network
/// I/O and can react to seeks immediately by dropping/replacing the decoder.
struct Decoder {
    child: Child,
    rx: Receiver<Picture>,
}

impl Drop for Decoder {
    /// The reader thread ends by itself: its pipe closes with ffmpeg, and its
    /// channel closes with `rx`.
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// `fast` uses the graphics card and skips ffmpeg's stream analysis, which
/// takes longer than everything else together. Not every video allows that.
fn spawn_decoder(
    ffmpeg: &str,
    source: &VideoSource,
    format: FrameFormat,
    start_secs: f64,
    fast: bool,
) -> Result<Decoder, String> {
    let mut cmd = Command::new(ffmpeg);
    cmd.args(["-hide_banner", "-loglevel", "error", "-nostdin"]);
    if fast {
        // ffmpeg decodes in software by itself when nothing suitable is found.
        cmd.args(["-hwaccel", "auto"])
            .args(["-probesize", "32k", "-analyzeduration", "0"]);
    }
    let pix_fmt = if format.yuv { "yuv420p" } else { "rgb24" };
    cmd.args(["-user_agent", &source.user_agent])
        .args(["-rw_timeout", NETWORK_TIMEOUT_US])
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
    let reader = thread::Builder::new()
        .name("rustoke-video-decoder".to_string())
        .spawn(move || {
            // Ends on EOF, a dead decoder, or when the receiver is dropped.
            while let Ok(picture) = format.read(&mut stdout) {
                if tx.send(picture).is_err() {
                    return;
                }
            }
        });
    let decoder = Decoder { child, rx };
    match reader {
        Ok(_) => Ok(decoder),
        Err(e) => Err(format!("เริ่มเธรดอ่านวิดีโอไม่สำเร็จ: {e}")),
    }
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

/// A decoder plus where its frames are relative to the audio clock.
struct ActiveDecoder {
    decoder: Decoder,
    /// Source time of its first frame.
    start_secs: f64,
    received: u64,
    opened_at: Instant,
    /// The clock when this decoder was aimed ahead of it, until it gets there.
    aimed_from: Option<f64>,
    /// When the first frame came, and how far behind the clock it was.
    first_lag: Option<(Instant, f64)>,
}

impl ActiveDecoder {
    fn new(decoder: Decoder, pos: f64, lead: f64) -> Self {
        Self {
            decoder,
            start_secs: pos + lead,
            received: 0,
            opened_at: Instant::now(),
            aimed_from: (lead > 0.0).then_some(pos),
            first_lag: None,
        }
    }

    fn next_frame_time(&self) -> f64 {
        self.start_secs + self.received as f64 / VIDEO_FPS
    }

    /// Count a received frame and return the time it belongs to.
    fn receive(&mut self, pos: f64) -> f64 {
        let due = self.next_frame_time();
        self.received += 1;
        self.first_lag
            .get_or_insert_with(|| (Instant::now(), (pos - due).max(0.0)));
        due
    }

    /// Whether a new decoder at `pos` gets there sooner than this one.
    /// `jumped` means the clock moved by more than normal playback.
    fn is_misplaced(&mut self, pos: f64, jumped: bool, paused: bool) -> bool {
        if paused || pos >= self.start_secs {
            self.aimed_from = None;
        }
        let next = self.next_frame_time();
        if pos + SEEK_BACK_TOLERANCE < self.aimed_from.unwrap_or(next) {
            return true;
        }
        let lag = pos - next;
        if lag <= SEEK_FORWARD_RESTART {
            return false;
        }
        // A stream that is still opening falls behind the clock, but starting
        // over would only make it later. Once open it has time to catch up.
        jumped
            || self.first_lag.is_some_and(|(at, first_lag)| {
                let left = first_lag - at.elapsed().as_secs_f64() * CATCH_UP_RATE;
                lag > SEEK_FORWARD_RESTART + left.max(0.0)
            })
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

    fn run(self, opened: ActiveDecoder, mut fast: bool) {
        let mut active = Some(opened);
        // Decoded frame waiting for the audio clock to reach its timestamp.
        let mut pending: Option<(f64, Picture)> = None;
        // How long the last decoder took to deliver after a seek.
        let mut open_secs = DEFAULT_OPEN_SECS;
        let mut last_pos = 0.0;

        while !self.stopped() {
            let snap = self.engine.snapshot();
            if !snap.has_track || snap.ended {
                break;
            }
            let pos = snap.position_secs.max(0.0);

            // Detect seeks (or falling behind the audio clock) and restart ffmpeg
            // at the new source position. Backward jumps always need a new decoder;
            // large forward jumps are faster to seek than to decode through.
            let jumped = pos > last_pos + SEEK_FORWARD_RESTART;
            last_pos = pos;
            if active
                .take_if(|dec| dec.is_misplaced(pos, jumped, snap.paused))
                .is_some()
            {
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
                        // The clock keeps running while the stream opens, so
                        // aim for where it will be by then.
                        let lead = (open_secs * f64::from(snap.speed)).min(MAX_LEAD_SECS);
                        let near_end = pos + lead + END_MARGIN_SECS > snap.duration_secs;
                        let lead = if snap.paused || near_end { 0.0 } else { lead };
                        let start = pos + lead;
                        match spawn_decoder(&self.ffmpeg, &self.source, self.format, start, fast) {
                            Ok(decoder) => active.insert(ActiveDecoder::new(decoder, pos, lead)),
                            Err(e) => {
                                self.report_error(e);
                                return;
                            }
                        }
                    }
                };
                match dec.decoder.rx.try_recv() {
                    Ok(picture) => {
                        if dec.first_lag.is_none() {
                            open_secs = dec.opened_at.elapsed().as_secs_f64();
                        }
                        pending = Some((dec.receive(pos), picture));
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) if fast && dec.received == 0 => {
                        fast = false;
                        active = None;
                    }
                    Err(TryRecvError::Disconnected) => {
                        // Decoder reached EOF or died. Report an error only if the
                        // track still has a substantial way to go.
                        let remaining = snap.duration_secs - snap.position_secs;
                        if snap.playing && remaining > 1.0 && snap.position_secs > 0.2 {
                            self.report_error("วิดีโอจบหรือไม่มีข้อมูลเพิ่มเติม".to_string());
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

    /// A stand-in for ffmpeg that takes `open_secs` before the first frame.
    #[cfg(unix)]
    fn slow_ffmpeg(name: &str, open_secs: f32) -> String {
        use std::os::unix::fs::PermissionsExt;
        let file = format!("rustoke-{name}-{}", std::process::id());
        let path = std::env::temp_dir().join(file);
        let script = format!(
            "#!/usr/bin/env perl\nselect(undef, undef, undef, {open_secs});\nexec 'cat', '/dev/zero';\n"
        );
        std::fs::write(&path, script).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path.to_string_lossy().into_owned()
    }

    #[cfg(unix)]
    fn wait_until(limit_secs: f32, mut done: impl FnMut() -> bool) -> bool {
        let start = Instant::now();
        while start.elapsed().as_secs_f32() < limit_secs {
            if done() {
                return true;
            }
            thread::sleep(Duration::from_millis(10));
        }
        false
    }

    /// Streams that open slower than the restart limit used to be reopened
    /// forever without ever showing a picture.
    #[cfg(unix)]
    #[test]
    fn slow_stream_shows_a_picture_at_start_and_after_seeking() {
        let ffmpeg = slow_ffmpeg("slow-ffmpeg", 1.8);
        let (engine, _host) = crate::audio::init_null_audio(None);
        let player = VideoPlayer::default();
        let source = VideoSource {
            url: String::new(),
            user_agent: String::new(),
            quality: VideoQuality::P360,
        };
        let mut video = player.open(ffmpeg.clone(), source).unwrap();
        assert!(wait_until(6.0, || video.poll_ready().unwrap()));

        let rate = engine.output_rate() as usize;
        engine
            .load_pcm(vec![[0.0; 2]; rate * 60], Vec::new(), 1.0)
            .unwrap();
        player.start(video, engine.clone());
        let first = player.take_frame_if_new(0).expect("a picture at once");
        assert!(wait_until(1.0, || {
            player.take_frame_if_new(first.seq).is_some()
        }));

        engine.seek(30.0);
        thread::sleep(Duration::from_millis(300));
        let before = player.take_frame_if_new(0).unwrap().seq;
        assert!(wait_until(6.0, || {
            player.take_frame_if_new(before).is_some()
        }));
        assert!(player.error().is_none());
        player.stop();
        let _ = std::fs::remove_file(ffmpeg);
    }

    #[test]
    fn broken_video_is_reported_after_one_retry() {
        let player = VideoPlayer::default();
        let source = VideoSource {
            url: String::new(),
            user_agent: String::new(),
            quality: VideoQuality::P360,
        };
        // Any program that ends without writing a frame.
        let program = std::env::current_exe().unwrap();
        let program = program.to_string_lossy().into_owned();
        let mut video = player.open(program, source).unwrap();
        let start = Instant::now();
        while video.poll_ready().is_ok() {
            assert!(start.elapsed().as_secs() < 10, "still waiting");
            thread::sleep(Duration::from_millis(10));
        }
        assert!(!video.fast);
    }

    #[cfg(unix)]
    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "hits live YouTube network, needs ffmpeg"]
    async fn live_video_opens_and_follows_seeks() {
        let client = innertube_rs::Innertube::new().await.expect("client");
        for quality in VideoQuality::ALL {
            let streams = crate::youtube::resolve_video_streams_skipping(
                &client,
                "dQw4w9WgXcQ",
                quality,
                &[],
            )
            .await
            .expect("resolve streams");
            let source = VideoSource {
                url: streams.video_url,
                user_agent: streams.user_agent,
                quality,
            };
            let (engine, _host) = crate::audio::init_null_audio(None);
            let player = VideoPlayer::default();
            let start = Instant::now();
            let mut video = player.open("ffmpeg".to_string(), source).unwrap();
            assert!(wait_until(15.0, || video.poll_ready().unwrap()));
            println!("{quality:?}: opened in {:?}", start.elapsed());

            let rate = engine.output_rate() as usize;
            engine
                .load_pcm(vec![[0.0; 2]; rate * 200], Vec::new(), 1.0)
                .unwrap();
            player.start(video, engine.clone());
            for target in [64.0, 150.0, 20.0] {
                thread::sleep(Duration::from_secs(2));
                engine.seek(target);
                thread::sleep(Duration::from_millis(100));
                let start = Instant::now();
                let before = player.take_frame_if_new(0).unwrap().seq;
                assert!(wait_until(15.0, || {
                    player.take_frame_if_new(before).is_some()
                }));
                println!("{quality:?}: seek to {target} in {:?}", start.elapsed());
                // It must keep playing after that.
                let before = player.take_frame_if_new(0).unwrap().seq;
                thread::sleep(Duration::from_secs(1));
                let shown = player.take_frame_if_new(0).unwrap().seq - before;
                println!("{quality:?}: {shown} frames in the next second");
                assert!(shown >= 20);
            }
            assert!(player.error().is_none());
            player.stop();
        }
    }
}
