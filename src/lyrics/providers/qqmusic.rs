//! QQ Music, line-timed (its word-timed format is encrypted). Songs are found
//! through the search suggestions, which refuse less than the full search.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json as value};

use super::{BROWSER_AGENT, Found, PER_PROVIDER, Query, json, names, string};
use crate::lyrics::matching::shortlist;
use crate::lyrics::parse_lrc;

const SUGGEST_URL: &str = "https://c.y.qq.com/splcloud/fcgi-bin/smartbox_new.fcg";
const API: &str = "https://u.y.qq.com/cgi-bin/musicu.fcg";
const REFERER: &str = "https://y.qq.com/";

async fn suggest(http: &reqwest::Client, term: &str) -> Result<Vec<Value>, String> {
    let request = http
        .get(SUGGEST_URL)
        .header("Referer", REFERER)
        .header("User-Agent", BROWSER_AGENT)
        .query(&[("key", term), ("format", "json")]);
    let mut root = json(request).await?;
    Ok(match root["data"]["song"]["itemlist"].take() {
        Value::Array(songs) => songs,
        _ => Vec::new(),
    })
}

pub async fn search(http: &reqwest::Client, query: &Query) -> Result<Vec<Found>, String> {
    let mut songs = suggest(http, &query.keywords()).await?;
    if songs.is_empty() {
        // QQ may not know the artist by this spelling.
        songs = suggest(http, &query.title).await?;
    }
    let songs = shortlist(query, songs, PER_PROVIDER, |song| {
        (string(&song["name"]), string(&song["singer"]), None)
    });
    let mut out = Vec::new();
    for song in songs {
        let Ok(id) = string(&song["id"]).parse::<i64>() else {
            continue;
        };
        let body = value!({
            "comm": { "ct": "19", "cv": "1859", "uin": "0" },
            "lyric": {
                "module": "music.musichallSong.PlayLyricInfo",
                "method": "GetPlayLyricInfo",
                "param": { "crypt": 0, "qrc": 0, "songID": id },
            },
            "detail": {
                "module": "music.pf_song_detail_svr",
                "method": "get_song_detail_yqq",
                "param": { "song_id": id },
            },
        });
        let request = http
            .post(API)
            .header("Referer", REFERER)
            .header("User-Agent", BROWSER_AGENT)
            .json(&body);
        let Ok(root) = json(request).await else {
            continue;
        };
        let info = &root["detail"]["data"]["track_info"];
        let lrc = STANDARD
            .decode(string(&root["lyric"]["data"]["lyric"]))
            .ok()
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .unwrap_or_default();
        out.push(Found {
            title: string(&song["name"]),
            artist: match names(&info["singer"]) {
                singers if singers.is_empty() => string(&song["singer"]),
                singers => singers,
            },
            album: string(&info["album"]["name"]),
            duration_secs: info["interval"].as_f64(),
            synced: parse_lrc(&super::super::unescape(&lrc)),
            plain: None,
        });
    }
    Ok(out)
}
