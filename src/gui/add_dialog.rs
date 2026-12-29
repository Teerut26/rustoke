//! "Add song" dialog: suggested songs, YouTube search, pasted link, or the library
//! of MIDI songs.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use eframe::egui::{self, Ui};
use egui_phosphor::regular as icons;

use super::radio_panel::{RadioSeed, RowClick, radio_btn};
use super::recommend_panel::{self, HITS, SIMILAR};
use super::theme::*;
use super::widgets::*;
use crate::model::{
    Collection, MAX_KEY, PlayMode, Playlist, SearchKind, SearchPage, SearchResult, Spelling,
};
use crate::state::{DESKTOP_OWNER_NAME, MidiStatus, Recommendations, Shared};
use crate::util::truncate_chars;
use crate::youtube::{is_youtube_url, playlist_id_from_url, video_id_from_url};

/// Limits for the height of a list of songs, which takes what the window has left.
const MIN_LIST_HEIGHT: f32 = 180.0;
const MAX_LIST_HEIGHT: f32 = 560.0;
/// The dialog's padding, and some space around it.
const AROUND_DIALOG: f32 = 2.0 * (20.0 + 12.0);
/// Suggestions are asked for once nothing was typed for this long.
const SUGGEST_DELAY: Duration = Duration::from_millis(300);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    Search,
    Recommended,
}

enum Msg {
    Search(Result<SearchPage, String>),
    /// A further page of search number `search`.
    More {
        search: u64,
        result: Result<SearchPage, String>,
    },
    /// Popular searches for what was typed when `suggest_id` was `id`.
    Suggested {
        id: u64,
        result: Result<Vec<String>, String>,
    },
    Playlist(Result<Playlist, String>),
    Added {
        video_id: String,
        /// Where it was added from.
        tab: Tab,
        mode: PlayMode,
        result: Result<(), String>,
    },
    /// A radio was made, or not, from a song of this tab.
    Radio(Tab, Result<(), String>),
    LinkAdded {
        mode: PlayMode,
        result: Result<(), String>,
    },
    AddedAll {
        video_ids: Vec<String>,
        added: usize,
        skipped: usize,
    },
}

enum Action {
    ShowTab(Tab),
    Submit,
    Add(SearchResult),
    /// A suggested song, which is added in karaoke mode whatever mode is chosen.
    AddRecommended(SearchResult),
    /// Make a radio from it.
    Radio(SearchResult),
    AddAll,
    ChooseKind(SearchKind),
    /// Search for these words instead.
    SearchFor(String),
    LoadMore,
    Open(Collection),
    /// From a collection's songs back to the results.
    Back,
    /// Answer to "one song or the whole playlist?".
    ChooseLink {
        whole_playlist: bool,
    },
}

/// What a search lists. Results of one kind must not be added in the mode of another.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Listing {
    Music(SearchKind),
    Videos,
    /// The library as it was, because its songs change when it is read again.
    Midi {
        folder: Option<PathBuf>,
        songs: usize,
        scanning: bool,
    },
}

/// What has to happen to the results after the mode, the tab or the library changed.
#[derive(Debug, PartialEq, Eq)]
enum Refresh {
    Keep,
    Clear,
    Search(String),
}

pub struct AddDialog {
    open: bool,
    tab: Tab,
    focus_input: bool,
    query: String,
    mode: PlayMode,
    /// What a karaoke search lists.
    kind: SearchKind,
    /// Key for the next song added.
    key: i32,
    busy: bool,
    status: Option<Status>,
    results: Vec<SearchResult>,
    /// Albums, artists or playlists found. Kept while the songs of one are listed.
    collections: Vec<Collection>,
    /// Token of the search's next page.
    more: Option<String>,
    loading_more: bool,
    /// Wait for a click before trying the next page again.
    more_failed: bool,
    spelling: Option<Spelling>,
    /// Popular searches like the words typed, listed under the input.
    suggestions: Vec<String>,
    /// The suggestion chosen with the arrow keys.
    suggestion: Option<usize>,
    /// When to ask for suggestions.
    suggest_at: Option<Instant>,
    /// Changes with every key typed, to drop suggestions for older words.
    suggest_id: u64,
    /// Counts searches, to drop pages of an older one.
    search_id: u64,
    /// Video ids already added from the results list.
    added: HashSet<String>,
    /// Title and "has more" flag while `results` are a playlist's songs.
    playlist: Option<(String, bool)>,
    /// A link that is both a song and a playlist, waiting for a choice.
    link_choice: Option<String>,
    /// The text search behind the results, and what it listed.
    searched: Option<(String, Listing)>,
    library: MidiStatus,
    recommended: Arc<Recommendations>,
    recommend_failed: bool,
    /// Shown with the suggested songs. `status` belongs to the search.
    recommend_status: Option<Status>,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
}

impl AddDialog {
    pub fn new() -> Self {
        let (tx, rx) = channel();
        Self {
            open: false,
            tab: Tab::Search,
            focus_input: false,
            query: String::new(),
            mode: PlayMode::Karaoke,
            kind: SearchKind::Songs,
            key: 0,
            busy: false,
            status: None,
            results: Vec::new(),
            collections: Vec::new(),
            more: None,
            loading_more: false,
            more_failed: false,
            spelling: None,
            suggestions: Vec::new(),
            suggestion: None,
            suggest_at: None,
            suggest_id: 0,
            search_id: 0,
            added: HashSet::new(),
            playlist: None,
            link_choice: None,
            searched: None,
            library: MidiStatus::default(),
            recommended: Arc::default(),
            recommend_failed: false,
            recommend_status: None,
            tx,
            rx,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn open(&mut self) {
        self.open = true;
        self.show_tab(Tab::Search);
    }

    fn show_tab(&mut self, tab: Tab) {
        self.close_suggestions();
        self.tab = tab;
        self.focus_input = tab == Tab::Search;
    }

    fn set_status_in(&mut self, tab: Tab, text: impl Into<String>, kind: StatusKind) {
        let status = Some(Status::new(text, kind));
        match tab {
            Tab::Search => self.status = status,
            Tab::Recommended => self.recommend_status = status,
        }
    }

    fn set_status(&mut self, text: impl Into<String>, kind: StatusKind) {
        self.set_status_in(Tab::Search, text, kind);
    }

    /// Run a request in the background and deliver its result to `poll`.
    fn spawn(
        &mut self,
        ctx: &egui::Context,
        shared: &Shared,
        request: impl Future<Output = Msg> + Send + 'static,
    ) {
        self.busy = true;
        self.send(ctx, shared, request);
    }

    fn send(
        &self,
        ctx: &egui::Context,
        shared: &Shared,
        request: impl Future<Output = Msg> + Send + 'static,
    ) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        shared.spawn_bg(async move {
            let _ = tx.send(request.await);
            ctx.request_repaint();
        });
    }

    /// Apply finished background requests.
    pub fn poll(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            if let Msg::More { search, result } = msg {
                self.add_page(search, result);
                continue;
            }
            if let Msg::Suggested { id, result } = msg {
                self.set_suggestions(id, result);
                continue;
            }
            self.busy = false;
            match msg {
                Msg::More { .. } | Msg::Suggested { .. } => {}
                Msg::Search(Ok(page)) => {
                    let midi = self.mode == PlayMode::Midi;
                    let everything = matches!(&self.searched, Some((query, _)) if query.is_empty());
                    let message = if midi && everything {
                        "เพลงทั้งหมดในคลัง — เลือกเพลงที่ต้องการแล้วกด “+ เข้าคิว”".to_string()
                    } else if page.collections.is_empty() {
                        let count = page.results.len();
                        // The library says how many there are, so a page must not look like all.
                        let more = if midi && page.more.is_some() { "+" } else { "" };
                        format!("พบ {count}{more} เพลง — เลือกเพลงที่ต้องการแล้วกด “+ เข้าคิว”")
                    } else {
                        let count = page.collections.len();
                        format!("พบ {count} รายการ — กด “ดูเพลง” เพื่อเลือกเพลงข้างใน")
                    };
                    self.playlist = None;
                    self.results = page.results;
                    self.collections = page.collections;
                    self.more = page.more;
                    self.spelling = page.spelling;
                    self.set_status(message, StatusKind::Info);
                }
                Msg::Search(Err(err)) => self.set_status(err, StatusKind::Error),
                Msg::Playlist(Ok(found)) => {
                    let count = found.songs.len();
                    let note = if found.truncated {
                        " (แสดงได้บางส่วน)"
                    } else {
                        ""
                    };
                    self.added.clear();
                    self.results = found.songs;
                    self.playlist = Some((found.title, found.truncated));
                    self.set_status(
                        format!("พบ {count} เพลงใน playlist{note}"),
                        StatusKind::Info,
                    );
                }
                Msg::Playlist(Err(err)) => self.set_status(err, StatusKind::Error),
                Msg::Added {
                    video_id,
                    tab,
                    mode,
                    result: Ok(()),
                } => {
                    self.added.insert(video_id);
                    self.key = 0;
                    let message = match mode {
                        PlayMode::Karaoke => "เพิ่มเข้าคิวแล้ว ✓ กำลังเตรียมเสียงร้อง",
                        PlayMode::Video => "เพิ่มเข้าคิวแล้ว ✓ โหมดวิดีโอ: พร้อมสตรีมวิดีโอ",
                        PlayMode::VideoKaraoke => "เพิ่มเข้าคิวแล้ว ✓ โหมดวิดีโอ: กำลังแยกเสียงร้อง",
                        PlayMode::Midi => "เพิ่มเข้าคิวแล้ว ✓ กำลังเตรียมเสียงดนตรี",
                    };
                    self.set_status_in(tab, message, StatusKind::Ok);
                }
                Msg::Added {
                    tab,
                    result: Err(err),
                    ..
                } => self.set_status_in(tab, err, StatusKind::Error),
                Msg::Radio(tab, Ok(())) => {
                    self.key = 0;
                    let message = "เติมคิวตามเพลงนี้แล้ว ✓ ปรับแนวเพลงได้ที่แผงคิว";
                    self.set_status_in(tab, message, StatusKind::Ok);
                }
                Msg::Radio(tab, Err(err)) => self.set_status_in(tab, err, StatusKind::Error),
                Msg::LinkAdded {
                    mode,
                    result: Ok(()),
                } => {
                    self.query.clear();
                    self.clear_results();
                    self.key = 0;
                    let message = if mode.is_video() {
                        "เพิ่มเข้าคิวแล้ว! โหมดวิดีโอจะสตรีมวิดีโอจาก YouTube..."
                    } else {
                        "เพิ่มเข้าคิวแล้ว! ระบบกำลังดาวน์โหลดและแยกเสียงร้อง..."
                    };
                    self.set_status(message, StatusKind::Ok);
                }
                Msg::LinkAdded {
                    result: Err(err), ..
                } => self.set_status(err, StatusKind::Error),
                Msg::AddedAll {
                    video_ids,
                    added,
                    skipped,
                } => {
                    self.added.extend(video_ids);
                    self.key = 0;
                    let mut summary = format!("เพิ่มเข้าคิว {added} เพลง");
                    if skipped > 0 {
                        summary.push_str(&format!(" · ข้าม {skipped} เพลง (ยาวเกินหรือไม่พบเพลง)"));
                    }
                    let kind = if added > 0 {
                        StatusKind::Ok
                    } else {
                        StatusKind::Error
                    };
                    self.set_status(summary, kind);
                }
            }
        }
    }

    /// Forget the last search or list, and any page of it still on its way.
    fn clear_results(&mut self) {
        self.close_suggestions();
        self.searched = None;
        self.playlist = None;
        self.results.clear();
        self.collections.clear();
        self.more = None;
        self.loading_more = false;
        self.more_failed = false;
        self.spelling = None;
        self.search_id += 1;
    }

    /// Hide the suggestions, and forget any still on their way.
    fn close_suggestions(&mut self) {
        self.suggestions.clear();
        self.suggestion = None;
        self.suggest_at = None;
        self.suggest_id += 1;
    }

    /// The words were edited: ask for new suggestions once the typing pauses.
    /// The old ones stay until then, so that the list does not flicker.
    fn query_edited(&mut self) {
        self.suggestion = None;
        self.suggest_id += 1;
        let query = self.query.trim();
        if self.mode == PlayMode::Midi || query.is_empty() || is_youtube_url(query) {
            self.close_suggestions();
        } else {
            self.suggest_at = Some(Instant::now() + SUGGEST_DELAY);
        }
    }

    fn set_suggestions(&mut self, id: u64, result: Result<Vec<String>, String>) {
        if id == self.suggest_id {
            // Only a help, so nothing is said when there are none.
            self.suggestions = result.unwrap_or_default();
            self.suggestion = None;
        }
    }

    /// Ask for suggestions when it is time to.
    fn request_suggestions(&mut self, ctx: &egui::Context, shared: &Arc<Shared>) {
        let Some(at) = self.suggest_at else { return };
        let left = at.saturating_duration_since(Instant::now());
        if !left.is_zero() {
            ctx.request_repaint_after(left);
            return;
        }
        self.suggest_at = None;
        let (hub, id, query) = (shared.clone(), self.suggest_id, self.query.clone());
        self.send(ctx, shared, async move {
            let result = hub.suggest(&query).await;
            Msg::Suggested { id, result }
        });
    }

    /// Move through the suggestions with the arrow keys, or close them with Escape.
    /// Runs before the input and the dialog, which have uses for these keys too.
    fn suggestion_keys(&mut self, ui: &Ui) {
        let pressed = |key| ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key));
        let count = self.suggestions.len();
        if pressed(egui::Key::ArrowDown) {
            self.suggestion = match self.suggestion {
                Some(index) if index + 1 == count => None,
                Some(index) => Some(index + 1),
                None => Some(0),
            };
        }
        if pressed(egui::Key::ArrowUp) {
            self.suggestion = match self.suggestion {
                Some(index) => index.checked_sub(1),
                None => Some(count - 1),
            };
        }
        if pressed(egui::Key::Escape) {
            self.close_suggestions();
            // Escape has taken the focus from the input already.
            self.focus_input = true;
        }
    }

    fn add_page(&mut self, search: u64, result: Result<SearchPage, String>) {
        if search != self.search_id {
            return;
        }
        self.loading_more = false;
        match result {
            Ok(page) => {
                self.more = page.more;
                for song in page.results {
                    if self.results.iter().all(|s| s.video_id != song.video_id) {
                        self.results.push(song);
                    }
                }
                for found in page.collections {
                    if self.collections.iter().all(|c| c.id != found.id) {
                        self.collections.push(found);
                    }
                }
            }
            Err(err) => {
                self.more_failed = true;
                self.set_status(err, StatusKind::Error);
            }
        }
    }

    fn load_more(&mut self, ctx: &egui::Context, shared: &Arc<Shared>) {
        let Some(token) = self.more.clone() else {
            return;
        };
        // Only searches on YouTube Music have a kind; the library ignores it.
        let (hub, kind, search) = (shared.clone(), self.kind, self.search_id);
        self.loading_more = true;
        self.more_failed = false;
        self.send(ctx, shared, async move {
            Msg::More {
                search,
                result: hub.search_more(&token, kind).await,
            }
        });
    }

    fn open_collection(&mut self, ctx: &egui::Context, shared: &Arc<Shared>, picked: Collection) {
        let hub = shared.clone();
        let title = truncate_chars(&picked.title, 48);
        self.set_status(format!("กำลังโหลดเพลงของ “{title}”..."), StatusKind::Info);
        self.spawn(ctx, shared, async move {
            Msg::Playlist(hub.open_collection(picked.kind, &picked.id).await)
        });
    }

    fn submit(&mut self, ctx: &egui::Context, shared: &Arc<Shared>) {
        let query = self.query.trim().to_string();
        if self.mode == PlayMode::Midi {
            if is_youtube_url(&query) {
                let message = "ลิงก์ YouTube ใช้ในโหมด MIDI ไม่ได้ — เปลี่ยนเป็นโหมดคาราโอเกะหรือวิดีโอก่อน";
                self.set_status(message, StatusKind::Error);
            } else {
                self.search(ctx, shared, query);
            }
            return;
        }
        if query.is_empty() {
            self.set_status("พิมพ์ชื่อเพลงหรือวางลิงก์ YouTube ก่อนนะ", StatusKind::Error);
            return;
        }
        self.link_choice = None;
        if is_youtube_url(&query) {
            match (
                playlist_id_from_url(&query).is_some(),
                video_id_from_url(&query).is_some(),
            ) {
                (true, true) => {
                    self.status = None;
                    self.link_choice = Some(query);
                }
                (true, false) => self.load_playlist(ctx, shared, query),
                (false, _) => self.add_link(ctx, shared, query),
            }
        } else {
            self.search(ctx, shared, query);
        }
    }

    fn search(&mut self, ctx: &egui::Context, shared: &Arc<Shared>, query: String) {
        let (mode, kind) = (self.mode, self.kind);
        let hub = shared.clone();
        self.clear_results();
        self.searched = Some((query.clone(), self.listing()));
        let message = if mode == PlayMode::Midi {
            "กำลังค้นหาในคลัง MIDI..."
        } else {
            "กำลังค้นหา YouTube..."
        };
        self.set_status(message, StatusKind::Info);
        self.spawn(ctx, shared, async move {
            Msg::Search(hub.search(&query, mode, kind).await)
        });
    }

    /// What a search lists now.
    fn listing(&self) -> Listing {
        match self.mode {
            PlayMode::Karaoke => Listing::Music(self.kind),
            PlayMode::Video | PlayMode::VideoKaraoke => Listing::Videos,
            PlayMode::Midi => Listing::Midi {
                folder: self.library.folder.clone(),
                songs: self.library.songs,
                scanning: self.library.scanning,
            },
        }
    }

    fn needed_refresh(&self) -> Refresh {
        let midi = self.mode == PlayMode::Midi;
        match &self.searched {
            Some((_, listed)) if *listed == self.listing() => Refresh::Keep,
            // The whole library was listed, and YouTube has nothing like that.
            Some((query, _)) if query.is_empty() && !midi => Refresh::Clear,
            Some((query, _)) => Refresh::Search(query.clone()),
            // Songs of a pasted playlist, or a question about one.
            None if midi && (self.playlist.is_some() || self.link_choice.is_some()) => {
                Refresh::Clear
            }
            None if midi && self.query.trim().is_empty() && self.library.songs > 0 => {
                Refresh::Search(String::new())
            }
            None => Refresh::Keep,
        }
    }

    /// Search again, or forget the results, when they no longer fit the mode or tab.
    fn refresh_search(&mut self, ctx: &egui::Context, shared: &Arc<Shared>) {
        if self.busy {
            return;
        }
        match self.needed_refresh() {
            Refresh::Keep => {}
            Refresh::Clear => {
                self.clear_results();
                self.link_choice = None;
                self.status = None;
            }
            Refresh::Search(query) => self.search(ctx, shared, query),
        }
    }

    fn add_link(&mut self, ctx: &egui::Context, shared: &Arc<Shared>, url: String) {
        let mode = self.mode;
        let key = self.key;
        let hub = shared.clone();
        self.set_status("กำลังตรวจสอบลิงก์ YouTube...", StatusKind::Info);
        self.spawn(ctx, shared, async move {
            let meta = match hub.resolve_link(&url).await {
                Ok(video) if mode == PlayMode::Karaoke => hub.song_for(&video).await,
                other => other,
            };
            let result = meta.and_then(|meta| hub.enqueue_desktop(meta, mode, key).map(drop));
            Msg::LinkAdded { mode, result }
        });
    }

    fn load_playlist(&mut self, ctx: &egui::Context, shared: &Arc<Shared>, url: String) {
        let hub = shared.clone();
        self.clear_results();
        self.set_status("กำลังโหลด playlist...", StatusKind::Info);
        self.spawn(ctx, shared, async move {
            Msg::Playlist(hub.resolve_playlist(&url).await)
        });
    }

    /// Queue the listed playlist songs not added from this list yet, in order.
    fn add_all(&mut self, ctx: &egui::Context, shared: &Arc<Shared>) {
        // Playlists come from YouTube only.
        if self.mode == PlayMode::Midi {
            return;
        }
        let (mode, key) = (self.mode, self.key);
        let songs: Vec<SearchResult> = self
            .results
            .iter()
            .filter(|song| !self.added.contains(&song.video_id))
            .cloned()
            .collect();
        let hub = shared.clone();
        self.set_status("กำลังเพิ่มเพลงจาก playlist...", StatusKind::Info);
        self.spawn(ctx, shared, async move {
            let mut video_ids = Vec::new();
            let (mut added, mut skipped) = (0, 0);
            for video in songs {
                let video_id = video.video_id.clone();
                let meta = if mode == PlayMode::Karaoke {
                    hub.song_for(&video).await
                } else if video.song {
                    hub.resolve_karaoke_meta(&video).await
                } else {
                    Ok(video)
                };
                match meta.and_then(|meta| hub.enqueue_desktop(meta, mode, key).map(drop)) {
                    Ok(()) => {
                        added += 1;
                        video_ids.push(video_id);
                    }
                    Err(_) => skipped += 1,
                }
            }
            Msg::AddedAll {
                video_ids,
                added,
                skipped,
            }
        });
    }

    fn add_result(
        &mut self,
        ctx: &egui::Context,
        shared: &Arc<Shared>,
        song: SearchResult,
        tab: Tab,
    ) {
        let mode = match tab {
            Tab::Search => self.mode,
            Tab::Recommended => PlayMode::Karaoke,
        };
        let key = self.key;
        let title = truncate_chars(&song.title, 48);
        // Videos in a playlist were picked as they are, like a pasted link.
        let find_karaoke = mode.is_video() && (self.playlist.is_none() || song.song);
        let find_song = mode == PlayMode::Karaoke;
        let message = if find_karaoke {
            format!("กำลังค้นหาวิดีโอคาราโอเกะของ “{title}”...")
        } else {
            format!("กำลังเพิ่ม “{title}” เข้าคิว...")
        };
        self.set_status_in(tab, message, StatusKind::Info);
        let hub = shared.clone();
        self.spawn(ctx, shared, async move {
            let video_id = song.video_id.clone();
            let meta = if find_karaoke {
                hub.resolve_karaoke_meta(&song).await
            } else if find_song {
                hub.song_for(&song).await
            } else {
                Ok(song)
            };
            let result = meta.and_then(|meta| hub.enqueue_desktop(meta, mode, key).map(drop));
            Msg::Added {
                video_id,
                tab,
                mode,
                result,
            }
        });
    }

    fn start_radio(&mut self, ctx: &egui::Context, shared: &Arc<Shared>, song: SearchResult) {
        let tab = self.tab;
        let title = truncate_chars(&song.title, 48);
        self.set_status_in(
            tab,
            format!("กำลังหาเพลงแนวเดียวกับ “{title}”..."),
            StatusKind::Info,
        );
        let made = RadioSeed::found(song, self.key).start(shared.clone());
        self.spawn(ctx, shared, async move { Msg::Radio(tab, made.await) });
    }

    pub fn show(&mut self, ctx: &egui::Context, shared: &Arc<Shared>) {
        if !self.open {
            return;
        }
        self.library = shared.midi_status();
        self.recommended = shared.recommendations();
        self.recommend_failed = shared.recommendations_failed();
        let mut action = None;
        let close = modal(
            ctx,
            "add_song_modal",
            600.0,
            "เพิ่มเพลงเข้าคิว",
            |ui| {
                action = self.contents(ui);
            },
        );
        if close {
            self.open = false;
            self.close_suggestions();
        }
        match action {
            Some(Action::ShowTab(tab)) => self.show_tab(tab),
            Some(Action::Submit) => self.submit(ctx, shared),
            Some(Action::Add(song)) => self.add_result(ctx, shared, song, Tab::Search),
            Some(Action::AddRecommended(song)) => {
                self.add_result(ctx, shared, song, Tab::Recommended);
            }
            Some(Action::Radio(song)) => self.start_radio(ctx, shared, song),
            Some(Action::AddAll) => self.add_all(ctx, shared),
            Some(Action::ChooseKind(kind)) => self.kind = kind,
            Some(Action::SearchFor(query)) => {
                self.query.clone_from(&query);
                self.search(ctx, shared, query);
            }
            Some(Action::LoadMore) => self.load_more(ctx, shared),
            Some(Action::Open(picked)) => self.open_collection(ctx, shared, picked),
            Some(Action::Back) => {
                self.playlist = None;
                self.results.clear();
                self.status = None;
            }
            Some(Action::ChooseLink { whole_playlist }) => {
                if let Some(url) = self.link_choice.take() {
                    if whole_playlist {
                        self.load_playlist(ctx, shared, url);
                    } else {
                        self.add_link(ctx, shared, url);
                    }
                }
            }
            None => {}
        }
        self.refresh_search(ctx, shared);
        self.request_suggestions(ctx, shared);
    }

    fn contents(&mut self, ui: &mut Ui) -> Option<Action> {
        ui.label(text(
            format!("เพิ่มในชื่อ {DESKTOP_OWNER_NAME} · เครื่องหลักเพิ่มได้ไม่จำกัด"),
            12.5,
            pal().muted,
        ));
        ui.add_space(6.0);
        const TABS: [(&str, &str, Tab); 2] = [
            ("ค้นหา", "ค้นหาเพลง หรือวางลิงก์ YouTube", Tab::Search),
            (
                "เพลงแนะนำ",
                "เพลงคล้ายที่เคยร้อง และเพลงฮิตตอนนี้",
                Tab::Recommended,
            ),
        ];
        let options = TABS.map(|(label, hint, _)| (label, hint));
        let selected = TABS.iter().position(|(_, _, tab)| *tab == self.tab);
        let picked = segmented(ui, &options, selected.unwrap_or(0));
        divider(ui, 6.0);
        let action = match self.tab {
            Tab::Search => self.search_tab(ui),
            Tab::Recommended => self.recommended_tab(ui),
        };
        action.or(picked.map(|index| Action::ShowTab(TABS[index].2)))
    }

    fn search_tab(&mut self, ui: &mut Ui) -> Option<Action> {
        let mut action = None;
        let playlist_only =
            playlist_id_from_url(&self.query).is_some() && video_id_from_url(&self.query).is_none();
        let midi = self.mode == PlayMode::Midi;
        let label = match (self.busy, !midi && is_youtube_url(&self.query)) {
            (true, true) => "กำลังโหลด...",
            (true, false) => "กำลังค้นหา...",
            (false, true) if playlist_only => "ดู playlist",
            (false, true) => "เพิ่มจากลิงก์",
            (false, false) => "ค้นหา",
        };
        let hint = if midi {
            "ค้นหาชื่อเพลง ศิลปิน หรือรหัสเพลง"
        } else {
            "ค้นหาชื่อเพลง หรือวางลิงก์ YouTube"
        };
        // A search cannot be started while busy, so none is offered.
        let suggesting = !self.busy && !self.suggestions.is_empty();
        if suggesting {
            self.suggestion_keys(ui);
        }
        let (input, submitted) = search_row(ui, &mut self.query, hint, label, !self.busy);
        if std::mem::take(&mut self.focus_input) {
            input.request_focus();
        }
        if input.changed() {
            self.link_choice = None;
            self.query_edited();
        }
        if submitted {
            let chosen = self.suggestion.and_then(|i| self.suggestions.get(i));
            action = Some(match chosen {
                Some(words) => Action::SearchFor(words.clone()),
                None => Action::Submit,
            });
        }
        let mut in_list = false;
        if suggesting && !self.suggestions.is_empty() {
            let (place, clicked) = suggestion_list(ui, &input, &self.suggestions, self.suggestion);
            if let Some(index) = clicked {
                action = Some(Action::SearchFor(self.suggestions[index].clone()));
            }
            // A press on the list takes the focus before the click is complete.
            in_list = ui.input(|i| i.pointer.interact_pos().is_some_and(|p| place.contains(p)));
        }
        let pressed_elsewhere = ui.input(|i| i.pointer.any_pressed()) && !input.hovered();
        if action.is_some() || (!in_list && (input.lost_focus() || pressed_elsewhere)) {
            self.close_suggestions();
        }

        ui.add_space(6.0);
        self.mode_selector(ui);
        if self.mode == PlayMode::Karaoke
            && let Some(kind) = self.kind_selector(ui)
        {
            action = Some(Action::ChooseKind(kind));
        }
        self.key_selector(ui);
        if let Some(status) = &self.status {
            status.show(ui);
        }
        if let Some(query) = self.spelling_note(ui) {
            action = Some(Action::SearchFor(query));
        }
        if self.link_choice.is_some() {
            ui.label(text(
                "ลิงก์นี้เป็นเพลงที่อยู่ใน playlist จะเพิ่มแบบไหน?",
                12.5,
                pal().text,
            ));
            ui.horizontal(|ui| {
                if ui.add(soft_btn("เพิ่มเฉพาะเพลงนี้", [150.0, 32.0])).clicked()
                {
                    action = Some(Action::ChooseLink {
                        whole_playlist: false,
                    });
                }
                if ui.add(soft_btn("ดูทั้ง playlist", [150.0, 32.0])).clicked() {
                    action = Some(Action::ChooseLink {
                        whole_playlist: true,
                    });
                }
            });
        }

        divider(ui, 10.0);
        if let Some((title, truncated_list)) = &self.playlist {
            ui.horizontal(|ui| {
                let back = small_btn(icons::ARROW_LEFT);
                if !self.collections.is_empty()
                    && ui
                        .add_enabled(!self.busy, back)
                        .on_hover_text("กลับไปผลการค้นหา")
                        .clicked()
                {
                    action = Some(Action::Back);
                }
                let remaining = self
                    .results
                    .iter()
                    .any(|song| !self.added.contains(&song.video_id));
                let button = soft_btn("+ เพิ่มทั้งหมด", [130.0, 32.0]);
                if ui.add_enabled(remaining && !self.busy, button).clicked() {
                    action = Some(Action::AddAll);
                }
                let more = if *truncated_list { "+" } else { "" };
                let summary = format!("{title} · {}{more} เพลง", self.results.len());
                truncated(ui, text(summary, 13.0, pal().text));
            });
            ui.add_space(6.0);
        }
        // A collection's songs, or else the results of the search.
        let collections: &[Collection] = match self.playlist {
            Some(_) => &[],
            None => &self.collections,
        };
        let nothing = self.results.is_empty() && collections.is_empty();
        let placeholder = match (nothing, self.busy) {
            (true, true) => Some("กำลังค้นหาเพลง..."),
            (true, false) if midi && self.library.folder.is_none() => {
                Some("เลือกโฟลเดอร์เพลง NCN / EMK ได้ที่ “ตั้งค่า” แท็บ “MIDI”")
            }
            (true, false) if midi => Some("พิมพ์ชื่อเพลง ศิลปิน หรือรหัสเพลง แล้วกดค้นหา"),
            (true, false) => Some("พิมพ์ชื่อเพลงหรือวางลิงก์ YouTube แล้วกดค้นหา"),
            _ => None,
        };
        results_list(
            ui,
            "add_results_scroll",
            list_height(ui),
            placeholder,
            |ui| {
                for song in &self.results {
                    match self.song_row(ui, song) {
                        Some(RowClick::Add) => action = Some(Action::Add(song.clone())),
                        Some(RowClick::Radio) => action = Some(Action::Radio(song.clone())),
                        None => {}
                    }
                }
                for found in collections {
                    if self.collection_row(ui, found) {
                        action = Some(Action::Open(found.clone()));
                    }
                }
                if self.playlist.is_none() && self.more.is_some() && self.next_page(ui) {
                    action = action.take().or(Some(Action::LoadMore));
                }
            },
        );
        action
    }

    fn recommended_tab(&mut self, ui: &mut Ui) -> Option<Action> {
        ui.label(text("กดเพื่อเข้าคิวแบบคาราโอเกะ", 12.0, pal().muted));
        self.key_selector(ui);
        if let Some(status) = &self.recommend_status {
            status.show(ui);
        }
        ui.add_space(6.0);
        let lists = &*self.recommended;
        let (similar, hits) = (&lists.similar, &lists.hits);
        if similar.is_empty() && hits.is_empty() {
            let note = recommend_panel::empty_note(lists, self.recommend_failed);
            let note = note.unwrap_or("ยังไม่มีเพลงแนะนำ");
            results_list(
                ui,
                "add_recommended_scroll",
                list_height(ui),
                Some(note),
                |_| {},
            );
            return None;
        }
        // A list on its own takes both columns.
        let every_other = |list: &[SearchResult], first: usize| {
            list.iter().skip(first).step_by(2).cloned().collect()
        };
        let columns: [(&str, Vec<SearchResult>); 2] = if similar.is_empty() || hits.is_empty() {
            let (title, list) = if hits.is_empty() {
                (SIMILAR, similar)
            } else {
                (HITS, hits)
            };
            [(title, every_other(list, 0)), ("", every_other(list, 1))]
        } else {
            [(SIMILAR, similar.clone()), (HITS, hits.clone())]
        };
        recommend_panel::two_columns(ui, |ui, column| {
            ui.label(text(columns[column].0, 13.0, pal().muted));
        });
        let mut picked = None;
        results_list(ui, "add_recommended_scroll", list_height(ui), None, |ui| {
            recommend_panel::two_columns(ui, |ui, column| {
                for song in &columns[column].1 {
                    let added = self.added.contains(&song.video_id);
                    match recommend_panel::row(ui, song, self.busy, added) {
                        Some(RowClick::Add) => {
                            picked = Some(Action::AddRecommended(song.clone()));
                        }
                        Some(RowClick::Radio) => picked = Some(Action::Radio(song.clone())),
                        None => {}
                    }
                }
            });
        });
        picked
    }

    fn mode_selector(&mut self, ui: &mut Ui) {
        const MODES: [(&str, PlayMode); 4] = [
            ("คาราโอเกะ", PlayMode::Karaoke),
            ("วิดีโอ", PlayMode::Video),
            ("วิดีโอ + ตัดเสียงร้อง", PlayMode::VideoKaraoke),
            ("MIDI", PlayMode::Midi),
        ];
        let options = MODES.map(|(label, mode)| (label, mode.label()));
        let selected = MODES.iter().position(|(_, mode)| *mode == self.mode);
        if let Some(index) = segmented(ui, &options, selected.unwrap_or(0)) {
            self.mode = MODES[index].1;
        }
        // Always one line, so the results do not jump when the mode changes.
        let hint = match self.mode {
            PlayMode::Karaoke => "ตัดเสียงร้องออก และแสดงเนื้อเพลงตามจังหวะ".to_string(),
            PlayMode::Video | PlayMode::VideoKaraoke => {
                "สตรีมวิดีโอคาราโอเกะจาก YouTube (เติมคำว่า “karaoke” ให้อัตโนมัติ ไม่มีเนื้อเพลง)".to_string()
            }
            PlayMode::Midi => library_hint(&self.library),
        };
        truncated(ui, text(hint, 12.0, pal().muted));
    }

    fn kind_selector(&self, ui: &mut Ui) -> Option<SearchKind> {
        const KINDS: [(&str, &str, SearchKind); 4] = [
            ("เพลง", "ค้นหาเพลง", SearchKind::Songs),
            ("อัลบั้ม", "ค้นหาอัลบั้ม แล้วเลือกเพลงข้างใน", SearchKind::Albums),
            ("ศิลปิน", "ค้นหาศิลปิน แล้วเลือกเพลงของศิลปิน", SearchKind::Artists),
            (
                "เพลย์ลิสต์",
                "ค้นหาเพลย์ลิสต์ แล้วเลือกเพลงข้างใน",
                SearchKind::Playlists,
            ),
        ];
        let options = KINDS.map(|(label, hint, _)| (label, hint));
        let selected = KINDS.iter().position(|(_, _, kind)| *kind == self.kind);
        // Changing it searches again, which has to wait for the search under way.
        ui.add_enabled_ui(!self.busy, |ui| {
            segmented(ui, &options, selected.unwrap_or(0)).map(|index| KINDS[index].2)
        })
        .inner
    }

    /// Returns the suggested words when they were clicked.
    fn spelling_note(&self, ui: &mut Ui) -> Option<String> {
        let spelling = self.spelling.as_ref().filter(|_| self.playlist.is_none())?;
        if spelling.applied {
            let note = format!("แสดงผลการค้นหาของ “{}”", spelling.query);
            truncated(ui, text(note, 12.5, pal().accent));
            return None;
        }
        let label = format!(
            "คุณหมายถึง “{}” หรือเปล่า?",
            truncate_chars(&spelling.query, 60)
        );
        ui.add_enabled(!self.busy, small_btn(label))
            .clicked()
            .then(|| spelling.query.clone())
    }

    /// The end of the results. Returns true when the next page should be loaded:
    /// as soon as it scrolls into view, or on a click after a failure.
    fn next_page(&self, ui: &mut Ui) -> bool {
        if self.more_failed {
            return ui
                .vertical_centered(|ui| ui.add(small_btn("โหลดเพิ่มไม่สำเร็จ — ลองอีกครั้ง")))
                .inner
                .clicked();
        }
        let end = ui
            .vertical_centered(|ui| ui.label(text("กำลังโหลดเพิ่ม...", 12.5, pal().muted)))
            .inner;
        !self.loading_more && !self.busy && ui.is_rect_visible(end.rect)
    }

    /// Returns true when its songs should be listed.
    fn collection_row(&self, ui: &mut Ui, found: &Collection) -> bool {
        let mut clicked = false;
        result_row(
            ui,
            None,
            108.0,
            42.0,
            |ui| {
                truncated(ui, text(&found.title, 13.5, pal().text));
                truncated(ui, text(&found.subtitle, 12.0, pal().muted));
            },
            |ui| {
                let button = soft_btn("ดูเพลง", [92.0, 32.0]);
                clicked = ui.add_enabled(!self.busy, button).clicked();
            },
        );
        clicked
    }

    fn key_selector(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(text("คีย์ของเพลงที่จะเพิ่ม", 12.5, pal().muted));
            if ui.add(small_btn(icons::MINUS)).clicked() {
                self.key = (self.key - 1).max(-MAX_KEY);
            }
            let color = if self.key == 0 {
                pal().text
            } else {
                pal().accent
            };
            centered_label(
                ui,
                32.0,
                heading(format!("{:+}", self.key), 13.0).color(color),
            );
            if ui.add(small_btn(icons::PLUS)).clicked() {
                self.key = (self.key + 1).min(MAX_KEY);
            }
        });
    }

    fn song_row(&self, ui: &mut Ui, song: &SearchResult) -> Option<RowClick> {
        let already = self.added.contains(&song.video_id);
        // A radio is sung, so it is offered with the songs of that mode.
        let has_radio = self.mode == PlayMode::Karaoke;
        let mut clicked = None;
        result_row(
            ui,
            Some(&song.video_id),
            if has_radio { 150.0 } else { 108.0 },
            42.0,
            |ui| {
                truncated(ui, text(&song.title, 13.5, pal().text));
                let artist = artist_or_default(&song.artist, self.mode).to_string();
                truncated(
                    ui,
                    text(with_duration(artist, song.duration_secs), 12.0, pal().muted),
                );
            },
            |ui| {
                let size = [92.0, 32.0];
                let button = if self.busy {
                    small_btn("รอสักครู่...").min_size(size.into())
                } else if already {
                    small_btn(format!("{} เพิ่มอีก", icons::CHECK)).min_size(size.into())
                } else {
                    soft_btn("+ เข้าคิว", size)
                };
                let response = ui.add_enabled(!self.busy, button);
                let response = if already {
                    response.on_hover_text("เพิ่มเข้าคิวไปแล้ว กดเพื่อเพิ่มซ้ำ")
                } else {
                    response
                };
                if response.clicked() {
                    clicked = Some(RowClick::Add);
                }
                if has_radio && radio_btn(ui, !self.busy, 30.0) {
                    clicked = Some(RowClick::Radio);
                }
            },
        );
        clicked
    }
}

/// Height for a list at the end of the dialog, so that all of it fits the window.
fn list_height(ui: &Ui) -> f32 {
    let above = ui.cursor().top() - ui.min_rect().top();
    let left = ui.ctx().content_rect().height() - AROUND_DIALOG - above;
    left.clamp(MIN_LIST_HEIGHT, MAX_LIST_HEIGHT)
}

/// What the MIDI mode searches, or why it cannot yet.
fn library_hint(library: &MidiStatus) -> String {
    const WHERE: &str = "ค้นหาจากคลังเพลง NCN / EMK ในเครื่องนี้";
    match library {
        MidiStatus { folder: None, .. } => {
            format!("{WHERE} · ยังไม่ได้เลือกโฟลเดอร์ เลือกได้ที่ “ตั้งค่า”")
        }
        MidiStatus { scanning: true, .. } => format!("{WHERE} · กำลังสแกนเพลง..."),
        MidiStatus { songs: 0, .. } => format!("{WHERE} · ไม่พบเพลงในโฟลเดอร์ที่เลือก"),
        MidiStatus { songs, .. } => format!("{WHERE} · มี {songs} เพลง"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape};

    const WIDTH: f32 = 560.0;

    /// Draws the dialog's contents the way the window would.
    struct Screen {
        ctx: egui::Context,
        dialog: AddDialog,
        time: f64,
        /// Draw them in the window they are in, and whether it was asked to close.
        in_modal: bool,
        closed: bool,
    }

    impl Screen {
        fn new(found: usize) -> Self {
            let ctx = egui::Context::default();
            setup(&ctx);
            let mut dialog = AddDialog::new();
            dialog.kind = SearchKind::Albums;
            dialog.searched = Some(("palmy".to_string(), Listing::Music(SearchKind::Albums)));
            dialog.collections = (0..found).map(album).collect();
            dialog.more = Some("next".to_string());
            let mut screen = Self {
                ctx,
                dialog,
                time: 0.0,
                in_modal: false,
                closed: false,
            };
            screen.frame(vec![]);
            screen
        }

        /// Run a frame. Returns what was asked for, and the texts with their places.
        fn frame(&mut self, events: Vec<Event>) -> (Option<Action>, Vec<(String, Rect)>) {
            self.time += 0.05;
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, [WIDTH, 900.0].into())),
                time: Some(self.time),
                events,
                ..RawInput::default()
            };
            let mut action = None;
            let mut out = self.ctx.run_ui(input, |ui| {
                if self.in_modal {
                    self.closed |= modal(
                        ui.ctx(),
                        "test_modal",
                        480.0,
                        "เพิ่มเพลง",
                        |ui| {
                            action = self.dialog.contents(ui);
                        },
                    );
                } else {
                    action = self.dialog.contents(ui);
                }
            });
            out.textures_delta.clear();
            let texts = out
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    Shape::Text(t) if !t.galley.text().is_empty() => {
                        Some((t.galley.text().to_string(), t.visual_bounding_rect()))
                    }
                    _ => None,
                })
                .collect();
            (action, texts)
        }

        fn click(&mut self, label: &str) -> Option<Action> {
            let texts = self.frame(vec![]).1;
            let found = texts.iter().find(|(text, _)| text == label);
            let pos = found.unwrap_or_else(|| panic!("no “{label}”")).1.center();
            self.click_at(pos)
        }

        fn click_at(&mut self, pos: Pos2) -> Option<Action> {
            let button = |pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::default(),
            };
            self.frame(vec![Event::PointerMoved(pos)]);
            self.frame(vec![button(true)]);
            self.frame(vec![button(false)]).0
        }
    }

    fn album(index: usize) -> Collection {
        Collection {
            kind: SearchKind::Albums,
            id: format!("id{index}"),
            title: format!("อัลบั้ม {index} {}", "ชื่อยาวมาก ".repeat(20)),
            subtitle: "Album · Palmy".to_string(),
        }
    }

    #[test]
    fn the_next_page_loads_when_the_end_is_in_view() {
        assert!(matches!(
            Screen::new(1).frame(vec![]).0,
            Some(Action::LoadMore)
        ));
        assert!(Screen::new(60).frame(vec![]).0.is_none());
        let mut screen = Screen::new(1);
        screen.dialog.loading_more = true;
        assert!(screen.frame(vec![]).0.is_none());
    }

    fn library(songs: usize) -> MidiStatus {
        MidiStatus {
            folder: Some("/songs".into()),
            songs,
            ..MidiStatus::default()
        }
    }

    #[test]
    fn results_of_one_mode_do_not_stay_in_another() {
        let mut dialog = AddDialog::new();
        assert_eq!(dialog.needed_refresh(), Refresh::Keep);
        dialog.searched = Some(("palmy".to_string(), dialog.listing()));
        assert_eq!(dialog.needed_refresh(), Refresh::Keep);
        let again = || Refresh::Search("palmy".to_string());
        for mode in [PlayMode::Video, PlayMode::Midi] {
            dialog.mode = mode;
            assert_eq!(dialog.needed_refresh(), again());
        }
        dialog.searched = Some(("palmy".to_string(), Listing::Videos));
        assert_eq!(dialog.needed_refresh(), again());
        dialog.mode = PlayMode::VideoKaraoke;
        assert_eq!(dialog.needed_refresh(), Refresh::Keep);

        // A pasted playlist can be added in the modes of YouTube only.
        dialog.searched = None;
        dialog.playlist = Some(("mix".to_string(), false));
        assert_eq!(dialog.needed_refresh(), Refresh::Keep);
        dialog.mode = PlayMode::Midi;
        assert_eq!(dialog.needed_refresh(), Refresh::Clear);
    }

    #[test]
    fn midi_mode_lists_the_library_by_itself() {
        let everything = || Refresh::Search(String::new());
        let mut dialog = AddDialog::new();
        dialog.mode = PlayMode::Midi;
        assert_eq!(dialog.needed_refresh(), Refresh::Keep, "no songs yet");
        dialog.library = library(20);
        assert_eq!(dialog.needed_refresh(), everything());
        dialog.query = "typing".to_string();
        assert_eq!(dialog.needed_refresh(), Refresh::Keep);

        dialog.searched = Some((String::new(), dialog.listing()));
        assert_eq!(dialog.needed_refresh(), Refresh::Keep);
        dialog.library = library(21);
        assert_eq!(dialog.needed_refresh(), everything(), "read again");
        dialog.mode = PlayMode::Karaoke;
        assert_eq!(dialog.needed_refresh(), Refresh::Clear);
    }

    #[test]
    fn midi_mode_fits_and_shows_no_youtube() {
        let mut screen = Screen::new(0);
        screen.dialog.more = None;
        screen.click("MIDI");
        assert_eq!(screen.dialog.mode, PlayMode::Midi);
        screen.dialog.library = library(1200);
        screen.dialog.results = vec![SearchResult {
            video_id: "midi".to_string(),
            title: "ชื่อเพลงยาวมาก ".repeat(20),
            artist: String::new(),
            duration_secs: None,
            song: true,
        }];
        let texts = screen.frame(vec![]).1;
        for (i, (text, rect)) in texts.iter().enumerate() {
            assert!(!text.contains("YouTube"), "{text}");
            assert!(rect.min.x >= 0.0 && rect.max.x <= WIDTH, "{text} at {rect}");
            for (other, place) in &texts[..i] {
                let shared = rect.intersect(*place);
                let overlap = shared.width() > 0.5 && shared.height() > 0.5;
                assert!(!overlap, "“{text}” at {rect} covers “{other}” at {place}");
            }
        }
        assert!(texts.iter().any(|(text, _)| text.contains("มี 1200 เพลง")));
        assert!(texts.iter().all(|(text, _)| text != "อัลบั้ม"));
        assert!(matches!(screen.click("+ เข้าคิว"), Some(Action::Add(_))));
        // A link is not offered to be added here.
        screen.dialog.query = "https://youtu.be/dQw4w9WgXcQ".to_string();
        let texts = screen.frame(vec![]).1;
        // The first one is the tab.
        let button = texts.iter().filter(|(text, _)| text == "ค้นหา").nth(1);
        let pos = button.expect("no button to search").1.center();
        assert!(matches!(screen.click_at(pos), Some(Action::Submit)));
    }

    fn suggested(prefix: &str, count: usize) -> Vec<SearchResult> {
        (0..count)
            .map(|i| SearchResult {
                video_id: format!("{prefix}{i}"),
                title: format!("{prefix}{i} {}", "ชื่อยาวมาก ".repeat(20)),
                artist: "ศิลปิน ".repeat(30),
                duration_secs: Some(200.0),
                song: true,
            })
            .collect()
    }

    #[test]
    fn suggested_songs_have_their_own_tab() {
        for (similar, hits) in [(30, 30), (0, 30), (30, 0)] {
            let mut screen = Screen::new(20);
            screen.dialog.set_status("พบ 20 รายการ", StatusKind::Info);
            screen.dialog.recommended = Arc::new(Recommendations {
                rev: 1,
                similar: suggested("s", similar),
                hits: suggested("h", hits),
            });
            let first = if similar > 0 { "s0" } else { "h0" };
            let shows = |texts: &[(String, Rect)], label: &str| {
                texts.iter().any(|(text, _)| text.starts_with(label))
            };
            let texts = screen.frame(vec![]).1;
            assert!(shows(&texts, "อัลบั้ม 0") && !shows(&texts, first));

            let Some(Action::ShowTab(tab)) = screen.click("เพลงแนะนำ") else {
                panic!("the tab does not open");
            };
            screen.dialog.show_tab(tab);
            screen.frame(vec![]);
            let texts = screen.frame(vec![]).1;
            assert!(shows(&texts, first) && !shows(&texts, "อัลบั้ม 0"));
            assert!(!shows(&texts, "พบ 20 รายการ") && !shows(&texts, "MIDI"));
            for (text, rect) in &texts {
                assert!(rect.min.x >= 0.0 && rect.max.x <= WIDTH, "{text} at {rect}");
            }
            // The first plus belongs to the key.
            let plus = texts.iter().filter(|(text, _)| text == icons::PLUS).nth(1);
            let pos = plus.expect("no button to add").1.center();
            match screen.click_at(pos) {
                Some(Action::AddRecommended(song)) => assert_eq!(song.video_id, first),
                _ => panic!("nothing added"),
            }
            let added = Msg::Added {
                video_id: first.to_string(),
                tab: Tab::Recommended,
                mode: PlayMode::Karaoke,
                result: Ok(()),
            };
            screen.dialog.tx.send(added).unwrap();
            screen.dialog.poll();
            let texts = screen.frame(vec![]).1;
            assert!(shows(&texts, icons::CHECK) && shows(&texts, "เพิ่มเข้าคิวแล้ว"));

            // The search is as it was left, and is what opens next time.
            screen.dialog.open();
            screen.frame(vec![]);
            let texts = screen.frame(vec![]).1;
            assert!(shows(&texts, "อัลบั้ม 0") && shows(&texts, "พบ 20 รายการ"));
        }
    }

    /// Type into the input and have `words` suggested.
    fn suggesting(words: &[&str]) -> Screen {
        let mut screen = Screen::new(20);
        screen.in_modal = true;
        screen.dialog.open();
        screen.frame(vec![]);
        screen.frame(vec![]);
        screen.frame(vec![Event::Text("body".to_string())]);
        assert_eq!(screen.dialog.query, "body");
        assert!(screen.dialog.suggest_at.is_some(), "nothing is asked for");
        let id = screen.dialog.suggest_id;
        let result = Ok(words.iter().map(|w| w.to_string()).collect());
        let msg = Msg::Suggested { id, result };
        screen.dialog.tx.send(msg).unwrap();
        screen.dialog.poll();
        screen.frame(vec![]);
        screen
    }

    fn key(key: egui::Key) -> Vec<Event> {
        vec![Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::default(),
        }]
    }

    fn suggestion(words: &str) -> String {
        format!("{}  {words}", icons::MAGNIFYING_GLASS)
    }

    #[test]
    fn a_clicked_suggestion_is_searched_for() {
        let mut screen = suggesting(&["bodyslam", "bodyslam ความเชื่อ"]);
        let action = screen.click(&suggestion("bodyslam ความเชื่อ"));
        assert!(matches!(action, Some(Action::SearchFor(q)) if q == "bodyslam ความเชื่อ"));
        assert!(screen.dialog.suggestions.is_empty());
    }

    #[test]
    fn suggestions_are_chosen_with_the_keyboard() {
        use egui::Key;
        let mut screen = suggesting(&["one", "two"]);
        for _ in 0..2 {
            screen.frame(key(Key::ArrowDown));
        }
        let action = screen.frame(key(Key::Enter)).0;
        assert!(matches!(action, Some(Action::SearchFor(q)) if q == "two"));

        let mut screen = suggesting(&["one", "two"]);
        let action = screen.frame(key(Key::Enter)).0;
        assert!(matches!(action, Some(Action::Submit)), "as it was typed");

        let mut screen = suggesting(&["one", "two"]);
        screen.frame(key(Key::Escape));
        assert!(screen.dialog.suggestions.is_empty());
        assert!(!screen.closed, "Escape is for the list first");
        screen.frame(vec![]);
        screen.frame(vec![Event::Text("s".to_string())]);
        assert_eq!(screen.dialog.query, "bodys", "still typing");
    }

    #[test]
    fn suggestions_close_when_something_else_is_clicked() {
        let mut screen = suggesting(&["one"]);
        screen.click_at(Pos2::new(WIDTH / 2.0, 890.0));
        assert!(screen.dialog.suggestions.is_empty());
    }

    #[test]
    fn suggestions_are_for_the_words_typed_last() {
        let mut dialog = AddDialog::new();
        dialog.query = "bo".to_string();
        dialog.query_edited();
        let old = dialog.suggest_id;
        dialog.query = "body".to_string();
        dialog.query_edited();
        dialog.set_suggestions(old, Ok(vec!["bow".to_string()]));
        assert!(dialog.suggestions.is_empty());
        dialog.set_suggestions(dialog.suggest_id, Ok(vec!["bodyslam".to_string()]));
        assert_eq!(dialog.suggestions, ["bodyslam"]);

        for (query, mode) in [
            ("", PlayMode::Karaoke),
            ("https://youtu.be/dQw4w9WgXcQ", PlayMode::Karaoke),
            ("body", PlayMode::Midi),
        ] {
            dialog.suggestions = vec!["old".to_string()];
            (dialog.query, dialog.mode) = (query.to_string(), mode);
            dialog.query_edited();
            assert!(dialog.suggestions.is_empty() && dialog.suggest_at.is_none());
        }
    }

    #[test]
    fn a_failed_page_waits_for_a_click() {
        let mut screen = Screen::new(1);
        let search = screen.dialog.search_id;
        screen.dialog.add_page(search, Err("ล้มเหลว".to_string()));
        assert!(screen.frame(vec![]).0.is_none());
        let action = screen.click("โหลดเพิ่มไม่สำเร็จ — ลองอีกครั้ง");
        assert!(matches!(action, Some(Action::LoadMore)));
    }

    #[test]
    fn pages_of_an_older_search_are_dropped() {
        let mut dialog = AddDialog::new();
        let page = || SearchPage {
            collections: vec![album(0), album(0), album(1)],
            ..SearchPage::default()
        };
        dialog.add_page(dialog.search_id, Ok(page()));
        assert_eq!(dialog.collections.len(), 2);
        let old = dialog.search_id;
        dialog.clear_results();
        dialog.add_page(old, Ok(page()));
        assert!(dialog.collections.is_empty());
    }

    #[test]
    fn albums_open_and_lead_back_and_everything_fits() {
        let mut screen = Screen::new(3);
        screen.dialog.more = None;
        screen.dialog.spelling = Some(Spelling {
            query: "ปาล์มมี่".to_string(),
            applied: false,
        });
        for (text, rect) in screen.frame(vec![]).1 {
            assert!(
                rect.min.x >= 0.0 && rect.max.x <= WIDTH,
                "{text} at {rect:?}"
            );
        }
        let action = screen.click("คุณหมายถึง “ปาล์มมี่” หรือเปล่า?");
        assert!(matches!(action, Some(Action::SearchFor(query)) if query == "ปาล์มมี่"));
        let action = screen.click("ศิลปิน");
        assert!(matches!(
            action,
            Some(Action::ChooseKind(SearchKind::Artists))
        ));
        let action = screen.click("ดูเพลง");
        assert!(matches!(action, Some(Action::Open(found)) if found.id == "id0"));

        screen
            .dialog
            .tx
            .send(Msg::Playlist(Ok(Playlist {
                title: "อัลบั้ม 0".to_string(),
                songs: vec![],
                truncated: false,
            })))
            .unwrap();
        screen.dialog.poll();
        let texts = screen.frame(vec![]).1;
        assert!(texts.iter().all(|(text, _)| text != "ดูเพลง"));
        assert!(matches!(
            screen.click(icons::ARROW_LEFT),
            Some(Action::Back)
        ));
    }
}
