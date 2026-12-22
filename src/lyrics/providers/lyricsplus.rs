//! LyricsPlus (YouLy+): community servers that match the song themselves and
//! answer with lines, often with their syllables timed.

use serde_json::Value;

use super::{Found, Query, json, string};
use crate::lyrics::timing::{Piece, line_from_pieces, with_breaks};
use crate::model::LyricLine;

/// Tried in turn.
const SERVERS: [&str; 2] = [
    "https://lyricsplus.binimum.org",
    "https://lyricsplus.prjktla.my.id",
];

pub async fn search(http: &reqwest::Client, query: &Query) -> Result<Vec<Found>, String> {
    let mut params = vec![
        ("title", query.title.clone()),
        ("artist", query.artist.clone()),
    ];
    if let Some(secs) = query.duration_secs {
        params.push(("duration", (secs.round() as i64).to_string()));
    }
    let mut error = String::new();
    for server in SERVERS {
        match json(http.get(format!("{server}/v2/lyrics/get")).query(&params)).await {
            Ok(root) => return Ok(found(&root, query).into_iter().collect()),
            // Not found is an answer, not a failure.
            Err(err) if err.starts_with("HTTP 404") => return Ok(Vec::new()),
            Err(err) => error = err,
        }
    }
    Err(error)
}

fn found(root: &Value, query: &Query) -> Option<Found> {
    let lines = root["lyrics"].as_array()?;
    let metadata = &root["metadata"];
    let named = |key: &str, fallback: &str| {
        let value = string(&metadata[key]);
        if value.is_empty() {
            fallback.to_string()
        } else {
            value
        }
    };
    let mut found = Found {
        title: named("title", &query.title),
        artist: named("artist", &query.artist),
        album: named("album", ""),
        ..Found::default()
    };
    if root["type"] == "None" {
        let plain: Vec<_> = lines.iter().filter_map(|l| l["text"].as_str()).collect();
        found.plain = Some(plain.join("\n"));
    } else {
        found.synced = with_breaks(lines.iter().filter_map(line).collect());
    }
    Some(found)
}

fn line(entry: &Value) -> Option<LyricLine> {
    let start = entry["time"].as_f64()? as i64;
    let syllables: Vec<Piece> = entry["syllabus"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| {
            let from = s["time"].as_f64()? as i64;
            let length = s["duration"].as_f64()? as i64;
            Some(Piece::new(from, from + length, s["text"].as_str()?))
        })
        .collect();
    if syllables.is_empty() {
        let text = entry["text"].as_str()?.trim();
        return (!text.is_empty()).then(|| LyricLine::new(start, text));
    }
    line_from_pieces(syllables)
}
