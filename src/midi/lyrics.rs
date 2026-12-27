//! The lyric sheet of a song (.lyr) and the times at which its letters are sung (.cur).

use super::smf::Smf;
use crate::model::{LyricLine, LyricWord, Lyrics, char_ms};

/// Lines before the lyrics: title, artist, key and a blank one.
const HEAD_LINES: usize = 4;
/// Ticks a beat in a .cur file, whatever the MIDI file has.
const CURSOR_DIVISION: f64 = 24.0;
/// The first letter of a line usually has no time of its own when it takes less than this.
const NO_TIME_MS: f64 = 30.0;
/// Singing may be marked to end this much after the last note.
const LATE_MS: f64 = 2000.0;

/// A lyric sheet, with a character for every time there should be in the .cur file.
pub(super) struct Sheet {
    lines: Vec<String>,
}

impl Sheet {
    pub fn parse(bytes: &[u8]) -> Self {
        let text = match std::str::from_utf8(bytes) {
            Ok(text) if !text.is_ascii() => text.trim_start_matches('\u{FEFF}').to_string(),
            _ => decode_cp874(bytes),
        };
        let lines = text.split('\n');
        Self {
            lines: lines
                .map(|line| line.strip_suffix('\r').unwrap_or(line).to_string())
                .collect(),
        }
    }

    pub fn title(&self) -> String {
        self.lines.first().cloned().unwrap_or_default()
    }

    pub fn artist(&self) -> String {
        self.lines.get(1).cloned().unwrap_or_default()
    }

    /// The lyrics with the times of a .cur file. Lines it has no times for are left out,
    /// but when it has none at all the lyrics are there to read without.
    pub fn timed(&self, cursor: &[u8], music: &Smf) -> Lyrics {
        let lines = self.lines.get(HEAD_LINES..).unwrap_or_default();
        let song_end = music.end_secs() * 1000.0;
        let times = letter_times(cursor, music, song_end);
        let mut rest = times.as_slice();
        let mut synced: Vec<LyricLine> = Vec::new();
        for text in lines {
            // One for the start of the line and one for the end of every character.
            let chars: Vec<char> = text.chars().collect();
            let (times, after) = rest.split_at((chars.len() + 1).min(rest.len()));
            rest = after;
            let sung_until = synced.last().and_then(LyricLine::end_ms).unwrap_or(0);
            synced.extend(timed_line(&chars, times, sung_until, song_end));
        }
        let plain = synced
            .is_empty()
            .then(|| lines.join("\n").trim().to_string());
        Lyrics {
            plain: plain.filter(|text| !text.is_empty()),
            synced,
        }
    }
}

/// The values of a .cur file in milliseconds, never going back. `None` where one cannot be.
fn letter_times(cursor: &[u8], music: &Smf, song_end: f64) -> Vec<Option<f64>> {
    let (pairs, _) = cursor.as_chunks::<2>();
    let ticks: Vec<u16> = pairs.iter().map(|pair| u16::from_le_bytes(*pair)).collect();
    let scale = f64::from(music.division) / CURSOR_DIVISION;
    let mut last = 0.0_f64;
    (ticks.iter().enumerate())
        .map(|(index, &tick)| {
            let time = music.secs(f64::from(tick) * scale) * 1000.0;
            if time > song_end + LATE_MS {
                return None;
            }
            let time = time.min(song_end);
            // A single value that is ahead of those after it would hold them all up.
            let ahead = |after: usize| ticks.get(index + after).is_some_and(|next| tick > *next);
            if !(ahead(1) && ahead(2)) {
                last = last.max(time);
            }
            Some(last)
        })
        .collect()
}

/// A letter with the marks and the space after it, and when it is sung to its end.
struct Letter {
    text: String,
    start: f64,
    end: f64,
}

/// `None` for a blank line, and for one without times. Letters that lack theirs are given
/// what one usually takes.
fn timed_line(
    chars: &[char],
    times: &[Option<f64>],
    sung_until: i64,
    song_end: f64,
) -> Option<LyricLine> {
    let start = times.iter().copied().flatten().next()?;
    let mut letters: Vec<Letter> = Vec::new();
    let mut now = start;
    for (index, &c) in chars.iter().enumerate() {
        let time = times.get(index + 1).copied().flatten();
        match letters.last_mut() {
            // Not until something is there to be sung.
            None if c.is_whitespace() => {}
            Some(letter) if c.is_whitespace() => letter.text.push(c),
            Some(letter) if is_mark(c) && !letter.text.ends_with(char::is_whitespace) => {
                letter.text.push(c);
                letter.end = time.unwrap_or(letter.end);
            }
            _ => letters.push(Letter {
                text: c.to_string(),
                start: now,
                end: time.unwrap_or((now + char_ms(c) as f64).min(song_end)),
            }),
        }
        now = match time {
            Some(time) => time,
            None => letters.last().map_or(now, |letter| letter.end.max(now)),
        };
    }
    let last = letters.last_mut()?;
    last.text.truncate(last.text.trim_end().len());
    lead_in(&mut letters);

    let t_ms = (letters[0].start.round() as i64).max(sung_until);
    let mut text = String::new();
    let mut words = Vec::with_capacity(letters.len());
    let mut free_from = t_ms;
    for letter in letters {
        let start = (letter.start.round() as i64).max(free_from);
        let end = (letter.end.round() as i64).max(start + 1);
        free_from = end;
        text.push_str(&letter.text);
        words.push(LyricWord {
            start_ms: start - t_ms,
            end_ms: end - t_ms,
            text: letter.text,
        });
    }
    Some(LyricLine {
        words,
        ..LyricLine::new(t_ms, text)
    })
}

/// The first letter of a line mostly ends where the line starts, already a little ahead of
/// the melody. Rather than starting earlier still, it shares the time of the second letter.
fn lead_in(letters: &mut [Letter]) {
    match letters {
        [first, second, ..] if first.end - first.start < NO_TIME_MS => {
            let middle = (first.start + second.end.max(first.start)) / 2.0;
            first.end = middle;
            second.start = middle;
        }
        // Nothing to share with.
        [only] if only.end - only.start < NO_TIME_MS => only.end = only.start + char_ms('ก') as f64,
        _ => {}
    }
}

/// Characters drawn as one with the letter before them, as in the lyrics view.
fn is_mark(c: char) -> bool {
    matches!(c,
        '\u{0E31}' | '\u{0E33}'..='\u{0E3A}' | '\u{0E47}'..='\u{0E4E}' | '\u{0300}'..='\u{036F}')
}

/// Decode the Thai code page of Windows. Every byte is one character: a space where
/// there is none for it.
pub(super) fn decode_cp874(bytes: &[u8]) -> String {
    let char_of = |byte: u8| match byte {
        b'\n' | b'\r' | 0x20..=0x7E => char::from(byte),
        0x80 => '€',
        0x85 => '…',
        0x91 => '‘',
        0x92 => '’',
        0x93 => '“',
        0x94 => '”',
        0x95 => '•',
        0x96 => '–',
        0x97 => '—',
        0xA0 => '\u{A0}',
        0xA1..=0xDA | 0xDF..=0xFB => char::from_u32(0x0E00 + u32::from(byte - 0xA0)).unwrap_or(' '),
        _ => ' ',
    };
    bytes.iter().map(|byte| char_of(*byte)).collect()
}

#[cfg(test)]
mod tests {
    use super::super::testing::{Parts, cp874, cursor, flat, smf};
    use super::*;

    /// 24 cursor ticks a beat of half a second; ends after `beats` (up to 127).
    fn music(beats: u8) -> Smf {
        let end = [0x80 | beats.div_euclid(2), (beats % 2) * 64, 0x80, 60, 0];
        Smf::parse(&smf(64, &[&[&[0, 0x90, 60, 100][..], &end].concat()])).unwrap()
    }

    fn timed(text: &str, ticks: &[u16]) -> Lyrics {
        let sheet = Sheet::parse(&cp874(&format!("T\nA\nC\n\n{text}")));
        sheet.timed(&cursor(ticks), &music(100))
    }

    fn word(start: i64, end: i64, text: &str) -> (i64, i64, String) {
        (start, end, text.to_string())
    }

    #[test]
    fn a_letter_is_sung_until_its_time() {
        let parts = Parts::sample();
        let lyrics = Sheet::parse(&parts.lyr).timed(&parts.cur, &Smf::parse(&parts.mid).unwrap());
        // The first two letters share the time of the second; the marks and the space go
        // with the letter before them, though the time of the space does not.
        assert_eq!(
            flat(&lyrics),
            [
                word(500, 625, "ก"),
                word(625, 750, "า "),
                word(1000, 1500, "มี"),
                word(2000, 2500, "รั"),
                word(2500, 3000, "ก"),
            ]
        );
        assert_eq!(lyrics.synced[0].text, "กา มี");
    }

    #[test]
    fn blank_lines_and_outer_spaces_take_their_times_along() {
        let lyrics = timed(
            "กา\n\n  กา \n\n\n",
            &[24, 36, 48, 50, 72, 74, 96, 108, 120, 200, 0],
        );
        let expected = [
            word(500, 750, "ก"),
            word(750, 1000, "า"),
            word(2000, 2250, "ก"),
            word(2250, 2500, "า"),
        ];
        assert_eq!(flat(&lyrics), expected);
        assert_eq!(lyrics.synced[1].text, "กา");
    }

    #[test]
    fn a_line_starts_when_the_file_says() {
        let lyrics = timed("กก\nก", &[24, 24, 48, 50, 50]);
        assert_eq!(lyrics.synced[0].t_ms, 500);
        assert_eq!(lyrics.synced[0].words[0].end_ms, 250);
        // A lone letter has none to share with.
        assert_eq!(lyrics.synced[1].t_ms, 1042);
        assert_eq!(lyrics.synced[1].words[0].end_ms, char_ms('ก'));
    }

    #[test]
    fn odd_values_do_not_upset_the_others() {
        // One far ahead, one far back, and garbage at the end.
        let lyrics = timed("กกกกก", &[24, 36, 2000, 60, 30, 84, 0xFFFF]);
        assert_eq!(
            flat(&lyrics)
                .iter()
                .map(|(from, to, _)| (*from, *to))
                .collect::<Vec<_>>(),
            [
                (500, 750),
                (750, 751),
                (751, 1250),
                (1250, 1251),
                (1251, 1750)
            ]
        );
        let lyrics = timed("กก", &[24, 36, 0xFFFF]);
        assert_eq!(flat(&lyrics)[1], word(750, 1000, "ก"));
    }

    #[test]
    fn lines_without_times_are_left_out() {
        let lyrics = timed("กก\nกก\nกก", &[24, 36, 48, 60]);
        assert_eq!(lyrics.synced.len(), 2);
        assert_eq!(lyrics.synced[1].end_ms(), Some(1250 + 500));
        let lyrics = timed("กก\nขข\n", &[]);
        assert!(lyrics.synced.is_empty());
        assert_eq!(lyrics.plain.as_deref(), Some("กก\nขข"));
    }

    #[test]
    fn utf8_has_a_time_for_every_character_too() {
        let text = "T\r\nA\r\nC\r\n\r\nกี้ a\r\n";
        let ticks = cursor(&[24, 48, 48, 48, 60, 72]);
        let utf8 = Sheet::parse(text.as_bytes()).timed(&ticks, &music(100));
        let thai = Sheet::parse(&cp874(text)).timed(&ticks, &music(100));
        assert_eq!(flat(&utf8), flat(&thai));
        assert_eq!(flat(&utf8), [word(500, 1000, "กี้ "), word(1250, 1500, "a")]);
    }

    #[test]
    fn decodes_the_thai_code_page() {
        assert_eq!(
            decode_cp874(b"\xA1\xD3 \xE0\xFB\x93a\x94\xDB\xFF"),
            "กำ เ๛“a”  "
        );
    }
}
