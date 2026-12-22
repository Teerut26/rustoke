//! KuGou, whose "krc" lyrics time every word. A krc file is base64 of "krc1"
//! and then zlib data XORed with the key every KuGou client carries.

use std::io::Read;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use flate2::read::ZlibDecoder;

use super::{BROWSER_AGENT, Found, PER_PROVIDER, Query, json, string};
use crate::lyrics::matching::shortlist;
use crate::lyrics::timing::parse_pieces;

const SEARCH_URL: &str = "https://krcs.kugou.com/search";
const DOWNLOAD_URL: &str = "https://lyrics.kugou.com/download";
const KEY: [u8; 16] = [
    64, 71, 97, 119, 94, 50, 116, 71, 81, 54, 49, 45, 206, 210, 110, 105,
];
/// Lyrics take a few kilobytes; more than this is not lyrics.
const MAX_BYTES: u64 = 1 << 20;

pub async fn search(http: &reqwest::Client, query: &Query) -> Result<Vec<Found>, String> {
    let keyword = if query.artist.is_empty() {
        query.title.clone()
    } else {
        format!("{} - {}", query.artist, query.title)
    };
    let mut params = vec![
        ("ver", "1".to_string()),
        ("man", "yes".to_string()),
        ("client", "mobi".to_string()),
        ("keyword", keyword),
    ];
    if let Some(secs) = query.duration_secs {
        params.push(("duration", ((secs * 1000.0).round() as i64).to_string()));
    }
    let request = http
        .get(SEARCH_URL)
        .header("User-Agent", BROWSER_AGENT)
        .query(&params);
    let root = json(request).await?;
    let mut hits = root["candidates"].as_array().cloned().unwrap_or_default();
    // Users' own uploads are unreliable.
    hits.retain(|hit| hit["product_from"] != "ugc");
    let seconds = |ms: Option<f64>| ms.map(|ms| ms / 1000.0);
    let hits = shortlist(query, hits, PER_PROVIDER, |hit| {
        (
            string(&hit["song"]),
            string(&hit["singer"]),
            seconds(hit["duration"].as_f64()),
        )
    });
    let mut out = Vec::new();
    for hit in hits {
        let params = [
            ("ver", "1".to_string()),
            ("client", "pc".to_string()),
            ("id", string(&hit["id"])),
            ("accesskey", string(&hit["accesskey"])),
            ("fmt", "krc".to_string()),
            ("charset", "utf8".to_string()),
        ];
        let request = http
            .get(DOWNLOAD_URL)
            .header("User-Agent", BROWSER_AGENT)
            .query(&params);
        let Ok(file) = json(request).await else {
            continue;
        };
        let Some(krc) = unpack(&string(&file["content"])) else {
            continue;
        };
        out.push(Found {
            title: string(&hit["song"]),
            artist: string(&hit["singer"]),
            album: String::new(),
            duration_secs: seconds(hit["duration"].as_f64()),
            synced: parse_pieces(&krc, true),
            plain: None,
        });
    }
    Ok(out)
}

fn unpack(content: &str) -> Option<String> {
    let packed = STANDARD.decode(content).ok()?;
    let zipped: Vec<u8> = packed
        .strip_prefix(b"krc1")?
        .iter()
        .zip(KEY.iter().cycle())
        .map(|(byte, key)| byte ^ key)
        .collect();
    let mut krc = String::new();
    ZlibDecoder::new(&zipped[..])
        .take(MAX_BYTES)
        .read_to_string(&mut krc)
        .ok()?;
    Some(krc)
}
