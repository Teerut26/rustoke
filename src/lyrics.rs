use std::time::Duration;

use serde::Deserialize;

use crate::model::{LyricLine, Lyrics};

/// Maximum length we keep for a lyric line, to avoid pathological displays.
const MAX_LINE_CHARS: usize = 300;

#[derive(Clone, Debug, Default, Deserialize)]
struct LrcLibItem {
    #[serde(default)]
    id: Option<i64>,
    #[serde(default)]
    #[serde(rename = "trackName")]
    track_name: Option<String>,
    #[serde(default)]
    #[serde(rename = "artistName")]
    artist_name: Option<String>,
    #[serde(default)]
    #[serde(rename = "albumName")]
    album_name: Option<String>,
    #[serde(default)]
    duration: Option<f64>,
    #[serde(default)]
    #[serde(rename = "syncedLyrics")]
    synced_lyrics: Option<String>,
    #[serde(default)]
    #[serde(rename = "plainLyrics")]
    plain_lyrics: Option<String>,
    #[serde(default)]
    instrumental: bool,
}

/// A selectable LRCLIB search result, including parsed lyrics ready to apply.
#[derive(Clone, Debug)]
pub struct LyricsCandidate {
    pub id: Option<i64>,
    pub track_name: String,
    pub artist_name: String,
    pub album_name: String,
    pub duration_secs: Option<f64>,
    pub synced: Vec<LyricLine>,
    pub plain: Option<String>,
    pub score: f64,
}

impl LyricsCandidate {
    pub fn has_synced(&self) -> bool {
        !self.synced.is_empty()
    }

    pub fn to_lyrics(&self) -> Lyrics {
        Lyrics {
            synced: self.synced.clone(),
            plain: self.plain.clone(),
        }
    }
}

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
            } else if let Some(val) = tag.strip_prefix("offset:") {
                if let Ok(v) = val.trim().parse::<i64>() {
                    offset_ms = v;
                }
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
            lines.push(LyricLine { t_ms: t, text: text.clone() });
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

/// Strip common YouTube title decorations and return (title, optional embedded artist).
/// Handles forms such as:
///   "Artist - Song (Official Music Video)"
///   "Song [Official Audio] | Artist"
///   "Artist – Song (Lyrics)"
pub fn clean_youtube_title(raw_title: &str) -> (String, Option<String>) {
    let mut title = raw_title.trim().to_string();
    // Cut at common separators like "| Official Video" or "// Lyrics"
    for marker in [" | ", " // ", "｜"] {
        if let Some((left, right)) = title.rsplit_once(marker) {
            let low = right.to_ascii_lowercase();
            if low.contains("official")
                || low.contains("lyric")
                || low.contains("audio")
                || low.contains("video")
                || low.contains("mv")
                || low.contains("music")
                || low.contains("cover")
                || low.contains("remix")
            {
                title = left.trim().to_string();
            }
        }
    }
    let mut cleaned = strip_brackets(&title);
    cleaned = cleaned
        .trim_matches(|c: char| " -–—|:".contains(c) || c.is_whitespace())
        .to_string();
    if cleaned.is_empty() {
        cleaned = title;
    }

    // Split embedded "Artist - Song" if present.
    for sep in [" - ", " – ", " — "] {
        if let Some((a, b)) = cleaned.split_once(sep) {
            let a = a.trim();
            let b = b.trim();
            if !a.is_empty() && !b.is_empty() && a.chars().count() <= 60 && b.chars().count() <= 120 {
                return (b.to_string(), Some(a.to_string()));
            }
        }
    }
    (cleaned, None)
}

fn strip_brackets(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut depth_paren = 0i32;
    let mut depth_square = 0i32;
    let mut depth_cjk = 0i32;
    for c in s.chars() {
        match c {
            '(' | '（' => depth_paren += 1,
            ')' | '）' => depth_paren = (depth_paren - 1).max(0),
            '[' | '【' => depth_square += 1,
            ']' | '】' => depth_square = (depth_square - 1).max(0),
            '「' => depth_cjk += 1,
            '」' => depth_cjk = (depth_cjk - 1).max(0),
            _ => {
                if depth_paren == 0 && depth_square == 0 && depth_cjk == 0 {
                    out.push(c);
                }
            }
        }
    }
    out
}

fn clean_artist(raw: &str) -> String {
    let mut a = raw.trim().to_string();
    for suffix in [" - Topic", " - topic", "VEVO", " Official", " OFFICIAL"] {
        if let Some(stripped) = a.strip_suffix(suffix) {
            a = stripped.trim().to_string();
        }
    }
    a.trim_start_matches("Official ").trim().to_string()
}

fn normalize_for_match(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn score_item(item: &LrcLibItem, track: &str, artist: &str, duration: Option<f64>) -> f64 {
    let mut score = 0.0f64;
    let has_synced = item
        .synced_lyrics
        .as_deref()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);
    let has_plain = item
        .plain_lyrics
        .as_deref()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);
    if has_synced {
        score += 50.0;
    } else if has_plain {
        score += 10.0;
    }
    let t_norm = normalize_for_match(track);
    let a_norm = normalize_for_match(artist);
    if let Some(it) = &item.track_name {
        let it_norm = normalize_for_match(it);
        if !t_norm.is_empty() && (it_norm == t_norm || it_norm.contains(&t_norm) || t_norm.contains(&it_norm)) {
            score += 25.0;
        }
    }
    if let Some(ia) = &item.artist_name {
        let ia_norm = normalize_for_match(ia);
        if !a_norm.is_empty() && !ia_norm.is_empty() && (ia_norm.contains(&a_norm) || a_norm.contains(&ia_norm)) {
            score += 15.0;
        }
    }
    if let (Some(expected), Some(actual)) = (duration, item.duration) {
        let diff = (expected - actual).abs();
        if diff <= 2.0 {
            score += 30.0;
        } else if diff <= 5.0 {
            score += 15.0;
        } else if diff <= 10.0 {
            score += 5.0;
        } else {
            score -= 5.0;
        }
    }
    score
}

fn candidates_from_items(
    items: Vec<LrcLibItem>,
    track: &str,
    artist: &str,
    duration: Option<f64>,
) -> Vec<LyricsCandidate> {
    let mut out: Vec<LyricsCandidate> = items
        .into_iter()
        .filter_map(|item| {
            if item.instrumental {
                return None;
            }
            let score = score_item(&item, track, artist, duration);
            let synced = item
                .synced_lyrics
                .as_deref()
                .map(parse_lrc)
                .unwrap_or_default();
            let plain = item
                .plain_lyrics
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());
            if synced.is_empty() && plain.is_none() {
                return None;
            }
            Some(LyricsCandidate {
                id: item.id,
                track_name: item
                    .track_name
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| "(ไม่ทราบชื่อเพลง)".to_string()),
                artist_name: item
                    .artist_name
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| "ไม่ทราบศิลปิน".to_string()),
                album_name: item.album_name.unwrap_or_default(),
                duration_secs: item.duration,
                synced,
                plain,
                score,
            })
        })
        .collect();
    // Stable sort keeps LRCLIB's order for equal scores.
    out.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    out
}

fn best_from_items(items: Vec<LrcLibItem>, track: &str, artist: &str, duration: Option<f64>) -> Option<(Lyrics, f64)> {
    candidates_from_items(items, track, artist, duration)
        .into_iter()
        .find(|c| c.score > 0.0)
        .map(|c| {
            let lyrics = c.to_lyrics();
            (lyrics, c.score)
        })
}

/// Fetch lyrics from LRCLIB. Network failures are non-fatal: returns empty lyrics.
pub async fn fetch_lyrics(
    http: &reqwest::Client,
    raw_title: &str,
    raw_artist: &str,
    duration_secs: Option<f64>,
) -> Lyrics {
    let (track, embedded_artist) = clean_youtube_title(raw_title);
    let artist_from_channel = clean_artist(raw_artist);
    let artist = embedded_artist.unwrap_or(artist_from_channel);

    // Attempt 1: structured track_name + artist_name query.
    if let Some(found) = lrclib_search(
        http,
        &[("track_name", track.as_str()), ("artist_name", artist.as_str())],
        &track,
        &artist,
        duration_secs,
    )
    .await
    {
        return found;
    }

    // Attempt 2: general query built from the raw title (handles odd YouTube naming).
    let query = format!("{raw_title} {raw_artist}");
    if let Some(found) = lrclib_search(
        http,
        &[("q", query.trim())],
        &track,
        &artist,
        duration_secs,
    )
    .await
    {
        return found;
    }

    // Attempt 3: track name only in q.
    if let Some(found) = lrclib_search(
        http,
        &[("q", track.as_str())],
        &track,
        &artist,
        duration_secs,
    )
    .await
    {
        return found;
    }

    Lyrics::default()
}

const LRCLIB_SEARCH_URL: &str = "https://lrclib.net/api/search";
const LRCLIB_USER_AGENT: &str = "Rustoke/0.1 (karaoke desktop app)";

async fn lrclib_search_items(
    http: &reqwest::Client,
    params: &[(&str, &str)],
) -> Result<Vec<LrcLibItem>, String> {
    let mut last_error = String::new();
    for attempt in 0..2u8 {
        let resp = http
            .get(LRCLIB_SEARCH_URL)
            .header("User-Agent", LRCLIB_USER_AGENT)
            .header("Accept", "application/json")
            .query(params)
            .timeout(Duration::from_secs(12))
            .send()
            .await
            .map_err(|e| format!("เชื่อมต่อ LRCLIB ไม่สำเร็จ: {e}"))?;
        let status = resp.status();
        if status.is_success() {
            return resp
                .json::<Vec<LrcLibItem>>()
                .await
                .map_err(|e| format!("อ่านข้อมูลจาก LRCLIB ไม่สำเร็จ: {e}"));
        }
        let retryable = status.as_u16() == 429 || status.is_server_error();
        last_error = if status.as_u16() == 429 {
            "LRCLIB จำกัดการเรียก (429) — ลองใหม่อีกครั้งภายหลัง".to_string()
        } else {
            format!("LRCLIB ตอบสถานะ {status}")
        };
        if !retryable || attempt == 1 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(650)).await;
    }
    Err(last_error)
}

/// Search LRCLIB manually and return ranked, selectable results.
pub async fn search_lyrics(
    http: &reqwest::Client,
    raw_query: &str,
    duration_secs: Option<f64>,
) -> Result<Vec<LyricsCandidate>, String> {
    let query = raw_query.trim();
    if query.is_empty() {
        return Err("กรุณาพิมพ์ชื่อเพลงหรือศิลปิน".to_string());
    }
    let items = lrclib_search_items(http, &[("q", query)]).await?;
    let mut candidates = candidates_from_items(items, query, "", duration_secs);
    candidates.truncate(40);
    Ok(candidates)
}

async fn lrclib_search(
    http: &reqwest::Client,
    params: &[(&str, &str)],
    track: &str,
    artist: &str,
    duration_secs: Option<f64>,
) -> Option<Lyrics> {
    let items = lrclib_search_items(http, params).await.ok()?;
    best_from_items(items, track, artist, duration_secs).map(|(l, _)| l)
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

    #[test]
    fn clean_titles() {
        assert_eq!(
            clean_youtube_title("Coldplay - Yellow (Official Video)"),
            ("Yellow".to_string(), Some("Coldplay".to_string()))
        );
        let (t, a) = clean_youtube_title("Shape of You [Official Lyric Video]");
        assert_eq!(t, "Shape of You");
        assert!(a.is_none());
        let (t, a) = clean_youtube_title("Rolling in the Deep | Adele Official");
        assert_eq!(t, "Rolling in the Deep");
        assert!(a.is_none());
    }

    #[test]
    fn choose_best_prefers_synced_and_duration() {
        let items = vec![
            LrcLibItem {
                track_name: Some("Song".into()),
                artist_name: Some("Artist".into()),
                duration: Some(200.0),
                synced_lyrics: None,
                plain_lyrics: Some("plain".into()),
                ..Default::default()
            },
            LrcLibItem {
                track_name: Some("Song".into()),
                artist_name: Some("Artist".into()),
                duration: Some(201.0),
                synced_lyrics: Some("[00:01.00]hi".into()),
                plain_lyrics: None,
                ..Default::default()
            },
        ];
        let (lyrics, _) = best_from_items(items, "Song", "Artist", Some(200.0)).unwrap();
        assert_eq!(lyrics.synced.len(), 1);
    }

    #[test]
    fn manual_candidates_rank_and_filter() {
        let items = vec![
            LrcLibItem {
                id: Some(1),
                track_name: Some("Song".into()),
                artist_name: Some("Artist".into()),
                duration: Some(50.0),
                plain_lyrics: Some("plain only".into()),
                ..Default::default()
            },
            LrcLibItem {
                id: Some(2),
                track_name: Some("Song".into()),
                artist_name: Some("Artist".into()),
                duration: Some(201.0),
                synced_lyrics: Some("[00:01.00]hi".into()),
                ..Default::default()
            },
            LrcLibItem {
                id: Some(3),
                track_name: Some("Song".into()),
                artist_name: Some("Artist".into()),
                duration: Some(200.0),
                synced_lyrics: None,
                plain_lyrics: None,
                ..Default::default()
            },
        ];
        let candidates = candidates_from_items(items, "Song", "Artist", Some(200.0));
        assert_eq!(candidates.len(), 2);
        assert_eq!(candidates[0].id, Some(2));
        assert!(candidates[0].has_synced());
        assert_eq!(candidates[0].to_lyrics().synced.len(), 1);
        assert_eq!(candidates[1].id, Some(1));
        assert_eq!(candidates[1].to_lyrics().plain.as_deref(), Some("plain only"));
    }

    #[tokio::test]
    async fn search_rejects_empty_query() {
        let http = reqwest::Client::new();
        assert!(search_lyrics(&http, "   ", None).await.is_err());
    }

    #[tokio::test]
    #[ignore = "hits the live lrclib.net API"]
    async fn live_fetch_yellow_has_synced_lyrics() {
        let http = reqwest::Client::new();
        let lyrics = fetch_lyrics(
            &http,
            "Coldplay - Yellow (Official Video)",
            "Coldplay",
            Some(273.0),
        )
        .await;
        println!(
            "synced lines={} plain={}",
            lyrics.synced.len(),
            lyrics.plain.is_some()
        );
        assert!(
            !lyrics.synced.is_empty(),
            "expected synced lyrics from LRCLIB for Yellow"
        );
        assert!(lyrics.synced.iter().any(|l| l.text.to_lowercase().contains("yellow")));
    }
}
