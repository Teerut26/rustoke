//! The page's behaviour. React calls these methods and draws the view it is sent.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use js_sys::Function;
use serde_json::{Value, json};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::api::{Playlist, Recommend, SearchPage, SearchResult, State};
use crate::browser;
use crate::model::{Model, PlaylistInfo, Tone};
use crate::text::{LinkKind, MIDI, MIDI_LINK, added_message, link_kind, looks_like_url, signed};
use crate::view::view;

const CID_KEY: &str = "rustoke_cid";
const NAME_KEY: &str = "rustoke_name";
const MAX_NAME: usize = 20;
const MAX_KEY: i32 = 6;
const POLL_MS: i32 = 2_000;
const REFRESH_TIMEOUT_MS: i32 = 10_000;
const TOAST_MS: i32 = 3_400;
const STATUS_MS: i32 = 4_500;
/// Suggestions are asked for once nothing was typed for this long.
const SUGGEST_DELAY_MS: i32 = 300;
const SUGGEST_TIMEOUT_MS: i32 = 6_000;

#[derive(Default)]
struct Refresh {
    sent: u32,
    applied: u32,
    pending: u32,
}

struct App {
    model: RefCell<Model>,
    refresh: RefCell<Refresh>,
    client_id: String,
    on_change: Function,
    last_view: RefCell<String>,
    started: Cell<bool>,
}

#[wasm_bindgen]
pub struct Remote(Rc<App>);

#[wasm_bindgen]
impl Remote {
    /// `on_change` receives the view as JSON whenever it changes.
    #[wasm_bindgen(constructor)]
    pub fn new(on_change: Function) -> Remote {
        let client_id = browser::load(CID_KEY)
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| {
                let id = browser::new_client_id();
                browser::save(CID_KEY, &id);
                id
            });
        let name = browser::load(NAME_KEY).unwrap_or_default();
        let model = Model {
            name_dialog: name.is_empty().then(String::new),
            name,
            ..Model::default()
        };
        Remote(Rc::new(App {
            model: RefCell::new(model),
            refresh: RefCell::default(),
            client_id,
            on_change,
            last_view: RefCell::default(),
            started: Cell::new(false),
        }))
    }

    /// Send the first view and keep the state fresh.
    pub fn start(&self) {
        if self.0.started.replace(true) {
            return;
        }
        self.0.emit();
        let app = self.0.clone();
        spawn_local(async move { app.refresh().await });
        let app = self.0.clone();
        browser::every(POLL_MS, move || app.poll());
    }

    /// Refresh now, unless the page is hidden or already waiting.
    pub fn poll(&self) {
        self.0.poll();
    }

    pub fn set_query(&self, query: String) {
        let mut suggest = false;
        self.0.update(|m| suggest = m.set_query(query));
        if !suggest {
            return;
        }
        let id = self.0.model.borrow().suggest_id;
        let app = self.0.clone();
        browser::after(SUGGEST_DELAY_MS, move || {
            if app.model.borrow().suggest_id == id {
                spawn_local(async move { app.suggest(id).await });
            }
        });
    }

    /// Search for a suggestion.
    pub fn pick_suggestion(&self, words: String) {
        self.0.update(|m| {
            m.set_query(words);
            m.close_suggestions();
        });
        self.submit();
    }

    pub fn close_suggestions(&self) {
        self.0.update(Model::close_suggestions);
    }

    pub fn set_mode(&self, mode: String) {
        let mut query = None;
        self.0.update(|m| query = m.set_mode(mode));
        match query {
            Some(query) => {
                let app = self.0.clone();
                spawn_local(async move { app.search(query).await });
            }
            None => self.0.refresh_search(),
        }
    }

    /// What a karaoke search lists.
    pub fn set_kind(&self, kind: String) {
        self.0.update(|m| m.kind = kind);
        self.0.refresh_search();
    }

    /// Search for the suggested spelling.
    pub fn accept_spelling(&self) {
        let query = {
            let m = self.0.model.borrow();
            if m.adding || m.searching {
                return;
            }
            m.spelling.as_ref().map(|s| s.query.clone())
        };
        let Some(query) = query else { return };
        self.0.update(|m| m.query.clone_from(&query));
        let app = self.0.clone();
        spawn_local(async move { app.search(query).await });
    }

    /// Load the next page; `retry` after it failed.
    pub fn load_more(&self, retry: bool) {
        let next = {
            let m = self.0.model.borrow();
            let waiting = m.searching || m.loading_more || m.playlist.is_some();
            if waiting || (m.more_failed && !retry) {
                return;
            }
            m.more.clone().zip(m.searched.clone())
        };
        let Some((token, kind)) = next else { return };
        let app = self.0.clone();
        spawn_local(async move { app.load_more(token, kind).await });
    }

    /// List the songs of the album, artist or playlist at `index`.
    pub fn open_collection(&self, index: usize) {
        let picked = {
            let m = self.0.model.borrow();
            if m.adding || m.searching {
                return;
            }
            m.collections.get(index).cloned()
        };
        let Some(picked) = picked else { return };
        let body = json!({ "kind": picked.kind, "id": picked.id });
        let app = self.0.clone();
        spawn_local(async move { app.list_songs("/collection", body).await });
    }

    /// From a collection's songs back to the search results.
    pub fn close_collection(&self) {
        if self.0.model.borrow().searching {
            return;
        }
        self.0.update(|m| {
            m.playlist = None;
            m.results.clear();
            m.search_status = None;
        });
    }

    /// Show other recommended songs.
    pub fn shuffle_recommend(&self) {
        self.0.update(|m| m.recommend_page += 1);
    }

    /// Close the search and show the recommended songs again.
    pub fn close_search(&self) {
        let busy = {
            let m = self.0.model.borrow();
            m.adding || m.searching
        };
        if !busy {
            self.0.update(Model::close_search);
        }
    }

    /// Queue a recommended song, always in karaoke mode.
    pub fn add_recommended(&self, video_id: String) {
        let found = {
            let m = self.0.model.borrow();
            if m.adding {
                return;
            }
            let mut songs = m.recommend.similar.iter().chain(&m.recommend.hits);
            songs.find(|r| r.video_id == video_id).cloned()
        };
        let Some(song) = found else { return };
        if !self.0.require_name() {
            return;
        }
        let body = json!({
            "video_id": song.video_id,
            "title": song.title,
            "artist": song.artist,
            "duration_secs": song.duration_secs,
            "mode": "karaoke",
            // The app then swaps a music video for its song.
            "playlist": !song.song,
        });
        let app = self.0.clone();
        spawn_local(async move {
            if app.submit_song(body).await.is_ok() {
                app.update(|m| {
                    m.added.insert(video_id);
                });
            }
        });
    }

    /// Key for the next song to be added.
    pub fn step_add_key(&self, step: i32) {
        self.0
            .update(|m| m.key = (m.key + step).clamp(-MAX_KEY, MAX_KEY));
    }

    /// The search box was submitted: add a pasted link, or search.
    pub fn submit(&self) {
        let (query, busy, midi) = {
            let m = self.0.model.borrow();
            let busy = m.adding || m.searching;
            (m.query.trim().to_string(), busy, m.is_midi())
        };
        if midi && looks_like_url(&query) {
            self.0.update(|m| m.set_status(MIDI_LINK, Tone::Error));
            return;
        }
        // A blank query lists the whole MIDI library.
        if query.is_empty() && !midi {
            self.0.toast("พิมพ์ชื่อเพลงหรือวางลิงก์ YouTube ก่อนนะ", false);
            return;
        }
        if !self.0.require_name() || busy {
            return;
        }
        let app = self.0.clone();
        if looks_like_url(&query) {
            match link_kind(&query) {
                LinkKind::Song => spawn_local(async move { app.add_url(query).await }),
                LinkKind::Playlist => spawn_local(async move { app.load_playlist(query).await }),
                LinkKind::SongInPlaylist => app.update(|m| m.link_choice = Some(query)),
            }
        } else {
            spawn_local(async move { app.search(query).await });
        }
    }

    /// Answer to "one song or the whole playlist?".
    pub fn choose_link(&self, whole_playlist: bool) {
        let url = {
            let m = self.0.model.borrow();
            if m.adding || m.searching {
                return;
            }
            m.link_choice.clone()
        };
        let Some(url) = url else { return };
        if !self.0.require_name() {
            return;
        }
        self.0.update(|m| m.link_choice = None);
        let app = self.0.clone();
        if whole_playlist {
            spawn_local(async move { app.load_playlist(url).await });
        } else {
            spawn_local(async move { app.add_url(url).await });
        }
    }

    /// Queue the playlist songs not added from this list yet, in order, until the quota runs out.
    pub fn add_all(&self) {
        let songs: Vec<SearchResult> = {
            let m = self.0.model.borrow();
            if m.adding || m.playlist.is_none() {
                return;
            }
            m.results
                .iter()
                .filter(|r| !m.added.contains(&r.video_id))
                .cloned()
                .collect()
        };
        if songs.is_empty() || !self.0.require_name() {
            return;
        }
        let app = self.0.clone();
        spawn_local(async move { app.add_songs(songs).await });
    }

    pub fn add_result(&self, video_id: String) {
        let found = {
            let m = self.0.model.borrow();
            if m.adding {
                return;
            }
            let query = m.last_query.clone();
            m.results
                .iter()
                .find(|r| r.video_id == video_id)
                .map(|r| (r.clone(), query, m.playlist.is_some()))
        };
        let Some((result, query, from_playlist)) = found else {
            return;
        };
        if !self.0.require_name() {
            return;
        }
        let query = if query.is_empty() {
            result.title.clone()
        } else {
            query
        };
        let song = json!({
            "video_id": result.video_id,
            "title": result.title,
            "artist": result.artist,
            "duration_secs": result.duration_secs,
            "query": query,
            "exact": is_picked_video(&result, from_playlist),
            "playlist": is_picked_video(&result, from_playlist),
        });
        let app = self.0.clone();
        spawn_local(async move {
            if app.submit_song(song).await.is_ok() {
                app.update(|m| {
                    m.added.insert(video_id);
                    if from_playlist {
                        m.key = 0;
                    }
                });
            }
        });
    }

    /// Queue the song at `index` of the history again, with its own mode and key.
    pub fn sing_again(&self, index: usize) {
        let song = {
            let m = self.0.model.borrow();
            if m.adding {
                return;
            }
            m.history_song(index)
        };
        let Some(song) = song else { return };
        if !self.0.require_name() {
            return;
        }
        let app = self.0.clone();
        spawn_local(async move {
            let _ = app.submit_song(song).await;
        });
    }

    /// Make a radio from a search result or a recommended song.
    pub fn radio_from_result(&self, video_id: String) {
        let song = {
            let m = self.0.model.borrow();
            let lists = [&m.results, &m.recommend.similar, &m.recommend.hits];
            let found = lists.into_iter().flatten().find(|r| r.video_id == video_id);
            found.map(|song| {
                json!({
                    "video_id": song.video_id,
                    "title": song.title,
                    "artist": song.artist,
                    "duration_secs": song.duration_secs,
                    "key": m.key,
                    // The app then swaps a music video for its song.
                    "playlist": !song.song,
                })
            })
        };
        self.0.start_radio(song);
    }

    /// Make a radio from the playing song.
    pub fn radio_from_now(&self) {
        let song = {
            let m = self.0.model.borrow();
            let now = m.data.as_ref().and_then(|d| d.now_playing.as_ref());
            now.map(|s| {
                json!({
                    "video_id": s.video_id,
                    "title": s.title,
                    "artist": s.artist,
                    "mode": s.mode,
                    "exact": true,
                })
            })
        };
        self.0.start_radio(song);
    }

    /// Make a radio from a waiting song.
    pub fn radio_from_queue(&self, song_id: String) {
        let song = {
            let m = self.0.model.borrow();
            let mut queue = m.data.iter().flat_map(|d| &d.queue);
            queue.find(|s| s.id == song_id).map(|s| {
                json!({
                    "video_id": s.video_id,
                    "title": s.title,
                    "artist": s.artist,
                    "duration_secs": s.duration_secs,
                    "mode": s.mode,
                    "key": s.key,
                    "exact": true,
                })
            })
        };
        self.0.start_radio(song);
    }

    /// Make a radio from the song at `index` of the history.
    pub fn radio_from_history(&self, index: usize) {
        let song = self.0.model.borrow().history_song(index);
        self.0.start_radio(song);
    }

    /// Change the radio to the style at `index`.
    pub fn pick_radio_style(&self, index: usize) {
        if let Some(body) = self.0.radio_body(index) {
            self.0.post_and_refresh("/radio/style", body);
        }
    }

    pub fn stop_radio(&self) {
        if let Some(body) = self.0.radio_body(0) {
            self.0.post_and_refresh("/radio/stop", body);
        }
    }

    /// One button of the remote. The server refuses what only the owner may do.
    pub fn control(&self, action: String, step: i32) {
        let song_id = {
            let m = self.0.model.borrow();
            let now = m.data.as_ref().and_then(|d| d.now_playing.as_ref());
            now.map(|n| n.id.clone())
        };
        let Some(song_id) = song_id else { return };
        if action == "skip" && !browser::confirm("ข้ามเพลงนี้เลยไหม?")
        {
            return;
        }
        let body = json!({
            "client_id": self.0.client_id,
            "song_id": song_id,
            "action": action,
            "step": step,
        });
        self.0.post_and_refresh("/control", body);
    }

    pub fn move_song(&self, song_id: String, up: bool) {
        let body = json!({ "client_id": self.0.client_id, "song_id": song_id, "up": up });
        self.0.post_and_refresh("/reorder", body);
    }

    pub fn remove(&self, song_id: String) {
        if !self.0.model.borrow_mut().removing.insert(song_id.clone()) {
            return;
        }
        self.0.emit();
        let body = json!({ "client_id": self.0.client_id, "song_id": song_id });
        let app = self.0.clone();
        spawn_local(async move {
            match browser::post::<Value>("/remove", &body).await {
                Ok(_) => {
                    app.toast("ลบเพลงออกจากคิวแล้ว", false);
                    app.refresh().await;
                }
                Err(message) => app.toast(message, true),
            }
            app.update(|m| {
                m.removing.remove(&song_id);
            });
        });
    }

    pub fn cheer(&self, kind: String) {
        if !self.0.require_name() {
            return;
        }
        let name = self.0.model.borrow().name.clone();
        let body = json!({ "client_id": self.0.client_id, "name": name, "kind": kind });
        let app = self.0.clone();
        spawn_local(async move {
            if let Err(message) = browser::post::<Value>("/react", &body).await {
                app.toast(message, true);
            }
        });
    }

    pub fn install_retry(&self) {
        self.0.install("/install/retry", "เริ่มติดตั้งอีกครั้ง");
    }

    pub fn install_cancel(&self) {
        self.0.install("/install/cancel", "กำลังยกเลิกการติดตั้ง...");
    }

    pub fn open_name(&self) {
        self.0.update(|m| m.name_dialog = Some(String::new()));
    }

    pub fn close_name(&self) {
        self.0.update(|m| m.name_dialog = None);
    }

    pub fn save_name(&self, value: String) {
        let name: String = value.trim().chars().take(MAX_NAME).collect();
        if name.is_empty() {
            self.0
                .update(|m| m.name_dialog = Some("กรุณาพิมพ์ชื่อเล่นก่อนนะ".to_string()));
            return;
        }
        let is_new = self.0.model.borrow().name.is_empty();
        browser::save(NAME_KEY, &name);
        let message = if is_new {
            format!("ยินดีต้อนรับ {name}")
        } else {
            "บันทึกชื่อแล้ว".to_string()
        };
        self.0.update(|m| {
            m.name = name;
            m.name_dialog = None;
        });
        self.0.toast(message, false);
    }
}

/// Videos in a playlist were picked as they are, like a pasted link.
fn is_picked_video(result: &SearchResult, from_playlist: bool) -> bool {
    from_playlist && !result.song
}

impl App {
    fn emit(&self) {
        let next = serde_json::to_string(&view(&self.model.borrow())).unwrap_or_default();
        if *self.last_view.borrow() == next {
            return;
        }
        self.last_view.borrow_mut().clone_from(&next);
        // No borrow is held here: React may call back in while handling it.
        let _ = self.on_change.call1(&JsValue::NULL, &next.into());
    }

    fn update(&self, change: impl FnOnce(&mut Model)) {
        change(&mut self.model.borrow_mut());
        self.emit();
    }

    fn toast(self: &Rc<Self>, message: impl Into<String>, error: bool) {
        let id = {
            let mut m = self.model.borrow_mut();
            m.toast_seq += 1;
            m.toast = Some((message.into(), error, m.toast_seq));
            m.toast_seq
        };
        self.emit();
        let app = self.clone();
        browser::after(TOAST_MS, move || {
            app.update(|m| {
                if m.toast.as_ref().is_some_and(|t| t.2 == id) {
                    m.toast = None;
                }
            });
        });
    }

    fn require_name(&self) -> bool {
        let named = !self.model.borrow().name.is_empty();
        if !named {
            self.update(|m| m.name_dialog = Some(String::new()));
        }
        named
    }

    fn poll(self: &Rc<Self>) {
        if browser::is_visible() && self.refresh.borrow().pending == 0 {
            let app = self.clone();
            spawn_local(async move { app.refresh().await });
        }
    }

    async fn refresh(self: &Rc<Self>) {
        let seq = {
            let mut r = self.refresh.borrow_mut();
            r.sent += 1;
            r.pending += 1;
            r.sent
        };
        let id = String::from(js_sys::encode_uri_component(&self.client_id));
        let answer =
            browser::get::<State>(&format!("/state?client_id={id}"), REFRESH_TIMEOUT_MS).await;
        // Answers can arrive out of order; never go back to an older one.
        let current = {
            let mut r = self.refresh.borrow_mut();
            r.pending -= 1;
            let current = seq > r.applied;
            if current && answer.is_ok() {
                r.applied = seq;
            }
            current
        };
        if current {
            self.update(|m| match answer {
                Ok(state) => m.set_state(state),
                Err(_) => m.offline = true,
            });
            if self.model.borrow().recommend_is_stale() {
                let app = self.clone();
                spawn_local(async move { app.load_recommend().await });
            }
        }
    }

    /// Fetch the recommended songs. After a failure the next refresh tries again.
    async fn load_recommend(&self) {
        // Not through `update`: nothing on screen depends on it.
        self.model.borrow_mut().recommend_loading = true;
        let answer = browser::get::<Recommend>("/recommend", REFRESH_TIMEOUT_MS).await;
        self.update(|m| {
            m.recommend_loading = false;
            if let Ok(recommend) = answer {
                m.set_recommend(recommend);
            }
        });
    }

    fn radio_body(&self, style: usize) -> Option<Value> {
        let m = self.model.borrow();
        let radio = m.data.as_ref()?.radio.as_ref()?;
        Some(json!({ "client_id": self.client_id, "radio_id": radio.id, "style": style }))
    }

    fn start_radio(self: &Rc<Self>, song: Option<Value>) {
        let Some(mut body) = song.filter(|_| !self.model.borrow().starting_radio) else {
            return;
        };
        if !self.require_name() {
            return;
        }
        body["client_id"] = self.client_id.clone().into();
        body["name"] = self.model.borrow().name.clone().into();
        self.update(|m| m.starting_radio = true);
        self.toast("กำลังหาเพลงแนวเดียวกัน...", false);
        let app = self.clone();
        spawn_local(async move {
            match browser::post::<Value>("/radio", &body).await {
                Ok(_) => {
                    app.toast("เติมคิวตามเพลงนี้แล้ว ปรับแนวเพลงได้ที่แท็บคิว", false);
                    app.refresh().await;
                }
                Err(message) => app.toast(message, true),
            }
            app.update(|m| m.starting_radio = false);
        });
    }

    fn post_and_refresh(self: &Rc<Self>, path: &'static str, body: Value) {
        let app = self.clone();
        spawn_local(async move {
            match browser::post::<Value>(path, &body).await {
                Ok(_) => app.refresh().await,
                Err(message) => app.toast(message, true),
            }
        });
    }

    fn install(self: &Rc<Self>, path: &'static str, message: &'static str) {
        if self.model.borrow().install_busy {
            return;
        }
        self.update(|m| m.install_busy = true);
        let app = self.clone();
        spawn_local(async move {
            match browser::post::<Value>(path, &json!({})).await {
                Ok(_) => {
                    app.toast(message, false);
                    app.refresh().await;
                }
                Err(message) => app.toast(message, true),
            }
            app.update(|m| m.install_busy = false);
        });
    }

    /// Search again when the mode or tab now lists another kind of result.
    fn refresh_search(self: &Rc<Self>) {
        let query = {
            let m = self.model.borrow();
            let stale = m.searched.as_deref().is_some_and(|kind| kind != m.listed());
            (stale && !m.searching && !m.adding).then(|| m.last_query.clone())
        };
        if let Some(query) = query {
            let app = self.clone();
            spawn_local(async move { app.search(query).await });
        }
    }

    /// Load suggestions for the words typed, unless they change meanwhile.
    async fn suggest(self: Rc<Self>, id: u32) {
        let query = browser::encode(self.model.borrow().query.trim());
        let path = format!("/suggest?q={query}");
        let answer = browser::get::<Vec<String>>(&path, SUGGEST_TIMEOUT_MS).await;
        self.update(|m| {
            if m.suggest_id == id {
                // Only a help, so nothing is said when there are none.
                m.suggestions = answer.unwrap_or_default();
            }
        });
    }

    async fn search(self: Rc<Self>, query: String) {
        let (mode, kind, listed) = {
            let m = self.model.borrow();
            (m.mode.clone(), m.kind.clone(), m.listed().to_string())
        };
        self.update(|m| {
            m.clear_results();
            m.searching = true;
            m.searched = Some(listed);
            m.last_query.clone_from(&query);
            let source = if m.is_midi() {
                "คลัง MIDI"
            } else {
                " YouTube"
            };
            m.set_status(format!("กำลังค้นหา{source}..."), Tone::Info);
        });
        let search_id = self.model.borrow().search_id;
        let body = json!({ "q": query, "mode": mode, "kind": kind });
        let answer = browser::post::<SearchPage>("/search", &body).await;
        self.update(|m| {
            if m.search_id != search_id {
                return;
            }
            m.searching = false;
            match answer {
                Ok(mut found) => {
                    m.spelling = found.spelling.take();
                    m.add_page(found);
                    match (m.results.len(), m.collections.len()) {
                        (0, 0) => m.set_status("ไม่พบผลการค้นหา ลองคำอื่นดูนะ", Tone::Error),
                        // Only the first page of a long list, so its length says little.
                        _ if m.is_midi() && m.more.is_some() => {
                            m.set_status("เลือกเพลงที่ต้องการแล้วกด “เข้าคิว”", Tone::Info)
                        }
                        (0, n) => m.set_status(
                            format!("พบ {n} รายการ — กด “ดูเพลง” เพื่อเลือกเพลงข้างใน"),
                            Tone::Info,
                        ),
                        (n, _) => m.set_status(
                            format!("พบ {n} เพลง — เลือกเพลงที่ต้องการแล้วกด “เข้าคิว”"),
                            Tone::Info,
                        ),
                    }
                }
                Err(message) => m.set_status(message, Tone::Error),
            }
        });
        // The mode may have changed while waiting.
        self.refresh_search();
    }

    async fn load_playlist(self: Rc<Self>, url: String) {
        self.update(Model::clear_results);
        self.list_songs("/playlist", json!({ "url": url })).await;
    }

    async fn load_more(self: Rc<Self>, token: String, kind: String) {
        let (search_id, mode) = {
            let m = self.model.borrow();
            (m.search_id, m.mode.clone())
        };
        self.update(|m| {
            m.loading_more = true;
            m.more_failed = false;
        });
        let mut body = json!({ "more": token, "mode": mode });
        // Only karaoke lists kinds; the app knows no others.
        if !["videos", MIDI].contains(&kind.as_str()) {
            body["kind"] = kind.into();
        }
        let answer = browser::post::<SearchPage>("/search", &body).await;
        self.update(|m| {
            if m.search_id != search_id {
                return;
            }
            m.loading_more = false;
            match answer {
                Ok(page) => m.add_page(page),
                Err(message) => {
                    m.more_failed = true;
                    m.set_status(message, Tone::Error);
                }
            }
        });
    }

    /// List the songs `path` answers with.
    async fn list_songs(self: &Rc<Self>, path: &str, body: Value) {
        self.update(|m| {
            m.searching = true;
            m.set_status("กำลังโหลดเพลง...", Tone::Info);
        });
        let search_id = self.model.borrow().search_id;
        let answer = browser::post::<Playlist>(path, &body).await;
        self.update(|m| {
            if m.search_id != search_id {
                return;
            }
            m.searching = false;
            match answer {
                Ok(found) => {
                    m.added.clear();
                    m.search_status = None;
                    m.playlist = Some(PlaylistInfo {
                        title: found.title,
                        truncated: found.truncated,
                    });
                    m.results = found.songs;
                }
                Err(message) => m.set_status(message, Tone::Error),
            }
        });
        // The mode or tab may have changed while waiting.
        self.refresh_search();
    }

    async fn add_songs(self: Rc<Self>, songs: Vec<SearchResult>) {
        let total = songs.len();
        let (mode, key) = {
            let m = self.model.borrow();
            (m.mode.clone(), m.key)
        };
        self.update(|m| m.adding = true);
        let (mut added, mut skipped) = (0, 0);
        let mut full = None;
        for (index, song) in songs.into_iter().enumerate() {
            self.update(|m| {
                m.set_status(
                    format!("กำลังเพิ่ม {}/{total}... อย่าเพิ่งปิดหน้านี้", index + 1),
                    Tone::Info,
                )
            });
            let body = json!({
                "client_id": self.client_id,
                "name": self.model.borrow().name,
                "mode": mode,
                "key": key,
                "video_id": song.video_id,
                "title": song.title,
                "artist": song.artist,
                "duration_secs": song.duration_secs,
                "exact": is_picked_video(&song, true),
                "playlist": is_picked_video(&song, true),
            });
            match browser::post::<Value>("/queue", &body).await {
                Ok(_) => {
                    added += 1;
                    self.update(|m| {
                        m.added.insert(song.video_id);
                    });
                }
                Err(message) if message.contains("เพิ่มเพลงครบ") => {
                    full = Some(message);
                    break;
                }
                Err(_) => skipped += 1,
            }
        }
        let mut summary = format!("เพิ่มเข้าคิว {added} เพลง");
        if skipped > 0 {
            summary.push_str(&format!(" · ข้าม {skipped} เพลง (ยาวเกินหรือเพิ่มไม่ได้)"));
        }
        if let Some(message) = full {
            summary.push_str(&format!(" · {message}"));
        }
        self.update(|m| {
            m.adding = false;
            m.key = 0;
            m.set_status(summary, if added > 0 { Tone::Ok } else { Tone::Error });
        });
        self.refresh().await;
    }

    async fn add_url(self: Rc<Self>, url: String) {
        self.update(|m| m.set_status("กำลังตรวจสอบลิงก์ YouTube...", Tone::Info));
        let search_id = self.model.borrow().search_id;
        let answer = self.submit_song(json!({ "url": url })).await;
        if self.model.borrow().search_id != search_id {
            // Something else is listed by now; the toast has told how it went.
            return;
        }
        match answer {
            Ok(()) => {
                const DONE: &str = "เพิ่มเข้าคิวแล้ว! กำลังเตรียมเพลง...";
                self.update(|m| {
                    m.query.clear();
                    m.clear_results();
                    m.set_status(DONE, Tone::Ok);
                });
                let app = self.clone();
                browser::after(STATUS_MS, move || {
                    app.update(|m| {
                        if m.search_status.as_ref().is_some_and(|s| s.0 == DONE) {
                            m.search_status = None;
                        }
                    });
                });
            }
            Err(message) => self.update(|m| m.set_status(message, Tone::Error)),
        }
    }

    /// Add a song to the queue in the selected mode; fields of `song` win.
    async fn submit_song(self: &Rc<Self>, song: Value) -> Result<(), String> {
        let mut body = {
            let m = self.model.borrow();
            json!({
                "client_id": self.client_id,
                "name": m.name,
                "mode": m.mode,
                "key": m.key,
            })
        };
        if let (Some(body), Value::Object(song)) = (body.as_object_mut(), song) {
            body.extend(song);
        }
        self.update(|m| m.adding = true);
        let answer = browser::post::<Value>("/queue", &body).await;
        match &answer {
            Ok(_) => {
                let mode = body["mode"].as_str().unwrap_or_default();
                let key = body["key"].as_i64().unwrap_or(0);
                let mut message = added_message(mode).to_string();
                if key != 0 {
                    message.push_str(&format!(" (คีย์ {})", signed(key)));
                }
                self.toast(message, false);
                if body["exact"] != Value::Bool(true) {
                    self.update(|m| m.key = 0);
                }
                self.refresh().await;
            }
            Err(message) => self.toast(message.clone(), true),
        }
        self.update(|m| m.adding = false);
        self.refresh_search();
        answer.map(|_| ())
    }
}
