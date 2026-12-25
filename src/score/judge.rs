//! Compares the singer with the original vocal, a few seconds at a time.

use super::echo::{self, Frames, Spectrum};
use super::pitch::{PitchFinder, distance};
use super::resample::Resampler;
use super::{BINS, FRAME, HOP, Outcome, RATE};
use crate::audio::TapeSample;

/// The clocks of speakers and microphone stay together well enough for this long.
const BLOCK: usize = 10 * RATE;
/// Shorter leftovers at the end of a song are not worth a look.
const SHORTEST: usize = 3 * RATE;
/// Silence put before the microphone's sound, as the two tapes start at slightly
/// different moments and it may be the one that is ahead.
const HEAD_START: usize = RATE / 5;
/// The song reaches the microphone no later than this, `HEAD_START` included.
const LATEST: usize = RATE;
/// Delay assumed as long as the song cannot be heard: buffers of the devices.
const USUAL_DELAY: usize = HEAD_START + RATE / 10;

/// Quietest original singing, and how far below its loudest it may be.
const QUIET: f32 = 1e-5;
const RANGE: f32 = 0.0025;
const ORIGINAL_CLARITY: f32 = 0.45;
/// Quietest singing at the microphone.
const MIC_QUIET: f32 = 1e-8;
const SINGER_CLARITY: f32 = 0.35;
/// What `cancel` leaves of the song: taken off each frequency, and how much
/// louder than that the voice has to be.
const LEFTOVER: f32 = 0.03;
const ABOVE_ECHO: f32 = 0.06;

/// Singing this many frames (0.13 s) early or late is fine.
const LOOSE: usize = 6;
/// Up to `TRUE_NOTE` semitones away a note is right, from `WRONG_NOTE` on wrong.
const TRUE_NOTE: f32 = 0.7;
const WRONG_NOTE: f32 = 2.2;
/// Share of the points for singing when the original does; the rest is for notes.
const TIMING_SHARE: f32 = 0.3;
/// Lifts the scores in the middle, as nobody follows the original exactly.
const KINDNESS: f32 = 0.8;

/// Less original singing than this says nothing about the singer.
const LEAST_SECS: usize = 10;
/// Below this share of the song's singing, nobody really sang.
const HARDLY_ANY: f32 = 0.08;

#[derive(Clone, Copy, Debug, Default)]
struct Tally {
    /// Frames in which the original sings.
    asked: usize,
    sung: usize,
    /// Of the frames asked for, how many had the right note; close ones in part.
    right: f32,
}

impl Tally {
    fn outcome(&self) -> Option<Outcome> {
        if self.asked * HOP < LEAST_SECS * RATE {
            return None;
        }
        let share = |n: f32| n / self.asked as f32;
        let timing = share(self.sung as f32);
        if timing < HARDLY_ANY {
            return Some(Outcome::NotHeard);
        }
        let raw = TIMING_SHARE * timing + (1.0 - TIMING_SHARE) * share(self.right);
        let points = (100.0 * raw.powf(KINDNESS)).round().clamp(0.0, 100.0);
        Some(Outcome::Points(points as u8))
    }
}

pub struct Judge {
    rates: (u32, u32),
    heard: (Resampler, Vec<f32>),
    played: (Resampler, Vec<f32>),
    vocal: (Resampler, Vec<f32>),
    /// For each sample of `vocal`, how many semitones above it the singer should
    /// be, as the song may be played in another key; NaN where it is not known.
    shifts: Vec<f32>,
    /// Samples given to `play` until the next one of `shifts`.
    until_shift: f64,
    frames: Frames,
    pitch: PitchFinder,
    delay: usize,
    /// Power of the loudest original singing so far.
    loudest: f32,
    tally: Tally,
}

impl Judge {
    /// For a microphone and a song with these sample rates.
    pub fn new(mic_rate: u32, song_rate: u32) -> Self {
        let empty = |rate| (Resampler::new(rate), Vec::new());
        let mut judge = Self {
            rates: (mic_rate, song_rate),
            heard: empty(mic_rate),
            played: empty(song_rate),
            vocal: empty(song_rate),
            shifts: Vec::new(),
            until_shift: 0.0,
            frames: Frames::new(),
            pitch: PitchFinder::new(),
            delay: USUAL_DELAY,
            loudest: 0.0,
            tally: Tally::default(),
        };
        judge.lose_track();
        judge
    }

    /// Next sound of the microphone.
    pub fn hear(&mut self, sound: impl Iterator<Item = f32>) {
        let (resampler, out) = &mut self.heard;
        resampler.push(sound, out);
    }

    /// Next sound of the speakers, with the original vocal of the same moments
    /// (none where it is not known) and how many semitones higher it is played.
    pub fn play(&mut self, played: &[TapeSample], vocal: &[Option<f32>], shift: f32) {
        let (resampler, out) = &mut self.played;
        resampler.push(played.iter().map(|s| s.sound), out);
        let (resampler, out) = &mut self.vocal;
        resampler.push(vocal.iter().map(|v| v.unwrap_or(0.0)), out);
        for v in vocal {
            while self.until_shift < 1.0 {
                self.shifts.push(if v.is_some() { shift } else { f32::NAN });
                self.until_shift += f64::from(self.rates.1) / RATE as f64;
            }
            self.until_shift -= 1.0;
        }
    }

    /// The two sounds no longer belong together: begin to match them anew.
    pub fn lose_track(&mut self) {
        let empty = |rate| (Resampler::new(rate), Vec::new());
        self.heard = empty(self.rates.0);
        self.heard.1.resize(HEAD_START, 0.0);
        self.played = empty(self.rates.1);
        self.vocal = empty(self.rates.1);
        self.shifts.clear();
        self.until_shift = 0.0;
    }

    /// Forget the points so far.
    pub fn start_over(&mut self) {
        self.tally = Tally::default();
        self.shifts.fill(f32::NAN);
    }

    /// Go through what has come in, as far as it is enough.
    pub fn count_full_blocks(&mut self) {
        while self.known() >= BLOCK + FRAME && self.heard.1.len() >= BLOCK + LATEST + FRAME {
            self.count(BLOCK);
        }
    }

    /// The song is over: count the rest too. None if there was not enough
    /// singing in it to compare with.
    pub fn finish(&mut self) -> Option<Outcome> {
        self.count_full_blocks();
        let rest = self.known().min(self.heard.1.len());
        if rest >= SHORTEST {
            self.count(rest);
        }
        self.tally.outcome()
    }

    /// Samples of the song that are complete.
    fn known(&self) -> usize {
        let vocal = self.vocal.1.len().min(self.shifts.len());
        vocal.min(self.played.1.len())
    }

    /// Compare the next `length` samples, then drop them.
    fn count(&mut self, length: usize) {
        if self.shifts[..length].iter().any(|s| s.is_finite()) {
            self.compare(length);
        }
        self.played.1.drain(..length);
        self.vocal.1.drain(..length);
        self.shifts.drain(..length);
        let heard = &mut self.heard.1;
        heard.drain(..length.min(heard.len()));
    }

    fn compare(&mut self, length: usize) {
        let count = length / HOP;
        let wanted = self.original_notes(length, count);
        if wanted.iter().all(Option::is_none) {
            return;
        }
        let sung = self.sung_notes(length, count);
        for (t, wanted) in wanted.iter().enumerate() {
            let Some(wanted) = wanted else { continue };
            let near = &sung[t.saturating_sub(LOOSE)..(t + LOOSE + 1).min(count)];
            self.tally.asked += 1;
            let off = near
                .iter()
                .flatten()
                .map(|note| distance(*note, *wanted))
                .min_by(f32::total_cmp);
            if let Some(off) = off {
                self.tally.sung += 1;
                self.tally.right += ((WRONG_NOTE - off) / (WRONG_NOTE - TRUE_NOTE)).clamp(0.0, 1.0);
            }
        }
    }

    /// The notes the singer should sing.
    fn original_notes(&mut self, length: usize, count: usize) -> Vec<Option<f32>> {
        let end = (length + FRAME).min(self.vocal.1.len());
        let spectra = self.frames.of(&self.vocal.1[..end], count);
        let powers: Vec<Vec<f32>> = spectra.iter().map(power).collect();
        let loudness: Vec<f32> = powers.iter().map(|p| level(p)).collect();
        self.loudest = loudness.iter().copied().fold(self.loudest, f32::max);
        let quiet = QUIET.max(self.loudest * RANGE);
        let notes = powers.iter().zip(&loudness).enumerate();
        let notes = notes.map(|(t, (power, loudness))| {
            let shift = self.shifts.get(t * HOP + FRAME / 2)?;
            if *loudness < quiet || !shift.is_finite() {
                return None;
            }
            let note = self.pitch.find(power)?;
            (note.clarity >= ORIGINAL_CLARITY).then_some(note.semitones + shift)
        });
        steady(notes.collect())
    }

    /// The notes heard at the same moments, without the song itself.
    fn sung_notes(&mut self, length: usize, count: usize) -> Vec<Option<f32>> {
        let heard = &self.heard.1;
        let end = (length + LATEST).min(heard.len());
        let played = &self.played.1[..(length + FRAME).min(self.played.1.len())];
        let found = echo::find_delay(played, &heard[..end], LATEST);
        self.delay = found.unwrap_or(self.delay);
        let heard = heard.get(self.delay..).unwrap_or_default();
        let heard = &heard[..(length + FRAME).min(heard.len())];

        let played = self.frames.of(played, count);
        let heard = self.frames.of(heard, count);
        let (voice, echo) = echo::cancel(&played, &heard);
        let notes = voice.iter().zip(&echo).map(|(voice, echo)| {
            let mut power = power(voice);
            for (p, e) in power.iter_mut().zip(echo) {
                *p = (*p - LEFTOVER * e).max(0.0);
            }
            let loudness = level(&power);
            if loudness < MIC_QUIET || loudness < ABOVE_ECHO * level(echo) {
                return None;
            }
            let note = self.pitch.find(&power)?;
            (note.clarity >= SINGER_CLARITY).then_some(note.semitones)
        });
        steady(notes.collect())
    }
}

fn power(spectrum: &Spectrum) -> Vec<f32> {
    spectrum.iter().map(|c| c.norm_sqr()).collect()
}

/// Mean square of a frame with this power, in the range of a voice.
fn level(power: &[f32]) -> f32 {
    let lowest = 100 * FRAME / RATE;
    // The window lets 3/8 of the power through.
    let scale = 2.0 / (FRAME * FRAME) as f32 / 0.375;
    power[lowest..BINS].iter().sum::<f32>() * scale
}

/// Drop notes that do not hold for at least three frames: clicks and noise.
fn steady(notes: Vec<Option<f32>>) -> Vec<Option<f32>> {
    let holds = |a: usize| {
        let three = notes.get(a..a + 3)?;
        let [a, b, c] = [three[0]?, three[1]?, three[2]?];
        (distance(a, b) < 1.0 && distance(b, c) < 1.0).then_some(())
    };
    (0..notes.len())
        .map(|t| {
            let held = (t.saturating_sub(2)..=t).any(|a| holds(a).is_some());
            notes[t].filter(|_| held)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    const SONG_RATE: u32 = 44_100;
    const SECS: usize = 34;

    /// Deterministic noise from -1 to 1.
    struct Noise(u32);

    impl Noise {
        fn next(&mut self) -> f32 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 17;
            self.0 ^= self.0 << 5;
            self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
        }
    }

    /// A note every half second, with a rest after every eighth.
    fn melody(secs: f32) -> Option<f32> {
        const NOTES: [f32; 8] = [-9.0, -7.0, -5.0, -2.0, -5.0, 0.0, -2.0, -7.0];
        let beat = (secs * 2.0) as usize;
        let bar = beat / 8;
        (beat % 8 != 7).then(|| NOTES[(beat + bar * 3) % 8])
    }

    /// Somebody singing `note(secs)`; `color` sets the strength of the overtones.
    fn sing(rate: u32, color: f32, note: impl Fn(f32) -> Option<f32>) -> Vec<f32> {
        let (mut phase, mut loud) = (0.0f32, 0.0f32);
        (0..rate as usize * SECS)
            .map(|i| {
                let t = i as f32 / rate as f32;
                let now = note(t);
                loud += (f32::from(now.is_some()) - loud) * 0.002;
                let vibrato = 0.2 * (2.0 * PI * 5.5 * t).sin();
                let hz = 440.0 * 2f32.powf((now.unwrap_or(0.0) + vibrato) / 12.0);
                phase = (phase + hz / rate as f32).fract();
                let wave: f32 = (1..9)
                    .map(|h| (2.0 * PI * phase * h as f32 + color * h as f32).sin())
                    .zip(1..)
                    .map(|(v, h)| v / (h as f32).powf(color))
                    .sum();
                wave * loud * 0.15
            })
            .collect()
    }

    /// Chords, a bass and drums.
    fn band() -> Vec<f32> {
        let mut noise = Noise(7);
        (0..SONG_RATE as usize * SECS)
            .map(|i| {
                let t = i as f32 / SONG_RATE as f32;
                let root = [-21.0, -14.0, -12.0, -16.0][(t / 2.0) as usize % 4];
                let chord: f32 = [0.0, 4.0, 7.0, 12.0, -12.0]
                    .iter()
                    .flat_map(|n| (1..6).map(move |h| (n, h as f32)))
                    .map(|(n, h)| {
                        let hz = 440.0 * 2f32.powf((root + n) / 12.0) * h;
                        (2.0 * PI * hz * t + h * n).sin() / h
                    })
                    .sum();
                let hit = (-(t % 0.5) * 25.0).exp();
                chord * 0.05 + noise.next() * hit * 0.3
            })
            .collect()
    }

    /// `sound` through a small speaker and a room, as a microphone gets it.
    fn room(sound: &[f32], delay: usize) -> Vec<f32> {
        // A speaker that distorts a little.
        let sound: Vec<f32> = sound.iter().map(|v| (v * 1.2).tanh() / 1.2).collect();
        let mut noise = Noise(99);
        let length = SONG_RATE as usize / 8;
        let echoes: Vec<(usize, f32)> = (0..60)
            .map(|_| {
                let at = ((noise.next() + 1.0) / 2.0 * length as f32) as usize;
                let fade = (-5.0 * at as f32 / length as f32).exp();
                (at, noise.next() * 0.35 * fade)
            })
            .chain([(0, 0.8)])
            .collect();
        (0..sound.len())
            .map(|i| {
                echoes
                    .iter()
                    .filter_map(|(at, gain)| {
                        let v = sound.get(i.checked_sub(at + delay)?)?;
                        Some(v * gain)
                    })
                    .sum()
            })
            .collect()
    }

    struct Scene {
        /// How loud the song reaches the microphone.
        speakers: f32,
        voice: Option<Vec<f32>>,
        /// The original singer is heard from the speakers.
        guide: bool,
        shift: f32,
    }

    fn judge(scene: Scene) -> Option<Outcome> {
        let original = sing(SONG_RATE, 1.0, |t| melody(t).map(|n| n - scene.shift));
        let mut song = band();
        if scene.guide {
            song.iter_mut().zip(&original).for_each(|(s, v)| *s += v);
        }
        let mut noise = Noise(3);
        let delay = SONG_RATE as usize * 13 / 100;
        let mut mic = room(&song, delay);
        for (i, v) in mic.iter_mut().enumerate() {
            let voice = scene.voice.as_ref();
            let voice = voice.and_then(|voice| voice.get(i.checked_sub(delay)?));
            *v = *v * scene.speakers + voice.unwrap_or(&0.0) + noise.next() * 0.001;
        }
        let mut judge = Judge::new(SONG_RATE, SONG_RATE);
        let size = 2205;
        for (i, part) in song.chunks(size).enumerate() {
            let from = i * size;
            judge.hear(mic[from..from + part.len()].iter().copied());
            let played: Vec<TapeSample> = part
                .iter()
                .map(|v| TapeSample {
                    sound: *v,
                    position: 0.0,
                })
                .collect();
            let vocal = original[from..from + part.len()].iter().map(|v| Some(*v));
            judge.play(&played, &vocal.collect::<Vec<_>>(), scene.shift);
            judge.count_full_blocks();
        }
        let outcome = judge.finish();
        println!("{outcome:?} {:?} delay {}", judge.tally, judge.delay);
        outcome
    }

    fn points(scene: Scene) -> u8 {
        match judge(scene) {
            Some(Outcome::Points(points)) => points,
            other => panic!("{other:?}"),
        }
    }

    /// A little late and not quite in tune, in a voice of its own.
    fn good_singer(t: f32) -> Option<f32> {
        melody((t - 0.05).max(0.0)).map(|n| n + 0.3 * (t * 1.7).sin())
    }

    fn voice(note: impl Fn(f32) -> Option<f32>) -> Option<Vec<f32>> {
        Some(sing(SONG_RATE, 1.6, note))
    }

    #[test]
    fn good_singing_scores_high_and_wrong_notes_low() {
        // Louder than that, the singer is drowned out.
        for speakers in [0.0, 1.0, 3.0] {
            let scene = |voice| Scene {
                speakers,
                voice,
                guide: false,
                shift: 0.0,
            };
            let good = points(scene(voice(good_singer)));
            // An octave lower, like a man singing a woman's song.
            let low = points(scene(voice(|t| good_singer(t).map(|n| n - 12.0))));
            let half = points(scene(voice(|t| good_singer(t).filter(|_| t % 16.0 < 8.0))));
            let flat = points(scene(voice(|t| melody(t).map(|_| -10.5))));
            println!("speakers {speakers}: good {good} low {low} half {half} flat {flat}");
            assert!(good >= 85, "{good}");
            assert!(low >= 80, "{low}");
            assert!((30..75).contains(&half), "{half}");
            assert!(flat + 15 < good, "{flat} {good}");
        }
    }

    #[test]
    fn the_song_from_the_speakers_is_not_taken_for_a_singer() {
        for guide in [false, true] {
            for speakers in [0.0, 1.0, 6.0] {
                let outcome = judge(Scene {
                    speakers,
                    voice: None,
                    guide,
                    shift: 0.0,
                });
                assert_eq!(outcome, Some(Outcome::NotHeard), "{guide} {speakers}");
            }
        }
    }

    #[test]
    fn follows_the_key_and_ignores_the_guide() {
        let good = points(Scene {
            speakers: 0.5,
            voice: voice(good_singer),
            guide: true,
            shift: 3.0,
        });
        assert!(good >= 80, "{good}");
        let old_key = points(Scene {
            speakers: 0.5,
            voice: voice(|t| good_singer(t).map(|n| n - 3.0)),
            guide: true,
            shift: 3.0,
        });
        assert!(old_key + 20 < good, "{old_key} {good}");
    }

    #[test]
    fn too_little_singing_gives_no_score() {
        let mut judge = Judge::new(48_000, 48_000);
        assert_eq!(judge.finish(), None);
        judge.hear((0..48_000 * 5).map(|_| 0.0));
        let silence = TapeSample {
            sound: 0.0,
            position: f32::NAN,
        };
        judge.play(&vec![silence; 48_000 * 5], &vec![None; 48_000 * 5], 0.0);
        assert_eq!(judge.finish(), None);
    }
}
