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
    /// Thai has no space before most words.
    pub join: bool,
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
    /// What `listen` finds. `known`: lines that are probably sung, with a guess when.
    pub fn phrases(
        &self,
        span: (f64, f64),
        last: bool,
        rate: u32,
        vocal: &[f32],
        known: &[LyricLine],
    ) -> Result<(Vec<Phrase>, f64), String> {
        let hints = hints(self.tongue, known, span.0, HINT_SECS);
        let hints: Vec<&str> = hints.iter().map(String::as_str).collect();
        listen(span, last, rate, vocal, |sound| {
            let silence = [0.0; SILENCE];
            let mut heard = Transcription::new(&self.models, self.tongue.code(), DEFAULT_BEAM)?;
            heard.set_context_phrases(&hints, 0.0);
            heard.push(&silence);
            heard.push(sound);
            heard.push(&silence);
            heard.finish();
            let at = |secs: f32| f64::from(secs) - SILENCE as f64 / f64::from(SAMPLE_RATE);
            let mut words: Vec<Word> = Vec::new();
            for word in heard.flatten() {
                let text = tidy(&word.text);
                if text.is_empty() {
                    continue;
                }
                match words.last_mut() {
                    Some(before) if word.join => {
                        before.text += &text;
                        before.end = at(word.end);
                    }
                    _ => words.push(Word {
                        text,
                        start: at(word.start),
                        end: at(word.end),
                        join: false,
                    }),
                }
            }
            Ok(words)
        })
    }
}

/// The phrases sung from `start` to `end`, and until when they were listened to: a phrase
/// that goes on after `end` is left for next time, unless this is the `last` time. `vocal`
/// starts `LEAD_SECS` before `start`, or at the start of the song, and stops at `end`.
/// `hear` gives the words in the sound of a phrase, timed from its start.
pub fn listen(
    (start, end): (f64, f64),
    last: bool,
    rate: u32,
    vocal: &[f32],
    mut hear: impl FnMut(&[f32]) -> Result<Vec<Word>, String>,
) -> Result<(Vec<Phrase>, f64), String> {
    let sound = resampled(rate, vocal);
    let from = (start - LEAD_SECS).max(0.0);
    let secs = |step: usize| from + step as f64 / STEPS_PER_SEC;
    let steps = ((end - from) * STEPS_PER_SEC).round() as usize;
    let lead = ((start - from) * STEPS_PER_SEC).round() as usize;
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
        let mut words = hear(&sound[first * STEP..((b + EDGE) * STEP).min(sound.len())])?;
        for word in &mut words {
            let within = |at: f64| (secs(first) + at).clamp(secs(a), secs(b));
            (word.start, word.end) = (within(word.start), within(word.end));
        }
        if let Some(word) = words.first_mut() {
            // Found by its sound, which is more exact.
            word.start = secs(a);
            word.join = false;
            found.push(Phrase { words });
        }
    }
    Ok((found, end))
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
    let words = phrases.iter().flat_map(|phrase| {
        // Without spaces nothing tells where a long phrase is best broken: into even parts,
        // so that no word is left alone.
        let whole: i64 = phrase.words.iter().map(length).sum();
        let joined = phrase.words.iter().any(|word| word.join);
        let parts = if joined { whole / LINE_MS + 1 } else { 1 };
        let mut sung = 0;
        phrase.words.iter().map(move |word| {
            let middle = sung + length(word) / 2;
            sung += length(word);
            (word, (parts > 1).then(|| middle * parts / whole))
        })
    });
    let mut part_before = None;
    for (word, part) in words {
        let sung: i64 = line.iter().map(|word| length(word)).sum();
        let full = match part {
            Some(part) => part > 0 && part_before != Some(part),
            None => sung + length(word) > LINE_MS,
        };
        part_before = part;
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
    let spaced = |i: usize| {
        let space = words.get(i + 1).is_some_and(|next| !next.join);
        format!("{}{}", words[i].text, if space { " " } else { "" })
    };
    let text: String = (0..words.len()).map(spaced).collect();
    let mut line = LyricLine::new(start, text);
    let timed = words.iter().enumerate().map(|(i, word)| LyricWord {
        start_ms: ms(word.start) - start,
        end_ms: ms(word.end) - start,
        text: spaced(i),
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
            join: false,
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
    fn thai_words_have_no_spaces_and_long_lines_end_between_them() {
        let word = |i: u32| Word {
            text: "หัวใจ".into(),
            start: f64::from(i),
            end: f64::from(i) + 1.0,
            join: i > 0,
        };
        let phrase = |words| Phrase { words };
        let short = lines(&[phrase(vec![word(0), word(1)])]);
        assert_eq!(short.len(), 1);
        assert_eq!(short[0].text, "หัวใจหัวใจ");
        // One word more than fits in a line.
        let fits = (LINE_MS / "หัวใจ".chars().map(char_ms).sum::<i64>()) as u32;
        let long = lines(&[phrase((0..=fits).map(word).collect())]);
        assert_eq!(long.len(), 2);
        assert!(long[0].words.len().abs_diff(long[1].words.len()) <= 1);
        for line in long {
            assert_eq!(line.text.replace("หัวใจ", ""), "");
            let words: String = line.words.iter().map(|w| w.text.as_str()).collect();
            assert_eq!(words, line.text);
        }
    }

    #[test]
    fn a_sentence_starts_a_line() {
        let words = "I heard that your dreams came true Guess she gave you things I didn't";
        let word = |(i, text): (usize, &str)| Word {
            text: text.into(),
            start: i as f64 * 0.5,
            end: i as f64 * 0.5 + 0.5,
            join: false,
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
