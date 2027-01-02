//! Playback engine: track state, the off-real-time stretching thread and the
//! control handle used by the rest of the app.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use rubberband::{Options, Stretcher};

use super::consumer::AudioChunk;
use super::equalizer::EqSetting;
use super::loudness::{Loudness, Normalize, measure};
use super::snapshot::{EngineSnapshot, SnapshotShared};
use super::{MAX_SPEED, MIN_SPEED, StereoFrame, Tape};
use crate::sing::{Length, Stems};

const STEREO: u32 = 2;
/// Frames per chunk handed from the producer thread to the real-time audio
/// callback. Keep this small so position/seek feedback stays responsive.
const AUDIO_CHUNK_FRAMES: usize = 2048;
/// Number of chunks buffered between the producer thread and the device.
/// 8 × 2048 frames ≈ 0.37 s at 44.1/48 kHz — enough cushion to absorb CPU
/// spikes (other apps, vocal separation, UI work) without stuttering.
const AUDIO_CHUNK_CAPACITY: usize = 8;
const INPUT_BLOCK_MIN: usize = 512;
const INPUT_BLOCK_MAX: usize = 2048;
/// Rubber Band work done per producer lock acquisition.
const PUMP_ITERS: usize = 4;
/// Producer waits: the queue is full (one chunk lasts ~43 ms, so there is
/// plenty of slack), nothing to play, or the stretcher needs more input.
const QUEUE_FULL_WAIT: Duration = Duration::from_millis(10);
const IDLE_WAIT: Duration = Duration::from_millis(20);
const STARVED_WAIT: Duration = Duration::from_millis(1);

const MIN_PITCH: f32 = -12.0;
const MAX_PITCH: f32 = 12.0;
const MAX_GAIN: f32 = 1.5;
const DEFAULT_VOLUME: f32 = 1.0;
/// How long the singer takes to fade out once the vocal is separated, and back
/// in ahead of a part where it is not.
const DUCK_SECS: f32 = 0.4;
/// Separated vocal needed ahead before the singer is faded out, so that a slow
/// computer does not make the voice come and go.
const DUCK_AHEAD_SECS: f32 = 2.0;
/// Playback that caught up with the download goes on once this much is there.
const REFILL_SECS: f32 = 2.0;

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
        STEREO,
        options,
        time_ratio_for_speed(speed),
        pitch_ratio(pitch_semitones),
    )
}

/// The vocal of a song, turned up or down by how much of it is mixed out.
struct VocalTrack {
    stems: Arc<Stems>,
    /// How far the chosen vocal level applies: 0 leaves the song as it is, for
    /// parts that are not separated yet.
    duck: f32,
    ramp: usize,
    min_ahead: usize,
}

impl VocalTrack {
    fn new(stems: Arc<Stems>) -> Self {
        let rate = stems.rate as f32;
        Self {
            stems,
            duck: 0.0,
            ramp: (rate * DUCK_SECS) as usize,
            min_ahead: (rate * DUCK_AHEAD_SECS) as usize,
        }
    }

    /// Playback jumped to `frame`: no fade when the vocal is already there.
    fn restart(&mut self, frame: usize) {
        self.stems.set_position(frame);
        let ahead = self.stems.with_sound(frame, 0, |_, _, ahead| ahead);
        self.duck = if ahead >= self.min_ahead { 1.0 } else { 0.0 };
    }

    /// Mix the block starting at `start`, with its vocal at `gain`.
    fn mix_into(&mut self, start: usize, gain: f32, out_l: &mut [f32], out_r: &mut [f32]) {
        let Self {
            stems,
            duck,
            ramp,
            min_ahead,
        } = self;
        stems.set_position(start);
        stems.with_sound(start, out_l.len(), |mix, vocal, ahead| {
            copy_planar(mix, out_l, out_r);
            let step = 1.0 / *ramp as f32;
            let start_fading = *duck > 0.0 || ahead >= *min_ahead;
            for (i, voice) in vocal.iter().enumerate() {
                let left = ahead.saturating_sub(i);
                if left == 0 {
                    *duck = 0.0;
                    break;
                }
                // Back to the song as it is before the vocal runs out.
                if left <= *ramp {
                    *duck = (*duck - step).max(0.0);
                } else if start_fading {
                    *duck = (*duck + step).min(1.0);
                }
                let change = (gain - 1.0) * *duck;
                out_l[i] += voice[0] * change;
                out_r[i] += voice[1] * change;
            }
        });
    }
}

impl Drop for VocalTrack {
    fn drop(&mut self) {
        self.stems.unload();
    }
}

fn copy_planar(sound: &[StereoFrame], out_l: &mut [f32], out_r: &mut [f32]) {
    for ((l, r), frame) in out_l.iter_mut().zip(out_r.iter_mut()).zip(sound) {
        [*l, *r] = *frame;
    }
}

enum Sound {
    /// Played as it is.
    Original(Vec<StereoFrame>, Option<Loudness>),
    /// With its vocal turned down. May still be arriving.
    Separated(VocalTrack),
}

impl Sound {
    fn length(&self) -> Length {
        match self {
            Self::Original(mix, _) => Length {
                frames: mix.len(),
                arrived: mix.len(),
                complete: true,
            },
            Self::Separated(vocal) => vocal.stems.length(),
        }
    }

    /// Loudness of the whole song, with its singer.
    fn loudness(&self) -> Option<Loudness> {
        match self {
            Self::Original(_, loudness) => *loudness,
            Self::Separated(vocal) => vocal.stems.loudness(),
        }
    }
}

struct LoadedTrack {
    sound: Sound,
    stretcher: Stretcher,
}

impl LoadedTrack {
    /// Mix `out_l.len()` frames starting at `start` into the planar buffers.
    /// Frames past the end are silent.
    fn mix_into(&mut self, start: usize, vocal_gain: f32, out_l: &mut [f32], out_r: &mut [f32]) {
        out_l.fill(0.0);
        out_r.fill(0.0);
        match &mut self.sound {
            Sound::Original(mix, _) => {
                copy_planar(mix.get(start..).unwrap_or_default(), out_l, out_r);
            }
            Sound::Separated(vocal) => vocal.mix_into(start, vocal_gain, out_l, out_r),
        }
    }
}

pub(super) struct EngineState {
    output_rate: u32,
    pub(super) null_output: bool,
    track: Option<LoadedTrack>,
    /// Length of the track; about right while it is being downloaded.
    total_frames: usize,
    input_pos: usize,
    /// Playback caught up with the download and waits for more.
    pub(super) buffering: bool,
    pad_remaining: usize,
    skip_output: usize,
    /// The last input block has been handed to the stretcher.
    final_sent: bool,
    /// All stretched output has been moved into `fifo`.
    final_done: bool,
    fifo: VecDeque<StereoFrame>,
    pub(super) paused: bool,
    pub(super) vocal_gain: f32,
    /// Vocal level last chosen on the desktop; every separated song starts at it.
    chosen_vocal_gain: f32,
    /// The same for the guide melody of MIDI songs, which is heard unless turned down.
    chosen_guide_gain: f32,
    pub(super) pitch_semitones: f32,
    pub(super) speed: f32,
    pub(super) volume: f32,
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
}

impl EngineState {
    fn new(output_rate: u32, null_output: bool) -> Self {
        Self {
            output_rate,
            null_output,
            track: None,
            total_frames: 0,
            input_pos: 0,
            buffering: false,
            pad_remaining: 0,
            skip_output: 0,
            final_sent: false,
            final_done: false,
            fifo: VecDeque::with_capacity(AUDIO_CHUNK_FRAMES * 4),
            paused: true,
            vocal_gain: 0.0, // karaoke mode by default
            chosen_vocal_gain: 0.0,
            chosen_guide_gain: 1.0,
            pitch_semitones: 0.0,
            speed: 1.0,
            volume: DEFAULT_VOLUME,
            applied_pitch: 0.0,
            applied_speed: 1.0,
            epoch: 0,
            in_l: Vec::with_capacity(INPUT_BLOCK_MAX),
            in_r: Vec::with_capacity(INPUT_BLOCK_MAX),
            out_l: Vec::with_capacity(INPUT_BLOCK_MAX),
            out_r: Vec::with_capacity(INPUT_BLOCK_MAX),
        }
    }

    pub(super) fn has_track(&self) -> bool {
        self.track.is_some()
    }

    /// The vocal of the track is a guide melody.
    fn has_guide(&self) -> bool {
        let sound = self.track.as_ref().map(|t| &t.sound);
        matches!(sound, Some(Sound::Separated(vocal)) if vocal.stems.guide().is_some())
    }

    /// The singer is still heard because this part is not separated yet.
    pub(super) fn vocal_pending(&self) -> bool {
        let sound = self.track.as_ref().map(|t| &t.sound);
        matches!(sound, Some(Sound::Separated(vocal)) if vocal.duck == 0.0)
    }

    pub(super) fn loudness(&self) -> Option<Loudness> {
        self.track.as_ref()?.sound.loudness()
    }

    pub(super) fn duration_secs(&self) -> f64 {
        self.total_frames as f64 / self.output_rate.max(1) as f64
    }

    /// Install a track (playing, default key/speed, chosen vocal level) and
    /// rewind to its start.
    fn load(&mut self, sound: Sound) {
        self.total_frames = sound.length().frames;
        self.pitch_semitones = 0.0;
        self.speed = 1.0;
        self.vocal_gain = match &sound {
            Sound::Original(..) => 1.0,
            Sound::Separated(vocal) if vocal.stems.guide().is_some() => self.chosen_guide_gain,
            Sound::Separated(_) => self.chosen_vocal_gain,
        };
        self.track = Some(LoadedTrack {
            sound,
            stretcher: make_stretcher(self.output_rate, self.speed, self.pitch_semitones),
        });
        self.paused = false;
        self.restart_from(0);
    }

    fn unload(&mut self) {
        self.track = None;
        self.total_frames = 0;
        self.paused = true;
        self.restart_from(0);
    }

    /// Reset the stream to `frame` and begin a new epoch. The heavy Rubber Band
    /// pre-fill happens on the producer thread, so control paths
    /// (seek/load/stop) never block the audio for long.
    fn restart_from(&mut self, frame: usize) {
        self.input_pos = frame.min(self.total_frames);
        self.buffering = false;
        self.fifo.clear();
        self.final_sent = false;
        self.final_done = false;
        self.applied_pitch = self.pitch_semitones;
        self.applied_speed = self.speed;
        self.pad_remaining = 0;
        self.skip_output = 0;
        if let Some(track) = self.track.as_mut() {
            let st = &mut track.stretcher;
            st.set_time_ratio(time_ratio_for_speed(self.speed));
            st.set_pitch_scale(pitch_ratio(self.pitch_semitones));
            st.reset();
            self.pad_remaining = st.preferred_start_pad() as usize;
            self.skip_output = st.start_delay() as usize;
            if let Sound::Separated(vocal) = &mut track.sound {
                vocal.restart(self.input_pos);
            }
        }
        self.epoch = self.epoch.wrapping_add(1);
    }

    fn apply_settings(&mut self) {
        let Some(track) = self.track.as_mut() else {
            return;
        };
        if (self.pitch_semitones - self.applied_pitch).abs() > 0.001 {
            track
                .stretcher
                .set_pitch_scale(pitch_ratio(self.pitch_semitones));
            self.applied_pitch = self.pitch_semitones;
        }
        if (self.speed - self.applied_speed).abs() > 0.001 {
            track
                .stretcher
                .set_time_ratio(time_ratio_for_speed(self.speed));
            self.applied_speed = self.speed;
        }
    }

    /// Generate more output into `fifo` by feeding input blocks to the stretcher.
    /// Stops once `target` frames are queued (or playback is finished).
    fn pump_until(&mut self, target: usize, max_iters: usize) {
        for _ in 0..max_iters {
            if self.fifo.len() >= target || self.final_done {
                return;
            }
            if self.retrieve_output() {
                continue;
            }
            if self.final_sent {
                self.final_done = true;
                return;
            }
            if !self.feed_input() {
                return;
            }
        }
    }

    /// Move already-stretched output into `fifo`. Returns false when the
    /// stretcher has nothing to give without more input.
    fn retrieve_output(&mut self) -> bool {
        let Some(track) = self.track.as_mut() else {
            self.final_done = true;
            return false;
        };
        let Some(available) = track.stretcher.available() else {
            // None means all input has been processed and all output read.
            self.final_sent = true;
            return false;
        };
        let n = (available as usize).min(INPUT_BLOCK_MAX);
        if n == 0 {
            return false;
        }
        self.out_l.resize(n, 0.0);
        self.out_r.resize(n, 0.0);
        let got = track
            .stretcher
            .retrieve(&mut [&mut self.out_l[..], &mut self.out_r[..]]) as usize;
        let skipped = self.skip_output.min(got);
        self.skip_output -= skipped;
        self.fifo.extend(
            self.out_l[skipped..got]
                .iter()
                .zip(&self.out_r[skipped..got])
                .map(|(l, r)| [*l, *r]),
        );
        got > 0
    }

    /// Give the stretcher the next input block. Returns false when it has not
    /// been downloaded yet.
    fn feed_input(&mut self) -> bool {
        let Some(track) = self.track.as_mut() else {
            return false;
        };
        let length = track.sound.length();
        self.total_frames = length.frames;
        // The end may turn out earlier than expected.
        self.input_pos = self.input_pos.min(self.total_frames);
        let wanted = if self.buffering {
            (self.output_rate as f32 * REFILL_SECS) as usize
        } else {
            INPUT_BLOCK_MAX
        };
        self.buffering = !length.complete && self.input_pos + wanted > length.arrived;
        if self.buffering {
            return false;
        }
        let block =
            (track.stretcher.samples_required() as usize).clamp(INPUT_BLOCK_MIN, INPUT_BLOCK_MAX);
        // `resize` alone would keep stale samples, so start from silence.
        self.in_l.clear();
        self.in_r.clear();
        self.in_l.resize(block, 0.0);
        self.in_r.resize(block, 0.0);

        // Leading silence compensates the realtime-mode latency.
        let pad = self.pad_remaining.min(block);
        self.pad_remaining -= pad;
        let take = (block - pad).min(self.total_frames.saturating_sub(self.input_pos));
        track.mix_into(
            self.input_pos,
            self.vocal_gain,
            &mut self.in_l[pad..pad + take],
            &mut self.in_r[pad..pad + take],
        );
        self.input_pos += take;

        let at_end =
            length.complete && self.pad_remaining == 0 && self.input_pos >= self.total_frames;
        track
            .stretcher
            .process(&[&self.in_l[..], &self.in_r[..]], at_end);
        self.final_sent = at_end;
        true
    }

    fn take_frames(&mut self, max: usize) -> Vec<StereoFrame> {
        let n = self.fifo.len().min(max);
        self.fifo.drain(..n).collect()
    }
}

#[derive(Clone)]
pub struct EngineHandle {
    state: Arc<Mutex<EngineState>>,
    pub(super) snap: Arc<SnapshotShared>,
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

enum Produced {
    Chunk(AudioChunk),
    /// The stretcher needs more input before it can output anything.
    Starved,
    /// The next part has not been downloaded yet.
    Buffering,
    /// No track, or everything has been sent already.
    Idle,
}

/// Off-real-time worker: owns all Rubber Band stretching and feeds chunks into
/// the bounded channel consumed by the device callback. This keeps the audio
/// callback tiny (copy only) so CPU spikes from other apps cannot starve it.
fn producer_loop(
    state: &Mutex<EngineState>,
    snap: &SnapshotShared,
    stop: &AtomicBool,
    sender: &Mutex<Option<ChunkSender>>,
) {
    let mut pending: Option<AudioChunk> = None;
    let mut finished_epoch: Option<u64> = None;
    while !stop.load(Ordering::Relaxed) {
        // Chunks from before a seek/stop are dropped instead of sent.
        if let Some(chunk) = pending.take()
            && chunk.epoch == snap.current_epoch()
        {
            let tx = sender.lock().unwrap().clone();
            if let Some(Err(TrySendError::Full(chunk))) = tx.map(|tx| tx.try_send(chunk)) {
                pending = Some(chunk);
                thread::sleep(QUEUE_FULL_WAIT);
                continue;
            }
        }

        // Bind first: a guard inside the `match` would stay locked while this
        // thread sleeps and starve every control call.
        let produced = {
            let mut st = state.lock().unwrap();
            let produced = produce_chunk(&mut st, &mut finished_epoch);
            snap.follow_track(&st);
            produced
        };
        match produced {
            Produced::Chunk(chunk) => {
                pending = Some(chunk);
                continue;
            }
            Produced::Starved => thread::sleep(STARVED_WAIT),
            Produced::Idle | Produced::Buffering => thread::sleep(IDLE_WAIT),
        }
    }
}

fn produce_chunk(st: &mut EngineState, finished_epoch: &mut Option<u64>) -> Produced {
    if !st.has_track() {
        return Produced::Idle;
    }
    st.apply_settings();
    st.pump_until(AUDIO_CHUNK_FRAMES, PUMP_ITERS);
    let epoch = st.epoch;
    let frames = st.take_frames(AUDIO_CHUNK_FRAMES);
    if !frames.is_empty() {
        return Produced::Chunk(AudioChunk {
            epoch,
            frames,
            last: false,
        });
    }
    if st.buffering {
        return Produced::Buffering;
    }
    if !st.final_done {
        return Produced::Starved;
    }
    if *finished_epoch == Some(epoch) {
        return Produced::Idle;
    }
    *finished_epoch = Some(epoch);
    Produced::Chunk(AudioChunk {
        epoch,
        frames: Vec::new(),
        last: true,
    })
}

impl EngineHandle {
    pub(super) fn new(output_rate: u32, null_output: bool) -> Self {
        let engine_state = EngineState::new(output_rate, null_output);
        let snap = Arc::new(SnapshotShared::from_state(&engine_state));
        let state = Arc::new(Mutex::new(engine_state));
        let stop = Arc::new(AtomicBool::new(false));
        let sender: Arc<Mutex<Option<ChunkSender>>> = Arc::new(Mutex::new(None));
        let handle = {
            let state = state.clone();
            let snap = snap.clone();
            let stop = stop.clone();
            let sender = sender.clone();
            thread::Builder::new()
                .name("rustoke-audio-pump".to_string())
                .spawn(move || producer_loop(&state, &snap, &stop, &sender))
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
    pub(super) fn new_output_receiver(&self) -> Receiver<AudioChunk> {
        let (tx, rx) = mpsc::sync_channel(AUDIO_CHUNK_CAPACITY);
        *self.producer.sender.lock().unwrap() = Some(tx);
        rx
    }

    pub fn snapshot(&self) -> EngineSnapshot {
        self.snap.to_snapshot()
    }

    /// What is sent to the speakers, in mono, at `output_rate`.
    pub fn played(&self) -> &Tape {
        &self.snap.played
    }

    pub fn output_rate(&self) -> u32 {
        self.state.lock().unwrap().output_rate
    }

    /// Load a song (blocking) and start playing it, with its singer at the
    /// chosen level wherever the vocal is separated. The rest of both may still be on its way.
    pub fn load_stems(&self, stems: Arc<Stems>) -> Result<(), String> {
        if stems.rate != self.output_rate() {
            return Err("อัตราสุ่มสัญญาณของไฟล์เสียงไม่ตรงกับอุปกรณ์เสียง".to_string());
        }
        stems.load()?;
        self.restart_stream(|st| st.load(Sound::Separated(VocalTrack::new(stems))));
        Ok(())
    }

    /// Install already-decoded stereo PCM into the engine and start playing it.
    pub fn load_pcm(&self, mix: Vec<StereoFrame>) -> Result<(), String> {
        if mix.is_empty() {
            return Err("ไฟล์เสียงว่างเปล่า".to_string());
        }
        let loudness = measure(&mix, self.output_rate());
        self.restart_stream(|st| st.load(Sound::Original(mix, loudness)));
        Ok(())
    }

    /// Stop playback and drop decoded audio from memory.
    pub fn stop(&self) {
        self.restart_stream(EngineState::unload);
    }

    pub fn seek(&self, secs: f64) {
        self.restart_stream(|st| {
            let frame = (secs.max(0.0) * st.output_rate.max(1) as f64).round() as usize;
            if st.has_track() {
                st.restart_from(frame);
            }
        });
    }

    pub fn play(&self) {
        self.set_paused(|_| false);
    }

    pub fn pause(&self) {
        self.set_paused(|_| true);
    }

    pub fn toggle_play(&self) {
        self.set_paused(|paused| !paused);
    }

    pub fn set_pitch(&self, semitones: f32) {
        self.update(|st| st.pitch_semitones = semitones.clamp(MIN_PITCH, MAX_PITCH));
    }

    pub fn set_speed(&self, speed: f32) {
        self.update(|st| st.speed = speed.clamp(MIN_SPEED, MAX_SPEED));
    }

    /// Set the vocal level of this song and the ones after it. MIDI songs keep one of their own.
    pub fn set_vocal_gain(&self, gain: f32) {
        self.update(|st| {
            st.vocal_gain = gain.clamp(0.0, MAX_GAIN);
            if st.has_guide() {
                st.chosen_guide_gain = st.vocal_gain;
            } else {
                st.chosen_vocal_gain = st.vocal_gain;
            }
        });
    }

    /// Set the vocal level of this song only.
    pub fn set_song_vocal_gain(&self, gain: f32) {
        self.update(|st| st.vocal_gain = gain.clamp(0.0, MAX_GAIN));
    }

    pub fn set_volume(&self, volume: f32) {
        self.update(|st| st.volume = volume.clamp(0.0, MAX_GAIN));
    }

    /// Set the tone of everything that is played.
    pub fn set_equalizer(&self, setting: EqSetting) {
        self.snap.set_equalizer(setting.applied_gains());
    }

    /// Set the level every song is brought to.
    pub fn set_normalize(&self, level: Normalize) {
        self.snap.set_target_lufs(level.target_lufs());
    }

    fn set_paused(&self, next: impl FnOnce(bool) -> bool) {
        self.update(|st| {
            if st.has_track() && !self.snap.is_ended() {
                st.paused = next(st.paused);
            }
        });
    }

    /// Change a setting and publish it to snapshot readers.
    fn update(&self, change: impl FnOnce(&mut EngineState)) {
        let mut st = self.state.lock().unwrap();
        change(&mut st);
        self.snap.store(&st);
    }

    /// Run a change that may restart the stream; when it did, announce the new
    /// epoch and position to the audio callback and snapshot readers.
    fn restart_stream(&self, change: impl FnOnce(&mut EngineState)) {
        let mut st = self.state.lock().unwrap();
        let old_epoch = st.epoch;
        change(&mut st);
        if st.epoch != old_epoch {
            let frame = st.input_pos;
            self.snap.set_ended(false);
            self.snap
                .anchor_position(frame as f64 / st.output_rate.max(1) as f64);
            // Before the epoch, so that the song starts at its level.
            self.snap.store_loudness(st.loudness());
            self.snap.begin_epoch(st.epoch, frame as u64);
            self.snap.store(&st);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_support::sine;
    use super::*;

    #[test]
    fn controls_are_not_blocked_by_the_waiting_producer() {
        let engine = EngineHandle::new(44100, true);
        let started = std::time::Instant::now();
        for i in 0..200 {
            engine.set_volume(i as f32 / 200.0);
            thread::sleep(Duration::from_micros(500));
        }
        // Waiting for even one in ten idle sleeps would add 400 ms.
        let elapsed = started.elapsed();
        assert!(elapsed < Duration::from_millis(500), "took {elapsed:?}");
    }

    #[test]
    fn realtime_stretcher_starts_and_finishes() {
        // A short synthetic stereo track run through the engine state directly.
        let rate = 44100u32;
        let mut st = EngineState::new(rate, true);
        st.load(Sound::Original(sine(rate, 0.5), None));
        assert!((st.duration_secs() - 0.5).abs() < 0.01);

        let mut rendered = 0usize;
        for _ in 0..500 {
            st.pump_until(1024, PUMP_ITERS);
            rendered += st.take_frames(1024).len();
            if st.final_done && st.fifo.is_empty() {
                break;
            }
        }
        assert!(st.final_done, "playback should finish");
        let secs = rendered as f64 / rate as f64;
        assert!(
            (0.35..0.75).contains(&secs),
            "output should be close to half a second, got {secs}"
        );
    }

    /// A track of 0.5 with a vocal of 0.2 for the given regions.
    fn track_with_vocal(regions: std::ops::Range<usize>) -> (LoadedTrack, std::path::PathBuf) {
        let (stems, dir) = crate::sing::stems::test_song(20.0);
        stems.fake(regions, 0.2);
        stems.load().unwrap();
        let track = LoadedTrack {
            sound: Sound::Separated(VocalTrack::new(Arc::new(stems))),
            stretcher: make_stretcher(44100, 1.0, 0.0),
        };
        (track, dir)
    }

    #[test]
    fn the_guide_melody_has_a_level_of_its_own() {
        let mut dirs = Vec::new();
        let mut sound = |guide: bool| {
            let (stems, dir) = crate::sing::stems::test_song(3.0);
            dirs.push(dir);
            if guide {
                stems.set_guide(Some(&vec![[0.2; 2]; 44_100])).unwrap();
            }
            stems.load().unwrap();
            Sound::Separated(VocalTrack::new(Arc::new(stems)))
        };
        let engine = EngineHandle::new(44_100, true);
        let start = |sound| {
            engine.restart_stream(|st| st.load(sound));
            engine.snapshot().vocal_gain
        };
        assert_eq!(start(sound(true)), 1.0, "heard from the start");
        engine.set_vocal_gain(0.4);
        assert_eq!(start(sound(false)), 0.0, "singers stay out");
        engine.set_vocal_gain(0.1);
        assert_eq!(start(sound(true)), 0.4);
        engine.stop();
        for dir in dirs {
            std::fs::remove_dir_all(dir).unwrap();
        }
    }

    fn vocal(track: &mut LoadedTrack) -> &mut VocalTrack {
        let Sound::Separated(vocal) = &mut track.sound else {
            unreachable!()
        };
        vocal
    }

    #[test]
    fn playback_waits_for_the_download_and_then_plays_all_of_it() {
        let dir = std::env::temp_dir().join(format!("rustoke-late-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let rate = 44_100;
        let song = sine(rate, 6.0);
        let stems = Arc::new(Stems::new(&dir, rate));
        stems.expect_secs(8.0);
        let second = rate as usize;
        stems.push(0, &song[..3 * second]).unwrap();
        stems.load().unwrap();
        let mut st = EngineState::new(rate, true);
        st.load(Sound::Separated(VocalTrack::new(stems.clone())));
        let render = |st: &mut EngineState| {
            let mut frames = 0;
            for _ in 0..2000 {
                st.pump_until(1024, PUMP_ITERS);
                frames += st.take_frames(1024).len();
            }
            frames
        };
        let first = render(&mut st);
        assert!(st.buffering && !st.final_done && st.epoch == 1);
        assert!((2 * second..3 * second).contains(&first), "{first}");
        // Not for just a little more.
        stems
            .push(3 * second, &song[3 * second..4 * second])
            .unwrap();
        assert_eq!(render(&mut st), 0);
        stems.push(4 * second, &song[4 * second..]).unwrap();
        stems.finish().unwrap();
        let all = first + render(&mut st);
        assert!(st.final_done && !st.buffering);
        assert_eq!(st.duration_secs(), 6.0);
        assert!((all as f64 / f64::from(rate) - 6.0).abs() < 0.15, "{all}");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_next_song_keeps_the_levels_chosen_on_the_desktop() {
        let (stems, dir) = crate::sing::stems::test_song(20.0);
        let stems = Arc::new(stems);
        let engine = EngineHandle::new(stems.rate, true);
        let levels = || {
            let snap = engine.snapshot();
            (snap.vocal_gain, snap.volume)
        };
        engine.load_stems(stems.clone()).unwrap();
        assert_eq!(levels(), (0.0, 1.0));
        engine.set_vocal_gain(0.4);
        engine.set_volume(0.7);
        // A singer's own change ends with their song.
        engine.set_song_vocal_gain(0.8);
        assert_eq!(levels(), (0.8, 0.7));
        // So does a video with its original sound.
        engine.load_pcm(sine(stems.rate, 0.5)).unwrap();
        assert_eq!(levels(), (1.0, 0.7));
        engine.stop();
        engine.load_stems(stems).unwrap();
        assert_eq!(levels(), (0.4, 0.7));
        engine.stop();
        std::fs::remove_dir_all(dir).unwrap();
    }

    fn render(track: &mut LoadedTrack, start: usize, frames: usize, gain: f32) -> Vec<f32> {
        let mut out = Vec::new();
        for at in (start..start + frames).step_by(1000) {
            let (mut l, mut r) = ([9.0f32; 1000], [9.0f32; 1000]);
            track.mix_into(at, gain, &mut l, &mut r);
            assert_eq!(l, r);
            out.extend(l);
        }
        out
    }

    fn near(value: f32, wanted: f32) -> bool {
        (value - wanted).abs() < 1e-3
    }

    #[test]
    fn a_separated_vocal_follows_its_level_from_the_first_note() {
        let (mut track, dir) = track_with_vocal(0..5);
        vocal(&mut track).restart(0);
        for (gain, wanted) in [(0.0, 0.3), (0.5, 0.4), (1.0, 0.5)] {
            let out = render(&mut track, 0, 3000, gain);
            assert!(out.iter().all(|v| near(*v, wanted)));
        }
        let end = track.sound.length().frames;
        assert_eq!(render(&mut track, end, 1000, 0.0), [0.0; 1000]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_singer_stays_until_the_vocal_is_separated_and_returns_smoothly() {
        let (mut track, dir) = track_with_vocal(1..2);
        let vocal = vocal(&mut track);
        vocal.restart(0);
        let step = vocal.stems.step();
        let out = render(&mut track, 0, 3 * step, 0.0);
        assert!(out[..step].iter().all(|v| near(*v, 0.5)));
        assert!(
            out[step + 20_000..2 * step - 20_000]
                .iter()
                .all(|v| near(*v, 0.3))
        );
        assert!(out[2 * step..].iter().all(|v| near(*v, 0.5)));
        let jump = out.windows(2).map(|w| (w[1] - w[0]).abs());
        assert!(jump.fold(0.0, f32::max) < 1e-3, "no click");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_little_vocal_ahead_does_not_make_the_singer_come_and_go() {
        let (mut track, dir) = track_with_vocal(0..1);
        let vocal = vocal(&mut track);
        let near_end = vocal.stems.step() - 44_100;
        vocal.restart(near_end);
        let out = render(&mut track, near_end, 44_000, 0.0);
        assert!(out.iter().all(|v| near(*v, 0.5)));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_vocal_separated_while_playing_is_used_at_once() {
        let (mut track, dir) = track_with_vocal(0..0);
        vocal(&mut track).restart(0);
        assert!(near(render(&mut track, 0, 1000, 0.0)[999], 0.5));
        vocal(&mut track).stems.fake(0..2, 0.2);
        let out = render(&mut track, 1000, 20_000, 0.0);
        assert!(near(out[0], 0.5) && near(out[19_999], 0.3));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
