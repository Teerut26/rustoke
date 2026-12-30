use serde_json::{Value, json};

use crate::model::Model;
use crate::text::*;
use crate::view::view;

fn render(m: &Model) -> Value {
    serde_json::to_value(view(m)).unwrap()
}

fn model(state: Value) -> Model {
    Model {
        data: Some(serde_json::from_value(state).unwrap()),
        ..Model::default()
    }
}

#[test]
fn links_are_told_apart_from_searches() {
    for url in [
        "https://www.youtube.com/watch?v=a",
        " youtu.be/a",
        "HTTP://music.youtube.com/watch?v=a",
        "m.youtube.com/shorts/a",
    ] {
        assert!(looks_like_url(url), "{url}");
    }
    for query in ["ลาวดวงเดือน", "youtube", "https://example.com/youtu.be/a"]
    {
        assert!(!looks_like_url(query), "{query}");
    }
}

#[test]
fn formatting() {
    assert_eq!(fmt_time(65.4), "1:05");
    assert_eq!(signed(3), "+3");
    assert_eq!(signed(-2), "-2");
    assert_eq!(signed(0.5), "+0.5");
    assert_eq!(key_text(0), "");
}

#[test]
fn a_full_quota_disables_results() {
    let mut m = model(json!({ "me": { "pending_count": 3, "limit": 3 } }));
    m.results = vec![serde_json::from_value(json!({ "video_id": "a", "title": "A" })).unwrap()];
    assert_eq!(render(&m)["search"]["results"][0]["button"], "full");
    m.added.insert("a".to_string());
    assert_eq!(render(&m)["search"]["results"][0]["button"], "full");
}

#[test]
fn added_songs_can_be_added_again() {
    let mut m = model(json!({ "me": { "pending_count": 1, "limit": 3 } }));
    m.results = vec![serde_json::from_value(json!({ "video_id": "a", "title": "A" })).unwrap()];
    m.added.insert("a".to_string());
    assert_eq!(render(&m)["search"]["results"][0]["button"], "added");
    m.adding = true;
    assert_eq!(render(&m)["search"]["results"][0]["button"], "adding");
}

#[test]
fn everyone_can_pause_but_only_the_owner_can_adjust() {
    let song = |is_mine| {
        model(json!({ "now_playing": {
            "id": "1", "is_mine": is_mine, "ready": true, "speed": 1.0, "cuts_vocals": false,
            "synced_lyrics": true, "lyrics_offset_ms": -500,
        }}))
    };
    let others = render(&song(false))["now"].clone();
    assert!(others["remote"].is_null());
    assert_eq!(others["ready"], true);
    let remote = render(&song(true))["now"]["remote"].clone();
    assert_eq!(remote["speed"], "1.00x");
    assert!(remote["vocal"].is_null());
    assert_eq!(remote["lyrics"], "-0.5 วิ");
}

#[test]
fn download_status_shows_progress_and_time() {
    let m = model(json!({ "queue": [{
        "id": "1", "status": "downloading", "progress_pct": 40, "elapsed_secs": 75,
    }]}));
    assert_eq!(render(&m)["queue"][0]["status"], "กำลังโหลด 40% · 1:15");
}

#[test]
fn a_playable_song_shows_how_much_of_its_vocal_is_removed() {
    let status = |progress: serde_json::Value| {
        let m =
            model(json!({ "queue": [{ "id": "1", "status": "ready", "progress_pct": progress }]}));
        render(&m)["queue"][0]["status"]
            .as_str()
            .unwrap()
            .to_string()
    };
    assert_eq!(status(json!(40)), "พร้อมเล่น · ตัดเสียงร้อง 40%");
    assert_eq!(status(json!(null)), "พร้อมเล่น");
}

#[test]
fn missing_tools_are_reported() {
    let m = model(json!({ "server": {
        "tunnel_status": "ปิดอยู่",
        "deps": { "checked": true, "separation": false, "cloudflared": false },
    }}));
    let warning = render(&m)["dep_warning"].as_str().unwrap().to_string();
    assert!(warning.contains("ตัวตัดเสียงร้อง"));
    assert!(!warning.contains("cloudflared"));
}

#[test]
fn playlist_links_are_recognised() {
    use crate::text::{LinkKind, link_kind};
    let kind = link_kind;
    assert_eq!(kind("https://youtu.be/jNQXAC9IVRw"), LinkKind::Song);
    assert_eq!(
        kind("https://www.youtube.com/playlist?list=PL123"),
        LinkKind::Playlist
    );
    assert_eq!(
        kind("https://www.youtube.com/watch?v=jNQXAC9IVRw&list=PL123"),
        LinkKind::SongInPlaylist
    );
    assert_eq!(
        kind("https://youtu.be/jNQXAC9IVRw?list=RDabc"),
        LinkKind::SongInPlaylist
    );
}

#[test]
fn an_opened_album_hides_the_results_behind_it() {
    use crate::model::PlaylistInfo;
    let mut m = model(json!({}));
    let page = json!({
        "collections": [{ "kind": "albums", "id": "a", "title": "A", "subtitle": "Palmy" }],
        "more": "next",
    });
    m.add_page(serde_json::from_value(page).unwrap());
    let search = render(&m)["search"].clone();
    assert_eq!(search["collections"][0]["subtitle"], "Palmy");
    assert_eq!(search["more"], "idle");
    m.playlist = Some(PlaylistInfo {
        title: "A".to_string(),
        truncated: false,
    });
    let search = render(&m)["search"].clone();
    assert_eq!(search["collections"], json!([]));
    assert!(search["more"].is_null());
    assert_eq!(search["playlist"]["can_go_back"], true);
}

#[test]
fn further_pages_skip_songs_already_listed() {
    let mut m = model(json!({}));
    for ids in [["a", "b"], ["b", "c"]] {
        let results: Vec<Value> = ids
            .iter()
            .map(|id| json!({ "video_id": id, "title": id }))
            .collect();
        m.add_page(serde_json::from_value(json!({ "results": results })).unwrap());
    }
    let ids: Vec<&str> = m.results.iter().map(|r| r.video_id.as_str()).collect();
    assert_eq!(ids, ["a", "b", "c"]);
    assert!(m.more.is_none());
}

fn midi_model(songs: usize) -> Model {
    let mut m = model(json!({ "server": { "midi_songs": songs } }));
    m.mode = "midi".to_string();
    m
}

fn list(m: &mut Model, id: &str) {
    let page = json!({ "results": [{ "video_id": id, "title": id }], "more": "next" });
    m.add_page(serde_json::from_value(page).unwrap());
    m.searched = Some(m.listed().to_string());
}

#[test]
fn the_midi_mode_is_offered_only_with_a_library() {
    assert_eq!(render(&Model::default())["search"]["has_midi"], false);
    assert_eq!(render(&model(json!({})))["search"]["has_midi"], false);
    let search = render(&midi_model(1234))["search"].clone();
    assert_eq!(search["has_midi"], true);
    assert!(search["mode_hint"].as_str().unwrap().contains("1234 เพลง"));
}

#[test]
fn selecting_midi_lists_the_library() {
    let mut m = model(json!({ "server": { "midi_songs": 5 } }));
    assert_eq!(m.set_mode("midi".to_string()).as_deref(), Some(""));
    assert_eq!(m.set_mode("karaoke".to_string()), None);
    m.query = " ลาวดวงเดือน ".to_string();
    assert_eq!(
        m.set_mode("midi".to_string()).as_deref(),
        Some("ลาวดวงเดือน")
    );
}

#[test]
fn results_never_outlive_their_source() {
    let mut m = model(json!({ "server": { "midi_songs": 5 } }));
    m.query = "a".to_string();
    // From a pasted playlist, so without a search to repeat.
    list(&mut m, "youtube");
    m.searched = None;
    m.searching = true;
    let before = m.search_id;
    assert!(m.set_mode("midi".to_string()).is_some());
    assert!(m.results.is_empty() && m.more.is_none() && !m.searching);
    assert_ne!(
        m.search_id, before,
        "an answer on its way must not be listed"
    );

    list(&mut m, "midi-1");
    assert_eq!(m.searched.as_deref(), Some("midi"));
    assert_eq!(m.set_mode("video".to_string()).as_deref(), Some("a"));
    assert!(m.results.is_empty());

    // Both video modes list the same videos.
    list(&mut m, "youtube");
    assert_eq!(m.set_mode("video_karaoke".to_string()), None);
    assert_eq!(m.results.len(), 1);
}

#[test]
fn links_are_not_searched_in_the_midi_library() {
    let mut m = model(json!({ "server": { "midi_songs": 5 } }));
    m.query = "https://youtu.be/a".to_string();
    assert_eq!(render(&m)["search"]["is_url"], true);
    assert_eq!(m.set_mode("midi".to_string()), None);
    let search = render(&m)["search"].clone();
    assert_eq!(search["is_url"], false);
    assert_eq!(search["submit_label"], "ค้นหา");
    assert_eq!(search["status"], MIDI_LINK);
}

#[test]
fn a_removed_library_falls_back_to_karaoke() {
    let state = |songs: usize| {
        serde_json::from_value(json!({ "server": { "midi_songs": songs } })).unwrap()
    };
    let mut m = midi_model(5);
    list(&mut m, "midi-1");
    m.set_state(state(4));
    assert_eq!((m.mode.as_str(), m.results.len()), ("midi", 1));
    m.set_state(state(0));
    assert_eq!((m.mode.as_str(), m.results.len()), ("karaoke", 0));
    assert_eq!(render(&m)["search"]["has_midi"], false);
}

#[test]
fn midi_songs_are_worded_as_such() {
    let mut m = model(json!({
        "server": { "midi_songs": 5 },
        "now_playing": {
            "id": "1", "is_mine": true, "mode": "midi", "owner_name": "A",
            "cuts_vocals": true, "vocal_pending": true, "vocal_percent": 0,
        },
        "queue": [
            { "id": "2", "mode": "midi", "status": "downloading", "owner_name": "A" },
            { "id": "3", "mode": "midi", "status": "ready", "progress_pct": 40 },
        ],
        "history": [{ "title": "T", "mode": "midi", "owner_name": "A" }],
    }));
    let v = render(&m);
    assert_eq!(v["now"]["mode"], "MIDI");
    assert_eq!(v["now"]["meta"], json!(["เพิ่มโดย A"]));
    assert_eq!(v["now"]["remote"]["vocal_label"], "ทำนองนำ");
    assert_eq!(v["now"]["remote"]["vocal"], "0%");
    assert_eq!(v["queue"][0]["status"], "กำลังเตรียมเสียง");
    assert_eq!(v["queue"][0]["meta"], json!(["เพิ่มโดย A", "MIDI"]));
    assert_eq!(v["queue"][1]["status"], "พร้อมเล่น");
    assert_eq!(v["history"][0]["meta"], json!(["A", "MIDI"]));
    assert!(!added_message("midi").contains("ร้อง"));

    m.data.as_mut().unwrap().now_playing.as_mut().unwrap().mode = "karaoke".to_string();
    let remote = render(&m)["now"]["remote"].clone();
    assert_eq!(remote["vocal_label"], "เสียงร้องนำ");
    assert_eq!(remote["vocal"], "กำลังตัด…");
}

fn songs(prefix: &str, count: usize) -> Value {
    (0..count)
        .map(|i| json!({ "video_id": format!("{prefix}{i}"), "title": "T" }))
        .collect()
}

fn recommending(similar: usize, hits: usize) -> Model {
    let mut m = model(json!({ "recommend_rev": 1, "me": { "pending_count": 0, "limit": 3 } }));
    let lists = json!({ "rev": 1, "similar": songs("s", similar), "hits": songs("h", hits) });
    m.set_recommend(serde_json::from_value(lists).unwrap());
    m
}

fn shown(m: &Model, section: usize) -> Vec<String> {
    let view = render(m);
    let songs = view["search"]["recommend"]["sections"][section]["songs"].as_array();
    songs
        .unwrap()
        .iter()
        .map(|s| s["video_id"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn recommended_songs_turn_over_and_start_again() {
    let mut m = recommending(7, 3);
    assert_eq!(shown(&m, 0), ["s0", "s1", "s2", "s3", "s4"]);
    m.recommend_page += 1;
    assert_eq!(shown(&m, 0), ["s5", "s6", "s0", "s1", "s2"]);
    assert_eq!(shown(&m, 1), ["h0", "h1", "h2"], "all are shown already");
    assert_eq!(render(&m)["search"]["recommend"]["can_shuffle"], true);
    m.set_recommend(recommending(5, 0).recommend);
    assert_eq!(shown(&m, 0), ["s0", "s1", "s2", "s3", "s4"]);
    let recommend = render(&m)["search"]["recommend"].clone();
    assert_eq!(recommend["can_shuffle"], false);
    assert_eq!(recommend["sections"].as_array().unwrap().len(), 1);
}

#[test]
fn recommended_songs_give_way_to_a_search() {
    let state = |m: &Model| {
        let search = render(m)["search"].clone();
        (
            !search["recommend"].is_null(),
            search["can_go_home"] == true,
        )
    };
    assert_eq!(state(&recommending(0, 0)), (false, false));
    let mut m = recommending(0, 2);
    assert_eq!(state(&m), (true, false));
    m.searching = true;
    assert_eq!(state(&m), (false, false));
    m.searching = false;
    m.link_choice = Some("https://youtu.be/a?list=b".to_string());
    assert_eq!(state(&m), (false, false));
    m.link_choice = None;
    m.query = "a".to_string();
    list(&mut m, "a");
    assert_eq!(state(&m), (false, true));
    m.close_search();
    assert_eq!(state(&m), (true, false));
    assert!(m.query.is_empty());
    m.mode = "midi".to_string();
    assert_eq!(state(&m), (false, false));
    list(&mut m, "midi-1");
    assert_eq!(state(&m), (false, false));
}

#[test]
fn recommended_songs_have_the_buttons_of_results() {
    let mut m = recommending(1, 1);
    let button =
        |m: &Model| render(m)["search"]["recommend"]["sections"][1]["songs"][0]["button"].clone();
    assert_eq!(button(&m), "add");
    m.added.insert("h0".to_string());
    assert_eq!(button(&m), "added");
    m.adding = true;
    assert_eq!(button(&m), "adding");
    m.data.as_mut().unwrap().me.pending_count = 3;
    assert_eq!(button(&m), "full");
}

#[test]
fn recommended_songs_are_fetched_only_when_they_changed() {
    let state = |rev: u64| serde_json::from_value(json!({ "recommend_rev": rev })).unwrap();
    let mut m = Model::default();
    assert!(!m.recommend_is_stale());
    m.set_state(state(1));
    assert!(m.recommend_is_stale());
    m.recommend_loading = true;
    assert!(!m.recommend_is_stale(), "one request at a time");
    m = recommending(1, 1);
    m.set_state(state(1));
    assert!(!m.recommend_is_stale());
    m.set_state(state(2));
    assert!(m.recommend_is_stale() && m.has_recommend());
    m.set_state(state(0));
    assert!(!m.recommend_is_stale() && !m.has_recommend());
}

#[test]
fn songs_from_youtube_have_covers() {
    let id = "dQw4w9WgXcQ";
    let song = json!({ "video_id": id, "title": "T" });
    let mut m = model(json!({ "now_playing": song, "queue": [song], "history": [song] }));
    m.results = vec![serde_json::from_value(song).unwrap()];
    let view = render(&m);
    let url = "https://i.ytimg.com/vi/dQw4w9WgXcQ/mqdefault.jpg";
    assert_eq!(view["now"]["cover"], url);
    assert_eq!(view["queue"][0]["cover"], url);
    assert_eq!(view["history"][0]["cover"], url);
    assert_eq!(view["search"]["results"][0]["cover"], url);
    for id in ["", "midi-0123456789abcdef", "../../etc/p"] {
        assert_eq!(cover_url(id), None, "{id}");
    }
}

#[test]
fn a_radio_is_shown_and_controlled_by_its_maker() {
    let radio = |is_mine: bool, failed: bool| {
        model(json!({ "radio": {
            "id": 1, "video_id": "dQw4w9WgXcQ", "title": "T", "artist": "A",
            "owner_name": "B", "is_mine": is_mine, "failed": failed,
            "styles": [
                { "title": "ทั้งหมด", "selected": true, "loading": false },
                { "title": "ยุค 80", "selected": false, "loading": true },
            ],
        }}))
    };
    assert!(render(&model(json!({})))["radio"].is_null());
    let view = render(&radio(true, false))["radio"].clone();
    assert_eq!(view["is_mine"], true);
    assert_eq!(view["meta"], json!(["A", "เลือกโดย B"]));
    assert_eq!(view["styles"][1]["loading"], true);
    assert!(view["cover"].is_string());
    let failed = render(&radio(false, true))["radio"].clone();
    assert_eq!(failed["is_mine"], false);
    assert_ne!(failed["hint"], view["hint"]);

    let mut m = radio(true, false);
    assert_eq!(render(&m)["can_start_radio"], true);
    m.starting_radio = true;
    assert_eq!(render(&m)["can_start_radio"], false);
}

#[test]
fn a_sung_song_is_asked_for_as_it_was() {
    let m = model(json!({ "history": [{ "video_id": "a", "mode": "video", "key": 2 }] }));
    let song = m.history_song(0).unwrap();
    assert_eq!((&song["mode"], &song["key"]), (&json!("video"), &json!(2)));
    assert_eq!(song["exact"], true);
    assert!(m.history_song(1).is_none());
}

#[test]
fn searches_are_suggested_for_words_only() {
    let mut m = model(json!({ "server": { "midi_songs": 20 } }));
    assert!(m.set_query("body".to_string()));
    let typed = m.suggest_id;
    m.suggestions = vec!["bodyslam".to_string()];
    assert_eq!(render(&m)["search"]["suggestions"], json!(["bodyslam"]));

    // The list stays while typing goes on, but answers for older words are dropped.
    assert!(m.set_query("bodys".to_string()));
    assert_ne!(m.suggest_id, typed);
    assert_eq!(m.suggestions.len(), 1);
    m.searching = true;
    assert_eq!(render(&m)["search"]["suggestions"], json!([]));
    m.searching = false;

    for query in ["  ", "https://youtu.be/a"] {
        m.suggestions = vec!["old".to_string()];
        assert!(!m.set_query(query.to_string()));
        assert!(m.suggestions.is_empty());
    }
    m.suggestions = vec!["old".to_string()];
    m.set_mode(MIDI.to_string());
    assert!(m.suggestions.is_empty());
    assert!(!m.set_query("body".to_string()));
}
