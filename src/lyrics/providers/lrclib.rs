//! https://lrclib.net

use std::time::Duration;

use serde::Deserialize;

use super::{Found, Query, REQUEST_TIMEOUT};
use crate::lyrics::parse_lrc;

const SEARCH_URL: &str = "https://lrclib.net/api/search";
const MAX_ITEMS: usize = 20;

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Item {
    track_name: Option<String>,
    artist_name: Option<String>,
    album_name: Option<String>,
    duration: Option<f64>,
    synced_lyrics: Option<String>,
    plain_lyrics: Option<String>,
    instrumental: bool,
}

pub async fn search(http: &reqwest::Client, query: &Query) -> Result<Vec<Found>, String> {
    let mut items = Vec::new();
    if !query.artist.is_empty() {
        let params = [
            ("track_name", query.title.as_str()),
            ("artist_name", query.artist.as_str()),
        ];
        items = request(http, &params).await?;
    }
    if items.is_empty() {
        items = request(http, &[("q", &query.keywords())]).await?;
    }
    Ok(items
        .into_iter()
        .filter(|item| !item.instrumental)
        .take(MAX_ITEMS)
        .map(|item| Found {
            title: item.track_name.unwrap_or_default(),
            artist: item.artist_name.unwrap_or_default(),
            album: item.album_name.unwrap_or_default(),
            duration_secs: item.duration,
            synced: item
                .synced_lyrics
                .as_deref()
                .map(parse_lrc)
                .unwrap_or_default(),
            plain: item.plain_lyrics,
        })
        .collect())
}

/// Tried twice: LRCLIB answers 429 or 5xx now and then.
async fn request(http: &reqwest::Client, params: &[(&str, &str)]) -> Result<Vec<Item>, String> {
    let mut error = String::new();
    for attempt in 0..2u8 {
        let response = http
            .get(SEARCH_URL)
            .header("Accept", "application/json")
            .query(params)
            .timeout(REQUEST_TIMEOUT)
            .send()
            .await
            .map_err(|e| e.to_string())?;
        let status = response.status();
        if status.is_success() {
            return response.json().await.map_err(|e| e.to_string());
        }
        error = format!("HTTP {status}");
        if attempt == 1 || !(status.as_u16() == 429 || status.is_server_error()) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(650)).await;
    }
    Err(error)
}
