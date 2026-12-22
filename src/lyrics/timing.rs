//! The word-timed formats: TTML, NetEase's yrc and KuGou's krc, and
//! Musixmatch's richsync.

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
    /// Depth inside a translation or romanisation, whose text is left out.
    skipped: u32,
}

impl Paragraph {
    fn open_span(&mut self, element: &BytesStart) {
        let role = attribute(element, "ttm:role").unwrap_or_default();
        if self.skipped > 0 || role == "x-translation" || role == "x-roman" {
            self.skipped += 1;
            return;
        }
        let time = |name| attribute(element, name).and_then(|v| ttml_time(&v));
        self.spans.push(time("begin").zip(time("end")));
    }

    fn text(&mut self, text: &str) {
        if self.skipped > 0 {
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
        if !self.pieces.is_empty() {
            return line_from_pieces(self.pieces);
        }
        let text = self.plain.split_whitespace().collect::<Vec<_>>().join(" ");
        (!text.is_empty()).then(|| LyricLine::new(self.begin, text))
    }
}

/// Apple Music style TTML.
pub fn parse_ttml(document: &str) -> Vec<LyricLine> {
    let mut reader = Reader::from_str(document);
    let mut lines = Vec::new();
    let mut paragraph: Option<Paragraph> = None;
    let mut in_body = false;
    loop {
        match reader.read_event() {
            Ok(Event::Start(element)) => match element.name().as_ref() {
                b"body" => in_body = true,
                b"p" if in_body => {
                    let begin = attribute(&element, "begin").and_then(|v| ttml_time(&v));
                    paragraph = begin.map(|begin| Paragraph {
                        begin,
                        ..Paragraph::default()
                    });
                }
                b"span" => {
                    if let Some(p) = &mut paragraph {
                        p.open_span(&element);
                    }
                }
                _ => {}
            },
            Ok(Event::End(element)) => match element.name().as_ref() {
                b"p" => lines.extend(paragraph.take().and_then(Paragraph::finish)),
                b"span" => {
                    if let Some(p) = &mut paragraph {
                        if p.skipped > 0 {
                            p.skipped -= 1;
                        } else {
                            p.spans.pop();
                        }
                    }
                }
                _ => {}
            },
            Ok(Event::Text(text)) => {
                if let (Some(p), Ok(text)) = (&mut paragraph, text.decode()) {
                    p.text(&text);
                }
            }
            Ok(Event::GeneralRef(reference)) => {
                if let (Some(p), Ok(name)) = (&mut paragraph, reference.decode()) {
                    p.text(&super::unescape(&format!("&{name};")));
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
