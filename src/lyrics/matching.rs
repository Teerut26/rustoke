//! Cleaning YouTube names, and judging whether a catalog's song is the one wanted.

/// What to look for.
#[derive(Clone, Debug, Default)]
pub struct Query {
    pub title: String,
    pub artist: String,
    pub duration_secs: Option<f64>,
}

impl Query {
    /// The names of a YouTube video, without its decorations.
    pub fn from_video(raw_title: &str, raw_artist: &str, duration_secs: Option<f64>) -> Self {
        let (title, embedded_artist) = clean_youtube_title(raw_title);
        let artist = embedded_artist.unwrap_or_else(|| clean_artist(raw_artist));
        Self {
            title,
            artist,
            duration_secs,
        }
    }

    /// Free text for the searches that take only one box.
    pub fn keywords(&self) -> String {
        format!("{} {}", self.title, self.artist).trim().to_string()
    }
}

/// How well a catalog entry agrees with the query.
#[derive(Clone, Copy, Debug)]
pub struct Fit {
    pub title: bool,
    pub artist: bool,
    /// Difference in length, when both are known.
    pub off_secs: Option<f64>,
    pub score: f64,
}

pub fn fit(query: &Query, title: &str, artist: &str, duration_secs: Option<f64>) -> Fit {
    let want_title = normalize(&query.title);
    let want_artist = normalize(&query.artist);
    let have_title = normalize(title);
    let have_artist = normalize(artist);

    let exact = !want_title.is_empty()
        && (have_title == want_title || normalize(&strip_brackets(title)) == want_title);
    let mut title_ok = exact || similar(&have_title, &want_title);
    let mut artist_ok = contains_either(&have_artist, &want_artist);
    // Many uploads are named "Song - Artist" rather than "Artist - Song".
    if !title_ok && similar(&have_title, &want_artist) && contains_either(&have_artist, &want_title)
    {
        (title_ok, artist_ok) = (true, true);
    }

    let off_secs = match (query.duration_secs, duration_secs) {
        (Some(expected), Some(actual)) if actual > 0.0 => Some((expected - actual).abs()),
        _ => None,
    };
    let mut score = 0.0;
    if title_ok {
        score += if exact { 25.0 } else { 18.0 };
    }
    if artist_ok {
        score += 15.0;
    }
    if let Some(off) = off_secs {
        score += match off {
            d if d <= 2.0 => 30.0,
            d if d <= 5.0 => 15.0,
            d if d <= 10.0 => 5.0,
            _ => -5.0,
        };
    }
    Fit {
        title: title_ok,
        artist: artist_ok,
        off_secs,
        score,
    }
}

/// The `limit` search hits worth downloading lyrics for, best first. `meta`
/// gives a hit's title, artist and length. Other titles are dropped.
pub fn shortlist<T>(
    query: &Query,
    hits: Vec<T>,
    limit: usize,
    meta: impl Fn(&T) -> (String, String, Option<f64>),
) -> Vec<T> {
    let mut ranked: Vec<(f64, T)> = hits
        .into_iter()
        .filter_map(|hit| {
            let (title, artist, duration) = meta(&hit);
            let fit = fit(query, &title, &artist, duration);
            fit.title.then_some((fit.score, hit))
        })
        .collect();
    ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
    ranked.into_iter().take(limit).map(|(_, hit)| hit).collect()
}

fn contains_either(a: &str, b: &str) -> bool {
    !a.is_empty() && !b.is_empty() && (a.contains(b) || b.contains(a))
}

/// One name holds the other and they are not of wildly different lengths.
fn similar(a: &str, b: &str) -> bool {
    let (short, long) = (a.chars().count(), b.chars().count());
    contains_either(a, b) && short.min(long) * 2 >= short.max(long)
}

pub fn normalize(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Words marking a title segment as decoration rather than part of the name.
const TITLE_NOISE: [&str; 8] = [
    "official", "lyric", "audio", "video", "mv", "music", "cover", "remix",
];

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
            if TITLE_NOISE.iter().any(|word| low.contains(word)) {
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
            if !a.is_empty() && !b.is_empty() && a.chars().count() <= 60 && b.chars().count() <= 120
            {
                return (b.to_string(), Some(a.to_string()));
            }
        }
    }
    (cleaned, None)
}

pub fn strip_brackets(s: &str) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;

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
    fn other_songs_are_not_taken_for_the_wanted_one() {
        let query = Query::from_video("Coldplay - Yellow", "", Some(269.0));
        assert!(fit(&query, "Yellow", "Coldplay", Some(268.0)).title);
        assert!(fit(&query, "Yellow (Live)", "Coldplay", None).title);
        assert!(!fit(&query, "Yellow Submarine Medley", "The Beatles", None).title);
        assert!(!fit(&query, "Clocks", "Coldplay", Some(269.0)).title);
    }

    #[test]
    fn swapped_song_and_artist_still_match() {
        let query = Query::from_video("คิดถึง - บอดี้สแลม", "", None);
        let fit = fit(&query, "คิดถึง", "บอดี้สแลม", None);
        assert!(fit.title && fit.artist);
    }
}
