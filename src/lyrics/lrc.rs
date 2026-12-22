//! LRC documents: `[mm:ss.xx] line`.

use crate::model::LyricLine;

/// Maximum length we keep for a lyric line, to avoid pathological displays.
pub const MAX_LINE_CHARS: usize = 300;

/// Parse an LRC document into sorted, timestamped lines.
/// Supports `[mm:ss.xx]`, `[mm:ss.xxx]`, `[mm:ss]`, multiple timestamps per line,
/// optional `[offset:ms]` and strips enhanced-LRC word time tags and HTML-ish tags.
pub fn parse_lrc(input: &str) -> Vec<LyricLine> {
    let mut lines: Vec<LyricLine> = Vec::new();
    let mut offset_ms: i64 = 0;

    for raw in input.lines() {
        let mut rest = raw.trim();
        if rest.is_empty() {
            continue;
        }
        let mut own_times: Vec<i64> = Vec::new();
        // Consume leading tag groups like [00:12.34] or metadata [ar:...]
        while let Some(stripped) = rest.strip_prefix('[') {
            let Some(end) = stripped.find(']') else { break };
            let tag = &stripped[..end];
            rest = stripped[end + 1..].trim_start();
            if let Some(ms) = parse_timestamp_tag(tag) {
                own_times.push(ms);
            } else if let Some(ms) = tag
                .strip_prefix("offset:")
                .and_then(|value| value.trim().parse().ok())
            {
                offset_ms = ms;
            }
            // else: metadata tag, ignore
        }
        if own_times.is_empty() {
            continue;
        }
        let text = clean_lyric_text(rest);
        if text.is_empty() {
            continue;
        }
        for t in own_times {
            lines.push(LyricLine::new(t, text.clone()));
        }
    }

    if offset_ms != 0 {
        for line in &mut lines {
            line.t_ms = (line.t_ms - offset_ms).max(0);
        }
    }

    lines.sort_by_key(|l| l.t_ms);
    // Drop exact-duplicate consecutive timestamps (common in karaoke-style LRC)
    lines.dedup_by(|a, b| a.t_ms == b.t_ms && a.text == b.text);
    lines
}

fn parse_timestamp_tag(tag: &str) -> Option<i64> {
    let (mm, rest) = tag.split_once(':')?;
    if mm.is_empty() || !mm.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let minutes: i64 = mm.parse().ok()?;
    let (ss, frac) = match rest.split_once('.') {
        Some((s, f)) => (s, Some(f)),
        None => (rest, None),
    };
    if ss.is_empty() || !ss.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let seconds: i64 = ss.parse().ok()?;
    let frac_ms = match frac {
        Some(f) if !f.is_empty() && f.chars().all(|c| c.is_ascii_digit()) => {
            let mut digits: String = f.chars().take(3).collect();
            while digits.len() < 3 {
                digits.push('0');
            }
            digits.parse::<i64>().ok()?
        }
        Some(_) => return None,
        None => 0,
    };
    Some((minutes * 60 + seconds) * 1000 + frac_ms)
}

fn clean_lyric_text(text: &str) -> String {
    // Remove enhanced LRC word timestamps like <00:12.34>
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '<' {
            let mut candidate = String::new();
            candidate.push(c);
            let mut closed = false;
            while let Some(&nc) = chars.peek() {
                candidate.push(nc);
                chars.next();
                if nc == '>' {
                    closed = true;
                    break;
                }
                if candidate.len() > 16 {
                    break;
                }
            }
            if closed && parse_timestamp_tag(&candidate[1..candidate.len() - 1]).is_some() {
                continue;
            }
            out.push_str(&candidate);
        } else {
            out.push(c);
        }
    }
    let cleaned: String = out.split_whitespace().collect::<Vec<_>>().join(" ");
    cleaned.chars().take(MAX_LINE_CHARS).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_basic_lrc() {
        let lrc = "\
[ar:Artist]
[ti:Song]
[offset:500]
[00:01.50]First line
[00:05.00][00:10.25]Chorus line
[00:08]Middle
[00:12.34] <00:12.35>Enhanced <00:12.80>line
";
        let lines = parse_lrc(lrc);
        assert_eq!(lines.len(), 5);
        assert_eq!(lines[0].t_ms, 1000);
        assert_eq!(lines[0].text, "First line");
        assert_eq!(lines[1].t_ms, 4500);
        assert_eq!(lines[1].text, "Chorus line");
        assert_eq!(lines[2].t_ms, 7500);
        assert_eq!(lines[3].t_ms, 9750);
        assert_eq!(lines[4].t_ms, 11840);
        assert_eq!(lines[4].text, "Enhanced line");
    }

    #[test]
    fn parse_hundredths_vs_thousandths() {
        assert_eq!(parse_timestamp_tag("00:05.1"), Some(5100));
        assert_eq!(parse_timestamp_tag("00:05.12"), Some(5120));
        assert_eq!(parse_timestamp_tag("00:05.123"), Some(5123));
        assert_eq!(parse_timestamp_tag("01:02"), Some(62000));
        assert_eq!(parse_timestamp_tag("ar:someone"), None);
        assert_eq!(parse_timestamp_tag("00:aa.12"), None);
    }
}
