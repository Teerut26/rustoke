//! BiniLyrics: word-timed Apple Music TTML. The search answers with a link to
//! each recording's file.

use super::{Found, PER_PROVIDER, Query, json, string, text};
use crate::lyrics::matching::shortlist;
use crate::lyrics::timing::parse_ttml;

const SEARCH_URL: &str = "https://lyrics-api.binimum.org/";

pub async fn search(http: &reqwest::Client, query: &Query) -> Result<Vec<Found>, String> {
    let mut params = vec![("track", query.title.clone())];
    if !query.artist.is_empty() {
        params.push(("artist", query.artist.clone()));
    }
    if let Some(secs) = query.duration_secs {
        params.push(("duration", (secs.round() as i64).to_string()));
    }
    let root = json(http.get(SEARCH_URL).query(&params)).await?;
    let hits = root["results"].as_array().cloned().unwrap_or_default();
    let hits = shortlist(query, hits, PER_PROVIDER, |hit| {
        (
            string(&hit["track_name"]),
            string(&hit["artist_name"]),
            hit["duration"].as_f64(),
        )
    });
    let mut out = Vec::new();
    for hit in hits {
        let url = string(&hit["lyricsUrl"]);
        if !url.starts_with("https://") {
            continue;
        }
        let Ok(document) = text(http.get(url)).await else {
            continue;
        };
        out.push(Found {
            title: string(&hit["track_name"]),
            artist: string(&hit["artist_name"]),
            album: string(&hit["album_name"]),
            duration_secs: hit["duration"].as_f64(),
            synced: parse_ttml(&document),
            plain: None,
        });
    }
    Ok(out)
}
