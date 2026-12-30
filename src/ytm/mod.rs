//! YouTube Music for karaoke mode: searching, opening albums, artists and
//! playlists, and fetching a song's audio. Signed out, and independent of the
//! `innertube-rs` client the video modes use.
//!
//! Adapted for Rustoke in December 2026 from Aeri / ytm-rs
//! (<https://github.com/grapedjuice/ytm-rs>, revision 7b8b6f0), which is
//! licensed under GPL-3.0-only: `api.rs` from its `ytmapi.rs`, `parse.rs` from
//! `ytm.rs`, and `player.rs` from `innertube.rs`, `stream.rs` and `hls.rs`.

mod api;
mod parse;
mod player;
mod thai;

use serde_json::{Value, json};

pub use api::Ytm;

use crate::model::{Collection, Playlist, SearchKind, SearchPage, SearchResult};
use crate::youtube::MAX_PLAYLIST_SONGS;

const NOTHING_FOUND: &str = "ไม่พบผลการค้นหา ลองค้นหาด้วยคำอื่น";
const MAX_SUGGESTIONS: usize = 7;
const EMPTY_LIST: &str = "ไม่พบเพลงในรายการนี้";

/// The `search` filters, as the chips on music.youtube.com set them.
const SONGS: &str = "EgWKAQIIAWoQEAMQBBAJEAoQBRAREBAQFQ%3D%3D";
const ALBUMS: &str = "EgWKAQIYAWoQEAMQBBAJEAoQBRAREBAQFQ%3D%3D";
const ARTISTS: &str = "EgWKAQIgAWoQEAMQBBAJEAoQBRAREBAQFQ%3D%3D";
/// Playlists made by YouTube Music, and the ones made by its listeners.
const OFFICIAL_PLAYLISTS: &str = "EgeKAQQoADgBahIQAxAEEAkQDhAKEAUQERAQEBU%3D";
const COMMUNITY_PLAYLISTS: &str = "EgeKAQQoAEABahIQAxAEEAkQDhAKEAUQERAQEBU%3D";

/// Another mix of a radio's song: what is popular, a decade, a genre...
#[derive(Clone, Debug)]
pub struct RadioStyle {
    /// In English.
    pub title: String,
    pub mix: String,
    pub selected: bool,
}

/// Some songs of a radio.
#[derive(Clone, Debug, Default)]
pub struct RadioPage {
    pub songs: Vec<SearchResult>,
    /// Only with the first page.
    pub styles: Vec<RadioStyle>,
    /// Token of the page after this one.
    pub more: Option<String>,
    /// Music videos are listed as well.
    pub videos: bool,
}

impl Ytm {
    async fn search_filtered(&self, query: &str, params: &str) -> Result<SearchPage, String> {
        let body = json!({ "query": query, "params": params });
        Ok(parse::search_page(&self.call("search", body).await?))
    }

    /// The first page of a search.
    pub async fn search(&self, query: &str, kind: SearchKind) -> Result<SearchPage, String> {
        let mut page = self.search_in_english(query, kind).await?;
        self.title_in_thai(&mut page.results).await;
        Ok(page)
    }

    /// Like `search`, with Thai songs under the names they have in English.
    pub async fn search_in_english(
        &self,
        query: &str,
        kind: SearchKind,
    ) -> Result<SearchPage, String> {
        let page = match kind {
            SearchKind::Songs => self.search_filtered(query, SONGS).await?,
            SearchKind::Albums => self.search_filtered(query, ALBUMS).await?,
            SearchKind::Artists => self.search_filtered(query, ARTISTS).await?,
            SearchKind::Playlists => {
                let (official, community) = tokio::join!(
                    self.search_filtered(query, OFFICIAL_PLAYLISTS),
                    self.search_filtered(query, COMMUNITY_PLAYLISTS),
                );
                match (official, community) {
                    (Ok(mut page), Ok(rest)) => {
                        page.collections.extend(rest.collections);
                        page.more = rest.more;
                        page.spelling = page.spelling.or(rest.spelling);
                        page
                    }
                    (Ok(page), Err(_)) | (Err(_), Ok(page)) => page,
                    (Err(e), Err(_)) => return Err(e),
                }
            }
        }
        .only(kind);
        if page.is_empty() {
            return Err(NOTHING_FOUND.to_string());
        }
        Ok(page)
    }

    /// What others search for that starts like `query`, best first.
    pub async fn suggest(&self, query: &str) -> Result<Vec<String>, String> {
        let body = json!({ "input": query });
        let answer = self
            .call_briefly("music/get_search_suggestions", body)
            .await?;
        let mut found = parse::suggestions(&answer);
        found.retain(|words| words.to_lowercase() != query.to_lowercase());
        found.truncate(MAX_SUGGESTIONS);
        Ok(found)
    }

    /// The page after `token`. An empty one is the end, not an error.
    pub async fn search_more(&self, token: &str, kind: SearchKind) -> Result<SearchPage, String> {
        let body = json!({ "continuation": token });
        let mut page = parse::search_page(&self.call("search", body).await?).only(kind);
        if page.is_empty() {
            page.more = None;
        }
        self.title_in_thai(&mut page.results).await;
        Ok(page)
    }

    async fn browse(&self, id: &str) -> Result<Value, String> {
        self.call("browse", json!({ "browseId": id })).await
    }

    /// The songs of an album, a playlist, or an artist's most played ones.
    pub async fn open(&self, kind: SearchKind, id: &str) -> Result<Playlist, String> {
        let found = match kind {
            SearchKind::Songs => return Err("รายการนี้เปิดดูไม่ได้".to_string()),
            SearchKind::Albums => parse::album(&self.browse(id).await?),
            SearchKind::Playlists => Some(self.playlist(id).await?),
            SearchKind::Artists => {
                let artist = parse::artist(&self.browse(id).await?)
                    .ok_or_else(|| "เปิดหน้าศิลปินนี้ไม่ได้".to_string())?;
                // The page shows a handful of songs; its "show all" list has the rest.
                let all = match &artist.all_songs {
                    Some(list) => self.playlist(list).await.ok(),
                    None => None,
                };
                let all = all.filter(|list| !list.songs.is_empty());
                Some(Playlist {
                    title: artist.name,
                    truncated: all.as_ref().is_some_and(|list| list.truncated),
                    songs: all.map_or(artist.top_songs, |list| list.songs),
                })
            }
        };
        let mut list = found
            .filter(|list| !list.songs.is_empty())
            .ok_or_else(|| EMPTY_LIST.to_string())?;
        self.title_in_thai(&mut list.songs).await;
        Ok(list)
    }

    /// Songs that go with the song `video_id`, best first. May include itself.
    /// `mix`: that of one of its styles, instead of its own.
    pub async fn radio(&self, video_id: &str, mix: Option<&str>) -> Result<RadioPage, String> {
        // The first style, which is all of them, is the song's own mix again.
        let Some(mix) = mix.filter(|mix| !mix.starts_with("RDAMVM")) else {
            let body = json!({
                "videoId": video_id,
                "playlistId": format!("RDAMVM{video_id}"),
                "isAudioOnly": true,
            });
            return self.radio_page(body, false).await;
        };
        let body = json!({
            "playlistId": mix,
            "params": "wAEB",
            "enablePersistentPlaylistPanel": true,
            "isAudioOnly": true,
        });
        self.radio_page(body, true).await
    }

    async fn radio_page(&self, body: Value, videos: bool) -> Result<RadioPage, String> {
        let mut page = parse::radio(&self.call("next", body).await?, videos);
        self.title_in_thai(&mut page.songs).await;
        Ok(page)
    }

    /// The page of a radio after `page`. None at its end.
    pub async fn radio_more(&self, page: &RadioPage) -> Result<Option<RadioPage>, String> {
        let Some(token) = &page.more else {
            return Ok(None);
        };
        let body = json!({
            "continuation": token,
            "enablePersistentPlaylistPanel": true,
            "isAudioOnly": true,
        });
        let next = self.radio_page(body, page.videos).await?;
        Ok(Some(next).filter(|page| !page.songs.is_empty()))
    }

    /// What is played most now in the country this machine is in.
    pub async fn hits(&self) -> Result<Vec<SearchResult>, String> {
        let chart = parse::chart(&self.browse("FEmusic_charts").await?)
            .ok_or_else(|| "ไม่พบชาร์ตเพลงฮิต".to_string())?;
        Ok(self.open(SearchKind::Playlists, &chart).await?.songs)
    }

    /// A playlist's songs, following its pages up to [`MAX_PLAYLIST_SONGS`].
    async fn playlist(&self, id: &str) -> Result<Playlist, String> {
        let (mut list, mut next) = parse::playlist(&self.browse(&format!("VL{id}")).await?)
            .ok_or_else(|| EMPTY_LIST.to_string())?;
        while list.songs.len() < MAX_PLAYLIST_SONGS {
            let Some(token) = next.take() else { break };
            // A failed later page still leaves a usable list.
            let Ok(answer) = self.call("browse", json!({ "continuation": token })).await else {
                list.truncated = true;
                break;
            };
            let (songs, more) = parse::playlist_more(&answer);
            if songs.is_empty() {
                break;
            }
            list.songs.extend(songs);
            next = more;
        }
        let mut seen = std::collections::HashSet::new();
        list.songs.retain(|song| seen.insert(song.video_id.clone()));
        list.truncated |= next.is_some() || list.songs.len() > MAX_PLAYLIST_SONGS;
        list.songs.truncate(MAX_PLAYLIST_SONGS);
        Ok(list)
    }
}

impl SearchPage {
    pub fn is_empty(&self) -> bool {
        self.results.is_empty() && self.collections.is_empty()
    }

    /// Without rows of another kind, should YouTube Music mix some in.
    fn only(mut self, kind: SearchKind) -> Self {
        if kind == SearchKind::Songs {
            self.collections.clear();
        } else {
            self.results.clear();
            self.collections.retain(|c: &Collection| c.kind == kind);
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore = "hits live YouTube network"]
    async fn live_radio_and_hits() {
        let ytm = Ytm::new();
        let found = ytm.search("Palmy ซ่อนกลิ่น", SearchKind::Songs).await.unwrap();
        for songs in [
            ytm.radio(&found.results[0].video_id, None)
                .await
                .unwrap()
                .songs,
            ytm.hits().await.unwrap(),
        ] {
            println!("{} songs", songs.len());
            songs.iter().take(8).for_each(|s| println!("  {s:?}"));
            assert!(songs.len() > 10);
            assert!(songs.iter().all(|s| s.duration_secs.is_some()));
        }
    }

    #[tokio::test]
    #[ignore = "hits live YouTube network"]
    async fn live_suggestions() {
        let ytm = Ytm::new();
        for query in ["บอดี้", "coldpl"] {
            let found = ytm.suggest(query).await.unwrap();
            println!("{query}: {found:?}");
            assert!(!found.is_empty());
        }
    }

    #[tokio::test]
    #[ignore = "hits live YouTube network"]
    async fn live_search_pages_corrects_and_opens_lists() {
        let ytm = Ytm::new();
        let first = ytm
            .search("coldpaly yelow", SearchKind::Songs)
            .await
            .unwrap();
        println!("{:?} {:?}", first.spelling, first.results[0]);
        assert_eq!(first.spelling.as_ref().unwrap().query, "coldplay yellow");
        assert!(
            first
                .results
                .iter()
                .all(|s| s.song && s.duration_secs.is_some())
        );
        let more = first.more.expect("a second page");
        let second = ytm.search_more(&more, SearchKind::Songs).await.unwrap();
        assert!(!second.results.is_empty());
        assert_ne!(second.results[0].video_id, first.results[0].video_id);
        for kind in [
            SearchKind::Albums,
            SearchKind::Artists,
            SearchKind::Playlists,
        ] {
            let page = ytm.search("Palmy", kind).await.unwrap();
            let picked = &page.collections[0];
            let list = ytm.open(kind, &picked.id).await.unwrap();
            println!(
                "{picked:?}\n  -> {} · {} songs, truncated {} · {:?}",
                list.title,
                list.songs.len(),
                list.truncated,
                list.songs[0]
            );
            assert!(list.songs.iter().all(|s| !s.artist.is_empty()));
        }
    }
}
