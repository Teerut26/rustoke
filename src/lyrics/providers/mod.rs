//! The lyrics catalogs. None needs an account; most are unofficial and may stop
//! answering, in which case they are simply left out.

mod alsong;
mod binilyrics;
mod genie;
mod kugou;
mod lrclib;
mod lyricsplus;
mod musixmatch;
mod netease;
mod qqmusic;

use std::time::Duration;

use reqwest::RequestBuilder;
use serde_json::Value;

use super::{Found, Query};

/// Recordings downloaded per provider.
const PER_PROVIDER: usize = 3;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
/// For the sites that turn away anything but a browser.
const BROWSER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0 Safari/537.36";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provider {
    BiniLyrics,
    LyricsPlus,
    Musixmatch,
    Lrclib,
    Netease,
    Qq,
    Kugou,
    Genie,
    Alsong,
}

impl Provider {
    /// In order of preference when two answers are as good.
    pub const ALL: [Provider; 9] = [
        Provider::BiniLyrics,
        Provider::LyricsPlus,
        Provider::Musixmatch,
        Provider::Lrclib,
        Provider::Netease,
        Provider::Qq,
        Provider::Kugou,
        Provider::Genie,
        Provider::Alsong,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Provider::BiniLyrics => "BiniLyrics",
            Provider::LyricsPlus => "LyricsPlus",
            Provider::Musixmatch => "Musixmatch",
            Provider::Lrclib => "LRCLIB",
            Provider::Netease => "NetEase",
            Provider::Qq => "QQ Music",
            Provider::Kugou => "KuGou",
            Provider::Genie => "Genie",
            Provider::Alsong => "ALSong",
        }
    }

    pub async fn search(self, http: &reqwest::Client, query: &Query) -> Result<Vec<Found>, String> {
        match self {
            Provider::BiniLyrics => binilyrics::search(http, query).await,
            Provider::LyricsPlus => lyricsplus::search(http, query).await,
            Provider::Musixmatch => musixmatch::search(http, query).await,
            Provider::Lrclib => lrclib::search(http, query).await,
            Provider::Netease => netease::search(http, query).await,
            Provider::Qq => qqmusic::search(http, query).await,
            Provider::Kugou => kugou::search(http, query).await,
            Provider::Genie => genie::search(http, query).await,
            Provider::Alsong => alsong::search(http, query).await,
        }
    }
}

/// Send and read the body of a successful answer.
async fn text(request: RequestBuilder) -> Result<String, String> {
    let response = request
        .timeout(REQUEST_TIMEOUT)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!("HTTP {status}"));
    }
    response.text().await.map_err(|e| e.to_string())
}

async fn json(request: RequestBuilder) -> Result<Value, String> {
    serde_json::from_str(&text(request).await?).map_err(|e| e.to_string())
}

/// A string, or the digits of a number.
fn string(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

/// The names in a list of `{ "name": … }`.
fn names(artists: &Value) -> String {
    artists
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|artist| artist["name"].as_str())
        .collect::<Vec<_>>()
        .join(", ")
}
