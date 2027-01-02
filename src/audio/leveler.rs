//! Turns each song up or down by what normalization asks for, and keeps the peaks of
//! songs that are turned up from clipping.

use std::collections::VecDeque;

use super::StereoFrame;

/// Peaks are held here (-1 dB), which leaves room for the device's own resampling.
const CEILING: f32 = 0.891;
/// The limiter looks this far ahead, so it is turned down before a peak gets out.
/// The sound comes out as much later.
const LOOKAHEAD_SECS: f32 = 0.002;
/// How quickly it lets go after a peak.
const RELEASE_SECS: f32 = 0.1;
/// Speed of a change while a song plays: another level chosen, or more of it measured.
const GLIDE_DB_PER_SEC: f32 = 6.0;
/// Fade between the sound with and without the limiter's delay.
const BLEND_SECS: f32 = 0.01;

fn from_db(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

/// `value` moved towards `target` by at most `step`.
fn approach(value: f32, target: f32, step: f32) -> f32 {
    value + (target - value).clamp(-step, step)
}

pub(super) struct Leveler {
    rate: f32,
    on: bool,
    target_db: f32,
    gain_db: f32,
    /// `gain_db` as a factor.
    gain: f32,
    /// How much of what is heard comes from the limiter.
    blend: f32,
    limiter: Limiter,
}

impl Leveler {
    pub(super) fn new(rate: f64) -> Self {
        let rate = rate as f32;
        Self {
            rate,
            on: false,
            target_db: 0.0,
            gain_db: 0.0,
            gain: 1.0,
            blend: 0.0,
            limiter: Limiter::new(rate),
        }
    }

    /// Glide to `gain_db`, or back to the song as it is for `None`. The sound is
    /// multiplied by `volume` afterwards, and limited so that it still fits then.
    pub(super) fn set(&mut self, gain_db: Option<f32>, volume: f32) {
        self.on = gain_db.is_some();
        self.target_db = gain_db.unwrap_or(0.0);
        self.limiter.ceiling = CEILING / volume;
    }

    /// Another song or another part of it: no glide, and nothing left from before.
    pub(super) fn restart(&mut self, gain_db: Option<f32>) {
        self.on = gain_db.is_some();
        self.target_db = gain_db.unwrap_or(0.0);
        self.gain_db = self.target_db;
        self.gain = from_db(self.gain_db);
        self.blend = if self.on { 1.0 } else { 0.0 };
        self.limiter.clear();
    }

    pub(super) fn process(&mut self, frame: StereoFrame) -> StereoFrame {
        let wanted = self.on || self.gain_db != 0.0;
        if !wanted && self.blend == 0.0 {
            return frame;
        }
        if self.gain_db != self.target_db {
            let step = GLIDE_DB_PER_SEC / self.rate;
            self.gain_db = approach(self.gain_db, self.target_db, step);
            self.gain = from_db(self.gain_db);
        }
        let raised = frame.map(|v| v * self.gain);
        let limited = self.limiter.process(raised);
        let blend = if wanted { 1.0 } else { 0.0 };
        self.blend = approach(self.blend, blend, 1.0 / (BLEND_SECS * self.rate));
        if self.blend == 0.0 {
            self.limiter.clear();
        }
        let mix = |side: usize| raised[side] * (1.0 - self.blend) + limited[side] * self.blend;
        [mix(0), mix(1)]
    }
}

struct Limiter {
    ceiling: f32,
    /// The frames still to come out; the one at `at` is next.
    delay: Vec<StereoFrame>,
    at: usize,
    /// Peaks of the frames in `delay` with their number, without those followed by a
    /// louder one: the first is the loudest.
    peaks: VecDeque<(u64, f32)>,
    frame: u64,
    gain: f32,
    attack: f32,
    release: f32,
}

impl Limiter {
    fn new(rate: f32) -> Self {
        let lookahead = ((rate * LOOKAHEAD_SECS) as usize).max(2);
        // Shares of the way left to go per frame; less than 0.3% is left after the lookahead.
        let share = |frames: f32| 1.0 - (-1.0 / frames).exp();
        Self {
            ceiling: CEILING,
            delay: vec![[0.0; 2]; lookahead],
            at: 0,
            // Never grows in the audio callback.
            peaks: VecDeque::with_capacity(lookahead + 2),
            frame: 0,
            gain: 1.0,
            attack: share(lookahead as f32 / 6.0),
            release: share(rate * RELEASE_SECS),
        }
    }

    fn clear(&mut self) {
        self.delay.fill([0.0; 2]);
        self.peaks.clear();
        self.gain = 1.0;
    }

    /// Takes a frame and returns the one from `LOOKAHEAD_SECS` earlier.
    fn process(&mut self, frame: StereoFrame) -> StereoFrame {
        let out = std::mem::replace(&mut self.delay[self.at], frame);
        self.at = (self.at + 1) % self.delay.len();

        let peak = frame[0].abs().max(frame[1].abs());
        while self.peaks.back().is_some_and(|(_, p)| *p <= peak) {
            self.peaks.pop_back();
        }
        self.peaks.push_back((self.frame, peak));
        // The frame coming out now still counts.
        let oldest = self.frame.saturating_sub(self.delay.len() as u64);
        while self.peaks.front().is_some_and(|(n, _)| *n < oldest) {
            self.peaks.pop_front();
        }
        self.frame += 1;

        let loudest = self.peaks.front().map_or(0.0, |(_, p)| *p);
        let wanted = if loudest > self.ceiling {
            self.ceiling / loudest
        } else {
            1.0
        };
        let share = if wanted < self.gain {
            self.attack
        } else {
            self.release
        };
        self.gain += (wanted - self.gain) * share;
        out.map(|v| v * self.gain)
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_support::sine;
    use super::*;

    const RATE: u32 = 48_000;

    fn leveler(gain_db: Option<f32>, volume: f32) -> Leveler {
        let mut leveler = Leveler::new(f64::from(RATE));
        leveler.set(gain_db, volume);
        leveler.restart(gain_db);
        leveler
    }

    fn run(leveler: &mut Leveler, sound: &[StereoFrame]) -> Vec<f32> {
        sound.iter().map(|f| leveler.process(*f)[0]).collect()
    }

    fn peak(sound: &[f32]) -> f32 {
        sound.iter().fold(0.0, |peak, v| peak.max(v.abs()))
    }

    /// Largest step between two samples.
    fn jump(sound: &[f32]) -> f32 {
        let steps = sound.windows(2).map(|w| (w[1] - w[0]).abs());
        steps.fold(0.0, f32::max)
    }

    #[test]
    fn a_song_is_untouched_while_normalization_is_off() {
        let song = sine(RATE, 0.1);
        let same: Vec<f32> = song.iter().map(|f| f[0]).collect();
        assert_eq!(run(&mut leveler(None, 1.5), &song), same);
    }

    #[test]
    fn a_song_is_turned_up_or_down_from_its_first_note() {
        let song = sine(RATE, 0.5); // Peaks at 0.4.
        for db in [-6.0, 0.0, 6.0] {
            let out = run(&mut leveler(Some(db), 1.0), &song);
            let wanted = 0.4 * from_db(db);
            assert!((peak(&out[..4800]) - wanted).abs() < 0.002, "{db}");
            assert!((peak(&out[4800..]) - wanted).abs() < 0.002, "{db}");
        }
    }

    #[test]
    fn peaks_never_clip_at_any_volume() {
        // Quiet, then suddenly at full scale.
        let mut song: Vec<StereoFrame> = sine(RATE, 0.3);
        song.extend(sine(RATE, 0.5).iter().map(|f| f.map(|v| v * 2.5)));
        for volume in [0.3, 1.0, 1.5] {
            let out = run(&mut leveler(Some(6.0), volume), &song);
            let loudest = peak(&out) * volume;
            assert!(loudest <= CEILING + 0.01, "{volume}: {loudest}");
            let free = from_db(6.0) * volume;
            let loudest = peak(&out[30_000..]) * volume;
            assert!(loudest > free.min(CEILING) - 0.02, "{volume}: {loudest}");
        }
    }

    #[test]
    fn changes_while_playing_glide_without_a_click() {
        let song = sine(RATE, 2.0);
        let smooth = jump(&run(&mut leveler(None, 1.0), &song)) * from_db(6.0);
        let mut leveler = leveler(None, 1.0);
        for db in [Some(6.0), Some(-6.0), None] {
            leveler.set(db, 1.0);
            let out = run(&mut leveler, &song);
            assert!(jump(&out) < smooth * 1.3, "{db:?}: {}", jump(&out));
            let wanted = 0.4 * from_db(db.unwrap_or(0.0));
            let end = peak(&out[RATE as usize * 2 - 1000..]);
            if db != Some(-6.0) {
                assert!((end - wanted).abs() < 0.002, "{db:?}: {end}");
            } else {
                // 12 dB take two seconds.
                assert!((end - wanted).abs() < 0.01, "{db:?}: {end}");
            }
        }
        // Off again, and back to passing everything through.
        let same: Vec<f32> = song.iter().map(|f| f[0]).collect();
        assert_eq!(run(&mut leveler, &song), same);
    }
}
