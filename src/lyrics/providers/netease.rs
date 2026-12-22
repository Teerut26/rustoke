//! NetEase Cloud Music. Its "yrc" lyrics time every word. Requests are sent
//! without cookies: with the one it sets, searches answer with other songs.

use serde_json::Value;

use super::{Found, PER_PROVIDER, Query, json, names, string};
use crate::lyrics::matching::shortlist;
use crate::lyrics::parse_lrc;
use crate::lyrics::timing::parse_pieces;

const API: &str = "https://music.163.com/api/";

async fn get(http: &reqwest::Client, path: &str, params: &[(&str, &str)]) -> Result<Value, String> {
    let request = http
        .get(format!("{API}{path}"))
        .header("Referer", "https://music.163.com")
        .query(params);
    json(request).await
}

pub async fn search(http: &reqwest::Client, query: &Query) -> Result<Vec<Found>, String> {
    let params = [("s", &*query.keywords()), ("type", "1"), ("limit", "10")];
    let root = get(http, "search/get", &params).await?;
    let songs = root["result"]["songs"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let seconds = |song: &Value| song["duration"].as_f64().map(|ms| ms / 1000.0);
    let songs = shortlist(query, songs, PER_PROVIDER, |song| {
        (
            string(&song["name"]),
            names(&song["artists"]),
            seconds(song),
        )
    });
    let mut out = Vec::new();
    for song in songs {
        let id = string(&song["id"]);
        let params = [("id", id.as_str()), ("lv", "1"), ("yv", "1"), ("tv", "-1")];
        let Ok(lyric) = get(http, "song/lyric/v1", &params).await else {
            continue;
        };
        let mut synced = parse_pieces(&string(&lyric["yrc"]["lyric"]), false);
        if synced.is_empty() {
            synced = parse_lrc(&string(&lyric["lrc"]["lyric"]));
        }
        out.push(Found {
            title: string(&song["name"]),
            artist: names(&song["artists"]),
            album: string(&song["album"]["name"]),
            duration_secs: seconds(&song),
            synced,
            plain: None,
        });
    }
    Ok(out)
}
