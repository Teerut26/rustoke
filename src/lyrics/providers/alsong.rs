//! ALSong (Korea): a SOAP service, offered over plain HTTP only. It wants the
//! fixed token its own player sends.

use super::{Found, PER_PROVIDER, Query, text};
use crate::lyrics::matching::shortlist;
use crate::lyrics::{parse_lrc, unescape};

const URL: &str = "http://lyrics.alsong.co.kr/alsongwebservice/service1.asmx";
const ENC_DATA: &str = "8456ec35caba5c981e705b0c5d76e4593e020ae5e3d469c75d1c6714b6b1244c0732f1f19cc32ee5123ef7de574fc8bc6d3b6bd38dd3c097f5a4a1aa1b438fea0e413baf8136d2d7d02bfcdcb2da4990df2f28675a3bd621f8234afa84fb4ee9caa8f853a5b06f884ea086fd3ed3b4c6e14f1efac5a4edbf6f6cb475445390b0";

pub async fn search(http: &reqwest::Client, query: &Query) -> Result<Vec<Found>, String> {
    let body = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><s:Envelope xmlns:s="http://www.w3.org/2003/05/soap-envelope"><s:Body><GetResembleLyric2 xmlns="ALSongWebServer"><encData>{ENC_DATA}</encData><stQuery><strTitle>{}</strTitle><strArtistName>{}</strArtistName><nCurPage>0</nCurPage></stQuery></GetResembleLyric2></s:Body></s:Envelope>"#,
        escape(&query.title),
        escape(&query.artist),
    );
    let request = http
        .post(URL)
        .header("Content-Type", "application/soap+xml; charset=utf-8")
        .header("User-Agent", "gSOAP/2.7")
        .header("SOAPAction", "ALSongWebServer/GetResembleLyric2")
        .body(body);
    let answer = text(request).await?;
    // It names no lengths, so only the names narrow the results.
    Ok(shortlist(query, parse(&answer), PER_PROVIDER, |found| {
        (found.title.clone(), found.artist.clone(), None)
    }))
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn tag<'a>(block: &'a str, name: &str) -> &'a str {
    block
        .split_once(&format!("<{name}>"))
        .and_then(|(_, rest)| rest.split_once(&format!("</{name}>")))
        .map_or("", |(value, _)| value)
}

fn parse(xml: &str) -> Vec<Found> {
    xml.split("<ST_GET_RESEMBLELYRIC2_RETURN>")
        .skip(1)
        .map(|block| {
            // Line breaks come as an escaped `<br>`.
            let lrc = unescape(tag(block, "strLyric")).replace("<br>", "\n");
            Found {
                title: unescape(tag(block, "strTitle")),
                artist: unescape(tag(block, "strArtistName")),
                album: unescape(tag(block, "strAlbumName")),
                duration_secs: None,
                synced: parse_lrc(&lrc),
                plain: None,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn results_are_read() {
        let found = parse(
            "<ST_GET_RESEMBLELYRIC2_RETURN><strTitle>A &amp; B</strTitle><strLyric>[00:01.00]one&lt;br&gt;[00:02.00]two&lt;br&gt;</strLyric></ST_GET_RESEMBLELYRIC2_RETURN>",
        );
        assert_eq!(found[0].title, "A & B");
        assert_eq!(found[0].synced.len(), 2);
    }
}
