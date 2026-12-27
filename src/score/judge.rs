//! Compares the singer with the original vocal, a few seconds at a time.

use super::echo::{self, Frames, Spectrum};
use super::pitch::{PitchFinder, distance};
use super::resample::Resampler;
use super::{BINS, FRAME, HOP, Outcome, RATE, Singing};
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
/// What `cancel` leaves of the song is measured for each frequency, as a share of
/// what it took out. A voice is only in some frequencies at a time, so this
/// quantile of all moments is the song's alone; its peaks are `PEAKS` times that.
const SONG_ALONE: f32 = 0.4;
const PEAKS: f32 = 8.0;
const LEFTOVER: [f32; 2] = [0.0003, 0.1];
/// The voice has to be this loud compared to what is left of the song.
const ABOVE_LEFTOVER: f32 = 0.5;
/// Mean square of an ordinary voice at the microphone (-40 dBFS). Where the song
/// leaves more than that, nobody could be heard.
const USUAL_VOICE: f32 = 1e-4;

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
/// The song is to blame if it covered this share of the singing that was missed.
const MOSTLY: f32 = 0.5;
/// What is said about the last seconds needs this many frames (1 s) of original
/// singing, and this share of them sung.
const LEAST_NEWS: usize = RATE / HOP;
const SINGING: f32 = 0.2;

#[derive(Clone, Copy, Debug, Default)]
struct Tally {
    /// Frames in which the original sings.
    asked: usize,
    sung: usize,
    /// Not heard, and the song was too loud to hear an ordinary voice.
    covered: usize,
    /// Of the frames asked for, how many had the right note; close ones in part.
    right: f32,
}

impl Tally {
    fn outcome(&self) -> Outcome {
        if self.asked * HOP < LEAST_SECS * RATE {
            return Outcome::TooLittle;
        }
        let share = |n: f32| n / self.asked as f32;
        let timing = share(self.sung as f32);
        if timing < HARDLY_ANY {
            return if self.is_covered() {
                Outcome::Drowned
            } else {
                Outcome::NotHeard
            };
        }
        let raw = TIMING_SHARE * timing + (1.0 - TIMING_SHARE) * share(self.right);
        let points = (100.0 * raw.powf(KINDNESS)).round().clamp(0.0, 100.0);
        Outcome::Points(points as u8)
    }

    fn is_covered(&self) -> bool {
        self.covered as f32 >= MOSTLY * (self.asked - self.sung) as f32
    }

    /// The same for a few seconds, while the song goes on.
    fn singing(&self) -> Option<Singing> {
        if self.asked < LEAST_NEWS {
            return None;
        }
        Some(if self.sung as f32 >= SINGING * self.asked as f32 {
            Singing::Heard
        } else if self.is_covered() {
            Singing::Drowned
        } else {
            Singing::Missing
        })
    }

    fn add(&mut self, other: Self) {
        self.asked += other.asked;
        self.sung += other.sung;
        self.covered += other.covered;
        self.right += other.right;
    }
}

/// What the microphone heard in one frame, apart from the song.
#[derive(Clone, Copy, Debug, Default)]
struct Moment {
    note: Option<f32>,
    /// The song was too loud to hear an ordinary voice.
    covered: bool,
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
    singing: Option<Singing>,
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
            singing: None,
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
        self.singing = None;
        self.shifts.fill(f32::NAN);
    }

    /// Whether the singer was heard in the last seconds that were counted. None
    /// before that, and where the original does not sing.
    pub fn singing(&self) -> Option<Singing> {
        self.singing
    }

    /// Go through what has come in, as far as it is enough.
    pub fn count_full_blocks(&mut self) {
        while self.known() >= BLOCK + FRAME && self.heard.1.len() >= BLOCK + LATEST + FRAME {
            self.count(BLOCK);
        }
    }

    /// The song is over: count the rest too.
    pub fn finish(&mut self) -> Outcome {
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
        let mut tally = Tally::default();
        if self.shifts[..length].iter().any(|s| s.is_finite()) {
            tally = self.compare(length);
        }
        self.singing = tally.singing();
        self.tally.add(tally);
        self.played.1.drain(..length);
        self.vocal.1.drain(..length);
        self.shifts.drain(..length);
        let heard = &mut self.heard.1;
        heard.drain(..length.min(heard.len()));
    }

    fn compare(&mut self, length: usize) -> Tally {
        let mut tally = Tally::default();
        let count = length / HOP;
        let wanted = self.original_notes(length, count);
        if wanted.iter().all(Option::is_none) {
            return tally;
        }
        let sung = self.sung_notes(length, count);
        for (t, wanted) in wanted.iter().enumerate() {
            let Some(wanted) = wanted else { continue };
            let near = &sung[t.saturating_sub(LOOSE)..(t + LOOSE + 1).min(count)];
            tally.asked += 1;
            let off = near
                .iter()
                .filter_map(|moment| moment.note)
                .map(|note| distance(note, *wanted))
                .min_by(f32::total_cmp);
            if let Some(off) = off {
                tally.sung += 1;
                tally.right += ((WRONG_NOTE - off) / (WRONG_NOTE - TRUE_NOTE)).clamp(0.0, 1.0);
            } else if sung[t].covered {
                tally.covered += 1;
            }
        }
        tally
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
    fn sung_notes(&mut self, length: usize, count: usize) -> Vec<Moment> {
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
        let voice: Vec<Vec<f32>> = voice.iter().map(power).collect();
        let shares = leftover(&voice, &echo);
        let (notes, covered): (Vec<_>, Vec<_>) = voice
            .into_iter()
            .zip(echo)
            .map(|(mut power, mut left)| {
                for ((p, l), share) in power.iter_mut().zip(&mut left).zip(&shares) {
                    *l *= share;
                    *p = (*p - *l).max(0.0);
                }
                let least = ABOVE_LEFTOVER * level(&left);
                let note = Some(level(&power))
                    .filter(|loudness| *loudness >= least.max(MIC_QUIET))
                    .and_then(|_| self.pitch.find(&power))
                    .filter(|note| note.clarity >= SINGER_CLARITY);
                (note.map(|note| note.semitones), least > USUAL_VOICE)
            })
            .unzip();
        let moments = steady(notes).into_iter().zip(covered);
        moments
            .map(|(note, covered)| Moment { note, covered })
            .collect()
    }
}

/// For each frequency, how much of the song that `echo::cancel` took out may still
/// be in `voice`.
fn leftover(voice: &[Vec<f32>], echo: &[Vec<f32>]) -> Vec<f32> {
    let [least, most] = LEFTOVER;
    (0..BINS)
        .map(|k| {
            let moments = voice.iter().zip(echo).filter(|(_, echo)| echo[k] > 0.0);
            let mut shares: Vec<f32> = moments.map(|(voice, echo)| voice[k] / echo[k]).collect();
            if shares.is_empty() {
                return most;
            }
            let at = (shares.len() as f32 * SONG_ALONE) as usize;
            let (_, share, _) = shares.select_nth_unstable_by(at, f32::total_cmp);
            (*share * PEAKS).clamp(least, most)
        })
        .collect()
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

    fn judge(scene: Scene) -> Outcome {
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
            Outcome::Points(points) => points,
            other => panic!("{other:?}"),
        }
    }

    /// Whether the guide melody of real MIDI songs is good enough to sing against.
    #[test]
    #[ignore = "needs a SoundFont and real songs"]
    fn real_songs_score_against_their_guide_melody() {
        use crate::midi::{self, Files, SoundFont};
        let var = |name| std::path::PathBuf::from(std::env::var_os(name).expect(name));
        let mut font = std::fs::File::open(var("RUSTOKE_TEST_SF2")).unwrap();
        let font = std::sync::Arc::new(SoundFont::new(&mut font).unwrap());
        let mut songs: Vec<_> = std::fs::read_dir(var("RUSTOKE_TEST_MIDI"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|kind| kind == "emk"))
            .collect();
        songs.sort();
        let secs = |secs: usize| secs * SONG_RATE as usize;
        for path in songs.into_iter().step_by(5) {
            let song = midi::read(&Files::Emk(path.clone())).unwrap();
            let notes = song.melody_notes();
            let sound = midi::render(&song, &font, SONG_RATE, &|| false).unwrap();
            let Some(melody) = sound.melody else { continue };
            let start = 40;
            let part = secs(start)..secs(start + SECS);
            // Someone else's voice, an octave down: a copy of the melody would be taken for
            // the speakers.
            let sung = |late: f32, shift: f32| {
                sing(SONG_RATE, 1.6, |t| {
                    let t = f64::from(start as f32 + t - late);
                    let note = notes
                        .iter()
                        .rfind(|(from, to, _)| (*from..*to).contains(&t))?;
                    Some(f32::from(note.2) - 69.0 - 12.0 + shift)
                })
            };
            let mono = |sound: &[crate::audio::StereoFrame]| -> Vec<f32> {
                sound.iter().map(|[l, r]| (l + r) / 2.0).collect()
            };
            let (song, guide) = (mono(&sound.mix), mono(&melody));
            // The song from the speakers, and the voice.
            let score = |voice: Vec<f32>| {
                let mut judge = Judge::new(SONG_RATE, SONG_RATE);
                let mut noise = Noise(3);
                for from in part.clone().step_by(2205) {
                    let at = from..(from + 2205).min(part.end);
                    let mic: Vec<f32> = at
                        .clone()
                        .map(|i| {
                            let speakers = song[i - secs(1) / 8] * 0.3;
                            let heard = (i - part.start).checked_sub(secs(1) / 8);
                            let voice = heard.and_then(|i| voice.get(i)).unwrap_or(&0.0);
                            speakers + voice + noise.next() * 0.001
                        })
                        .collect();
                    judge.hear(mic.into_iter());
                    let played: Vec<_> = (song[at.clone()].iter())
                        .map(|v| TapeSample {
                            sound: *v,
                            position: 0.0,
                        })
                        .collect();
                    let vocal: Vec<_> = guide[at].iter().map(|v| Some(*v)).collect();
                    judge.play(&played, &vocal, 0.0);
                    judge.count_full_blocks();
                }
                judge.finish()
            };
            let right = score(sung(0.05, 0.2));
            let wrong = score(sung(0.05, 4.0));
            let silent = score(Vec::new());
            println!("{}: {right:?} {wrong:?} {silent:?}", path.display());
            let (Outcome::Points(right), Outcome::Points(wrong)) = (right, wrong) else {
                panic!("{right:?} {wrong:?}");
            };
            assert!(right >= 75 && wrong + 20 < right, "{right} {wrong}");
            assert!(!matches!(silent, Outcome::Points(_)), "{silent:?}");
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
                // Which of the two depends on how loud it is.
                let nobody = matches!(outcome, Outcome::NotHeard | Outcome::Drowned);
                assert!(nobody, "{guide} {speakers}: {outcome:?}");
            }
        }
    }

    #[test]
    fn a_loud_song_hides_the_singer_only_when_it_is_far_too_loud() {
        let scene = |speakers, guide| Scene {
            speakers,
            voice: voice(good_singer),
            guide,
            shift: 0.0,
        };
        // Some 15 dB louder than the singer, as with a laptop's own speakers.
        let loud = points(scene(6.0, false));
        assert!(loud >= 70, "{loud}");
        assert_eq!(judge(scene(40.0, true)), Outcome::Drowned);
        // Nobody sings, and the song does not get in the way.
        let silent = Scene {
            voice: None,
            ..scene(0.0, false)
        };
        assert_eq!(judge(silent), Outcome::NotHeard);
    }

    #[test]
    fn tells_about_the_last_seconds_while_the_song_goes_on() {
        let tally = |asked, sung, covered| Tally {
            asked,
            sung,
            covered,
            right: 0.0,
        };
        assert_eq!(tally(LEAST_NEWS - 1, 0, 0).singing(), None);
        assert_eq!(tally(100, 60, 40).singing(), Some(Singing::Heard));
        assert_eq!(tally(100, 5, 80).singing(), Some(Singing::Drowned));
        assert_eq!(tally(100, 5, 10).singing(), Some(Singing::Missing));
        let mut judge = Judge::new(48_000, 48_000);
        assert_eq!(judge.singing(), None);
        judge.singing = Some(Singing::Heard);
        judge.start_over();
        assert_eq!(judge.singing(), None);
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
        assert_eq!(judge.finish(), Outcome::TooLittle);
        judge.hear((0..48_000 * 5).map(|_| 0.0));
        let silence = TapeSample {
            sound: 0.0,
            position: f32::NAN,
        };
        judge.play(&vec![silence; 48_000 * 5], &vec![None; 48_000 * 5], 0.0);
        assert_eq!(judge.finish(), Outcome::TooLittle);
    }
}
