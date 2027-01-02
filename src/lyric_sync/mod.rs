//! Times lyrics by the vocal of their song: TinyASR
//! (<https://github.com/dkaraush/tinyasr>, Apache-2.0) listens to the separated vocal,
//! and what it heard is matched to the lyrics (`align`). Only times change, never words.
//! Songs without lyrics get what was heard instead (`phrases`), in Thai also by a larger
//! model (`openthai`).
//! `state::lyric_sync` decides what to listen to next.

mod align;
pub mod files;
pub mod openthai;
mod phrases;

use tinyasr::{DEFAULT_BEAM, Models, SAMPLE_RATE, Transcription};

use crate::model::{LyricLine, Lyrics};
use crate::score::Resampler;

pub use align::{Letter, line_times, place};
pub use phrases::{LEAD_SECS, Phrase, WINDOW_SECS, Word, lines};

/// The vocal is listened to in parts this long.
pub const PART_SECS: f64 = 12.0;
/// Heard around a part too, so that no word is cut in two.
pub const PAD_SECS: f64 = 2.0;
/// The recognizer takes this many hints at most.
const MAX_HINTS: usize = 64;
/// Lines this far from a part may be sung in it.
const HINT_SECS: f64 = 30.0;
/// English words in one hint: only short ones are taken.
const HINT_WORDS: usize = 5;

/// A language that is understood.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tongue {
    Thai,
    English,
}

impl Tongue {
    fn code(self) -> &'static str {
        match self {
            Tongue::Thai => "th",
            Tongue::English => "en",
        }
    }

    /// What the lyrics are mostly written in, if that is one of these.
    pub fn of(lyrics: &Lyrics) -> Option<Self> {
        /// Share of Thai letters from which a song is Thai: many mix in English.
        const THAI_SHARE: f64 = 0.25;
        /// Other languages in Latin letters have hardly any of these words.
        const COMMON: [&str; 32] = [
            "the", "you", "and", "i", "to", "my", "it", "of", "is", "that", "your", "we", "i'm",
            "for", "on", "be", "with", "this", "all", "but", "don't", "it's", "what", "was",
            "when", "know", "just", "can", "are", "have", "so", "like",
        ];
        const COMMON_SHARE: f64 = 0.15;
        let plain = lyrics.plain.as_deref().filter(|_| lyrics.synced.is_empty());
        let lines = || {
            let synced = lyrics.synced.iter().map(|line| line.text.as_str());
            synced.chain(plain)
        };
        let letters = || lines().flat_map(str::chars).filter(|c| c.is_alphabetic());
        let all = letters().count().max(1) as f64;
        let share = |is: fn(&char) -> bool| letters().filter(is).count() as f64 / all;
        if share(|c| ('\u{0E00}'..='\u{0E7F}').contains(c)) >= THAI_SHARE {
            return Some(Self::Thai);
        }
        if share(char::is_ascii) < 0.9 {
            return None;
        }
        let (mut words, mut common) = (0, 0);
        for word in lines().flat_map(str::split_whitespace) {
            let word = word.to_lowercase().replace('’', "'");
            let word = word.trim_matches(|c: char| !c.is_alphanumeric());
            words += usize::from(!word.is_empty());
            common += usize::from(COMMON.contains(&word));
        }
        (words > 0 && f64::from(common as u32) >= COMMON_SHARE * f64::from(words as u32))
            .then_some(Self::English)
    }
}

/// What writes down Thai songs without lyrics. TinyASR does everything else.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Writer {
    #[default]
    OpenThai,
    TinyAsr,
}

impl Writer {
    pub const ALL: [Self; 2] = [Self::OpenThai, Self::TinyAsr];

    /// Its name in the saved settings.
    pub fn key(self) -> &'static str {
        match self {
            Self::OpenThai => "openthai2.1-asr-edge",
            Self::TinyAsr => "tinyasr",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|writer| writer.key() == key)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::OpenThai => "OpenThai 2.1 ASR Edge",
            Self::TinyAsr => "TinyASR",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::OpenThai => {
                "โมเดลภาษาไทยโดย iApp Technology · ดาวน์โหลดราว 141 MB ใช้แรมราว 0.5 GB ระหว่างทำเนื้อ · เพลงอังกฤษใช้ TinyASR ให้เอง"
            }
            Self::TinyAsr => "เล็กและเบา ดาวน์โหลดราว 35 MB ต่อภาษา ใช้ได้ทั้งเพลงไทยและอังกฤษ",
        }
    }
}

/// What is known about the language of a song.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Known(Tongue),
    /// None that is understood.
    Other,
    Unclear,
}

impl Language {
    /// By the letters of the title and the artist. Latin ones are used for every language.
    pub fn of_names(names: &[&str]) -> Self {
        let any = |is: fn(char) -> bool| names.iter().any(|name| name.chars().any(is));
        if any(|c| ('\u{0E00}'..='\u{0E7F}').contains(&c)) {
            Self::Known(Tongue::Thai)
        } else if any(|c| c.is_alphabetic() && c >= '\u{0370}' && !is_latin(c)) {
            Self::Other
        } else {
            Self::Unclear
        }
    }

    /// By the sound of `vocal`. Singing is hard to tell, so this is a guess between the two
    /// that are understood, unless it is clearly another.
    pub fn of_sound(rate: u32, vocal: &[f32]) -> Result<Self, String> {
        /// Less singing says nothing.
        const LEAST_SECS: usize = 8;
        /// Another language must be this likely, and this many times likelier than both.
        const OTHER: f32 = 0.4;
        const OTHER_TIMES: f32 = 2.0;
        let mut model = tinyasr::lid::Model::from_file(files::LANGUAGE.path())?;
        let voice = std::fs::read(files::VOICE.path()).map_err(|e| e.to_string())?;
        model.set_vad(&voice)?;
        let sung = model.speech(&resampled(rate, vocal)).unwrap_or_default();
        if sung.len() < LEAST_SECS * SAMPLE_RATE as usize {
            return Ok(Self::Unclear);
        }
        let shares = model.predict(&sung, tinyasr::lid::Mode::Fast);
        let all = model.top(&shares, shares.len());
        // Its neighbours are what sung Thai is often taken for.
        let (mut thai, mut english, mut other) = (0.0, 0.0, 0.0_f32);
        for (code, share) in all {
            match code {
                "th" | "lo" | "km" => thai += share,
                "en" => english += share,
                "other" => {}
                _ => other = other.max(share),
            }
        }
        let best = f32::max(thai, english);
        Ok(if other >= OTHER && other >= best * OTHER_TIMES {
            Self::Other
        } else if thai > english {
            Self::Known(Tongue::Thai)
        } else {
            Self::Known(Tongue::English)
        })
    }
}

fn is_latin(c: char) -> bool {
    // Latin Extended Additional and the full-width letters.
    matches!(c, '\u{1E00}'..='\u{1EFF}' | '\u{FF21}'..='\u{FF5A}')
}

/// `vocal` as the models take it.
fn resampled(rate: u32, vocal: &[f32]) -> Vec<f32> {
    let mut sound = Vec::new();
    // Some silence pushes the end out of the filter.
    let silence = std::iter::repeat_n(0.0, rate as usize / 10);
    let vocal = vocal.iter().copied().chain(silence);
    Resampler::between(rate, SAMPLE_RATE).push(vocal, &mut sound);
    sound
}

/// For a recognizer. The rest is for separating the vocal and drawing the lyrics.
fn threads() -> usize {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    if cores >= 4 { 2 } else { 1 }
}

/// The recognizer for one language, loaded.
pub struct Ear {
    models: Models,
    pub tongue: Tongue,
}

impl Ear {
    pub fn load(tongue: Tongue) -> Result<Self, String> {
        let (words, voice) = (files::words(tongue).path(), files::VOICE.path());
        let mut models = Models::load_file(words, voice)?;
        models.set_threads(threads());
        Ok(Self { models, tongue })
    }

    /// What is sung in part `part`. `vocal` starts `PAD_SECS` before it, or at the start of
    /// the song, and ends `PAD_SECS` after it.
    pub fn hear(
        &self,
        part: usize,
        rate: u32,
        vocal: &[f32],
        lines: &[LyricLine],
    ) -> Result<Vec<Letter>, String> {
        let (from, to) = (part as f64 * PART_SECS, (part + 1) as f64 * PART_SECS);
        let start = (from - PAD_SECS).max(0.0);
        let sound = resampled(rate, vocal);
        let mut words = Transcription::new(&self.models, self.tongue.code(), DEFAULT_BEAM)?;
        let hints = hints(self.tongue, lines, from, HINT_SECS);
        let hints: Vec<&str> = hints.iter().map(String::as_str).collect();
        words.set_context_phrases(&hints, 0.0);
        words.push(&sound);
        words.finish();
        Ok(words
            .flatten()
            .flat_map(|word| {
                let at = |secs: f32| start + f64::from(secs);
                align::spread(&word.text, at(word.start), at(word.end))
            })
            // The rest belongs to the parts before and after.
            .filter(|letter| (from..to).contains(&letter.at))
            .collect())
    }
}

/// What is probably sung around `secs`, the nearest first.
fn hints(tongue: Tongue, lines: &[LyricLine], secs: f64, within: f64) -> Vec<String> {
    let away = |line: &LyricLine| {
        let at = line.t_ms as f64 / 1000.0;
        (at - secs - PART_SECS / 2.0).abs()
    };
    let mut near: Vec<&LyricLine> = lines.iter().filter(|l| away(l) <= within).collect();
    near.sort_by(|a, b| away(a).total_cmp(&away(b)));
    let mut hints: Vec<String> = Vec::new();
    for line in near {
        let words: Vec<&str> = line.text.split_whitespace().collect();
        // Thai has spaces between phrases only.
        let size = match tongue {
            Tongue::Thai => 1,
            Tongue::English => HINT_WORDS,
        };
        for phrase in words.chunks(size) {
            let phrase = phrase.join(" ");
            let phrase = phrase.trim_matches(|c: char| c.is_ascii_punctuation());
            if !phrase.is_empty() && !hints.iter().any(|hint| hint == phrase) {
                hints.push(phrase.to_string());
            }
        }
    }
    hints.truncate(MAX_HINTS);
    hints
}

/// `lines` without times, sung evenly through a song this long: a first guess.
pub fn guessed(lines: &[&str], length_secs: f64) -> Vec<LyricLine> {
    let each = length_secs * 1000.0 / lines.len().max(1) as f64;
    let line = |(i, text): (usize, &&str)| LyricLine::new((i as f64 * each) as i64, *text);
    lines.iter().enumerate().map(line).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lyrics(lines: &[&str]) -> Lyrics {
        let line = |(i, text): (usize, &&str)| LyricLine::new(i as i64 * 5000, *text);
        Lyrics {
            synced: lines.iter().enumerate().map(line).collect(),
            plain: None,
        }
    }

    #[test]
    fn only_thai_and_english_songs_are_listened_to() {
        let tongue = |lines: &[&str]| Tongue::of(&lyrics(lines));
        assert_eq!(
            tongue(&["ฉันจะพาเธอลอย", "I said 100% rich"]),
            Some(Tongue::Thai)
        );
        let yellow = ["Look at the stars", "Look how they shine for you"];
        assert_eq!(tongue(&yellow), Some(Tongue::English));
        assert_eq!(tongue(&["Despacito, quiero respirar tu cuello"]), None);
        assert_eq!(
            tongue(&["Aku ingin menjadi mimpi indah dalam tidurmu"]),
            None
        );
        assert_eq!(tongue(&["夜に駆ける", "沈むように溶けてゆくように"]), None);
        assert_eq!(tongue(&["사랑해 baby oh my love"]), None);
        assert_eq!(tongue(&[""]), None);
    }

    #[test]
    fn hints_are_short_phrases_from_around_the_part() {
        let lines = lyrics(&["คงไว้ได้แค่กลิ่น ที่ไม่เคยเลือนลา", "", "(ซ่อนเธอไว้ในใจ)"]).synced;
        // Sung from 0 to 12 s: the line at 10 s is nearer to the middle of that.
        let found = hints(Tongue::Thai, &lines, 0.0, HINT_SECS);
        assert_eq!(found, ["ซ่อนเธอไว้ในใจ", "คงไว้ได้แค่กลิ่น", "ที่ไม่เคยเลือนลา"]);
        assert!(hints(Tongue::Thai, &lines, 100.0, HINT_SECS).is_empty());
        let lines = lyrics(&["Look at the stars, look how they shine"]).synced;
        let found = hints(Tongue::English, &lines, 0.0, HINT_SECS);
        assert_eq!(found, ["Look at the stars, look", "how they shine"]);
    }

    /// Lyrics that fit are put out of time; then they must find their way back.
    #[test]
    #[ignore = "needs the models and RUSTOKE_VOCALS: a folder of vocals.pcm files (44.1 kHz) as <name>.pcm with <name>.lrc"]
    fn real_vocals_time_their_lyrics() {
        const RATE: u32 = 44_100;
        let dir = std::path::PathBuf::from(std::env::var("RUSTOKE_VOCALS").unwrap());
        let read = |path: &std::path::Path| {
            let lrc = std::fs::read_to_string(path.with_extension("lrc")).unwrap();
            crate::lyrics::parse_lrc(&lrc)
        };
        let songs: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|e| e == "pcm"))
            .collect();
        let moved = |lines: &[LyricLine], by: &dyn Fn(usize) -> i64| -> Vec<LyricLine> {
            let mut lines = lines.to_vec();
            for (i, line) in lines.iter_mut().enumerate() {
                line.t_ms = (line.t_ms + by(i)).max(0);
            }
            lines
        };
        let check = |path: &std::path::Path| {
            let lines = read(path);
            let lyrics = Lyrics {
                synced: lines.clone(),
                plain: None,
            };
            let ear = Ear::load(Tongue::of(&lyrics).unwrap()).unwrap();
            let bytes = std::fs::read(path).unwrap();
            let sample = |b: &[u8]| f32::from(i16::from_le_bytes([b[0], b[1]])) / 16_384.0;
            let (frames, _) = bytes.as_chunks::<4>();
            let sound: Vec<f32> = frames
                .iter()
                .map(|f| (sample(f) + sample(&f[2..])) / 2.0)
                .collect();
            let late = moved(&lines, &|_| 4000);
            let parts = (sound.len() as f64 / f64::from(RATE) / PART_SECS).ceil() as usize;
            let started = std::time::Instant::now();
            let mut heard = Vec::new();
            for part in 0..parts {
                let at = |secs: f64| ((secs.max(0.0) * f64::from(RATE)) as usize).min(sound.len());
                let start = part as f64 * PART_SECS;
                let vocal = &sound[at(start - PAD_SECS)..at(start + PART_SECS + PAD_SECS)];
                heard.extend(ear.hear(part, RATE, vocal, &late).unwrap());
            }
            let mut report = format!(
                "{} {:?}: {} s heard in {:.1} s\n",
                path.file_stem().unwrap().display(),
                ear.tongue,
                parts * PART_SECS as usize,
                started.elapsed().as_secs_f32()
            );
            let uneven = |i: usize| [0, 1500, -1000, 800][i % 4];
            let half = lines.len() / 2;
            let ways: [(&str, &dyn Fn(usize) -> i64); 5] = [
                ("as they are", &|_| 0),
                ("4 s late", &|_| 4000),
                ("10 s early", &|_| -10_000),
                ("half 3 s late", &|i| if i < half { 0 } else { 3000 }),
                ("uneven", &uneven),
            ];
            for (name, by) in ways {
                let times = line_times(&moved(&lines, by), &heard, |_| true);
                let Some(times) = times else {
                    report += &format!("  {name}: left alone\n");
                    continue;
                };
                let sung = lines.iter().zip(&times).filter(|(l, _)| !l.text.is_empty());
                let mut off: Vec<i64> = sung.map(|(l, t)| (t - l.t_ms).abs()).collect();
                off.sort();
                let within = |ms| off.iter().filter(|o| **o <= ms).count() * 100 / off.len();
                report += &format!(
                    "  {name}: median {} ms, 90% {} ms, within 0.5 s {}%, 1 s {}%\n",
                    off[off.len() / 2],
                    off[off.len() * 9 / 10],
                    within(500),
                    within(1000)
                );
            }
            for other in songs.iter().filter(|other| *other != path) {
                let wrong = line_times(&read(other), &heard, |_| true).is_some();
                report += &format!(
                    "  lyrics of {}: {wrong}\n",
                    other.file_stem().unwrap().display()
                );
            }
            print!("{report}");
        };
        std::thread::scope(|scope| {
            for path in &songs {
                scope.spawn(|| check(path));
            }
        });
    }

    /// Lyrics are taken away, or only their times, and made again.
    #[test]
    #[ignore = "needs the models and RUSTOKE_VOCALS, as above"]
    fn real_vocals_make_lyrics() {
        const RATE: u32 = 44_100;
        let dir = std::path::PathBuf::from(std::env::var("RUSTOKE_VOCALS").unwrap());
        let paths = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path());
        let songs: Vec<_> = paths
            .filter(|path| path.extension().is_some_and(|e| e == "pcm"))
            .collect();
        let check = |path: &std::path::Path| {
            let lrc = std::fs::read_to_string(path.with_extension("lrc")).unwrap();
            let mut lines = crate::lyrics::parse_lrc(&lrc);
            lines.retain(|line| !line.text.trim().is_empty());
            let lyrics = Lyrics {
                synced: lines.clone(),
                plain: None,
            };
            let ear = Ear::load(Tongue::of(&lyrics).unwrap()).unwrap();
            let bytes = std::fs::read(path).unwrap();
            let sample = |b: &[u8]| f32::from(i16::from_le_bytes([b[0], b[1]])) / 16_384.0;
            let (frames, _) = bytes.as_chunks::<4>();
            let mix = |f: &[u8; 4]| (sample(f) + sample(&f[2..])) / 2.0;
            let sound: Vec<f32> = frames.iter().map(mix).collect();
            let length = sound.len() as f64 / f64::from(RATE);
            let at = |secs: f64| ((secs.max(0.0) * f64::from(RATE)) as usize).min(sound.len());
            let started = std::time::Instant::now();
            let listen = |known: &[LyricLine]| {
                let (mut from, mut all) = (0.0, Vec::new());
                while from < length - 0.1 {
                    let end = (from + phrases::WINDOW_SECS).min(length);
                    let vocal = &sound[at(from - phrases::LEAD_SECS)..at(end)];
                    let (some, to) = ear
                        .phrases((from, end), end == length, RATE, vocal, known)
                        .unwrap();
                    all.extend(some);
                    assert!(to > from);
                    from = to;
                }
                all
            };
            let letters = |text: &str| -> Vec<char> {
                let letters = align::spread(text, 0.0, 0.0).into_iter();
                letters.map(|letter| letter.c).collect()
            };
            let all = |lines: &[LyricLine]| -> Vec<char> {
                lines.iter().flat_map(|line| letters(&line.text)).collect()
            };
            let made = phrases::lines(&listen(&[]));
            let (real, heard) = (all(&lines), all(&made));
            let mut row: Vec<usize> = (0..=heard.len()).collect();
            for (i, a) in real.iter().enumerate() {
                let mut diagonal = std::mem::replace(&mut row[0], i + 1);
                for (j, b) in heard.iter().enumerate() {
                    let new = (row[j + 1] + 1).min(row[j] + 1);
                    let new = new.min(diagonal + usize::from(a != b));
                    diagonal = std::mem::replace(&mut row[j + 1], new);
                }
            }
            let language = Language::of_sound(RATE, &sound[..at(40.0)]);
            let mut report = format!(
                "{} {language:?}: {} lines, {}% of the letters wrong, {:.1} s\n",
                path.file_stem().unwrap().display(),
                made.len(),
                row[heard.len()] * 100 / real.len(),
                started.elapsed().as_secs_f32()
            );
            if std::env::var("RUSTOKE_SHOW").is_ok() {
                for line in &made {
                    report += &format!("    {:6.1} {}\n", line.t_ms as f64 / 1000.0, line.text);
                }
            }
            let texts: Vec<&str> = lines.iter().map(|line| line.text.as_str()).collect();
            let heard: Vec<Letter> = listen(&guessed(&texts, length))
                .iter()
                .flat_map(Phrase::letters)
                .collect();
            match place(&texts, &heard) {
                None => report += "  not placed\n",
                Some(times) => {
                    let pairs = lines.iter().zip(&times);
                    let mut off: Vec<i64> = pairs.map(|(l, t)| (t - l.t_ms).abs()).collect();
                    off.sort();
                    let within = |ms| off.iter().filter(|o| **o <= ms).count() * 100 / off.len();
                    report += &format!(
                        "  placed: median {} ms, 90% {} ms, within 0.5 s {}%, 1 s {}%, 2 s {}%\n",
                        off[off.len() / 2],
                        off[off.len() * 9 / 10],
                        within(500),
                        within(1000),
                        within(2000)
                    );
                }
            }
            for other in songs.iter().filter(|other| *other != path) {
                let lrc = std::fs::read_to_string(other.with_extension("lrc")).unwrap();
                let other = crate::lyrics::parse_lrc(&lrc);
                let texts: Vec<&str> = other.iter().map(|line| line.text.as_str()).collect();
                assert_eq!(place(&texts, &heard), None, "lyrics of another song");
            }
            print!("{report}");
        };
        std::thread::scope(|scope| {
            for path in &songs {
                scope.spawn(|| check(path));
            }
        });
    }
}
