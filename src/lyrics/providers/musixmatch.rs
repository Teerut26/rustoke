//! Musixmatch, asked as its iOS app with an anonymous token. The token is kept
//! between runs: asking for them often is answered with a captcha.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde_json::Value;
use tokio::sync::Mutex;

use super::{Found, Query, json, string};
use crate::lyrics::parse_lrc;
use crate::lyrics::timing::parse_richsync;
use crate::model::LyricLine;

const API: &str = "https://apic-appmobile.musixmatch.com/ws/1.1/";
const APP_ID: &str = "mac-ios-v2.0";
/// How long to leave Musixmatch alone after it refused a token.
const TOKEN_PAUSE: Duration = Duration::from_secs(600);

#[derive(Default)]
struct Token {
    value: Option<String>,
    refused: Option<Instant>,
}

static TOKEN: Mutex<Token> = Mutex::const_new(Token {
    value: None,
    refused: None,
});

fn token_file() -> PathBuf {
    crate::installer::app_data_dir().join("musixmatch-token")
}

async fn call(
    http: &reqwest::Client,
    method: &str,
    params: &[(&str, String)],
) -> Result<Value, String> {
    let request = http
        .get(format!("{API}{method}"))
        .header("Accept", "application/json")
        .header("x-mxm-app-version", "10.1.1")
        .header(
            "X-User-Agent",
            "Musixmatch/2025120901 CFNetwork/3860.300.31 Darwin/25.2.0",
        )
        .query(&[("format", "json"), ("app_id", APP_ID)])
        .query(params);
    Ok(json(request).await?["message"].take())
}

/// The kept token, or a new one. `stale` is a token Musixmatch no longer takes.
async fn token(http: &reqwest::Client, stale: Option<&str>) -> Result<String, String> {
    let mut held = TOKEN.lock().await;
    if held.value.is_none() {
        held.value = std::fs::read_to_string(token_file())
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
    }
    if let Some(value) = &held.value
        && stale != Some(value.as_str())
    {
        return Ok(value.clone());
    }
    if held.refused.is_some_and(|at| at.elapsed() < TOKEN_PAUSE) {
        return Err("Musixmatch refused a token".to_string());
    }
    let message = call(http, "token.get", &[]).await?;
    let fresh = string(&message["body"]["user_token"]);
    if fresh.is_empty() || fresh == "UpgradeRequired" {
        held.refused = Some(Instant::now());
        return Err("Musixmatch refused a token".to_string());
    }
    // Losing the file only means asking again next time.
    let _ = std::fs::create_dir_all(crate::installer::app_data_dir());
    let _ = std::fs::write(token_file(), &fresh);
    held.value = Some(fresh.clone());
    Ok(fresh)
}

pub async fn search(http: &reqwest::Client, query: &Query) -> Result<Vec<Found>, String> {
    let mut stale = None;
    // Twice: an old token is replaced once.
    for _ in 0..2 {
        let usertoken = token(http, stale.as_deref()).await?;
        // No q_duration: it makes Musixmatch withhold timed lyrics of a
        // recording that is a second or two longer or shorter.
        let params = [
            ("usertoken", usertoken.clone()),
            ("namespace", "lyrics_richsynched".to_string()),
            ("subtitle_format", "mxm".to_string()),
            ("optional_calls", "track.richsync".to_string()),
            ("q_track", query.title.clone()),
            ("q_artist", query.artist.clone()),
        ];
        let message = call(http, "macro.subtitles.get", &params).await?;
        match message["header"]["status_code"].as_i64() {
            Some(200) => {
                return Ok(found(&message["body"]["macro_calls"]).into_iter().collect());
            }
            Some(401) => stale = Some(usertoken),
            status => return Err(format!("Musixmatch status {status:?}")),
        }
    }
    Err("Musixmatch refused the token".to_string())
}

/// The one recording its matcher settled on.
fn found(calls: &Value) -> Option<Found> {
    let body = |name: &str| &calls[name]["message"]["body"];
    let track = &body("matcher.track.get")["track"];
    if !track.is_object() || track["instrumental"].as_i64() == Some(1) {
        return None;
    }
    let shown = |value: &Value| value["restricted"].as_i64() != Some(1);
    let richsync = &body("track.richsync.get")["richsync"];
    let subtitle = &body("track.subtitles.get")["subtitle_list"][0]["subtitle"];
    let lyrics = &body("track.lyrics.get")["lyrics"];

    let mut synced = Vec::new();
    if shown(richsync) {
        synced = parse_richsync(&string(&richsync["richsync_body"]));
    }
    if synced.is_empty() && shown(subtitle) {
        synced = subtitles(&string(&subtitle["subtitle_body"]));
    }
    let plain = shown(lyrics)
        .then(|| string(&lyrics["lyrics_body"]))
        .filter(|s| !s.is_empty());
    Some(Found {
        title: string(&track["track_name"]),
        artist: string(&track["artist_name"]),
        album: string(&track["album_name"]),
        duration_secs: track["track_length"].as_f64(),
        synced,
        plain,
    })
}

/// `[{ "text": "…", "time": { "total": 3.3 } }]`, or LRC. An empty text is a
/// break.
fn subtitles(body: &str) -> Vec<LyricLine> {
    let Ok(Value::Array(entries)) = serde_json::from_str::<Value>(body) else {
        return parse_lrc(body);
    };
    entries
        .iter()
        .filter_map(|entry| {
            let secs = entry["time"]["total"].as_f64()?;
            Some(LyricLine::new(
                (secs * 1000.0).round() as i64,
                entry["text"].as_str().unwrap_or("").trim(),
            ))
        })
        .collect()
}
