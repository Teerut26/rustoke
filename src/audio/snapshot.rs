//! Lock-free playback state shared between the audio callback and UI/web readers.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use super::engine::EngineState;
use super::equalizer::{EQ_BANDS_HZ, EqGains};
use super::loudness::Loudness;
use super::tape::Tape;
use super::{MAX_SPEED, MIN_SPEED};

/// Longest time readers may extrapolate past the last audio callback.
const MAX_EXTRAPOLATION_SECS: f64 = 0.15;

pub(super) fn monotonic_secs() -> f64 {
    static ORIGIN: OnceLock<Instant> = OnceLock::new();
    ORIGIN.get_or_init(Instant::now).elapsed().as_secs_f64()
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
    /// The singer is still heard because this part is not separated yet.
    pub vocal_pending: bool,
    /// Waiting for more of the song to be downloaded.
    pub buffering: bool,
    pub volume: f32,
    /// What normalization does to the song, in dB. `None` while it is off or
    /// does not know how loud the song is.
    pub normalized_db: Option<f32>,
    pub device_error: Option<String>,
    pub null_output: bool,
}

/// Lock-free snapshot shared with the UI/web threads so polling state never
/// contends with the real-time audio callback. Floats are stored as raw bits.
#[derive(Default)]
pub(super) struct SnapshotShared {
    has_track: AtomicBool,
    playing: AtomicBool,
    pub(super) paused: AtomicBool,
    ended: AtomicBool,
    position_bits: AtomicU64,
    position_time_bits: AtomicU64,
    epoch: AtomicU64,
    epoch_start_frames: AtomicU64,
    duration_bits: AtomicU64,
    pitch_bits: AtomicU32,
    speed_bits: AtomicU32,
    vocal_bits: AtomicU32,
    vocal_pending: AtomicBool,
    buffering: AtomicBool,
    volume_bits: AtomicU32,
    /// Gain of each equalizer band in dB.
    equalizer_bits: [AtomicU32; EQ_BANDS_HZ.len()],
    /// Loudness that songs are brought to; NaN while normalization is off.
    target_lufs_bits: AtomicU32,
    /// Loudness of the song; NaN while it is not known.
    lufs_bits: AtomicU32,
    lufs_settled: AtomicBool,
    null_output: AtomicBool,
    device_error: Mutex<Option<String>>,
    /// What the audio callback sends to the device.
    pub(super) played: Tape,
}

fn load_f32(bits: &AtomicU32) -> f32 {
    f32::from_bits(bits.load(Ordering::Relaxed))
}

/// A value that may be missing, stored as NaN then.
fn load_known(bits: &AtomicU32) -> Option<f32> {
    Some(load_f32(bits)).filter(|v| !v.is_nan())
}

fn store_known(bits: &AtomicU32, value: Option<f32>) {
    bits.store(value.unwrap_or(f32::NAN).to_bits(), Ordering::Relaxed);
}

fn load_f64(bits: &AtomicU64) -> f64 {
    f64::from_bits(bits.load(Ordering::Relaxed))
}

impl SnapshotShared {
    pub(super) fn from_state(st: &EngineState) -> Self {
        let snap = Self {
            null_output: AtomicBool::new(st.null_output),
            ..Self::default()
        };
        snap.set_target_lufs(None);
        snap.store(st);
        snap.store_loudness(st.loudness());
        snap.anchor_position(0.0);
        snap
    }

    pub(super) fn store(&self, st: &EngineState) {
        let active = st.has_track() && !st.paused && !self.is_ended();
        self.has_track.store(st.has_track(), Ordering::Relaxed);
        self.playing.store(active, Ordering::Relaxed);
        self.paused.store(st.paused, Ordering::Relaxed);
        self.duration_bits
            .store(st.duration_secs().to_bits(), Ordering::Relaxed);
        self.pitch_bits
            .store(st.pitch_semitones.to_bits(), Ordering::Relaxed);
        self.speed_bits.store(st.speed.to_bits(), Ordering::Relaxed);
        self.vocal_bits
            .store(st.vocal_gain.to_bits(), Ordering::Relaxed);
        self.volume_bits
            .store(st.volume.to_bits(), Ordering::Relaxed);
    }

    pub(super) fn set_ended(&self, ended: bool) {
        self.ended.store(ended, Ordering::Relaxed);
    }

    pub(super) fn mark_ended(&self) {
        self.set_ended(true);
        self.playing.store(false, Ordering::Relaxed);
    }

    /// Publish what changes on its own while a track plays.
    pub(super) fn follow_track(&self, st: &EngineState) {
        self.vocal_pending
            .store(st.vocal_pending(), Ordering::Relaxed);
        self.buffering.store(st.buffering, Ordering::Relaxed);
        self.store_loudness(st.loudness());
        self.duration_bits
            .store(st.duration_secs().to_bits(), Ordering::Relaxed);
    }

    pub(super) fn is_ended(&self) -> bool {
        self.ended.load(Ordering::Relaxed)
    }

    pub(super) fn duration_secs(&self) -> f64 {
        load_f64(&self.duration_bits)
    }

    pub(super) fn volume(&self) -> f32 {
        load_f32(&self.volume_bits)
    }

    pub(super) fn speed(&self) -> f32 {
        load_f32(&self.speed_bits).clamp(MIN_SPEED, MAX_SPEED)
    }

    /// Anchor the playback position to `secs` at the current monotonic time.
    pub(super) fn anchor_position(&self, secs: f64) {
        self.anchor_position_at(secs, monotonic_secs());
    }

    pub(super) fn anchor_position_at(&self, secs: f64, time: f64) {
        self.position_time_bits
            .store(time.to_bits(), Ordering::Relaxed);
        self.position_bits.store(secs.to_bits(), Ordering::Release);
    }

    /// Start a new stream epoch; callbacks discard chunks tagged with older epochs.
    pub(super) fn begin_epoch(&self, epoch: u64, start_frames: u64) {
        self.epoch_start_frames
            .store(start_frames, Ordering::Relaxed);
        self.epoch.store(epoch, Ordering::Release);
    }

    pub(super) fn current_epoch(&self) -> u64 {
        self.epoch.load(Ordering::Acquire)
    }

    pub(super) fn epoch_start_frames(&self) -> u64 {
        self.epoch_start_frames.load(Ordering::Acquire)
    }

    pub(super) fn to_snapshot(&self) -> EngineSnapshot {
        let base_position = f64::from_bits(self.position_bits.load(Ordering::Acquire));
        let anchor_time = load_f64(&self.position_time_bits);
        let duration = self.duration_secs().max(0.0);
        let speed = load_f32(&self.speed_bits);
        let playing = self.playing.load(Ordering::Relaxed);
        let paused = self.paused.load(Ordering::Relaxed);
        let ended = self.is_ended();
        // Interpolate between audio callbacks so UI/video see a smooth clock.
        let elapsed = if playing && !paused && !ended {
            (monotonic_secs() - anchor_time).clamp(0.0, MAX_EXTRAPOLATION_SECS)
        } else {
            0.0
        };
        EngineSnapshot {
            has_track: self.has_track.load(Ordering::Relaxed),
            playing,
            paused,
            ended,
            position_secs: (base_position + elapsed * speed as f64).clamp(0.0, duration),
            duration_secs: duration,
            pitch_semitones: load_f32(&self.pitch_bits),
            speed,
            vocal_gain: load_f32(&self.vocal_bits),
            vocal_pending: self.vocal_pending.load(Ordering::Relaxed),
            buffering: self.buffering.load(Ordering::Relaxed),
            volume: load_f32(&self.volume_bits),
            normalized_db: self.target_lufs().and_then(|t| self.song_gain_db(t)),
            device_error: self
                .device_error
                .lock()
                .ok()
                .and_then(|guard| guard.clone()),
            null_output: self.null_output.load(Ordering::Relaxed),
        }
    }

    pub(super) fn set_equalizer(&self, gains: EqGains) {
        for (bits, gain) in self.equalizer_bits.iter().zip(gains) {
            bits.store(gain.to_bits(), Ordering::Relaxed);
        }
    }

    pub(super) fn equalizer(&self) -> EqGains {
        std::array::from_fn(|band| load_f32(&self.equalizer_bits[band]))
    }

    pub(super) fn store_loudness(&self, loudness: Option<Loudness>) {
        self.lufs_settled
            .store(loudness.is_some_and(|l| l.settled), Ordering::Relaxed);
        store_known(&self.lufs_bits, loudness.map(|l| l.lufs));
    }

    pub(super) fn set_target_lufs(&self, target: Option<f32>) {
        store_known(&self.target_lufs_bits, target);
    }

    fn target_lufs(&self) -> Option<f32> {
        load_known(&self.target_lufs_bits)
    }

    fn song_gain_db(&self, target_lufs: f32) -> Option<f32> {
        let loudness = Loudness {
            lufs: load_known(&self.lufs_bits)?,
            settled: self.lufs_settled.load(Ordering::Relaxed),
        };
        Some(loudness.gain_db(target_lufs))
    }

    /// Gain normalization gives the song: `None` while it is off, 0 for a song of
    /// unknown loudness.
    pub(super) fn normalize_gain_db(&self) -> Option<f32> {
        self.target_lufs()
            .map(|target| self.song_gain_db(target).unwrap_or(0.0))
    }

    /// Whether the sound goes nowhere for lack of a device.
    pub(super) fn set_null_output(&self, null: bool) {
        self.null_output.store(null, Ordering::Relaxed);
    }

    pub(super) fn set_device_error(&self, message: Option<String>) {
        if let Ok(mut slot) = self.device_error.lock() {
            *slot = message;
        }
    }
}
