//! Lyrics lookup: every provider is asked at once. LRCLIB wins if it has the
//! song with timed lines, otherwise the best answer does.

mod lrc;
pub mod matching;
mod providers;
mod timing;
mod translate;
mod translation_cache;

use std::cmp::Ordering;
use std::time::Duration;

use crate::model::{LyricLine, Lyrics};

pub use lrc::parse_lrc;
pub use matching::Query;
pub use providers::Provider;
pub use translate::{Language, Translation, translate};
pub use translation_cache::sweep as sweep_translations;

/// A provider slower than this is left out.
const PROVIDER_TIMEOUT: Duration = Duration::from_secs(12);
/// Most results listed in the lyrics dialog.
const MAX_RESULTS: usize = 80;

/// What a provider has for one recording.
#[derive(Clone, Debug, Default)]
pub struct Found {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_secs: Option<f64>,
    pub synced: Vec<LyricLine>,
    pub plain: Option<String>,
}

impl Found {
    pub fn has_words(&self) -> bool {
        self.synced.iter().any(|line| !line.words.is_empty())
    }
}

/// A selectable search result.
#[derive(Clone, Debug)]
pub struct LyricsCandidate {
    pub source: Provider,
    pub found: Found,
    fit: matching::Fit,
    pub score: f64,
}

impl LyricsCandidate {
    fn new(source: Provider, mut found: Found, query: &Query) -> Option<Self> {
        drop_credits(&mut found.synced, query);
        found.plain = found
            .plain
            .map(|plain| plain.trim().to_string())
            .filter(|plain| !plain.is_empty());
        if found.synced.is_empty() && found.plain.is_none() {
            return None;
        }
        let fit = matching::fit(query, &found.title, &found.artist, found.duration_secs);
        let timing = if found.has_words() {
            65.0
        } else if !found.synced.is_empty() {
            50.0
        } else {
            10.0
        };
        Some(Self {
            source,
            found,
            fit,
            score: fit.score + timing,
        })
    }

    pub fn to_lyrics(&self) -> Lyrics {
        Lyrics {
            synced: self.found.synced.clone(),
            plain: self.found.plain.clone(),
        }
    }

    /// How sure it is that this is the wanted recording: 2, 1, or 0 for not.
    fn confidence(&self) -> u8 {
        let fit = self.fit;
        let near = fit.off_secs.is_none_or(|off| off <= 10.0);
        let close = fit.off_secs.is_some_and(|off| off <= 3.0);
        if fit.title && near && (fit.artist || close) {
            2
        } else if fit.title && fit.artist {
            1
        } else {
            0
        }
    }

    /// Best first: the wanted recording, then lines with times over plain text,
    /// then LRCLIB over the others, whether or not they time each word.
    fn order(&self, other: &Self) -> Ordering {
        let rank = |c: &Self| {
            let timed = !c.found.synced.is_empty();
            (c.confidence(), timed, c.source == Provider::Lrclib)
        };
        rank(other)
            .cmp(&rank(self))
            .then(other.score.total_cmp(&self.score))
    }
}

/// Song headers and credits that some catalogs put in as timed lines.
fn drop_credits(lines: &mut Vec<LyricLine>, query: &Query) {
    const CREDITS: [&str; 16] = [
        "作词",
        "作詞",
        "作曲",
        "编曲",
        "編曲",
        "制作人",
        "词",
        "詞",
        "曲",
        "작사",
        "작곡",
        "편곡",
        "lyrics by",
        "composed by",
        "written by",
        "producer",
    ];
    let title = matching::normalize(&query.title);
    let artist = matching::normalize(&query.artist);
    let is_credit = |line: &LyricLine| {
        let text = line.text.trim().to_lowercase();
        let labelled = CREDITS.iter().any(|label| {
            text.strip_prefix(label)
                .is_some_and(|rest| rest.trim_start().starts_with([':', '：']))
        }) || text.starts_with("lyrics by ")
            || text.starts_with("composed by ");
        let named = matching::normalize(&text);
        let header = !title.is_empty()
            && !artist.is_empty()
            && named.contains(&title)
            && named.contains(&artist);
        labelled || header
    };
    let leading = lines
        .iter()
        .take_while(|line| line.text.trim().is_empty() || is_credit(line))
        .count();
    lines.drain(..leading);
}

fn best(candidates: &[LyricsCandidate]) -> Option<&LyricsCandidate> {
    // Of equals, the first wins: providers are listed in order of preference.
    candidates
        .iter()
        .filter(|c| c.confidence() > 0)
        .min_by(|a, b| a.order(b))
}

/// Ask every provider at once. Returns the candidates, best first, and the
/// providers that could not answer.
async fn gather(http: &reqwest::Client, query: &Query) -> (Vec<LyricsCandidate>, Vec<Provider>) {
    let tasks: Vec<_> = Provider::ALL
        .into_iter()
        .map(|provider| {
            let (http, query) = (http.clone(), query.clone());
            let task = tokio::spawn(async move {
                tokio::time::timeout(PROVIDER_TIMEOUT, provider.search(&http, &query)).await
            });
            (provider, task)
        })
        .collect();
    let mut candidates = Vec::new();
    let mut failed = Vec::new();
    for (provider, task) in tasks {
        match task.await {
            Ok(Ok(Ok(found))) => candidates.extend(
                found
                    .into_iter()
                    .filter_map(|found| LyricsCandidate::new(provider, found, query)),
            ),
            _ => failed.push(provider),
        }
    }
    candidates.sort_by(LyricsCandidate::order);
    (candidates, failed)
}

/// The best lyrics any provider has. Network failures are non-fatal: returns
/// empty lyrics.
pub async fn fetch_lyrics(
    http: &reqwest::Client,
    raw_title: &str,
    raw_artist: &str,
    duration_secs: Option<f64>,
) -> (Lyrics, Option<Provider>) {
    let query = Query::from_video(raw_title, raw_artist, duration_secs);
    let (candidates, _) = gather(http, &query).await;
    if let Some(found) = best(&candidates) {
        return (found.to_lyrics(), Some(found.source));
    }
    // Odd YouTube naming: LRCLIB's free search over the raw title.
    let raw = Query {
        title: format!("{raw_title} {raw_artist}").trim().to_string(),
        artist: String::new(),
        duration_secs,
    };
    let found = Provider::Lrclib
        .search(http, &raw)
        .await
        .unwrap_or_default()
        .into_iter()
        .filter_map(|found| LyricsCandidate::new(Provider::Lrclib, found, &query))
        .filter(|c| c.score > 0.0)
        .max_by(|a, b| a.score.total_cmp(&b.score));
    match found {
        Some(found) => (found.to_lyrics(), Some(found.source)),
        None => (Lyrics::default(), None),
    }
}

/// Search by hand and return ranked, selectable results, with the providers
/// that could not answer.
pub async fn search_lyrics(
    http: &reqwest::Client,
    query: Query,
) -> Result<(Vec<LyricsCandidate>, Vec<Provider>), String> {
    if query.title.trim().is_empty() {
        return Err("กรุณาพิมพ์ชื่อเพลง".to_string());
    }
    let (mut candidates, failed) = gather(http, &query).await;
    if candidates.is_empty() && failed.len() == Provider::ALL.len() {
        return Err("เชื่อมต่อแหล่งเนื้อเพลงไม่ได้เลย — ตรวจสอบอินเทอร์เน็ต".to_string());
    }
    candidates.truncate(MAX_RESULTS);
    Ok((candidates, failed))
}

/// Decode the XML and HTML entities that turn up in lyrics.
fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let entity = rest.find(';').filter(|&end| end <= 10).and_then(|end| {
            let decoded = match &rest[1..end] {
                "amp" => '&',
                "lt" => '<',
                "gt" => '>',
                "quot" => '"',
                "apos" => '\'',
                "nbsp" => ' ',
                number => {
                    let number = number.strip_prefix('#')?;
                    let code = match number.strip_prefix(['x', 'X']) {
                        Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                        None => number.parse().ok()?,
                    };
                    char::from_u32(code)?
                }
            };
            Some((decoded, end))
        });
        match entity {
            Some((decoded, end)) => {
                out.push(decoded);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(artist: &str, duration: f64, lrc: &str) -> Found {
        Found {
            title: "Song".into(),
            artist: artist.into(),
            duration_secs: Some(duration),
            synced: parse_lrc(lrc),
            ..Found::default()
        }
    }

    fn candidate(source: Provider, found: Found) -> LyricsCandidate {
        let query = Query::from_video("Artist - Song", "", Some(200.0));
        LyricsCandidate::new(source, found, &query).unwrap()
    }

    #[test]
    fn the_right_length_and_word_timing_win() {
        let mut words = found("Artist", 201.0, "[00:01.00]hi");
        words.synced = timing::parse_pieces("[1000,500](1000,500,0)hi", false);
        let candidates = [
            candidate(Provider::Lrclib, found("Artist", 260.0, "[00:01.00]hi")),
            candidate(Provider::Netease, found("Artist", 200.0, "[00:01.00]hi")),
            candidate(Provider::Kugou, words),
        ];
        assert_eq!(best(&candidates).unwrap().source, Provider::Kugou);
    }

    #[test]
    fn lrclib_wins_when_it_has_the_song_with_times() {
        let mut words = found("Artist", 200.0, "[00:01.00]hi");
        words.synced = timing::parse_pieces("[1000,500](1000,500,0)hi", false);
        let other = candidate(Provider::BiniLyrics, words);
        let lrclib = |lrc| candidate(Provider::Lrclib, found("Artist", 203.0, lrc));
        let candidates = [other.clone(), lrclib("[00:01.00]hi")];
        assert_eq!(best(&candidates).unwrap().source, Provider::Lrclib);

        // Without times it only wins over others that have none either.
        let plain = |source, secs| {
            let mut plain = found("Artist", secs, "");
            plain.plain = Some("hi".into());
            candidate(source, plain)
        };
        let lrclib = plain(Provider::Lrclib, 203.0);
        let candidates = [other, lrclib.clone()];
        assert_eq!(best(&candidates).unwrap().source, Provider::BiniLyrics);
        let candidates = [plain(Provider::Genie, 200.0), lrclib];
        assert_eq!(best(&candidates).unwrap().source, Provider::Lrclib);
    }

    #[test]
    fn a_stranger_is_never_picked_automatically() {
        let mut other = found("Someone", 300.0, "[00:01.00]hi");
        other.title = "Another".into();
        assert!(best(&[candidate(Provider::Netease, other)]).is_none());
    }

    #[test]
    fn credit_lines_are_dropped() {
        let lrc = "[00:00.00]Song - Artist\n[00:01.00]作词：someone\n[00:09.00]hello";
        let c = candidate(Provider::Qq, found("Artist", 200.0, lrc));
        assert_eq!(c.found.synced.len(), 1);
    }

    #[test]
    fn entities_are_decoded() {
        assert_eq!(unescape("a &amp; b &#39;c&#x27; & d"), "a & b 'c' & d");
    }

    #[tokio::test]
    async fn search_rejects_empty_query() {
        let http = reqwest::Client::new();
        assert!(search_lyrics(&http, Query::default()).await.is_err());
    }

    #[tokio::test]
    #[ignore = "hits the live lyrics providers"]
    async fn live_fetch_yellow_has_synced_lyrics() {
        let http = reqwest::Client::new();
        let (lyrics, source) = fetch_lyrics(
            &http,
            "Coldplay - Yellow (Official Video)",
            "Coldplay",
            Some(269.0),
        )
        .await;
        println!("source={source:?} lines={}", lyrics.synced.len());
        assert!(
            !lyrics.synced.is_empty(),
            "expected synced lyrics for Yellow"
        );
        assert!(
            lyrics
                .synced
                .iter()
                .any(|l| l.text.to_lowercase().contains("yellow"))
        );
    }

    #[tokio::test]
    #[ignore = "hits the live lyrics providers"]
    async fn live_every_provider() {
        let http = reqwest::Client::new();
        for (title, artist, secs) in [("Yellow", "Coldplay", 269.0), ("晴天", "周杰伦", 269.0)]
        {
            let query = Query {
                title: title.into(),
                artist: artist.into(),
                duration_secs: Some(secs),
            };
            println!("== {title}");
            for provider in Provider::ALL {
                match provider.search(&http, &query).await {
                    Ok(found) => {
                        let first = found.first();
                        println!(
                            "{}: {} result(s), lines={} words={} first={:?}",
                            provider.name(),
                            found.len(),
                            first.map_or(0, |f| f.synced.len()),
                            first.is_some_and(Found::has_words),
                            first.and_then(|f| f.synced.first()).map(|l| &l.text),
                        );
                    }
                    Err(err) => println!("{}: ERROR {err}", provider.name()),
                }
            }
        }
    }
}
