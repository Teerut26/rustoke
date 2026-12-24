//! The word-timed formats: TTML, NetEase's yrc and KuGou's krc, and
//! Musixmatch's richsync.

use std::collections::HashMap;

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use serde_json::Value;

use super::lrc::MAX_LINE_CHARS;
use crate::model::{LyricLine, LyricWord};

/// A silence this long after a line is shown as an instrumental break.
const BREAK_MS: i64 = 5_000;

/// A word or syllable, with its own trailing space, timed from the song start.
pub struct Piece {
    pub start_ms: i64,
    pub end_ms: i64,
    pub text: String,
}

impl Piece {
    pub fn new(start_ms: i64, end_ms: i64, text: impl Into<String>) -> Self {
        Self {
            start_ms,
            end_ms,
            text: text.into(),
        }
    }
}

/// A line made of timed pieces, or `None` when it has no text.
pub fn line_from_pieces(pieces: Vec<Piece>) -> Option<LyricLine> {
    let start = pieces.iter().find(|p| !p.text.trim().is_empty())?.start_ms;
    let mut text = String::new();
    let mut words: Vec<LyricWord> = Vec::new();
    for piece in pieces {
        let mut part = String::new();
        for c in piece.text.chars() {
            // One space at most between words, and none at the front.
            let space = c.is_whitespace();
            let last = part.chars().last().or_else(|| text.chars().last());
            if space && last.is_none_or(char::is_whitespace) {
                continue;
            }
            part.push(if space { ' ' } else { c });
        }
        if part.is_empty() {
            continue;
        }
        text.push_str(&part);
        // A space on its own belongs to the word before it.
        if part == " "
            && let Some(word) = words.last_mut()
        {
            word.text.push(' ');
            continue;
        }
        words.push(LyricWord {
            start_ms: piece.start_ms - start,
            end_ms: piece.end_ms.max(piece.start_ms) - start,
            text: part,
        });
    }
    while text.ends_with(' ') {
        text.pop();
        if let Some(word) = words.last_mut() {
            word.text.pop();
        }
    }
    words.retain(|word| !word.text.is_empty());
    if text.is_empty() {
        return None;
    }
    let mut line = LyricLine::new(start, text.chars().take(MAX_LINE_CHARS).collect::<String>());
    line.words = words;
    Some(line)
}

/// Sort word-timed lines and mark the long silences between them, so that they
/// are counted in like any other break.
pub fn with_breaks(mut lines: Vec<LyricLine>) -> Vec<LyricLine> {
    lines.sort_by_key(|line| line.t_ms);
    let mut out: Vec<LyricLine> = Vec::with_capacity(lines.len());
    for line in lines {
        if let Some(end) = out.last().and_then(LyricLine::end_ms)
            && line.t_ms - end >= BREAK_MS
        {
            out.push(LyricLine::new(end, ""));
        }
        out.push(line);
    }
    out
}

/// `[line_start,length](start,length,0)word…`, or for krc
/// `[line_start,length]<offset,length,0>word…`.
pub fn parse_pieces(body: &str, krc: bool) -> Vec<LyricLine> {
    let (open, close) = if krc { ('<', '>') } else { ('(', ')') };
    // `(12,34,0)` or `<12,34,0>` at the start of `text`: start, length, bytes used.
    let tag = |text: &str| -> Option<(i64, i64, usize)> {
        let inner = text.strip_prefix(open)?;
        let end = inner.find(close)?;
        let mut numbers = inner[..end]
            .split(',')
            .map(|n| n.trim().parse::<i64>().ok());
        let (start, length) = (numbers.next()??, numbers.next()??);
        numbers.next()??;
        Some((start, length, end + 2))
    };
    let mut lines = Vec::new();
    for row in body.lines() {
        let Some((head, mut rest)) = row.trim().strip_prefix('[').and_then(|r| r.split_once(']'))
        else {
            continue;
        };
        let Some(line_start) = head
            .split_once(',')
            .and_then(|(a, _)| a.parse::<i64>().ok())
        else {
            continue;
        };
        let mut pieces = Vec::new();
        while let Some((start, length, used)) = tag(rest) {
            rest = &rest[used..];
            // The word runs up to the next tag, which may hold brackets itself.
            let next = rest
                .char_indices()
                .find(|&(i, c)| c == open && tag(&rest[i..]).is_some())
                .map_or(rest.len(), |(i, _)| i);
            let start = if krc { line_start + start } else { start };
            pieces.push(Piece::new(start, start + length, &rest[..next]));
            rest = &rest[next..];
        }
        lines.extend(line_from_pieces(pieces));
    }
    with_breaks(lines)
}

/// Musixmatch: `[{ "ts": 27.1, "te": 28.2, "l": [{ "c": "word", "o": 0.0 }] }]`.
pub fn parse_richsync(body: &str) -> Vec<LyricLine> {
    let ms = |value: &Value| value.as_f64().map(|s| (s * 1000.0).round() as i64);
    let Ok(Value::Array(entries)) = serde_json::from_str::<Value>(body) else {
        return Vec::new();
    };
    let lines = entries
        .iter()
        .filter_map(|entry| {
            let (start, end) = (ms(&entry["ts"])?, ms(&entry["te"])?);
            let parts = entry["l"].as_array()?;
            let pieces = parts.iter().enumerate().filter_map(|(i, part)| {
                let from = start + ms(&part["o"])?;
                let until = parts
                    .get(i + 1)
                    .and_then(|next| ms(&next["o"]))
                    .map_or(end, |offset| start + offset);
                Some(Piece::new(from, until, part["c"].as_str()?))
            });
            line_from_pieces(pieces.collect())
        })
        .collect();
    with_breaks(lines)
}

/// `1:02.5`, `00:01:02.5`, `62.5` or `62.5s`.
fn ttml_time(value: &str) -> Option<i64> {
    let mut seconds = 0.0;
    for part in value.trim().trim_end_matches('s').split(':') {
        seconds = seconds * 60.0 + part.parse::<f64>().ok()?;
    }
    Some((seconds * 1000.0).round() as i64)
}

fn attribute(element: &BytesStart, name: &str) -> Option<String> {
    element
        .attributes()
        .flatten()
        .find(|a| a.key.as_ref() == name.as_bytes())
        .map(|a| String::from_utf8_lossy(&a.value).into_owned())
}

/// A `<p>` being read.
#[derive(Default)]
struct Paragraph {
    begin: i64,
    /// Text of a line without word timing.
    plain: String,
    pieces: Vec<Piece>,
    /// Open spans: their times, `None` for one that only groups others.
    spans: Vec<Option<(i64, i64)>>,
    /// Depth inside a translation or romanisation, whose text is not sung.
    skipped: u32,
    /// By language. The last one is being read while `translating`.
    translations: Vec<(String, String)>,
    translating: bool,
}

impl Paragraph {
    fn open_span(&mut self, element: &BytesStart) {
        let role = attribute(element, "ttm:role").unwrap_or_default();
        if self.skipped > 0 || role == "x-translation" || role == "x-roman" {
            if self.skipped == 0
                && role == "x-translation"
                && let Some(language) = attribute(element, "xml:lang")
            {
                self.translations.push((language, String::new()));
                self.translating = true;
            }
            self.skipped += 1;
            return;
        }
        let time = |name| attribute(element, name).and_then(|v| ttml_time(&v));
        self.spans.push(time("begin").zip(time("end")));
    }

    fn text(&mut self, text: &str) {
        if self.skipped > 0 {
            if self.translating
                && let Some((_, translation)) = self.translations.last_mut()
            {
                translation.push_str(text);
            }
            return;
        }
        if let Some(&Some((begin, end))) = self.spans.last() {
            self.pieces.push(Piece::new(begin, end, text));
        } else if let Some(last) = self.pieces.last_mut() {
            // The space between two spans ends the word before it.
            last.text.push_str(text);
        } else {
            self.plain.push_str(text);
        }
    }

    fn finish(self) -> Option<LyricLine> {
        let mut line = if self.pieces.is_empty() {
            let text = one_line(&self.plain);
            (!text.is_empty()).then(|| LyricLine::new(self.begin, text))
        } else {
            line_from_pieces(self.pieces)
        }?;
        let translations = self.translations.into_iter();
        line.translations = translations
            .map(|(language, text)| (language, one_line(&text)))
            .filter(|(_, text)| !text.is_empty())
            .collect();
        Some(line)
    }
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The translations Apple Music lists in the head, for lines named by a key.
#[derive(Default)]
struct HeadTranslations {
    language: Option<String>,
    /// The line whose translation is being read.
    key: Option<String>,
    found: HashMap<String, Vec<(String, String)>>,
}

impl HeadTranslations {
    fn open(&mut self, element: &BytesStart) {
        match element.local_name().as_ref() {
            b"translations" | b"translation" => {
                if let Some(language) = attribute(element, "xml:lang") {
                    self.language = Some(language);
                }
            }
            b"text" => {
                let named = attribute(element, "for").zip(self.language.clone());
                self.key = named.as_ref().map(|(key, _)| key.clone());
                if let Some((key, language)) = named {
                    let line = self.found.entry(key).or_default();
                    line.push((language, String::new()));
                }
            }
            _ => {}
        }
    }

    fn text(&mut self, text: &str) {
        let line = self.key.as_ref().and_then(|key| self.found.get_mut(key));
        if let Some((_, translation)) = line.and_then(|line| line.last_mut()) {
            translation.push_str(text);
        }
    }

    fn close(&mut self, name: &[u8]) {
        match name {
            b"text" => self.key = None,
            // Transliterations after it look the same.
            b"translations" => self.language = None,
            _ => {}
        }
    }
}

/// Apple Music style TTML.
pub fn parse_ttml(document: &str) -> Vec<LyricLine> {
    let mut reader = Reader::from_str(document);
    let mut lines = Vec::new();
    let mut paragraph: Option<Paragraph> = None;
    let mut in_body = false;
    let mut head = HeadTranslations::default();
    loop {
        match reader.read_event() {
            Ok(Event::Start(element)) => match element.name().as_ref() {
                b"body" => in_body = true,
                b"p" if in_body => {
                    let begin = attribute(&element, "begin").and_then(|v| ttml_time(&v));
                    let key = attribute(&element, "itunes:key").unwrap_or_default();
                    paragraph = begin.map(|begin| Paragraph {
                        begin,
                        translations: head.found.remove(&key).unwrap_or_default(),
                        ..Paragraph::default()
                    });
                }
                b"span" if in_body => {
                    if let Some(p) = &mut paragraph {
                        p.open_span(&element);
                    }
                }
                _ if !in_body => head.open(&element),
                _ => {}
            },
            Ok(Event::End(element)) => match element.name().as_ref() {
                b"p" => lines.extend(paragraph.take().and_then(Paragraph::finish)),
                b"span" => {
                    if let Some(p) = &mut paragraph {
                        if p.skipped > 0 {
                            p.skipped -= 1;
                            p.translating &= p.skipped > 0;
                        } else {
                            p.spans.pop();
                        }
                    }
                }
                _ => head.close(element.local_name().as_ref()),
            },
            Ok(Event::Text(text)) => {
                if let Ok(text) = text.decode() {
                    match &mut paragraph {
                        Some(p) => p.text(&text),
                        None => head.text(&text),
                    }
                }
            }
            Ok(Event::GeneralRef(reference)) => {
                if let Ok(name) = reference.decode() {
                    let text = super::unescape(&format!("&{name};"));
                    match &mut paragraph {
                        Some(p) => p.text(&text),
                        None => head.text(&text),
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    with_breaks(lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(line: &LyricLine) -> Vec<(&str, i64, i64)> {
        line.words
            .iter()
            .map(|w| (w.text.as_str(), w.start_ms, w.end_ms))
            .collect()
    }

    #[test]
    fn ttml_keeps_word_times_and_drops_translations() {
        let lines = parse_ttml(
            r#"<tt><head><metadata><p begin="1">no</p></metadata></head><body><div>
<p begin="1:00.0" end="1:02.0"><span begin="60.0" end="60.5">Rock</span> <span begin="60.5" end="61.0">&amp;</span> <span begin="61.0" end="62.0">roll</span><span ttm:role="x-translation">ร็อก</span></p>
<p begin="70" end="71">whole line</p></div></body></tt>"#,
        );
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].text, "Rock & roll");
        assert_eq!(
            words(&lines[0]),
            [("Rock ", 0, 500), ("& ", 500, 1000), ("roll", 1000, 2000)]
        );
        // Eight quiet seconds become a break.
        assert_eq!((lines[1].t_ms, lines[1].text.as_str()), (62_000, ""));
        assert_eq!(lines[2].text, "whole line");
        assert!(lines[2].words.is_empty());
    }

    #[test]
    fn ttml_translations_are_kept_apart_from_the_words() {
        let lines = parse_ttml(
            r#"<tt><head><metadata><iTunesMetadata><translations><translation type="subtitle" xml:lang="en">
<text for="L1">Hello <span>&amp; bye</span></text></translation></translations>
<transliterations><transliteration xml:lang="ja-Latn"><text for="L1">kon</text></transliteration></transliterations>
</iTunesMetadata></metadata></head><body><div>
<p begin="1" end="2" itunes:key="L1"><span begin="1" end="2">今日</span><span ttm:role="x-translation" xml:lang="th">สวัส<span>ดี</span></span><span ttm:role="x-roman" xml:lang="ja">x</span></p>
<p begin="3" end="4" itunes:key="L2">次</p></div></body></tt>"#,
        );
        assert_eq!(lines[0].text, "今日");
        let expected = [("en", "Hello & bye"), ("th", "สวัสดี")];
        assert_eq!(
            lines[0].translations,
            expected.map(|(l, t)| (l.to_string(), t.to_string()))
        );
        assert!(lines[1].translations.is_empty());
    }

    #[test]
    fn yrc_and_krc_word_times() {
        let yrc = parse_pieces(
            "{\"t\":0}\n[1000,900](1000,400,0)Look (1400,500,0)(up)",
            false,
        );
        assert_eq!(yrc[0].text, "Look (up)");
        assert_eq!(words(&yrc[0]), [("Look ", 0, 400), ("(up)", 400, 900)]);
        let krc = parse_pieces("[ar:x]\n[1000,900]<0,400,0>ดาว<400,500,0>เดือน", true);
        assert_eq!(krc[0].text, "ดาวเดือน");
        assert_eq!(words(&krc[0]), [("ดาว", 0, 400), ("เดือน", 400, 900)]);
    }

    #[test]
    fn richsync_words_run_until_the_next() {
        let lines = parse_richsync(
            r#"[{"ts":2.0,"te":4.0,"l":[{"c":"Look","o":0},{"c":" ","o":0.5},{"c":"up","o":1.0}]}]"#,
        );
        assert_eq!(words(&lines[0]), [("Look ", 0, 500), ("up", 1000, 2000)]);
    }
}
