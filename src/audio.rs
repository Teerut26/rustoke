use std::collections::VecDeque;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, StreamConfig};
use rubberband::{Options, Stretcher};

const STEREO: usize = 2;
/// Frames per chunk handed from the producer thread to the real-time audio
/// callback. Keep this small so position/seek feedback stays responsive.
const AUDIO_CHUNK_FRAMES: usize = 2048;
/// Number of chunks buffered between the producer thread and the device.
/// 8 × 2048 frames ≈ 0.37 s at 44.1/48 kHz — enough cushion to absorb CPU
/// spikes (other apps, Demucs, UI work) without stuttering.
const AUDIO_CHUNK_CAPACITY: usize = 8;
/// Target FIFO used by the direct (test) render path.
const TARGET_FIFO_FRAMES: usize = 16_384;
const INPUT_BLOCK_MAX: usize = 2048;
/// Device buffer size. The real-time callback now only copies pre-rendered
/// chunks, so a moderate period keeps latency + position updates responsive
/// while still giving the OS enough deadline slack.
const PREFERRED_BUFFER_FRAMES: u32 = 2048;
/// Rubber Band work done per producer lock acquisition.
const PUMP_ITERS_PRODUCER: usize = 4;
const PUMP_ITERS_CALLBACK: usize = 3;
const MIN_PITCH: f32 = -12.0;
const MAX_PITCH: f32 = 12.0;
const MIN_SPEED: f32 = 0.5;
const MAX_SPEED: f32 = 1.5;

fn monotonic_secs() -> f64 {
    use std::sync::OnceLock;
    static ORIGIN: OnceLock<Instant> = OnceLock::new();
    let origin = ORIGIN.get_or_init(Instant::now);
    Instant::now().duration_since(*origin).as_secs_f64()
}

fn pitch_ratio(semitones: f32) -> f64 {
    2.0f64.powf(semitones as f64 / 12.0)
}

fn time_ratio_for_speed(speed: f32) -> f64 {
    1.0 / speed.max(0.01) as f64
}

fn make_stretcher(rate: u32, speed: f32, pitch_semitones: f32) -> Stretcher {
    let options = Options::PROCESS_REALTIME | Options::ENGINE_FINER | Options::FORMANT_PRESERVED;
    Stretcher::new(
        rate,
        STEREO as u32,
        options,
        time_ratio_for_speed(speed),
        pitch_ratio(pitch_semitones),
    )
}

struct LoadedTrack {
    instrumental: Vec<[f32; 2]>,
    vocals: Vec<[f32; 2]>,
}

pub struct EngineState {
    pub output_rate: u32,
    pub output_channels: u16,
    track: Option<LoadedTrack>,
    stretcher: Option<Stretcher>,
    input_pos: usize,
    pad_remaining: usize,
    skip_output: usize,
    final_sent: bool,
    final_done: bool,
    fifo: VecDeque<[f32; 2]>,
    total_frames: usize,
    #[allow(dead_code)]
    pos_out_frames: f64,
    paused: bool,
    ended: bool,
    vocal_gain: f32,
    pitch_semitones: f32,
    speed: f32,
    volume: f32,
    applied_pitch: f32,
    applied_speed: f32,
    /// Incremented whenever the stream is reset (seek / stop / new track).
    /// Chunks tagged with an older epoch are discarded by the device callback.
    epoch: u64,
    // Reusable scratch buffers (avoid allocations while processing).
    in_l: Vec<f32>,
    in_r: Vec<f32>,
    out_l: Vec<f32>,
    out_r: Vec<f32>,
    null_output: bool,
}

impl EngineState {
    fn new(output_rate: u32, output_channels: u16, null_output: bool) -> Self {
        Self {
            output_rate,
            output_channels,
            track: None,
            stretcher: None,
            input_pos: 0,
            pad_remaining: 0,
            skip_output: 0,
            final_sent: false,
            final_done: false,
            fifo: VecDeque::with_capacity(TARGET_FIFO_FRAMES * 2),
            total_frames: 0,
            pos_out_frames: 0.0,
            paused: true,
            ended: false,
            vocal_gain: 0.0, // karaoke mode by default
            pitch_semitones: 0.0,
            speed: 1.0,
            volume: 0.9,
            applied_pitch: 0.0,
            applied_speed: 1.0,
            epoch: 0,
            in_l: Vec::with_capacity(INPUT_BLOCK_MAX),
            in_r: Vec::with_capacity(INPUT_BLOCK_MAX),
            out_l: Vec::with_capacity(INPUT_BLOCK_MAX),
            out_r: Vec::with_capacity(INPUT_BLOCK_MAX),
            null_output,
        }
    }

    fn has_track(&self) -> bool {
        self.track.is_some()
    }

    fn reset_stream_state(&mut self, seek_frame: usize) {
        self.input_pos = seek_frame.min(self.total_frames);
        self.pos_out_frames = self.input_pos as f64;
        self.fifo.clear();
        self.final_sent = false;
        self.final_done = false;
        self.ended = false;
        self.applied_pitch = self.pitch_semitones;
        self.applied_speed = self.speed;
        if let Some(st) = self.stretcher.as_mut() {
            st.set_time_ratio(time_ratio_for_speed(self.speed));
            st.set_pitch_scale(pitch_ratio(self.pitch_semitones));
            st.reset();
            self.pad_remaining = st.preferred_start_pad() as usize;
            self.skip_output = st.start_delay() as usize;
        } else {
            self.pad_remaining = 0;
            self.skip_output = 0;
        }
        // Heavy Rubber Band pre-fill now happens on the producer thread, so
        // control paths (seek/load/stop) never block the audio for long.
    }

    fn stop_locked(&mut self) {
        self.track = None;
        self.stretcher = None;
        self.fifo.clear();
        self.input_pos = 0;
        self.pos_out_frames = 0.0;
        self.total_frames = 0;
        self.final_sent = false;
        self.final_done = false;
        self.paused = true;
        self.ended = false;
        self.pad_remaining = 0;
        self.skip_output = 0;
    }

    fn apply_settings(&mut self) {
        let pitch = self.pitch_semitones.clamp(MIN_PITCH, MAX_PITCH);
        let speed = self.speed.clamp(MIN_SPEED, MAX_SPEED);
        if let Some(st) = self.stretcher.as_mut() {
            if (pitch - self.applied_pitch).abs() > 0.001 {
                st.set_pitch_scale(pitch_ratio(pitch));
                self.applied_pitch = pitch;
            }
            if (speed - self.applied_speed).abs() > 0.001 {
                st.set_time_ratio(time_ratio_for_speed(speed));
                self.applied_speed = speed;
            }
        }
    }

    /// Generate more output into `fifo` by feeding input blocks to the stretcher.
    /// Stops once `target_fifo` frames are queued (or playback is finished).
    fn pump_until(&mut self, target_fifo: usize, max_iters: usize) {
        if self.final_done || self.fifo.len() >= target_fifo {
            return;
        }
        for _ in 0..max_iters {
            if self.fifo.len() >= target_fifo || self.final_done {
                return;
            }
            // 1) Try to retrieve already-available output.
            let mut available: Option<u32> = None;
            if let Some(st) = self.stretcher.as_ref() {
                available = st.available();
            }
            if let Some(avail) = available {
                if avail > 0 {
                    let n = (avail as usize).min(INPUT_BLOCK_MAX);
                    self.out_l.resize(n, 0.0);
                    self.out_r.resize(n, 0.0);
                    let got = if let Some(st) = self.stretcher.as_mut() {
                        let out_l = &mut self.out_l[..n];
                        let out_r = &mut self.out_r[..n];
                        st.retrieve(&mut [out_l, out_r]) as usize
                    } else {
                        0
                    };
                    let mut start = 0usize;
                    if self.skip_output > 0 {
                        let drop = self.skip_output.min(got);
                        self.skip_output -= drop;
                        start = drop;
                    }
                    for i in start..got {
                        self.fifo.push_back([self.out_l[i], self.out_r[i]]);
                    }
                    if got == 0 {
                        // Defensive: no progress possible without new input.
                        if self.final_sent {
                            self.final_done = true;
                            return;
                        }
                    } else {
                        continue;
                    }
                } else if self.final_sent {
                    self.final_done = true;
                    return;
                }
            } else {
                // None means all input has been fully processed and all output read.
                self.final_done = true;
                return;
            }

            if self.final_sent {
                self.final_done = true;
                return;
            }

            // 2) Feed more input.
            let req = self
                .stretcher
                .as_ref()
                .map(|st| (st.samples_required() as usize).clamp(512, INPUT_BLOCK_MAX))
                .unwrap_or(512);
            self.in_l.resize(req, 0.0);
            self.in_r.resize(req, 0.0);

            let mut filled = 0usize;
            // Leading silence pad for realtime mode latency compensation.
            while filled < req && self.pad_remaining > 0 {
                self.in_l[filled] = 0.0;
                self.in_r[filled] = 0.0;
                filled += 1;
                self.pad_remaining -= 1;
            }
            if filled < req {
                let remaining_in_track = self.total_frames.saturating_sub(self.input_pos);
                let take = (req - filled).min(remaining_in_track);
                if let Some(track) = self.track.as_ref() {
                    let gain = self.vocal_gain;
                    for k in 0..take {
                        let idx = self.input_pos + k;
                        let ins = track.instrumental.get(idx).copied().unwrap_or([0.0, 0.0]);
                        let voc = track.vocals.get(idx).copied().unwrap_or([0.0, 0.0]);
                        self.in_l[filled + k] = ins[0] + voc[0] * gain;
                        self.in_r[filled + k] = ins[1] + voc[1] * gain;
                    }
                }
                self.input_pos += take;
                filled += take;
            }
            for k in filled..req {
                self.in_l[k] = 0.0;
                self.in_r[k] = 0.0;
            }
            let at_end = self.pad_remaining == 0 && self.input_pos >= self.total_frames;
            if let Some(st) = self.stretcher.as_mut() {
                let in_l = &self.in_l[..req];
                let in_r = &self.in_r[..req];
                st.process(&[in_l, in_r], at_end);
            }
            if at_end {
                self.final_sent = true;
            }
        }
    }

    /// Direct render path used by unit tests (production audio goes through
    /// the producer thread + real-time chunk consumer).
    #[cfg(test)]
    fn render_to_f32(&mut self, out: &mut [f32], channels: usize) {
        out.fill(0.0);
        if channels == 0 {
            return;
        }
        let frames = out.len() / channels;
        if frames == 0 || !self.has_track() || self.paused || self.ended {
            return;
        }
        self.apply_settings();
        let volume = self.volume.clamp(0.0, 2.0);
        let speed = self.speed.clamp(MIN_SPEED, MAX_SPEED) as f64;

        self.pump_until(TARGET_FIFO_FRAMES, PUMP_ITERS_CALLBACK);

        for f in 0..frames {
            if self.fifo.is_empty() && !self.final_done {
                self.pump_until(TARGET_FIFO_FRAMES, PUMP_ITERS_CALLBACK);
            }
            let Some(sample) = self.fifo.pop_front() else {
                if self.final_done {
                    self.ended = true;
                }
                break;
            };
            let l = (sample[0] * volume).clamp(-1.0, 1.0);
            let r = (sample[1] * volume).clamp(-1.0, 1.0);
            let base = f * channels;
            if channels == 1 {
                out[base] = (l + r) * 0.5;
            } else {
                out[base] = l;
                out[base + 1] = r;
            }
            self.pos_out_frames += speed;
            if self.pos_out_frames > self.total_frames as f64 {
                self.pos_out_frames = self.total_frames as f64;
            }
        }
        if self.final_done && self.fifo.is_empty() {
            self.ended = true;
        }
    }

    fn duration_secs(&self) -> f64 {
        self.total_frames as f64 / self.output_rate.max(1) as f64
    }
}

/// A block of already-stretched stereo frames sent from the producer thread to
/// the real-time consumer (device callback or null-audio thread).
struct AudioChunk {
    epoch: u64,
    frames: Vec<[f32; 2]>,
    /// Marks the final chunk of the current epoch (all input processed).
    last: bool,
}

#[derive(Clone, Debug)]
pub struct EngineSnapshot {
    pub has_track: bool,
    pub playing: bool,
    pub paused: bool,
    pub ended: bool,
    pub position_secs: f64,
    pub duration_secs: f64,
    pub pitch_semitones: f32,
    pub speed: f32,
    pub vocal_gain: f32,
    pub volume: f32,
    pub device_error: Option<String>,
    pub null_output: bool,
}

/// Lock-free snapshot shared with the UI/web threads so polling state never
/// contends with the real-time audio callback.
struct SnapshotShared {
    has_track: AtomicBool,
    playing: AtomicBool,
    paused: AtomicBool,
    ended: AtomicBool,
    position_bits: AtomicU64,
    position_time_bits: AtomicU64,
    epoch: AtomicU64,
    epoch_start_frames: AtomicU64,
    duration_bits: AtomicU64,
    pitch_bits: AtomicU32,
    speed_bits: AtomicU32,
    vocal_bits: AtomicU32,
    volume_bits: AtomicU32,
    null_output: bool,
    device_error: Mutex<Option<String>>,
}

impl SnapshotShared {
    fn from_state(st: &EngineState) -> Self {
        let snap = Self {
            has_track: AtomicBool::new(false),
            playing: AtomicBool::new(false),
            paused: AtomicBool::new(false),
            ended: AtomicBool::new(false),
            position_bits: AtomicU64::new(0),
            position_time_bits: AtomicU64::new(0.0f64.to_bits()),
            epoch: AtomicU64::new(0),
            epoch_start_frames: AtomicU64::new(0),
            duration_bits: AtomicU64::new(0),
            pitch_bits: AtomicU32::new(0),
            speed_bits: AtomicU32::new(1.0f32.to_bits()),
            vocal_bits: AtomicU32::new(0),
            volume_bits: AtomicU32::new(0),
            null_output: st.null_output,
            device_error: Mutex::new(None),
        };
        snap.store(st);
        snap
    }

    fn store(&self, st: &EngineState) {
        let duration = st.duration_secs();
        let ended = self.ended.load(Ordering::Relaxed);
        let active = st.track.is_some() && !st.paused && !st.ended && !ended;
        self.has_track.store(st.track.is_some(), Ordering::Relaxed);
        self.playing.store(active, Ordering::Relaxed);
        self.paused.store(st.paused, Ordering::Relaxed);
        self.duration_bits
            .store(duration.to_bits(), Ordering::Relaxed);
        self.pitch_bits
            .store(st.pitch_semitones.to_bits(), Ordering::Relaxed);
        self.speed_bits.store(st.speed.to_bits(), Ordering::Relaxed);
        self.vocal_bits
            .store(st.vocal_gain.to_bits(), Ordering::Relaxed);
        self.volume_bits
            .store(st.volume.to_bits(), Ordering::Relaxed);
    }

    fn set_ended(&self, ended: bool) {
        self.ended.store(ended, Ordering::Relaxed);
    }

    fn is_ended(&self) -> bool {
        self.ended.load(Ordering::Relaxed)
    }

    /// Anchor the playback position to `secs` at the current monotonic time.
    fn anchor_position(&self, secs: f64) {
        self.position_time_bits
            .store(monotonic_secs().to_bits(), Ordering::Relaxed);
        self.position_bits.store(secs.to_bits(), Ordering::Release);
    }

    /// Start a new stream epoch; callbacks discard chunks tagged with older epochs.
    fn begin_epoch(&self, epoch: u64, start_frames: u64) {
        self.epoch_start_frames
            .store(start_frames, Ordering::Relaxed);
        self.epoch.store(epoch, Ordering::Release);
    }

    fn to_snapshot(&self) -> EngineSnapshot {
        let base_position = f64::from_bits(self.position_bits.load(Ordering::Acquire));
        let anchor_time = f64::from_bits(self.position_time_bits.load(Ordering::Relaxed));
        let duration = f64::from_bits(self.duration_bits.load(Ordering::Relaxed));
        let pitch = f32::from_bits(self.pitch_bits.load(Ordering::Relaxed));
        let speed = f32::from_bits(self.speed_bits.load(Ordering::Relaxed));
        let vocal = f32::from_bits(self.vocal_bits.load(Ordering::Relaxed));
        let volume = f32::from_bits(self.volume_bits.load(Ordering::Relaxed));
        let playing = self.playing.load(Ordering::Relaxed);
        let paused = self.paused.load(Ordering::Relaxed);
        let ended = self.ended.load(Ordering::Relaxed);
        // Interpolate between audio callbacks so UI/video see a smooth clock.
        let position = if playing && !paused && !ended && duration > 0.0 {
            let elapsed = (monotonic_secs() - anchor_time).clamp(0.0, 0.15);
            (base_position + elapsed * speed as f64).clamp(0.0, duration)
        } else {
            base_position.clamp(0.0, duration.max(0.0))
        };
        EngineSnapshot {
            has_track: self.has_track.load(Ordering::Relaxed),
            playing,
            paused,
            ended,
            position_secs: position,
            duration_secs: duration,
            pitch_semitones: pitch,
            speed,
            vocal_gain: vocal,
            volume,
            device_error: self
                .device_error
                .lock()
                .ok()
                .and_then(|guard| guard.clone()),
            null_output: self.null_output,
        }
    }

    fn set_device_error(&self, message: String) {
        if let Ok(mut slot) = self.device_error.lock() {
            *slot = Some(message);
        }
    }
}

#[derive(Clone)]
pub struct EngineHandle {
    state: Arc<Mutex<EngineState>>,
    snap: Arc<SnapshotShared>,
    producer: Arc<Producer>,
}

type ChunkSender = SyncSender<AudioChunk>;

struct Producer {
    stop: Arc<AtomicBool>,
    sender: Arc<Mutex<Option<ChunkSender>>>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl Drop for Producer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.thread.lock().unwrap().take() {
            let _ = handle.join();
        }
    }
}

/// Off-real-time worker: owns all Rubber Band stretching and feeds chunks into
/// the bounded channel consumed by the device callback. This keeps the audio
/// callback tiny (copy only) so CPU spikes from other apps cannot starve it.
fn producer_loop(
    state: Arc<Mutex<EngineState>>,
    snap: Arc<SnapshotShared>,
    stop: Arc<AtomicBool>,
    sender: Arc<Mutex<Option<ChunkSender>>>,
) {
    let mut pending: Option<AudioChunk> = None;
    let mut last_sent_epoch: Option<u64> = None;
    while !stop.load(Ordering::Relaxed) {
        if let Some(chunk) = pending.take() {
            let current_epoch = snap.epoch.load(Ordering::Acquire);
            if chunk.epoch == current_epoch {
                let tx = sender.lock().unwrap().clone();
                let mut retry = false;
                if let Some(tx) = tx {
                    match tx.try_send(chunk) {
                        Ok(()) => {}
                        Err(TrySendError::Full(chunk)) => {
                            pending = Some(chunk);
                            retry = true;
                        }
                        Err(TrySendError::Disconnected(_)) => {}
                    }
                }
                if retry {
                    thread::sleep(Duration::from_millis(3));
                    continue;
                }
            }
        }

        let produced = {
            let mut st = state.lock().unwrap();
            if st.track.is_none() {
                None
            } else {
                st.apply_settings();
                let epoch = st.epoch;
                if !st.final_done && st.fifo.len() < AUDIO_CHUNK_FRAMES {
                    st.pump_until(AUDIO_CHUNK_FRAMES, PUMP_ITERS_PRODUCER);
                }
                if !st.fifo.is_empty() {
                    let take = st.fifo.len().min(AUDIO_CHUNK_FRAMES);
                    let mut frames = Vec::with_capacity(take);
                    for _ in 0..take {
                        if let Some(frame) = st.fifo.pop_front() {
                            frames.push(frame);
                        }
                    }
                    Some(AudioChunk {
                        epoch,
                        frames,
                        last: false,
                    })
                } else if st.final_done && last_sent_epoch != Some(epoch) {
                    last_sent_epoch = Some(epoch);
                    Some(AudioChunk {
                        epoch,
                        frames: Vec::new(),
                        last: true,
                    })
                } else {
                    None
                }
            }
        };

        match produced {
            Some(chunk) => pending = Some(chunk),
            None => {
                let idle = {
                    let st = state.lock().unwrap();
                    st.track.is_none() || (st.final_done && last_sent_epoch == Some(st.epoch))
                };
                thread::sleep(Duration::from_millis(if idle { 5 } else { 1 }));
            }
        }
    }
}

/// Real-time consumer state: only pulls pre-rendered chunks, scales volume and
/// publishes the interpolated playback position via atomics. Never touches the
/// engine mutex or Rubber Band.
struct AudioConsumer {
    rx: Receiver<AudioChunk>,
    epoch: u64,
    rate: f64,
    pos_frames: f64,
    current: Option<AudioChunk>,
    cur_idx: usize,
    finished: bool,
}

impl AudioConsumer {
    fn new(rx: Receiver<AudioChunk>, rate: f64) -> Self {
        Self {
            rx,
            epoch: u64::MAX,
            rate: rate.max(1.0),
            pos_frames: 0.0,
            current: None,
            cur_idx: 0,
            finished: false,
        }
    }

    fn adopt(&mut self, shared: &SnapshotShared, epoch: u64) {
        self.epoch = epoch;
        self.pos_frames = shared.epoch_start_frames.load(Ordering::Acquire) as f64;
        self.current = None;
        self.cur_idx = 0;
        self.finished = false;
    }

    fn fill_f32(&mut self, out: &mut [f32], channels: usize, shared: &SnapshotShared) {
        out.fill(0.0);
        if channels == 0 {
            return;
        }
        let frames = out.len() / channels;
        if frames == 0 {
            return;
        }
        let latest_epoch = shared.epoch.load(Ordering::Acquire);
        if latest_epoch != self.epoch {
            self.adopt(shared, latest_epoch);
        }
        let duration = f64::from_bits(shared.duration_bits.load(Ordering::Relaxed));
        let paused = shared.paused.load(Ordering::Relaxed);
        if paused {
            let pos = (self.pos_frames / self.rate).clamp(0.0, duration.max(0.0));
            shared.anchor_position(pos);
            return;
        }
        if shared.ended.load(Ordering::Relaxed) && self.finished && self.current.is_none() {
            return;
        }
        let volume = f32::from_bits(shared.volume_bits.load(Ordering::Relaxed)).clamp(0.0, 2.0);
        let speed = f32::from_bits(shared.speed_bits.load(Ordering::Relaxed))
            .clamp(MIN_SPEED, MAX_SPEED) as f64;
        let anchor_pos_frames = self.pos_frames;
        let anchor_time = monotonic_secs();
        let total_frames = duration * self.rate;

        for f in 0..frames {
            let sample = loop {
                let has_sample = self
                    .current
                    .as_ref()
                    .is_some_and(|chunk| self.cur_idx < chunk.frames.len());
                if has_sample {
                    break self.current.as_ref().map(|chunk| {
                        let s = chunk.frames[self.cur_idx];
                        s
                    });
                }
                if let Some(chunk) = self.current.take() {
                    if chunk.last {
                        self.finished = true;
                    }
                }
                self.cur_idx = 0;
                if self.finished {
                    break None;
                }
                match self.rx.try_recv() {
                    Ok(chunk) => {
                        let latest = shared.epoch.load(Ordering::Acquire);
                        if chunk.epoch != latest {
                            continue;
                        }
                        if latest != self.epoch {
                            self.adopt(shared, latest);
                        }
                        self.current = Some(chunk);
                        self.cur_idx = 0;
                    }
                    Err(TryRecvError::Empty) => break None,
                    Err(TryRecvError::Disconnected) => {
                        self.finished = true;
                        break None;
                    }
                }
            };
            let Some(sample) = sample else { break };
            self.cur_idx += 1;
            let l = (sample[0] * volume).clamp(-1.0, 1.0);
            let r = (sample[1] * volume).clamp(-1.0, 1.0);
            let base = f * channels;
            if channels == 1 {
                out[base] = (l + r) * 0.5;
            } else {
                out[base] = l;
                out[base + 1] = r;
            }
            self.pos_frames += speed;
            if self.pos_frames > total_frames {
                self.pos_frames = total_frames;
            }
        }

        // Detect a chunk that ended exactly at the end of this buffer.
        let at_chunk_end = match self.current.as_ref() {
            Some(chunk) => self.cur_idx >= chunk.frames.len(),
            None => true,
        };
        if at_chunk_end {
            if let Some(chunk) = self.current.take() {
                if chunk.last {
                    self.finished = true;
                }
            }
            self.cur_idx = 0;
        }

        if self.finished && self.current.is_none() {
            let end_secs = (self.pos_frames / self.rate).clamp(0.0, duration.max(0.0));
            shared
                .position_time_bits
                .store(anchor_time.to_bits(), Ordering::Relaxed);
            shared
                .position_bits
                .store(end_secs.to_bits(), Ordering::Release);
            shared.ended.store(true, Ordering::Relaxed);
            shared.playing.store(false, Ordering::Relaxed);
        } else {
            // Publish an anchor for the start of this buffer; readers interpolate
            // from it using the monotonic clock for smooth position updates.
            let anchor_secs =
                (anchor_pos_frames / self.rate).clamp(0.0, duration.max(0.0));
            shared
                .position_time_bits
                .store(anchor_time.to_bits(), Ordering::Relaxed);
            shared
                .position_bits
                .store(anchor_secs.to_bits(), Ordering::Release);
        }
    }
}

impl EngineHandle {
    fn new(state: Arc<Mutex<EngineState>>) -> Self {
        let snap = Arc::new(SnapshotShared::from_state(&state.lock().unwrap()));
        snap.anchor_position(0.0);
        let stop = Arc::new(AtomicBool::new(false));
        let sender: Arc<Mutex<Option<ChunkSender>>> = Arc::new(Mutex::new(None));
        let handle = {
            let state = state.clone();
            let snap = snap.clone();
            let stop = stop.clone();
            let sender = sender.clone();
            thread::Builder::new()
                .name("rustoke-audio-pump".to_string())
                .spawn(move || producer_loop(state, snap, stop, sender))
                .expect("spawn audio producer thread")
        };
        Self {
            state,
            snap,
            producer: Arc::new(Producer {
                stop,
                sender,
                thread: Mutex::new(Some(handle)),
            }),
        }
    }

    /// Create a fresh receiver for the real-time consumer and point the
    /// producer at its matching sender.
    fn new_output_receiver(&self) -> Receiver<AudioChunk> {
        let (tx, rx) = mpsc::sync_channel(AUDIO_CHUNK_CAPACITY);
        *self.producer.sender.lock().unwrap() = Some(tx);
        rx
    }

    pub fn snapshot(&self) -> EngineSnapshot {
        self.snap.to_snapshot()
    }

    pub fn output_rate(&self) -> u32 {
        self.state.lock().unwrap().output_rate
    }

    /// Decode both stems (blocking) and make the track ready to play (paused until `play`).
    /// Returns the track duration in seconds.
    pub fn load_wavs(&self, instrumental: &Path, vocals: &Path) -> Result<f64, String> {
        let (rate, _channels) = {
            let st = self.state.lock().unwrap();
            (st.output_rate, st.output_channels)
        };
        let ins = decode_wav_stereo(instrumental, rate)?;
        let voc = decode_wav_stereo(vocals, rate)?;
        self.install_track(ins, voc, 0.0, "ไฟล์เสียงที่แยกได้ว่างเปล่า")
    }

    /// Install already-decoded stereo PCM into the engine (used for streamed video
    /// audio that is never written to disk). Returns the track duration in seconds.
    pub fn load_pcm(
        &self,
        instrumental: Vec<[f32; 2]>,
        vocals: Vec<[f32; 2]>,
        vocal_gain: f32,
    ) -> Result<f64, String> {
        self.install_track(instrumental, vocals, vocal_gain, "ไฟล์เสียงว่างเปล่า")
    }

    fn install_track(
        &self,
        ins: Vec<[f32; 2]>,
        voc: Vec<[f32; 2]>,
        vocal_gain: f32,
        empty_error: &str,
    ) -> Result<f64, String> {
        let total = ins.len().max(voc.len());
        if total == 0 {
            return Err(empty_error.to_string());
        }
        let mut st = self.state.lock().unwrap();
        st.stop_locked();
        st.track = Some(LoadedTrack {
            instrumental: ins,
            vocals: voc,
        });
        st.total_frames = total;
        st.pitch_semitones = 0.0;
        st.speed = 1.0;
        st.vocal_gain = vocal_gain;
        st.stretcher = Some(make_stretcher(st.output_rate, st.speed, st.pitch_semitones));
        st.paused = false;
        st.epoch = st.epoch.wrapping_add(1);
        st.reset_stream_state(0);
        let epoch = st.epoch;
        self.snap.set_ended(false);
        self.snap.anchor_position(0.0);
        self.snap.begin_epoch(epoch, 0);
        self.snap.store(&st);
        Ok(total as f64 / st.output_rate.max(1) as f64)
    }

    pub fn play(&self) {
        let mut st = self.state.lock().unwrap();
        if st.track.is_some() && !st.ended && !self.snap.is_ended() {
            st.paused = false;
        }
        self.snap.store(&st);
    }

    pub fn toggle_play(&self) {
        let mut st = self.state.lock().unwrap();
        if st.track.is_some() && !st.ended && !self.snap.is_ended() {
            st.paused = !st.paused;
        }
        self.snap.store(&st);
    }

    /// Stop playback and drop decoded audio from memory.
    pub fn stop(&self) {
        let mut st = self.state.lock().unwrap();
        st.stop_locked();
        st.epoch = st.epoch.wrapping_add(1);
        let epoch = st.epoch;
        self.snap.set_ended(false);
        self.snap.anchor_position(0.0);
        self.snap.begin_epoch(epoch, 0);
        self.snap.store(&st);
    }

    pub fn seek(&self, secs: f64) {
        let mut st = self.state.lock().unwrap();
        if st.track.is_none() {
            return;
        }
        let rate = st.output_rate.max(1) as f64;
        let frame = ((secs.max(0.0) * rate).round() as usize).min(st.total_frames);
        st.reset_stream_state(frame);
        st.epoch = st.epoch.wrapping_add(1);
        let epoch = st.epoch;
        let start_secs = frame as f64 / rate;
        self.snap.set_ended(false);
        self.snap.anchor_position(start_secs);
        self.snap.begin_epoch(epoch, frame as u64);
        self.snap.store(&st);
    }

    pub fn set_pitch(&self, semitones: f32) {
        let mut st = self.state.lock().unwrap();
        st.pitch_semitones = semitones.clamp(MIN_PITCH, MAX_PITCH);
        self.snap.store(&st);
    }

    pub fn set_speed(&self, speed: f32) {
        let mut st = self.state.lock().unwrap();
        st.speed = speed.clamp(MIN_SPEED, MAX_SPEED);
        self.snap.store(&st);
    }

    pub fn set_vocal_gain(&self, gain: f32) {
        let mut st = self.state.lock().unwrap();
        st.vocal_gain = gain.clamp(0.0, 1.5);
        self.snap.store(&st);
    }

    pub fn set_volume(&self, volume: f32) {
        let mut st = self.state.lock().unwrap();
        st.volume = volume.clamp(0.0, 1.5);
        self.snap.store(&st);
    }
}

pub struct AudioHost {
    stream: Option<cpal::Stream>,
    null_stop: Option<Arc<AtomicBool>>,
    null_thread: Option<JoinHandle<()>>,
    pub info: String,
    pub is_null: bool,
}

impl AudioHost {
    fn cpal(stream: cpal::Stream, info: String) -> Self {
        Self {
            stream: Some(stream),
            null_stop: None,
            null_thread: None,
            info,
            is_null: false,
        }
    }

    fn null(info: String, stop: Arc<AtomicBool>, thread: JoinHandle<()>) -> Self {
        Self {
            stream: None,
            null_stop: Some(stop),
            null_thread: Some(thread),
            info,
            is_null: true,
        }
    }
}

impl Drop for AudioHost {
    fn drop(&mut self) {
        if let Some(stop) = &self.null_stop {
            stop.store(true, Ordering::Relaxed);
        }
        if let Some(handle) = self.null_thread.take() {
            let _ = handle.join();
        }
        // Dropping the cpal stream stops playback.
        let _ = self.stream.take();
    }
}

/// Build a typed cpal output stream for sample format T.
fn build_stream<T>(
    device: &cpal::Device,
    config: StreamConfig,
    snap: Arc<SnapshotShared>,
    rx: Receiver<AudioChunk>,
) -> Result<cpal::Stream, String>
where
    T: SizedSample + FromSample<f32>,
{
    let channels = config.channels as usize;
    let rate = config.sample_rate as f64;
    let cb_snap = snap.clone();
    let err_snap = snap;
    let last_xrun_log = Arc::new(Mutex::new(None::<Instant>));
    let mut consumer = AudioConsumer::new(rx, rate);
    let mut scratch = vec![0.0f32; 8192];
    device
        .build_output_stream(
            config,
            move |data: &mut [T], _info: &cpal::OutputCallbackInfo| {
                let len = data.len();
                if scratch.len() < len {
                    scratch.resize(len, 0.0);
                }
                consumer.fill_f32(&mut scratch[..len], channels, &cb_snap);
                for (dst, src) in data.iter_mut().zip(scratch[..len].iter()) {
                    *dst = T::from_sample(*src);
                }
            },
            move |err| {
                if matches!(err.kind(), cpal::ErrorKind::Xrun) {
                    // Buffer underrun/overrun is usually a transient CPU spike
                    // (e.g. while Demucs separates stems). Log at most every 2s
                    // and never surface it as a device failure.
                    let mut last = last_xrun_log
                        .lock()
                        .unwrap_or_else(|e| e.into_inner());
                    let now = Instant::now();
                    let should_log = last
                        .map(|t| now.duration_since(t) >= Duration::from_secs(2))
                        .unwrap_or(true);
                    if should_log {
                        eprintln!("[audio] stream warning (buffer overload, continuing): {err}");
                        *last = Some(now);
                    }
                } else {
                    eprintln!("[audio] stream error: {err}");
                    err_snap.set_device_error(err.to_string());
                }
            },
            None,
        )
        .map_err(|e| format!("เปิดอุปกรณ์เสียงไม่สำเร็จ: {e}"))
}

fn start_null_audio(engine: &EngineHandle, reason: Option<String>) -> AudioHost {
    let state = engine.state.clone();
    let snap = engine.snap.clone();
    let rate = 44100u32;
    {
        let mut st = state.lock().unwrap();
        st.output_rate = rate;
        st.output_channels = 1;
        st.null_output = true;
        snap.store(&st);
    }
    let rx = engine.new_output_receiver();
    let stop = Arc::new(AtomicBool::new(false));
    let stop_thread = stop.clone();
    let thread_snap = snap.clone();
    let frames = 882usize; // 20ms at 44.1kHz
    let handle = thread::Builder::new()
        .name("rustoke-null-audio".to_string())
        .spawn(move || {
            let mut consumer = AudioConsumer::new(rx, rate as f64);
            let mut buf = vec![0.0f32; frames];
            let frame_dur = Duration::from_secs_f64(frames as f64 / rate as f64);
            let mut next = Instant::now();
            while !stop_thread.load(Ordering::Relaxed) {
                consumer.fill_f32(&mut buf, 1, &thread_snap);
                next += frame_dur;
                let now = Instant::now();
                if next > now {
                    thread::sleep(next - now);
                } else if now.duration_since(next) > Duration::from_millis(200) {
                    next = now;
                }
            }
        })
        .expect("spawn null audio thread");
    let mut info = "โหมดทดสอบเสียง (Null audio)".to_string();
    if let Some(reason) = reason {
        info = format!("{info} — {reason}");
    }
    AudioHost::null(info, stop, handle)
}

/// Initialize the audio output. Falls back to a real-time null output thread when
/// no audio device is usable (or RUSTOKE_NULL_AUDIO=1), so the queue still advances.
pub fn init_audio() -> (EngineHandle, AudioHost) {
    let force_null = std::env::var("RUSTOKE_NULL_AUDIO")
        .map(|v| matches!(v.trim(), "1" | "true" | "yes"))
        .unwrap_or(false);

    if !force_null {
        match try_init_cpal() {
            Ok((handle, host)) => return (handle, host),
            Err(reason) => {
                eprintln!("[audio] {reason}");
                let state = Arc::new(Mutex::new(EngineState::new(44100, 1, true)));
                let engine = EngineHandle::new(state);
                let host = start_null_audio(&engine, Some(reason));
                return (engine, host);
            }
        }
    }

    let state = Arc::new(Mutex::new(EngineState::new(44100, 1, true)));
    let engine = EngineHandle::new(state);
    let host = start_null_audio(&engine, None);
    (engine, host)
}

fn try_init_cpal() -> Result<(EngineHandle, AudioHost), String> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or_else(|| "ไม่พบอุปกรณ์ส่งเสียงออก".to_string())?;
    let supported = device
        .default_output_config()
        .map_err(|e| format!("อ่านค่าอุปกรณ์เสียงไม่สำเร็จ: {e}"))?;
    let sample_format = supported.sample_format();
    let mut config: StreamConfig = supported.config();
    // Request a moderately larger device buffer when the backend exposes a
    // range; this gives the audio callback more slack during CPU-heavy work.
    if let cpal::SupportedBufferSize::Range { min, max } = *supported.buffer_size() {
        let target = PREFERRED_BUFFER_FRAMES.clamp(min, max);
        config.buffer_size = cpal::BufferSize::Fixed(target);
    }
    let rate = config.sample_rate;
    let channels = config.channels;
    let state = Arc::new(Mutex::new(EngineState::new(rate, channels, false)));
    let engine = EngineHandle::new(state);

    let build = |cfg: StreamConfig| -> Result<cpal::Stream, String> {
        match sample_format {
            SampleFormat::F32 => {
                let rx = engine.new_output_receiver();
                build_stream::<f32>(&device, cfg, engine.snap.clone(), rx)
            }
            SampleFormat::I16 => {
                let rx = engine.new_output_receiver();
                build_stream::<i16>(&device, cfg, engine.snap.clone(), rx)
            }
            SampleFormat::U16 => {
                let rx = engine.new_output_receiver();
                build_stream::<u16>(&device, cfg, engine.snap.clone(), rx)
            }
            SampleFormat::I32 => {
                let rx = engine.new_output_receiver();
                build_stream::<i32>(&device, cfg, engine.snap.clone(), rx)
            }
            SampleFormat::F64 => {
                let rx = engine.new_output_receiver();
                build_stream::<f64>(&device, cfg, engine.snap.clone(), rx)
            }
            SampleFormat::I8 => {
                let rx = engine.new_output_receiver();
                build_stream::<i8>(&device, cfg, engine.snap.clone(), rx)
            }
            SampleFormat::U8 => {
                let rx = engine.new_output_receiver();
                build_stream::<u8>(&device, cfg, engine.snap.clone(), rx)
            }
            other => Err(format!("ไม่รองรับรูปแบบเสียงอุปกรณ์: {other:?}")),
        }
    };
    let stream = match build(config.clone()) {
        Ok(stream) => stream,
        Err(err) if matches!(config.buffer_size, cpal::BufferSize::Fixed(_)) => {
            eprintln!("[audio] ใช้ขนาดบัฟเฟอร์ที่กำหนดไม่ได้ ลองค่าเริ่มต้น: {err}");
            let mut fallback = config.clone();
            fallback.buffer_size = cpal::BufferSize::Default;
            build(fallback)?
        }
        Err(err) => return Err(err),
    };
    stream
        .play()
        .map_err(|e| format!("เริ่มเล่นเสียงออกไม่สำเร็จ: {e}"))?;
    let device_name = device
        .description()
        .map(|d| d.to_string())
        .unwrap_or_else(|_| "audio output".to_string());
    let info = format!("{device_name} — {rate} Hz, {channels} ch");
    Ok((engine, AudioHost::cpal(stream, info)))
}

/// Decode a WAV file to stereo f32 frames, resampled to `target_rate`.
/// Convert raw f32le interleaved stereo PCM (ffmpeg `-f f32le -ac 2`) into frames.
pub fn parse_pcm_f32le_stereo(bytes: &[u8]) -> Vec<[f32; 2]> {
    let mut out = Vec::with_capacity(bytes.len() / 8);
    for chunk in bytes.chunks_exact(8) {
        let l = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        let r = f32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]);
        if l.is_finite() && r.is_finite() {
            out.push([l, r]);
        } else {
            out.push([0.0, 0.0]);
        }
    }
    out
}

fn decode_wav_stereo(path: &Path, target_rate: u32) -> Result<Vec<[f32; 2]>, String> {
    let mut reader = hound::WavReader::open(path)
        .map_err(|e| format!("เปิดไฟล์เสียง {} ไม่สำเร็จ: {e}", path.display()))?;
    let spec = reader.spec();
    if spec.channels == 0 || spec.sample_rate == 0 {
        return Err("ไฟล์เสียงมีข้อมูลไม่ถูกต้อง".to_string());
    }
    let ch = spec.channels as usize;
    if ch > 8 {
        return Err(format!("ไม่รองรับไฟล์เสียงที่มี {ch} ช่องสัญญาณ"));
    }
    let mut frames: Vec<[f32; 2]> = Vec::new();
    match spec.sample_format {
        hound::SampleFormat::Int => {
            let bits = spec.bits_per_sample.clamp(1, 32);
            let scale = 1.0f32 / ((1u64 << (bits - 1)) as f32);
            let mut it = reader.samples::<i32>();
            let mut tmp = [0.0f32; 8];
            loop {
                let mut ok = true;
                for i in 0..ch {
                    match it.next() {
                        Some(Ok(v)) => tmp[i] = (v as f32) * scale,
                        Some(Err(e)) => return Err(format!("อ่านไฟล์เสียงไม่สำเร็จ: {e}")),
                        None => {
                            ok = false;
                            break;
                        }
                    }
                }
                if !ok {
                    break;
                }
                if ch == 1 {
                    frames.push([tmp[0], tmp[0]]);
                } else {
                    frames.push([tmp[0], tmp[1]]);
                }
            }
        }
        hound::SampleFormat::Float => {
            let mut it = reader.samples::<f32>();
            let mut tmp = [0.0f32; 8];
            loop {
                let mut ok = true;
                for i in 0..ch {
                    match it.next() {
                        Some(Ok(v)) => tmp[i] = v,
                        Some(Err(e)) => return Err(format!("อ่านไฟล์เสียงไม่สำเร็จ: {e}")),
                        None => {
                            ok = false;
                            break;
                        }
                    }
                }
                if !ok {
                    break;
                }
                if ch == 1 {
                    frames.push([tmp[0], tmp[0]]);
                } else {
                    frames.push([tmp[0], tmp[1]]);
                }
            }
        }
    }
    if frames.is_empty() {
        return Err("ไฟล์เสียงไม่มีข้อมูล".to_string());
    }
    if spec.sample_rate == target_rate {
        Ok(frames)
    } else {
        Ok(resample_stereo(&frames, spec.sample_rate, target_rate))
    }
}

/// Catmull-Rom interpolation resampler (offline, at load time).
fn resample_stereo(input: &[[f32; 2]], src_rate: u32, dst_rate: u32) -> Vec<[f32; 2]> {
    if input.is_empty() || src_rate == 0 || dst_rate == 0 {
        return Vec::new();
    }
    if src_rate == dst_rate {
        return input.to_vec();
    }
    let ratio = src_rate as f64 / dst_rate as f64;
    let out_len = ((input.len() as f64) * dst_rate as f64 / src_rate as f64).round().max(1.0) as usize;
    let n = input.len() as isize;
    let mut out = Vec::with_capacity(out_len);
    let get = |idx: isize, c: usize| -> f32 {
        if idx < 0 || idx >= n {
            0.0
        } else {
            input[idx as usize][c]
        }
    };
    for i in 0..out_len {
        let pos = i as f64 * ratio;
        let i0 = pos.floor() as isize;
        let t = (pos - i0 as f64) as f32;
        let interp = |c: usize| -> f32 {
            let p0 = get(i0 - 1, c);
            let p1 = get(i0, c);
            let p2 = get(i0 + 1, c);
            let p3 = get(i0 + 2, c);
            let a0 = -0.5 * p0 + 1.5 * p1 - 1.5 * p2 + 0.5 * p3;
            let a1 = p0 - 2.5 * p1 + 2.0 * p2 - 0.5 * p3;
            let a2 = -0.5 * p0 + 0.5 * p2;
            ((a0 * t + a1) * t + a2) * t + p1
        };
        out.push([
            interp(0).clamp(-1.0, 1.0),
            interp(1).clamp(-1.0, 1.0),
        ]);
    }
    out
}

/// Extract a Cloudflare Quick Tunnel URL from log text (used by tunnel.rs as well).
pub fn extract_cloudflare_url(line: &str) -> Option<String> {
    for token in line.split_whitespace() {
        let cleaned = token.trim_matches(|c: char| {
            c.is_whitespace() || matches!(c, '|' | '"' | '\'' | ',' | ';' | ')' | '(' | '[' | ']')
        });
        if cleaned.starts_with("https://") && cleaned.contains(".trycloudflare.com") {
            return Some(cleaned.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pcm_f32le_stereo_parsing() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&0.25f32.to_le_bytes());
        bytes.extend_from_slice(&(-0.5f32).to_le_bytes());
        bytes.extend_from_slice(&1.0f32.to_le_bytes());
        bytes.extend_from_slice(&0.0f32.to_le_bytes());
        bytes.extend_from_slice(&[0u8; 3]); // trailing partial sample ignored
        let frames = parse_pcm_f32le_stereo(&bytes);
        assert_eq!(frames, vec![[0.25, -0.5], [1.0, 0.0]]);
    }

    #[test]
    fn cloudflare_url_parsing() {
        let line = "2026-01-01T00:00:00Z INF |  https://funny-name-1234.trycloudflare.com  |";
        assert_eq!(
            extract_cloudflare_url(line).as_deref(),
            Some("https://funny-name-1234.trycloudflare.com")
        );
        assert!(extract_cloudflare_url("https://example.com").is_none());
    }

    #[test]
    fn resampler_preserves_length_and_silence() {
        let input = vec![[0.0f32, 0.0f32]; 44100];
        let out = resample_stereo(&input, 44100, 48000);
        assert_eq!(out.len(), 48000);
        assert!(out.iter().all(|f| f[0] == 0.0 && f[1] == 0.0));
    }

    #[test]
    fn resampler_handles_constant_signal() {
        let input = vec![[0.5f32, -0.25f32]; 1000];
        let out = resample_stereo(&input, 22050, 44100);
        assert_eq!(out.len(), 2000);
        // Interior samples should stay near the constant value.
        let mid = out[1000];
        assert!((mid[0] - 0.5).abs() < 0.01);
        assert!((mid[1] + 0.25).abs() < 0.01);
    }

    #[test]
    fn producer_consumer_pipeline_plays_and_finishes() {
        let rate = 44100u32;
        let frames = rate as usize / 3;
        let mut samples = Vec::with_capacity(frames);
        for i in 0..frames {
            let t = i as f32 / rate as f32;
            let v = (t * 440.0 * std::f32::consts::TAU).sin() * 0.4;
            samples.push([v, v]);
        }
        let state = Arc::new(Mutex::new(EngineState::new(rate, 2, true)));
        let engine = EngineHandle::new(state);
        let rx = engine.new_output_receiver();
        let snap = engine.snap.clone();
        let mut consumer = AudioConsumer::new(rx, rate as f64);
        engine.load_pcm(samples, Vec::new(), 1.0).unwrap();
        let mut out = vec![0.0f32; 512 * 2];
        let deadline = Instant::now() + Duration::from_secs(3);
        let mut saw_audio = false;
        let mut max_peak = 0.0f32;
        while Instant::now() < deadline {
            consumer.fill_f32(&mut out, 2, &snap);
            for s in &out {
                if s.abs() > max_peak {
                    max_peak = s.abs();
                }
            }
            if max_peak > 0.05 {
                saw_audio = true;
            }
            if snap.ended.load(Ordering::Relaxed) {
                break;
            }
            thread::sleep(Duration::from_millis(1));
        }
        assert!(saw_audio, "consumer should receive non-silent audio chunks");
        assert!(snap.ended.load(Ordering::Relaxed), "pipeline should finish");

        // Seeking back to the middle must restart playback from there.
        engine.seek(0.15);
        assert!(!snap.ended.load(Ordering::Relaxed));
        assert!((engine.snapshot().position_secs - 0.15).abs() < 0.05);
    }

    #[test]
    fn realtime_stretcher_starts_and_finishes() {
        // A short synthetic stereo track run through the engine state directly.
        let rate = 44100u32;
        let frames = rate as usize / 2; // 0.5s
        let mut samples = Vec::with_capacity(frames);
        for i in 0..frames {
            let t = i as f32 / rate as f32;
            let v = (t * 440.0 * std::f32::consts::TAU).sin() * 0.4;
            samples.push([v, v]);
        }
        let mut st = EngineState::new(rate, 2, true);
        st.track = Some(LoadedTrack {
            instrumental: samples.clone(),
            vocals: vec![[0.0, 0.0]; frames],
        });
        st.total_frames = frames;
        st.vocal_gain = 0.0;
        st.stretcher = Some(make_stretcher(rate, 1.0, 0.0));
        st.paused = false;
        st.reset_stream_state(0);

        let mut out = vec![0.0f32; 1024 * 2];
        let mut produced = 0usize;
        for _ in 0..200 {
            st.render_to_f32(&mut out, 2);
            produced += 1024;
            if st.ended {
                break;
            }
        }
        assert!(st.ended, "playback should finish");
        assert!(
            produced < 200 * 1024 && produced > 15000,
            "output length should be close to half a second, got {produced} frames"
        );
        // Position should have reached the end of the song.
        assert!((st.duration_secs() - 0.5).abs() < 0.01);
        assert!(st.pos_out_frames / st.output_rate as f64 > 0.35);
    }
}
