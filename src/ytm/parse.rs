//! Reads songs, albums, artists and playlists out of YouTube Music's answers.

use std::collections::HashMap;

use serde_json::Value;

use super::{RadioPage, RadioStyle};
use crate::model::{Collection, Playlist, SearchKind, SearchPage, SearchResult, Spelling};
use crate::youtube::is_valid_video_id;

const UNKNOWN_ARTIST: &str = "YouTube";

fn arr(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}

fn runs(v: &Value) -> &[Value] {
    arr(&v["runs"])
}

fn text(v: &Value) -> Option<String> {
    let joined: String = runs(v).iter().filter_map(|r| r["text"].as_str()).collect();
    let joined = joined.trim();
    (!joined.is_empty()).then(|| joined.to_string())
}

fn page_type(v: &Value) -> Option<&str> {
    v["navigationEndpoint"]["browseEndpoint"]["browseEndpointContextSupportedConfigs"]
        ["browseEndpointContextMusicConfig"]["pageType"]
        .as_str()
}

fn is_artist_page(kind: Option<&str>) -> bool {
    matches!(
        kind,
        Some("MUSIC_PAGE_TYPE_ARTIST" | "MUSIC_PAGE_TYPE_USER_CHANNEL")
    )
}

fn looks_like_duration(s: &str) -> bool {
    s.contains(':')
        && s.split(':')
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

fn parse_duration(s: &str) -> Option<f64> {
    let s = s.trim();
    if !looks_like_duration(s) {
        return None;
    }
    s.split(':')
        .try_fold(0u32, |total, part| {
            total.checked_mul(60)?.checked_add(part.parse().ok()?)
        })
        .map(f64::from)
}

/// The run at `i` goes between names rather than being one: unlinked, and no
/// letters or digits (",", "&"), or a word between two linked names.
fn joins_names(all: &[Value], i: usize) -> bool {
    let linked = |j: usize| {
        all.get(j)
            .is_some_and(|r| !r["navigationEndpoint"].is_null())
    };
    let text = all[i]["text"].as_str().unwrap_or_default();
    !linked(i)
        && (!text.chars().any(char::is_alphanumeric) || i > 0 && linked(i - 1) && linked(i + 1))
}

/// Names in a header line, linked or not.
fn names(v: &Value) -> String {
    let all = runs(v);
    let names: Vec<&str> = (0..all.len())
        .filter(|&i| !joins_names(all, i))
        .filter_map(|i| all[i]["text"].as_str())
        .map(str::trim)
        .collect();
    names.join(", ")
}

/// The first `musicVideoType` anywhere under `v`.
fn video_type(v: &Value) -> Option<&str> {
    match v {
        Value::Object(m) => m
            .get("musicVideoType")
            .and_then(Value::as_str)
            .or_else(|| m.values().find_map(video_type)),
        Value::Array(a) => a.iter().find_map(video_type),
        _ => None,
    }
}

/// A row that plays a music video or an upload rather than the song.
fn is_video(row: &Value) -> bool {
    let kind = video_type(&row["overlay"]).or_else(|| video_type(&row["flexColumns"][0]));
    matches!(
        kind,
        Some(
            "MUSIC_VIDEO_TYPE_OMV"
                | "MUSIC_VIDEO_TYPE_UGC"
                | "MUSIC_VIDEO_TYPE_OFFICIAL_SOURCE_MUSIC"
        )
    )
}

fn column(row: &Value, i: usize) -> &Value {
    &row["flexColumns"][i]["musicResponsiveListItemFlexColumnRenderer"]["text"]
}

/// A row that plays. `artist` is who to credit when the row names no one.
fn song(row: &Value, artist: &str) -> Option<SearchResult> {
    // Hidden, deleted or blocked here: YouTube Music shows it but won't play it.
    if row["musicItemRendererDisplayPolicy"] == "MUSIC_ITEM_RENDERER_DISPLAY_POLICY_GREY_OUT" {
        return None;
    }
    let title = text(column(row, 0))?;
    let video_id = row["playlistItemData"]["videoId"]
        .as_str()
        .or_else(|| {
            runs(column(row, 0))
                .iter()
                .find_map(|r| r["navigationEndpoint"]["watchEndpoint"]["videoId"].as_str())
        })
        .filter(|id| is_valid_video_id(id))?;
    // "A & B • Album • 3:22", the names linked or not. Lists carry the length
    // ("3:45") in a fixed column instead.
    let line = runs(column(row, 1));
    let mut artists: Vec<&str> = Vec::new();
    let mut in_artists = true;
    let mut duration = None;
    for (i, run) in line.iter().enumerate() {
        let name = run["text"].as_str().unwrap_or_default().trim();
        if name == "•" {
            in_artists = false;
        } else if looks_like_duration(name) {
            duration = parse_duration(name);
        } else if in_artists && !joins_names(line, i) && !name.is_empty() {
            let kind = page_type(run);
            let label = i == 0 && kind.is_none() && matches!(name, "Song" | "Video" | "Episode");
            let plays = kind.is_none() && name.ends_with(" plays");
            if !label && !plays && (kind.is_none() || is_artist_page(kind)) {
                artists.push(name);
            }
        } else if is_artist_page(page_type(run)) && !artists.contains(&name) {
            artists.push(name);
        }
    }
    let fixed = &row["fixedColumns"][0]["musicResponsiveListItemFixedColumnRenderer"]["text"];
    let duration_secs = text(fixed).as_deref().and_then(parse_duration).or(duration);
    let artist = match artists.join(", ") {
        joined if !joined.is_empty() => joined,
        _ if !artist.is_empty() => artist.to_string(),
        _ => UNKNOWN_ARTIST.to_string(),
    };
    Some(SearchResult {
        video_id: video_id.to_string(),
        title,
        artist,
        duration_secs,
        song: !is_video(row),
    })
}

fn songs(items: &[Value], artist: &str) -> Vec<SearchResult> {
    items
        .iter()
        .filter_map(|i| song(&i["musicResponsiveListItemRenderer"], artist))
        .collect()
}

/// A row that opens an album, an artist or a playlist.
fn collection(row: &Value) -> Option<Collection> {
    let id = row["navigationEndpoint"]["browseEndpoint"]["browseId"].as_str()?;
    let (kind, id) = match page_type(row)? {
        "MUSIC_PAGE_TYPE_ALBUM" => (SearchKind::Albums, id),
        "MUSIC_PAGE_TYPE_ARTIST" => (SearchKind::Artists, id),
        "MUSIC_PAGE_TYPE_PLAYLIST" => (SearchKind::Playlists, id.strip_prefix("VL").unwrap_or(id)),
        _ => return None,
    };
    let line = text(column(row, 1)).unwrap_or_default();
    let mut parts: Vec<&str> = line.split(" • ").filter(|p| !p.is_empty()).collect();
    // The tab says the kind already; "Album", "Single" and "EP" tell more.
    if matches!(parts.first(), Some(&("Artist" | "Playlist"))) {
        parts.remove(0);
    }
    Some(Collection {
        kind,
        id: id.to_string(),
        title: text(column(row, 0))?,
        subtitle: parts.join(" · "),
    })
}

fn continuation(shelf: &Value) -> Option<String> {
    shelf["continuations"][0]["nextContinuationData"]["continuation"]
        .as_str()
        .map(str::to_string)
}

/// The token of a trailing "load more" item: its command, or one of several.
fn item_token(items: &[Value]) -> Option<String> {
    items.iter().find_map(|item| {
        let more = &item["continuationItemRenderer"]["continuationEndpoint"];
        std::iter::once(more)
            .chain(arr(&more["commandExecutorCommand"]["commands"]))
            .find_map(|c| c["continuationCommand"]["token"].as_str())
            .map(str::to_string)
    })
}

fn shelf_token(shelf: &Value) -> Option<String> {
    continuation(shelf).or_else(|| item_token(arr(&shelf["contents"])))
}

fn appended(v: &Value) -> &[Value] {
    arr(&v["onResponseReceivedActions"][0]["appendContinuationItemsAction"]["continuationItems"])
}

fn spelling(item: &Value) -> Option<Spelling> {
    [
        ("showingResultsForRenderer", true),
        ("didYouMeanRenderer", false),
    ]
    .into_iter()
    .find_map(|(renderer, applied)| {
        let query = text(&item[renderer]["correctedQuery"])?;
        Some(Spelling { query, applied })
    })
}

/// The words suggested for a search that is being typed.
pub fn suggestions(v: &Value) -> Vec<String> {
    arr(&v["contents"])
        .iter()
        .flat_map(|section| arr(&section["searchSuggestionsSectionRenderer"]["contents"]))
        .filter_map(|item| text(&item["searchSuggestionRenderer"]["suggestion"]))
        .collect()
}

/// A filtered search's answer, or the answer to its continuation.
pub fn search_page(v: &Value) -> SearchPage {
    let mut page = SearchPage::default();
    let add = |page: &mut SearchPage, items: &[Value]| {
        page.results.extend(songs(items, ""));
        page.collections.extend(
            items
                .iter()
                .filter_map(|i| collection(&i["musicResponsiveListItemRenderer"])),
        );
    };
    let tab = &v["contents"]["tabbedSearchResultsRenderer"]["tabs"][0]["tabRenderer"];
    for section in arr(&tab["content"]["sectionListRenderer"]["contents"]) {
        for item in arr(&section["itemSectionRenderer"]["contents"]) {
            page.spelling = page.spelling.or_else(|| spelling(item));
        }
        let shelf = &section["musicShelfRenderer"];
        add(&mut page, arr(&shelf["contents"]));
        page.more = page.more.or_else(|| shelf_token(shelf));
    }
    let items = appended(v);
    add(&mut page, items);
    let shelf = &v["continuationContents"]["musicShelfContinuation"];
    add(&mut page, arr(&shelf["contents"]));
    page.more = page
        .more
        .or_else(|| item_token(items))
        .or_else(|| shelf_token(shelf));
    page
}

fn header(two: &Value) -> Option<&Value> {
    let first = &two["tabs"][0]["tabRenderer"]["content"]["sectionListRenderer"]["contents"][0];
    [
        &first["musicResponsiveHeaderRenderer"],
        &first["musicEditablePlaylistDetailHeaderRenderer"]["header"]
            ["musicResponsiveHeaderRenderer"],
    ]
    .into_iter()
    .find(|h| !h.is_null())
}

pub fn album(v: &Value) -> Option<Playlist> {
    let two = &v["contents"]["twoColumnBrowseResultsRenderer"];
    let head = header(two)?;
    let artist = names(&head["straplineTextOne"]);
    let sections = arr(&two["secondaryContents"]["sectionListRenderer"]["contents"]);
    Some(Playlist {
        title: text(&head["title"])?,
        songs: sections
            .iter()
            .flat_map(|s| songs(arr(&s["musicShelfRenderer"]["contents"]), &artist))
            .collect(),
        truncated: false,
    })
}

/// A playlist's first page and the token of the next one.
pub fn playlist(v: &Value) -> Option<(Playlist, Option<String>)> {
    let two = &v["contents"]["twoColumnBrowseResultsRenderer"];
    let title = text(&header(two)?["title"])?;
    let section = &two["secondaryContents"]["sectionListRenderer"]["contents"][0];
    let shelf = ["musicPlaylistShelfRenderer", "musicShelfRenderer"]
        .into_iter()
        .map(|name| &section[name])
        .find(|shelf| !shelf.is_null())
        .unwrap_or(&Value::Null);
    let list = Playlist {
        title,
        songs: songs(arr(&shelf["contents"]), ""),
        truncated: false,
    };
    Some((list, shelf_token(shelf)))
}

/// A playlist's later page and the token of the one after it.
pub fn playlist_more(v: &Value) -> (Vec<SearchResult>, Option<String>) {
    let items = appended(v);
    if !items.is_empty() {
        return (songs(items, ""), item_token(items));
    }
    let more = &v["continuationContents"];
    let shelf = ["musicPlaylistShelfContinuation", "musicShelfContinuation"]
        .into_iter()
        .map(|name| &more[name])
        .find(|shelf| !shelf.is_null())
        .unwrap_or(&Value::Null);
    (songs(arr(&shelf["contents"]), ""), shelf_token(shelf))
}

/// The song of a queue's item.
fn queue_row(item: &Value) -> Option<&Value> {
    // A song that also has a video comes wrapped together with it.
    let wrapped = &item["playlistPanelVideoWrapperRenderer"]["primaryRenderer"];
    [item, wrapped]
        .into_iter()
        .map(|i| &i["playlistPanelVideoRenderer"])
        .find(|row| !row.is_null())
}

/// The titles in a `music/get_queue` answer, by video id.
pub fn queue_titles(v: &Value) -> HashMap<String, String> {
    arr(&v["queueDatas"])
        .iter()
        .filter_map(|item| {
            let row = queue_row(&item["content"])?;
            Some((row["videoId"].as_str()?.to_string(), text(&row["title"])?))
        })
        .collect()
}

/// The songs of a radio, or of a further page of one, and the styles offered with
/// it. `videos`: list music videos too, as the mix of a style is mostly those.
pub fn radio(v: &Value, videos: bool) -> RadioPage {
    let tabs = &v["contents"]["singleColumnMusicWatchNextResultsRenderer"]["tabbedRenderer"]["watchNextTabbedResultsRenderer"]
        ["tabs"];
    let queue = &tabs[0]["tabRenderer"]["content"]["musicQueueRenderer"];
    let panel = [
        &queue["content"]["playlistPanelRenderer"],
        &v["continuationContents"]["playlistPanelContinuation"],
    ]
    .into_iter()
    .find(|panel| !panel.is_null())
    .unwrap_or(&Value::Null);
    let songs = arr(&panel["contents"])
        .iter()
        .filter_map(|item| {
            let row = queue_row(item)?;
            let song = video_type(&row["navigationEndpoint"]) == Some("MUSIC_VIDEO_TYPE_ATV");
            let video_id = row["videoId"].as_str().filter(|id| is_valid_video_id(id))?;
            // "A & B • Album • 2018"
            let line = text(&row["longBylineText"]).unwrap_or_default();
            let artist = line.split(" • ").next().unwrap_or_default();
            (song || videos).then_some(SearchResult {
                video_id: video_id.to_string(),
                title: text(&row["title"])?,
                artist: match artist {
                    "" => UNKNOWN_ARTIST.to_string(),
                    _ => artist.to_string(),
                },
                duration_secs: text(&row["lengthText"]).as_deref().and_then(parse_duration),
                song,
            })
        })
        .collect();
    let styles = arr(&queue["subHeaderChipCloud"]["chipCloudRenderer"]["chips"])
        .iter()
        .map(|chip| &chip["chipCloudChipRenderer"])
        .filter_map(|chip| {
            let update = &chip["navigationEndpoint"]["queueUpdateCommand"];
            let mix = &update["fetchContentsCommand"]["watchEndpoint"]["playlistId"];
            Some(RadioStyle {
                title: text(&chip["text"])?,
                mix: mix.as_str()?.to_string(),
                selected: chip["isSelected"].as_bool().unwrap_or(false),
            })
        })
        .collect();
    let next = &panel["continuations"][0]["nextRadioContinuationData"]["continuation"];
    RadioPage {
        songs,
        styles,
        more: next.as_str().map(str::to_string),
        videos,
    }
}

/// Playlist id of the day's most played songs on the charts page, or of
/// another chart if that is missing.
pub fn chart(v: &Value) -> Option<String> {
    let tab = &v["contents"]["singleColumnBrowseResultsRenderer"]["tabs"][0]["tabRenderer"];
    let charts: Vec<(String, &str)> = arr(&tab["content"]["sectionListRenderer"]["contents"])
        .iter()
        .flat_map(|section| arr(&section["musicCarouselShelfRenderer"]["contents"]))
        .filter_map(|item| {
            let title = &item["musicTwoRowItemRenderer"]["title"];
            let link = &title["runs"][0]["navigationEndpoint"]["browseEndpoint"]["browseId"];
            Some((text(title)?, link.as_str()?.strip_prefix("VL")?))
        })
        .collect();
    let daily = charts.iter().find(|(title, _)| title.starts_with("Daily"));
    daily.or(charts.first()).map(|(_, id)| id.to_string())
}

pub struct Artist {
    pub name: String,
    pub top_songs: Vec<SearchResult>,
    /// Playlist id of all their songs.
    pub all_songs: Option<String>,
}

pub fn artist(v: &Value) -> Option<Artist> {
    let name = ["musicImmersiveHeaderRenderer", "musicVisualHeaderRenderer"]
        .into_iter()
        .find_map(|h| text(&v["header"][h]["title"]))?;
    let tab = &v["contents"]["singleColumnBrowseResultsRenderer"]["tabs"][0]["tabRenderer"];
    let shelf = arr(&tab["content"]["sectionListRenderer"]["contents"])
        .iter()
        .map(|s| &s["musicShelfRenderer"])
        .find(|shelf| !shelf.is_null())
        .unwrap_or(&Value::Null);
    let all_songs = [
        &shelf["bottomEndpoint"],
        &shelf["title"]["runs"][0]["navigationEndpoint"],
    ]
    .into_iter()
    .find_map(|e| e["browseEndpoint"]["browseId"].as_str())
    .and_then(|id| id.strip_prefix("VL"))
    .map(str::to_string);
    Some(Artist {
        top_songs: songs(arr(&shelf["contents"]), &name),
        all_songs,
        name,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn linked(name: &str, id: &str, kind: &str) -> Value {
        json!({ "text": name, "navigationEndpoint": { "browseEndpoint": {
            "browseId": id,
            "browseEndpointContextSupportedConfigs": {
                "browseEndpointContextMusicConfig": { "pageType": kind }
            }
        }}})
    }

    fn col(runs: Value) -> Value {
        json!({ "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": runs } } })
    }

    fn song_row(id: &str, line: Value) -> Value {
        json!({ "musicResponsiveListItemRenderer": {
            "playlistItemData": { "videoId": id },
            "flexColumns": [col(json!([{ "text": "ซ่อนกลิ่น" }])), col(line)],
        }})
    }

    fn answer(sections: Value) -> Value {
        json!({ "contents": { "tabbedSearchResultsRenderer": { "tabs": [{ "tabRenderer": {
            "content": { "sectionListRenderer": { "contents": sections } }
        }}]}}})
    }

    #[test]
    fn suggested_words_are_read_without_the_songs_after_them() {
        let answer = json!({ "contents": [
            { "searchSuggestionsSectionRenderer": { "contents": [
                { "searchSuggestionRenderer": { "suggestion": { "runs": [
                    { "text": "บอดี้", "bold": true }, { "text": "สแลม รวมเพลง" },
                ]}}},
                { "searchSuggestionRenderer": { "suggestion": { "runs": [] } } },
            ]}},
            { "searchSuggestionsSectionRenderer": { "contents": [
                { "musicResponsiveListItemRenderer": {} },
            ]}},
        ]});
        assert_eq!(suggestions(&answer), ["บอดี้สแลม รวมเพลง"]);
        assert!(suggestions(&json!({})).is_empty());
    }

    #[test]
    fn songs_spelling_and_next_page_are_read() {
        let line = json!([
            linked("Palmy", "UC1", "MUSIC_PAGE_TYPE_ARTIST"),
            { "text": " & " },
            linked("Stamp", "UC2", "MUSIC_PAGE_TYPE_ARTIST"),
            { "text": " • " },
            linked("Album", "MPREb_1", "MUSIC_PAGE_TYPE_ALBUM"),
            { "text": " • " },
            { "text": "4:12" },
        ]);
        let page = search_page(&answer(json!([
            { "itemSectionRenderer": { "contents": [{ "showingResultsForRenderer": {
                "correctedQuery": { "runs": [{ "text": "ซ่อนกลิ่น " }, { "text": "ปาล์มมี่" }] }
            }}]}},
            { "musicShelfRenderer": {
                "contents": [song_row("aaaaaaaaaaa", line)],
                "continuations": [{ "nextContinuationData": { "continuation": "next" } }],
            }},
        ])));
        assert_eq!(page.more.as_deref(), Some("next"));
        let spelling = page.spelling.unwrap();
        assert_eq!(spelling.query, "ซ่อนกลิ่น ปาล์มมี่");
        assert!(spelling.applied);
        let song = &page.results[0];
        assert_eq!(song.artist, "Palmy, Stamp");
        assert_eq!(song.duration_secs, Some(252.0));
        assert!(song.song);
    }

    #[test]
    fn later_pages_come_in_both_shapes() {
        let row = song_row("aaaaaaaaaaa", json!([{ "text": "Palmy" }]));
        let appended = json!({ "onResponseReceivedActions": [{ "appendContinuationItemsAction": {
            "continuationItems": [row, { "continuationItemRenderer": { "continuationEndpoint": {
                "continuationCommand": { "token": "t2" }
            }}}]
        }}]});
        let shelf = json!({ "continuationContents": { "musicShelfContinuation": {
            "contents": [row],
            "continuations": [{ "nextContinuationData": { "continuation": "t2" } }],
        }}});
        for answer in [appended, shelf] {
            let page = search_page(&answer);
            assert_eq!(page.results[0].artist, "Palmy");
            assert_eq!(page.more.as_deref(), Some("t2"));
        }
    }

    #[test]
    fn collections_keep_what_opens_them() {
        let row = |kind: &str, id: &str, line: &str| {
            let mut row = linked("", id, kind);
            row["flexColumns"] = json!([
                col(json!([{ "text": "Palmy" }])),
                col(json!([{ "text": line }]))
            ]);
            json!({ "musicResponsiveListItemRenderer": row })
        };
        let page = search_page(&answer(json!([{ "musicShelfRenderer": { "contents": [
            row("MUSIC_PAGE_TYPE_ALBUM", "MPREb_1", "Album • Palmy • 2001"),
            row("MUSIC_PAGE_TYPE_ARTIST", "UC1", "Artist • 73.8K subscribers"),
            row("MUSIC_PAGE_TYPE_PLAYLIST", "VLPL1", "Gabo • 10K views"),
            row("MUSIC_PAGE_TYPE_PODCAST_SHOW_DETAIL_PAGE", "MPSP1", "Podcast"),
        ]}}])));
        let found: Vec<_> = page
            .collections
            .iter()
            .map(|c| (c.kind, c.id.as_str(), c.subtitle.as_str()))
            .collect();
        assert_eq!(
            found,
            [
                (SearchKind::Albums, "MPREb_1", "Album · Palmy · 2001"),
                (SearchKind::Artists, "UC1", "73.8K subscribers"),
                (SearchKind::Playlists, "PL1", "Gabo · 10K views"),
            ]
        );
    }

    #[test]
    fn a_radio_lists_its_songs_only() {
        let row = |id: &str, kind: &str| {
            json!({ "playlistPanelVideoRenderer": {
                "videoId": id,
                "title": { "runs": [{ "text": "สลักจิต" }] },
                "longBylineText": { "runs": [
                    { "text": "Pop" }, { "text": " & " }, { "text": "Da" },
                    { "text": " • " }, { "text": "สลักจิต" }, { "text": " • " }, { "text": "2022" },
                ]},
                "lengthText": { "runs": [{ "text": "3:44" }] },
                "navigationEndpoint": { "watchEndpoint": { "musicVideoType": kind } },
            }})
        };
        let wrapped = json!({ "playlistPanelVideoWrapperRenderer": {
            "primaryRenderer": row("bbbbbbbbbbb", "MUSIC_VIDEO_TYPE_ATV")
        }});
        let answer = json!({ "contents": { "singleColumnMusicWatchNextResultsRenderer": {
            "tabbedRenderer": { "watchNextTabbedResultsRenderer": { "tabs": [{ "tabRenderer": {
                "content": { "musicQueueRenderer": { "content": { "playlistPanelRenderer": {
                    "contents": [
                        row("aaaaaaaaaaa", "MUSIC_VIDEO_TYPE_ATV"),
                        row("ccccccccccc", "MUSIC_VIDEO_TYPE_UGC"),
                        wrapped,
                        { "automixPreviewVideoRenderer": {} },
                    ]
                }}}}
            }}]}}
        }}});
        let found = radio(&answer, false).songs;
        let ids: Vec<_> = found.iter().map(|s| s.video_id.as_str()).collect();
        assert_eq!(ids, ["aaaaaaaaaaa", "bbbbbbbbbbb"]);
        assert_eq!(found[0].artist, "Pop & Da");
        assert_eq!(found[0].duration_secs, Some(224.0));
        let with_videos = radio(&answer, true).songs;
        assert_eq!(with_videos.len(), 3);
        assert!(!with_videos[1].song);
        assert!(radio(&json!({}), false).songs.is_empty());
    }

    #[test]
    fn a_radio_offers_styles_and_further_pages() {
        let chip = |title: &str, selected: bool, command: Value| {
            json!({ "chipCloudChipRenderer": {
                "text": { "runs": [{ "text": title }] },
                "isSelected": selected,
                "navigationEndpoint": command,
            }})
        };
        let plays = |mix: &str| {
            json!({ "queueUpdateCommand": { "fetchContentsCommand": {
                "watchEndpoint": { "playlistId": mix }
            }}})
        };
        let next = json!([{ "nextRadioContinuationData": { "continuation": "next" } }]);
        let queue = json!({
            "content": { "playlistPanelRenderer": { "contents": [], "continuations": next } },
            "subHeaderChipCloud": { "chipCloudRenderer": { "chips": [
                chip("All", true, plays("RDAMVMa")),
                chip("Discover", false, plays("RDATiXva")),
                chip("Not a mix", false, json!({ "browseEndpoint": { "browseId": "FE" } })),
            ]}},
        });
        let page = radio(
            &json!({ "contents": { "singleColumnMusicWatchNextResultsRenderer": {
                "tabbedRenderer": { "watchNextTabbedResultsRenderer": { "tabs": [{ "tabRenderer": {
                    "content": { "musicQueueRenderer": queue }
                }}]}}
            }}}),
            false,
        );
        let styles: Vec<_> = page
            .styles
            .iter()
            .map(|s| (s.title.as_str(), s.mix.as_str(), s.selected))
            .collect();
        assert_eq!(
            styles,
            [("All", "RDAMVMa", true), ("Discover", "RDATiXva", false)]
        );
        assert_eq!(page.more.as_deref(), Some("next"));
        let row = json!({ "playlistPanelVideoRenderer": {
            "videoId": "aaaaaaaaaaa",
            "title": { "runs": [{ "text": "A" }] },
            "navigationEndpoint": { "musicVideoType": "MUSIC_VIDEO_TYPE_ATV" },
        }});
        let more = json!({ "continuationContents": { "playlistPanelContinuation": {
            "contents": [row], "continuations": next,
        }}});
        let page = radio(&more, false);
        assert_eq!(page.songs.len(), 1);
        assert!(page.more.is_some() && page.styles.is_empty());
    }

    #[test]
    fn the_daily_chart_is_preferred() {
        let page = |titles: &[&str]| {
            let items: Vec<Value> = titles
                .iter()
                .map(|title| {
                    let id = format!("VL{}", &title[..5]);
                    let link = linked(title, &id, "MUSIC_PAGE_TYPE_PLAYLIST");
                    json!({ "musicTwoRowItemRenderer": { "title": { "runs": [link] } } })
                })
                .collect();
            json!({ "contents": { "singleColumnBrowseResultsRenderer": { "tabs": [{
                "tabRenderer": { "content": { "sectionListRenderer": { "contents": [
                    { "musicShelfRenderer": {} },
                    { "musicCarouselShelfRenderer": { "contents": items } },
                ]}}}
            }]}}})
        };
        let find = |titles: &[&str]| chart(&page(titles));
        assert_eq!(
            find(&["Trending 20", "Daily Top"]).as_deref(),
            Some("Daily")
        );
        assert_eq!(find(&["Trending 20"]).as_deref(), Some("Trend"));
        assert_eq!(find(&[]), None);
    }

    #[test]
    fn list_rows_credit_the_header_and_mark_videos() {
        let mut video = song_row("aaaaaaaaaaa", json!([]));
        let row = &mut video["musicResponsiveListItemRenderer"];
        row["overlay"] = json!({ "watchEndpointMusicConfig": {
            "musicVideoType": "MUSIC_VIDEO_TYPE_OMV"
        }});
        row["fixedColumns"] = json!([{ "musicResponsiveListItemFixedColumnRenderer": {
            "text": { "runs": [{ "text": "1:02:03" }] }
        }}]);
        let mut hidden = song_row("bbbbbbbbbbb", json!([]));
        hidden["musicResponsiveListItemRenderer"]["musicItemRendererDisplayPolicy"] =
            json!("MUSIC_ITEM_RENDERER_DISPLAY_POLICY_GREY_OUT");
        let found = songs(&[video, hidden], "Palmy");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].artist, "Palmy");
        assert_eq!(found[0].duration_secs, Some(3723.0));
        assert!(!found[0].song);
    }

    #[test]
    fn titles_of_a_queue_are_read_wrapped_or_not() {
        let row = |id: &str, title: &str| {
            json!({ "playlistPanelVideoRenderer": {
                "videoId": id,
                "title": { "runs": [{ "text": title }] },
            } })
        };
        let titles = queue_titles(&json!({ "queueDatas": [
            { "content": row("pJt9T_w8sN0", "ทะเลใจ") },
            { "content": { "playlistPanelVideoWrapperRenderer": {
                "primaryRenderer": row("BhFshe3ImDo", "เมด อิน ไทยแลนด์"),
            } } },
            { "content": {} },
        ] }));
        assert_eq!(titles.len(), 2);
        assert_eq!(titles["pJt9T_w8sN0"], "ทะเลใจ");
        assert_eq!(titles["BhFshe3ImDo"], "เมด อิน ไทยแลนด์");
    }
}
