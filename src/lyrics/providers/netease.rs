//! NetEase Cloud Music. Its "yrc" lyrics time every word. Requests are sent
//! without cookies: with the one it sets, searches answer with other songs.

use serde_json::Value;

use super::{Found, PER_PROVIDER, Query, json, names, string};
use crate::lyrics::matching::shortlist;
use crate::lyrics::parse_lrc;
use crate::lyrics::timing::parse_pieces;
use crate::model::LyricLine;

const API: &str = "https://music.163.com/api/";

async fn get(http: &reqwest::Client, path: &str, params: &[(&str, &str)]) -> Result<Value, String> {
    let request = http
        .get(format!("{API}{path}"))
        .header("Referer", "https://music.163.com")
        .query(params);
    json(request).await
}

/// The lines, timed by word if possible, with their Chinese translations.
fn synced_lines(lyric: &Value) -> Vec<LyricLine> {
    let text = |key: &str| string(&lyric[key]["lyric"]);
    let mut lines = parse_lrc(&text("lrc"));
    attach_translations(&mut lines, &parse_lrc(&text("tlyric")));
    let mut words = parse_pieces(&text("yrc"), false);
    if words.is_empty() {
        return lines;
    }
    attach_translations(&mut words, &parse_lrc(&text("ytlrc")));
    // The word times differ a little, so those of the same line are taken.
    for word in &mut words {
        let off = |line: &&LyricLine| line.t_ms.abs_diff(word.t_ms);
        let same = lines
            .iter()
            .filter(|line| line.text == word.text && off(line) <= 1_000);
        if word.translations.is_empty()
            && let Some(line) = same.min_by_key(off)
        {
            word.translations = line.translations.clone();
        }
    }
    words
}

/// Give each translation to the line starting nearest to it.
fn attach_translations(lines: &mut [LyricLine], translations: &[LyricLine]) {
    for translation in translations {
        let off = |line: &&mut LyricLine| line.t_ms.abs_diff(translation.t_ms);
        let near = lines
            .iter_mut()
            .filter(|line| !line.text.is_empty() && off(line) <= 80)
            .min_by_key(off);
        if let Some(line) = near
            && line.translations.is_empty()
        {
            let text = translation.text.clone();
            line.translations.push(("zh-Hans".to_string(), text));
        }
    }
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
        let synced = synced_lines(&lyric);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translations_go_with_their_lines() {
        let mut lyric = serde_json::json!({
            "lrc": {"lyric": "[00:01.00]one\n[00:02.00]two\n[00:03.00]three"},
            "tlyric": {"lyric": "[by:x]\n[00:01.02]一\n[00:03.00]三"},
        });
        let read = |lyric: &Value| -> Vec<Option<String>> {
            let lines = synced_lines(lyric);
            let first = |line: LyricLine| line.translations.first().map(|t| t.1.clone());
            lines.into_iter().map(first).collect()
        };
        let expected = [Some("一".to_string()), None, Some("三".to_string())];
        assert_eq!(read(&lyric), expected);
        let yrc =
            "[1200,500](1200,500,0)one\n[2200,500](2200,500,0)two\n[3300,500](3300,500,0)three";
        lyric["yrc"] = serde_json::json!({ "lyric": yrc });
        assert!(!synced_lines(&lyric)[0].words.is_empty());
        assert_eq!(read(&lyric), expected);
    }
}
