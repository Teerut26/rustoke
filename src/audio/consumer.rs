//! Real-time side of the pipeline: copies pre-rendered chunks to the device.

use std::sync::atomic::Ordering;
use std::sync::mpsc::Receiver;

use super::StereoFrame;
use super::equalizer::Equalizer;
use super::leveler::Leveler;
use super::snapshot::{SnapshotShared, monotonic_secs};
use super::tape::{NOWHERE, TapeSample};

/// A block of already-stretched stereo frames sent from the producer thread to
/// the real-time consumer (device callback or null-audio thread).
pub(super) struct AudioChunk {
    pub(super) epoch: u64,
    pub(super) frames: Vec<StereoFrame>,
    /// Marks the final chunk of the current epoch (all input processed).
    pub(super) last: bool,
}

/// Real-time consumer state: only pulls pre-rendered chunks, applies the equalizer,
/// the normalization and the volume, and publishes the interpolated playback position via atomics. Never touches the
/// engine mutex or Rubber Band.
pub(super) struct AudioConsumer {
    rx: Receiver<AudioChunk>,
    epoch: u64,
    rate: f64,
    pos_frames: f64,
    current: Option<AudioChunk>,
    cur_idx: usize,
    finished: bool,
    /// Here rather than in the engine, so that a change is heard at once and not
    /// after the chunks rendered ahead.
    equalizer: Equalizer,
    leveler: Leveler,
}

impl AudioConsumer {
    pub(super) fn new(rx: Receiver<AudioChunk>, rate: f64) -> Self {
        let rate = rate.max(1.0);
        Self {
            rx,
            epoch: u64::MAX,
            rate,
            pos_frames: 0.0,
            current: None,
            cur_idx: 0,
            finished: false,
            equalizer: Equalizer::new(rate),
            leveler: Leveler::new(rate),
        }
    }

    fn adopt(&mut self, shared: &SnapshotShared, epoch: u64) {
        self.epoch = epoch;
        self.pos_frames = shared.epoch_start_frames() as f64;
        self.current = None;
        self.cur_idx = 0;
        self.finished = false;
        self.equalizer.restart(shared.equalizer());
        self.leveler.restart(shared.normalize_gain_db());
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
        let silent = out.len() / channels - self.play(out, channels, shared);
        // The tape goes on without a song too: its readers count samples to keep
        // time.
        shared.played.write((0..silent).map(|_| TapeSample {
            sound: 0.0,
            position: NOWHERE,
        }));
    }

    /// Fill the start of `out` with the song, and put that on the tape. Returns
    /// the number of frames written.
    fn play(&mut self, out: &mut [f32], channels: usize, shared: &SnapshotShared) -> usize {
        let latest_epoch = shared.current_epoch();
        if latest_epoch != self.epoch {
            self.adopt(shared, latest_epoch);
        }
        let duration = shared.duration_secs().max(0.0);
        if shared.paused.load(Ordering::Relaxed) {
            shared.anchor_position((self.pos_frames / self.rate).clamp(0.0, duration));
            return 0;
        }
        if shared.is_ended() && self.finished && self.current.is_none() {
            return 0;
        }
        self.equalizer.set_gains(shared.equalizer());
        let volume = shared.volume().clamp(0.0, 2.0);
        self.leveler.set(shared.normalize_gain_db(), volume);
        let speed = shared.speed() as f64;
        let start_pos = self.pos_frames;
        let start_time = monotonic_secs();
        let total_frames = duration * self.rate;

        let mut played = 0;
        let mut rest = out;
        while rest.len() >= channels && self.ensure_chunk(shared) {
            let Some(chunk) = &self.current else { break };
            let frames = &chunk.frames[self.cur_idx..];
            let n = frames.len().min(rest.len() / channels);
            let (block, tail) = rest.split_at_mut(n * channels);
            let leveled = frames[..n]
                .iter()
                .map(|f| self.leveler.process(self.equalizer.process(*f)));
            write_frames(block, channels, leveled, volume);
            // Read here: taking a chunk may have moved it to after a seek.
            let first = self.pos_frames;
            shared
                .played
                .write(block.chunks_exact(channels).enumerate().map(|(i, frame)| {
                    let position = (first + i as f64 * speed).min(total_frames);
                    TapeSample {
                        sound: mono(frame),
                        position: (position / self.rate) as f32,
                    }
                }));
            rest = tail;
            played += n;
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
        played
    }
}

fn write_frames(
    out: &mut [f32],
    channels: usize,
    frames: impl Iterator<Item = StereoFrame>,
    volume: f32,
) {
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

/// One frame as written by `write_frames`; further channels are silent.
fn mono(frame: &[f32]) -> f32 {
    match frame {
        [l, r, ..] => (l + r) * 0.5,
        [one] => *one,
        [] => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::super::engine::EngineHandle;
    use super::super::equalizer::{EqPreset, EqSetting};
    use super::super::loudness::Normalize;
    use super::super::test_support::sine;
    use super::*;
    use std::sync::mpsc::{SyncSender, sync_channel};
    use std::time::{Duration, Instant};

    #[test]
    fn producer_consumer_pipeline_plays_and_finishes() {
        let rate = 44100u32;
        let engine = EngineHandle::new(rate, true);
        let rx = engine.new_output_receiver();
        let snap = engine.snap.clone();
        let mut consumer = AudioConsumer::new(rx, rate as f64);
        engine.load_pcm(sine(rate, 1.0 / 3.0)).unwrap();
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

    /// Loudest sample of the middle of `song` as it is sent to the device.
    fn peak_played(song: Vec<StereoFrame>, rate: u32, level: Normalize) -> f32 {
        let engine = EngineHandle::new(rate, true);
        engine.set_normalize(level);
        let rx = engine.new_output_receiver();
        let mut consumer = AudioConsumer::new(rx, f64::from(rate));
        engine.load_pcm(song).unwrap();
        let (mut out, mut peak) = (vec![0.0f32; 512 * 2], 0.0f32);
        let deadline = Instant::now() + Duration::from_secs(20);
        while !engine.snap.is_ended() {
            assert!(Instant::now() < deadline, "playback should finish");
            consumer.fill_f32(&mut out, 2, &engine.snap);
            if (0.5..1.5).contains(&engine.snapshot().position_secs) {
                peak = out.iter().fold(peak, |peak, s| peak.max(s.abs()));
            }
            std::thread::sleep(Duration::from_micros(200));
        }
        peak
    }

    #[test]
    fn loud_and_quiet_songs_are_played_equally_loud() {
        let rate = 44_100;
        let quieter = |factor: f32| -> Vec<StereoFrame> {
            let song = sine(rate, 2.0);
            song.iter().map(|f| f.map(|v| v * factor)).collect()
        };
        let peaks = |level| [1.0, 0.3].map(|f| peak_played(quieter(f), rate, level));
        let [loud, quiet] = peaks(Normalize::Off);
        assert!(loud / quiet > 3.0, "{loud} {quiet}");
        let [loud, quiet] = peaks(Normalize::Normal);
        assert!((loud / quiet - 1.0).abs() < 0.05, "{loud} {quiet}");
        let [lower, _] = peaks(Normalize::Quiet);
        assert!((loud / lower - 1.78).abs() < 0.1, "5 dB: {loud} {lower}");
    }

    #[test]
    fn frames_are_written_for_any_channel_count() {
        let frames = [[0.5, -0.25], [1.0, 1.0]];
        let mut mono = [0.0; 2];
        write_frames(&mut mono, 1, frames.into_iter(), 1.0);
        assert_eq!(mono, [0.125, 1.0]);
        let mut surround = [0.0; 8];
        write_frames(&mut surround, 4, frames.into_iter(), 2.0);
        assert_eq!(surround, [1.0, -0.5, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0]);
    }

    const RATE: u32 = 8000;

    /// A consumer fed by hand, with a one second song loaded.
    fn fed_by_hand() -> (EngineHandle, SyncSender<AudioChunk>, AudioConsumer) {
        let engine = EngineHandle::new(RATE, true);
        engine.load_pcm(sine(RATE, 1.0)).unwrap();
        let (tx, rx) = sync_channel(8);
        (engine, tx, AudioConsumer::new(rx, f64::from(RATE)))
    }

    fn chunk(engine: &EngineHandle, frames: usize, last: bool) -> AudioChunk {
        AudioChunk {
            epoch: engine.snap.current_epoch(),
            frames: vec![[0.5, 0.25]; frames],
            last,
        }
    }

    /// Fill one buffer and return what it put on the tape.
    fn fill(engine: &EngineHandle, consumer: &mut AudioConsumer, frames: usize) -> Vec<TapeSample> {
        let mut reader = engine.played().reader();
        let mut out = vec![0.0; frames * 2];
        consumer.fill_f32(&mut out, 2, &engine.snap);
        let mut taped = Vec::new();
        assert!(engine.played().read(&mut reader, &mut taped));
        assert_eq!(taped.len(), frames);
        for (sample, frame) in taped.iter().zip(out.as_chunks::<2>().0) {
            assert_eq!(sample.sound, (frame[0] + frame[1]) / 2.0);
        }
        taped
    }

    fn assert_plays_from(taped: &[TapeSample], start: usize) {
        for (i, sample) in taped.iter().enumerate() {
            assert!((sample.position - (start + i) as f32 / RATE as f32).abs() < 1e-5);
            assert_eq!(sample.sound, 0.375);
        }
    }

    fn assert_nowhere(taped: &[TapeSample]) {
        assert!(taped.iter().all(|s| s.position.is_nan() && s.sound == 0.0));
    }

    #[test]
    fn the_tape_has_every_frame_with_its_position() {
        let (engine, tx, mut consumer) = fed_by_hand();
        assert_nowhere(&fill(&engine, &mut consumer, 64));
        tx.send(chunk(&engine, 60, false)).unwrap();
        tx.send(chunk(&engine, 60, false)).unwrap();
        assert_plays_from(&fill(&engine, &mut consumer, 100), 0);

        engine.pause();
        assert_nowhere(&fill(&engine, &mut consumer, 100));
        engine.play();

        // The song runs dry in the middle of the buffer.
        let taped = fill(&engine, &mut consumer, 50);
        assert_plays_from(&taped[..20], 100);
        assert_nowhere(&taped[20..]);

        // What was rendered before a seek is not played.
        tx.send(chunk(&engine, 60, false)).unwrap();
        engine.seek(0.5);
        tx.send(chunk(&engine, 40, true)).unwrap();
        let taped = fill(&engine, &mut consumer, 50);
        assert_plays_from(&taped[..40], 4000);
        assert_nowhere(&taped[40..]);
        assert!(engine.snap.is_ended());
        assert_nowhere(&fill(&engine, &mut consumer, 50));
    }

    #[test]
    fn positions_on_the_tape_follow_the_speed() {
        let (engine, tx, mut consumer) = fed_by_hand();
        engine.set_speed(1.5);
        tx.send(chunk(&engine, 10, false)).unwrap();
        let taped = fill(&engine, &mut consumer, 10);
        assert!((taped[9].position - 13.5 / RATE as f32).abs() < 1e-5);
    }

    #[test]
    fn the_song_is_equalized_on_its_way_to_the_device_and_the_tape() {
        let (engine, tx, mut consumer) = fed_by_hand();
        let gains = [6.0, 0.0, 0.0, 0.0, -9.0, 3.0, 0.0, 0.0, 0.0, 0.0];
        let song = sine(RATE, 0.1);
        let send = |engine: &EngineHandle| {
            tx.send(AudioChunk {
                frames: song.clone(),
                ..chunk(engine, 0, false)
            })
            .unwrap();
        };
        let mut expected = Equalizer::new(f64::from(RATE));
        expected.restart(gains);
        let expected: Vec<f32> = song.iter().map(|f| mono(&expected.process(*f))).collect();

        engine.set_equalizer(EqSetting {
            on: true,
            preset: EqPreset::Custom,
            custom: gains,
        });
        send(&engine);
        // `fill` checks that the tape has what went out.
        let sounds = |taped: Vec<TapeSample>| taped.iter().map(|s| s.sound).collect::<Vec<_>>();
        assert_eq!(sounds(fill(&engine, &mut consumer, song.len())), expected);

        // Nothing from before a seek rings on after it.
        engine.seek(0.5);
        send(&engine);
        assert_eq!(sounds(fill(&engine, &mut consumer, song.len())), expected);

        // Turned off while the song plays, it is soon as if it was never there.
        engine.set_equalizer(EqSetting::default());
        for _ in 0..6 {
            send(&engine);
            fill(&engine, &mut consumer, song.len());
        }
        send(&engine);
        let plain: Vec<f32> = song.iter().map(|f| f[0]).collect();
        assert_eq!(sounds(fill(&engine, &mut consumer, song.len())), plain);
    }
}
