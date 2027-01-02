//! Writes down what is sung, phrase by phrase: singers breathe between them, so the vocal is
//! cut where it is quiet. That is heard better than parts of a fixed length, and each phrase
//! makes a line that starts when it is sung.

use tinyasr::{DEFAULT_BEAM, SAMPLE_RATE, Transcription};

use super::{Ear, Letter, align, hints, resampled};
use crate::model::{LyricLine, LyricWord, char_ms};

/// The vocal is listened to this much at a time.
pub const WINDOW_SECS: f64 = 20.0;
/// Of the vocal before it, to know how loud the singer is.
pub const LEAD_SECS: f64 = 3.0;

/// Loudness is measured in steps of this many samples: 20 ms.
const STEP: usize = SAMPLE_RATE as usize / 50;
const STEPS_PER_SEC: f64 = 50.0;
/// Quiet is this much below the loudest within `AROUND` steps, or below `SILENCE`.
const DROP_DB: f32 = 22.0;
const AROUND: usize = 150;
const SILENCE_DB: f32 = -48.0;
/// Steps of quiet that end a phrase.
const PAUSE: usize = 15;
/// Shorter sounds are not words.
const SHORTEST: usize = 12;
/// Longer phrases are cut at their quietest place.
const LONGEST: usize = 600;
/// Heard around a phrase too.
const EDGE: usize = 10;
/// The recognizer wants some silence around what is said.
const SILENCE: usize = SAMPLE_RATE as usize / 2;
/// Lines may be off by this much before they are timed.
const HINT_SECS: f64 = 60.0;

/// A line shorter than this goes on after a pause.
const SHORT_LINE_MS: i64 = 700;
/// A pause this long starts a new line.
const LINE_PAUSE_SECS: f64 = 0.3;
/// The same in English, where the recognizer also tells sentences apart.
const WORD_PAUSE_SECS: f64 = 0.8;
/// A pause this long always does.
const LONG_PAUSE_SECS: f64 = 1.5;
/// Time to sing the longest line at the usual speed: a longer one is broken between words.
const LINE_MS: i64 = 4500;

#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    pub text: String,
    /// From the start of the song.
    pub start: f64,
    pub end: f64,
}

/// What was sung in one breath.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Phrase {
    pub words: Vec<Word>,
}

impl Phrase {
    pub fn start(&self) -> f64 {
        self.words.first().map_or(0.0, |word| word.start)
    }

    pub fn letters(&self) -> impl Iterator<Item = Letter> {
        let words = self.words.iter();
        words.flat_map(|word| align::spread(&word.text, word.start, word.end))
    }
}

/// Where there is singing in `sound`, in steps.
fn sung(sound: &[f32]) -> Vec<(usize, usize)> {
    let level = |step: &[f32]| {
        let power = step.iter().map(|x| x * x).sum::<f32>() / step.len() as f32;
        10.0 * (power + 1e-10).log10()
    };
    let levels: Vec<f32> = sound.chunks(STEP).map(level).collect();
    let near =
        |at: usize, by: usize| &levels[at.saturating_sub(by)..(at + by + 1).min(levels.len())];
    let smooth = |at: usize| near(at, 1).iter().sum::<f32>() / near(at, 1).len() as f32;
    let is_sung = |at: &usize| {
        let loudest = near(*at, AROUND).iter().copied().fold(f32::MIN, f32::max);
        smooth(*at) >= (loudest - DROP_DB).max(SILENCE_DB)
    };
    let mut phrases: Vec<(usize, usize)> = Vec::new();
    for at in (0..levels.len()).filter(is_sung) {
        match phrases.last_mut() {
            Some((_, end)) if at - *end < PAUSE => *end = at + 1,
            _ => phrases.push((at, at + 1)),
        }
    }
    let mut cut = Vec::new();
    for (mut start, end) in phrases {
        while end - start > LONGEST {
            let places = start + LONGEST * 3 / 10..(start + LONGEST).min(end - 25);
            let loud = |at: &usize| near(*at, 2).iter().sum::<f32>();
            let quietest = places.min_by(|a, b| loud(a).total_cmp(&loud(b)));
            let at = quietest.unwrap_or(start + LONGEST);
            cut.push((start, at));
            start = at;
        }
        cut.push((start, end));
    }
    cut
}

impl Ear {
    /// The phrases sung from `start` to `end`, and until when they were listened to: a phrase
    /// that goes on after `end` is left for next time, unless this is the `last` time. `vocal`
    /// starts `LEAD_SECS` before `start`, or at the start of the song, and stops at `end`.
    /// `known`: lines that are probably sung, with a guess when.
    pub fn phrases(
        &self,
        (start, end): (f64, f64),
        last: bool,
        rate: u32,
        vocal: &[f32],
        known: &[LyricLine],
    ) -> Result<(Vec<Phrase>, f64), String> {
        let sound = resampled(rate, vocal);
        let from = (start - LEAD_SECS).max(0.0);
        let secs = |step: usize| from + step as f64 / STEPS_PER_SEC;
        let steps = ((end - from) * STEPS_PER_SEC).round() as usize;
        let lead = ((start - from) * STEPS_PER_SEC).round() as usize;
        let hints = hints(self.tongue, known, start, HINT_SECS);
        let hints: Vec<&str> = hints.iter().map(String::as_str).collect();
        let mut found = Vec::new();
        for (a, b) in sung(&sound) {
            // Listened to before.
            if b <= lead {
                continue;
            }
            let a = a.max(lead);
            if !last && b + PAUSE > steps && a > lead {
                return Ok((found, secs(a)));
            }
            if b - a < SHORTEST {
                continue;
            }
            let first = a.saturating_sub(EDGE);
            let some = &sound[first * STEP..((b + EDGE) * STEP).min(sound.len())];
            let silence = [0.0; SILENCE];
            let mut words = Transcription::new(&self.models, self.tongue.code(), DEFAULT_BEAM)?;
            words.set_context_phrases(&hints, 0.0);
            words.push(&silence);
            words.push(some);
            words.push(&silence);
            words.finish();
            let zero = secs(first) - SILENCE as f64 / f64::from(SAMPLE_RATE);
            let within = |at: f32| (zero + f64::from(at)).clamp(secs(a), secs(b));
            let mut phrase = Phrase::default();
            for word in words.flatten() {
                let text = tidy(&word.text);
                if text.is_empty() {
                    continue;
                }
                let (start, end) = (within(word.start), within(word.end));
                match phrase.words.last_mut() {
                    Some(before) if word.join => {
                        before.text += &text;
                        before.end = end;
                    }
                    _ => phrase.words.push(Word { text, start, end }),
                }
            }
            if let Some(word) = phrase.words.first_mut() {
                // Found by its sound, which is more exact.
                word.start = secs(a);
                found.push(phrase);
            }
        }
        Ok((found, end))
    }
}

/// A word without the marks that end a sentence, which the recognizer adds at every breath.
fn tidy(word: &str) -> String {
    let word = word.replace("\u{0E4D}\u{0E32}", "\u{0E33}");
    let word = word.trim_end_matches(['.', ',', '…', ';', ':']);
    if word.chars().any(char::is_alphanumeric) {
        word.to_string()
    } else {
        String::new()
    }
}

/// `phrases`, in order, as lyrics.
pub fn lines(phrases: &[Phrase]) -> Vec<LyricLine> {
    let length = |word: &Word| word.text.chars().map(char_ms).sum::<i64>();
    let mut lines = Vec::new();
    let mut line: Vec<&Word> = Vec::new();
    for word in phrases.iter().flat_map(|phrase| &phrase.words) {
        let sung: i64 = line.iter().map(|word| length(word)).sum();
        let full = sung + length(word) > LINE_MS;
        let ends = |last: &&Word| {
            let pause = word.start - last.end;
            let usual = if word.text.is_ascii() {
                WORD_PAUSE_SECS
            } else {
                LINE_PAUSE_SECS
            };
            // Slow singers pause within a line too.
            let long = pause >= usual || starts_sentence(&word.text);
            long && sung >= SHORT_LINE_MS || pause >= LONG_PAUSE_SECS
        };
        if !line.is_empty() && (full || line.last().is_some_and(ends)) {
            lines.push(written(&line));
            line.clear();
        }
        line.push(word);
    }
    if !line.is_empty() {
        lines.push(written(&line));
    }
    lines
}

/// Whether the recognizer wrote `word` as the first of a sentence. "I" always has a capital.
fn starts_sentence(word: &str) -> bool {
    let is_i = word == "I" || word.starts_with("I'");
    !is_i && word.starts_with(|c: char| c.is_ascii_uppercase())
}

fn written(words: &[&Word]) -> LyricLine {
    let ms = |secs: f64| (secs * 1000.0).round() as i64;
    let start = ms(words[0].start);
    let text: Vec<&str> = words.iter().map(|word| word.text.as_str()).collect();
    let mut line = LyricLine::new(start, text.join(" "));
    let last = words.len() - 1;
    let timed = words.iter().enumerate().map(|(i, word)| LyricWord {
        start_ms: ms(word.start) - start,
        end_ms: ms(word.end) - start,
        text: format!("{}{}", word.text, if i < last { " " } else { "" }),
    });
    line.words = timed.collect();
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Seconds of sound at a level.
    fn sound(parts: &[(f64, f32)]) -> Vec<f32> {
        let part = |&(secs, level): &(f64, f32)| {
            let samples = (secs * f64::from(SAMPLE_RATE)) as usize;
            (0..samples).map(move |i| if i % 2 == 0 { level } else { -level })
        };
        parts.iter().flat_map(part).collect()
    }

    #[test]
    fn phrases_end_where_the_singer_breathes() {
        let found = sung(&sound(&[
            (1.0, 0.0),
            (2.0, 0.3),
            (0.1, 0.0),
            (1.0, 0.2),
            (0.5, 0.001),
            (1.0, 0.3),
        ]));
        let near = |a: usize, b: usize| a.abs_diff(b) <= 2;
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(near(found[0].0, 50) && near(found[0].1, 205), "{found:?}");
        assert!(near(found[1].0, 230) && near(found[1].1, 280), "{found:?}");
        assert!(sung(&sound(&[(5.0, 0.0005)])).is_empty());
        // Without a breath it is cut where it is least loud.
        let found = sung(&sound(&[(8.0, 0.3), (0.2, 0.1), (8.0, 0.3)]));
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(
            found[0].1 == found[1].0 && found[0].1.abs_diff(405) < 8,
            "{found:?}"
        );
    }

    #[test]
    fn a_line_is_what_was_sung_in_one_breath() {
        let word = |text: &str, start, end| Word {
            text: text.into(),
            start,
            end,
        };
        let phrase = Phrase {
            words: vec![
                word("Look", 1.0, 1.5),
                word("at", 1.5, 2.0),
                word("me", 4.0, 4.5),
            ],
        };
        let lines = lines(&[phrase]);
        let texts: Vec<_> = lines.iter().map(|l| (l.t_ms, l.text.as_str())).collect();
        assert_eq!(texts, [(1000, "Look at"), (4000, "me")]);
        let words: String = lines[0].words.iter().map(|w| w.text.as_str()).collect();
        assert_eq!(words, lines[0].text);
        assert_eq!(lines[0].end_ms(), Some(2000));
    }

    #[test]
    fn a_sentence_starts_a_line() {
        let words = "I heard that your dreams came true Guess she gave you things I didn't";
        let word = |(i, text): (usize, &str)| Word {
            text: text.into(),
            start: i as f64 * 0.5,
            end: i as f64 * 0.5 + 0.5,
        };
        let words = words.split(' ').enumerate().map(word).collect();
        let lines = lines(&[Phrase { words }]);
        let texts: Vec<_> = lines.iter().map(|line| line.text.as_str()).collect();
        let wanted = [
            "I heard that your dreams came true",
            "Guess she gave you things I didn't",
        ];
        assert_eq!(texts, wanted);
    }

    #[test]
    fn marks_of_a_sentence_are_dropped() {
        assert_eq!(tidy("yellow..."), "yellow");
        assert_eq!(tidy("don't,"), "don't");
        assert_eq!(tidy("—"), "");
        assert_eq!(tidy("น\u{0E4D}\u{0E32}"), "น\u{0E33}");
    }
}
