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
fn only_the_owner_gets_the_remote() {
    let song = |is_mine| {
        model(json!({ "now_playing": {
            "id": "1", "is_mine": is_mine, "speed": 1.0, "cuts_vocals": false,
            "synced_lyrics": true, "lyrics_offset_ms": -500,
        }}))
    };
    assert!(render(&song(false))["now"]["remote"].is_null());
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
        "deps": { "checked": true, "ffmpeg": true, "separation": false, "cloudflared": false },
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
