//! Genie (Korea). The search and song pages are HTML; the lyrics are
//! `callback({"<ms>": "<line>", …})`.

use super::{BROWSER_AGENT, Found, PER_PROVIDER, Query, text};
use crate::lyrics::matching::shortlist;
use crate::lyrics::unescape;
use crate::model::LyricLine;

const SEARCH_URL: &str = "https://www.genie.co.kr/search/searchMain";
const SONG_URL: &str = "https://www.genie.co.kr/detail/songInfo";
const LYRICS_URL: &str = "https://dn.genie.co.kr/app/purchase/get_msl.asp";

#[derive(Debug, PartialEq)]
struct Song {
    id: String,
    title: String,
    artist: String,
    album: String,
}

async fn page(
    http: &reqwest::Client,
    url: &str,
    params: &[(&str, &str)],
) -> Result<String, String> {
    let request = http
        .get(url)
        .header("User-Agent", BROWSER_AGENT)
        .query(params);
    text(request).await
}

pub async fn search(http: &reqwest::Client, query: &Query) -> Result<Vec<Found>, String> {
    let body = page(http, SEARCH_URL, &[("query", &query.keywords())]).await?;
    let songs = shortlist(query, parse_search(&body), PER_PROVIDER, |song| {
        (song.title.clone(), song.artist.clone(), None)
    });
    let mut out = Vec::new();
    for song in songs {
        let params = [("path", "a"), ("songid", song.id.as_str())];
        let Ok(body) = page(http, LYRICS_URL, &params).await else {
            continue;
        };
        let synced = parse_lyrics(&body);
        if synced.is_empty() {
            continue;
        }
        let detail = page(http, SONG_URL, &[("xgnm", &song.id)]).await;
        out.push(Found {
            title: song.title,
            artist: song.artist,
            album: song.album,
            duration_secs: detail.ok().as_deref().and_then(parse_duration),
            synced,
            plain: None,
        });
    }
    Ok(out)
}

/// The text of the link with this class in a result row.
fn link_text(row: &str, class: &str) -> String {
    let Some((_, after)) = row.split_once(&format!("class=\"{class} ellipsis\"")) else {
        return String::new();
    };
    // Past the rest of the opening tag, whose attributes may hold anything.
    let body = after
        .split_once("return false;\">")
        .map_or("", |(_, body)| body);
    let mut body = body.split("</a>").next().unwrap_or("").to_string();
    // Badges such as "TITLE" are spans ahead of the name.
    while let Some(start) = body.find("<span") {
        let Some(end) = body[start..].find("</span>") else {
            break;
        };
        body.replace_range(start..start + end + "</span>".len(), "");
    }
    unescape(&body)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn parse_search(body: &str) -> Vec<Song> {
    body.split("<tr class=\"list\"")
        .skip(1)
        .filter_map(|row| {
            let row = row.split("</tr>").next()?;
            let id = row.split_once("songid=\"")?.1.split('"').next()?;
            Some(Song {
                id: id.to_string(),
                title: link_text(row, "title"),
                artist: link_text(row, "artist"),
                album: link_text(row, "albumtitle"),
            })
        })
        .collect()
}

fn parse_duration(body: &str) -> Option<f64> {
    let after = body.split_once("alt=\"재생시간\"")?.1;
    let value = after.split_once("class=\"value\">")?.1.split('<').next()?;
    let (minutes, seconds) = value.trim().split_once(':')?;
    Some(minutes.parse::<f64>().ok()? * 60.0 + seconds.parse::<f64>().ok()?)
}

fn parse_lyrics(body: &str) -> Vec<LyricLine> {
    let (Some(start), Some(end)) = (body.find('{'), body.rfind('}')) else {
        return Vec::new();
    };
    let Ok(entries) =
        serde_json::from_str::<std::collections::BTreeMap<String, String>>(&body[start..=end])
    else {
        return Vec::new();
    };
    let mut lines: Vec<LyricLine> = entries
        .into_iter()
        .filter_map(|(ms, text)| Some(LyricLine::new(ms.parse().ok()?, unescape(text.trim()))))
        .collect();
    lines.sort_by_key(|line| line.t_ms);
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_rows_and_lyrics_are_read() {
        let body = r##"<tr class="list"  songid="16336944"><td>
<a href="#" class="title ellipsis" title="yellow
" onclick="fnPlaySong('16336944;','1');return false;">
    <span class="icon icon-title">TITLE</span>
    Rock &amp; Yellow
</a>
<a href="#" class="artist ellipsis" onclick="fnViewArtist('1');return false;"> Coldplay </a>
<a href="#" class="albumtitle ellipsis" onclick="fnViewAlbumLayer('2');return false;">Parachutes</a></td></tr>"##;
        let songs = parse_search(body);
        assert_eq!(songs[0].id, "16336944");
        assert_eq!(songs[0].title, "Rock & Yellow");
        assert_eq!(songs[0].artist, "Coldplay");
        assert_eq!(songs[0].album, "Parachutes");

        let lines = parse_lyrics(r#"null({"9020":"second","1040":"first"});"#);
        assert_eq!((lines[0].t_ms, lines[0].text.as_str()), (1040, "first"));
        assert_eq!(lines[1].t_ms, 9020);
        assert!(parse_lyrics("NOT FOUND LYRICS").is_empty());
    }
}
