//! Real-time side of the pipeline: copies pre-rendered chunks to the device.

use std::sync::atomic::Ordering;
use std::sync::mpsc::Receiver;

use super::StereoFrame;
use super::snapshot::{SnapshotShared, monotonic_secs};

/// A block of already-stretched stereo frames sent from the producer thread to
/// the real-time consumer (device callback or null-audio thread).
pub(super) struct AudioChunk {
    pub(super) epoch: u64,
    pub(super) frames: Vec<StereoFrame>,
    /// Marks the final chunk of the current epoch (all input processed).
    pub(super) last: bool,
}

/// Real-time consumer state: only pulls pre-rendered chunks, scales volume and
/// publishes the interpolated playback position via atomics. Never touches the
/// engine mutex or Rubber Band.
pub(super) struct AudioConsumer {
    rx: Receiver<AudioChunk>,
    epoch: u64,
    rate: f64,
    pos_frames: f64,
    current: Option<AudioChunk>,
    cur_idx: usize,
    finished: bool,
}

impl AudioConsumer {
    pub(super) fn new(rx: Receiver<AudioChunk>, rate: f64) -> Self {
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
        self.pos_frames = shared.epoch_start_frames() as f64;
        self.current = None;
        self.cur_idx = 0;
        self.finished = false;
    }

    /// Make sure `current` holds unread frames. Returns false on underrun or
    /// at the end of the track.
    fn ensure_chunk(&mut self, shared: &SnapshotShared) -> bool {
        loop {
            if let Some(chunk) = &self.current {
                if self.cur_idx < chunk.frames.len() {
                    return true;
                }
                self.finished |= chunk.last;
                self.current = None;
                self.cur_idx = 0;
            }
            if self.finished {
                return false;
            }
            let Ok(chunk) = self.rx.try_recv() else {
                return false;
            };
            let latest = shared.current_epoch();
            if chunk.epoch != latest {
                continue; // Rendered before a seek/stop.
            }
            if latest != self.epoch {
                self.adopt(shared, latest);
            }
            self.current = Some(chunk);
        }
    }

    pub(super) fn fill_f32(&mut self, out: &mut [f32], channels: usize, shared: &SnapshotShared) {
        out.fill(0.0);
        if channels == 0 || out.len() < channels {
            return;
        }
        let latest_epoch = shared.current_epoch();
        if latest_epoch != self.epoch {
            self.adopt(shared, latest_epoch);
        }
        let duration = shared.duration_secs().max(0.0);
        if shared.paused.load(Ordering::Relaxed) {
            shared.anchor_position((self.pos_frames / self.rate).clamp(0.0, duration));
            return;
        }
        if shared.is_ended() && self.finished && self.current.is_none() {
            return;
        }
        let volume = shared.volume().clamp(0.0, 2.0);
        let speed = shared.speed() as f64;
        let start_pos = self.pos_frames;
        let start_time = monotonic_secs();
        let total_frames = duration * self.rate;

        let mut rest = out;
        while rest.len() >= channels && self.ensure_chunk(shared) {
            let Some(chunk) = &self.current else { break };
            let frames = &chunk.frames[self.cur_idx..];
            let n = frames.len().min(rest.len() / channels);
            let (block, tail) = rest.split_at_mut(n * channels);
            write_frames(block, channels, &frames[..n], volume);
            rest = tail;
            self.cur_idx += n;
            self.pos_frames = (self.pos_frames + n as f64 * speed).min(total_frames);
        }

        // A chunk that ended exactly at the end of this buffer may be the last.
        if let Some(chunk) = &self.current
            && self.cur_idx >= chunk.frames.len()
        {
            self.finished |= chunk.last;
            self.current = None;
            self.cur_idx = 0;
        }

        let ended = self.finished && self.current.is_none();
        // While playing, publish an anchor for the start of this buffer; readers
        // interpolate from it using the monotonic clock for smooth updates.
        let anchor = if ended { self.pos_frames } else { start_pos };
        shared.anchor_position_at((anchor / self.rate).clamp(0.0, duration), start_time);
        if ended {
            shared.mark_ended();
        }
    }
}

fn write_frames(out: &mut [f32], channels: usize, frames: &[StereoFrame], volume: f32) {
    for (dst, frame) in out.chunks_exact_mut(channels).zip(frames) {
        let l = (frame[0] * volume).clamp(-1.0, 1.0);
        let r = (frame[1] * volume).clamp(-1.0, 1.0);
        if channels == 1 {
            dst[0] = (l + r) * 0.5;
        } else {
            dst[0] = l;
            dst[1] = r;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::engine::EngineHandle;
    use super::super::test_support::sine;
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn producer_consumer_pipeline_plays_and_finishes() {
        let rate = 44100u32;
        let engine = EngineHandle::new(rate, true);
        let rx = engine.new_output_receiver();
        let snap = engine.snap.clone();
        let mut consumer = AudioConsumer::new(rx, rate as f64);
        engine
            .load_pcm(sine(rate, 1.0 / 3.0), Vec::new(), 1.0)
            .unwrap();
        let mut out = vec![0.0f32; 512 * 2];
        let deadline = Instant::now() + Duration::from_secs(3);
        let mut max_peak = 0.0f32;
        while Instant::now() < deadline && !snap.is_ended() {
            consumer.fill_f32(&mut out, 2, &snap);
            max_peak = out.iter().fold(max_peak, |peak, s| peak.max(s.abs()));
            std::thread::sleep(Duration::from_millis(1));
        }
        assert!(
            max_peak > 0.05,
            "consumer should receive non-silent audio chunks"
        );
        assert!(snap.is_ended(), "pipeline should finish");

        // Seeking back to the middle must restart playback from there.
        engine.seek(0.15);
        assert!(!snap.is_ended());
        assert!((engine.snapshot().position_secs - 0.15).abs() < 0.05);
    }

    #[test]
    fn frames_are_written_for_any_channel_count() {
        let frames = [[0.5, -0.25], [1.0, 1.0]];
        let mut mono = [0.0; 2];
        write_frames(&mut mono, 1, &frames, 1.0);
        assert_eq!(mono, [0.125, 1.0]);
        let mut surround = [0.0; 8];
        write_frames(&mut surround, 4, &frames, 2.0);
        assert_eq!(surround, [1.0, -0.5, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0]);
    }
}
