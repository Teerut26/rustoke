//! "Add song" dialog: YouTube search or pasted link.

use std::collections::HashSet;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use eframe::egui::{self, Ui};
use egui_phosphor::regular as icons;

use super::theme::*;
use super::widgets::*;
use crate::model::{MAX_KEY, PlayMode, Playlist, SearchResult};
use crate::state::{DESKTOP_OWNER_NAME, Shared};
use crate::util::truncate_chars;
use crate::youtube::{is_youtube_url, playlist_id_from_url, video_id_from_url};

const RESULTS_HEIGHT: f32 = 340.0;

enum Msg {
    Search(Result<Vec<SearchResult>, String>),
    Playlist(Result<Playlist, String>),
    Added {
        video_id: String,
        mode: PlayMode,
        result: Result<(), String>,
    },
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
    Submit,
    Add(SearchResult),
    AddAll,
    /// Answer to "one song or the whole playlist?".
    ChooseLink {
        whole_playlist: bool,
    },
}

pub struct AddDialog {
    open: bool,
    focus_input: bool,
    query: String,
    mode: PlayMode,
    /// Key for the next song added.
    key: i32,
    busy: bool,
    status: Option<Status>,
    results: Vec<SearchResult>,
    /// Video ids already added from the results list.
    added: HashSet<String>,
    /// Title and "has more" flag while `results` are a playlist's songs.
    playlist: Option<(String, bool)>,
    /// A link that is both a song and a playlist, waiting for a choice.
    link_choice: Option<String>,
    /// The text search behind `results`, and whether it asked for songs.
    searched: Option<(String, bool)>,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
}

impl AddDialog {
    pub fn new() -> Self {
        let (tx, rx) = channel();
        Self {
            open: false,
            focus_input: false,
            query: String::new(),
            mode: PlayMode::Karaoke,
            key: 0,
            busy: false,
            status: None,
            results: Vec::new(),
            added: HashSet::new(),
            playlist: None,
            link_choice: None,
            searched: None,
            tx,
            rx,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn open(&mut self) {
        self.open = true;
        self.focus_input = true;
    }

    fn set_status(&mut self, text: impl Into<String>, kind: StatusKind) {
        self.status = Some(Status::new(text, kind));
    }

    /// Run a request in the background and deliver its result to `poll`.
    fn spawn(
        &mut self,
        ctx: &egui::Context,
        shared: &Shared,
        request: impl Future<Output = Msg> + Send + 'static,
    ) {
        self.busy = true;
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
            self.busy = false;
            match msg {
                Msg::Search(Ok(results)) => {
                    let count = results.len();
                    self.playlist = None;
                    self.results = results;
                    self.set_status(
                        format!("พบ {count} เพลง — เลือกเพลงที่ต้องการแล้วกด “+ เข้าคิว”"),
                        StatusKind::Info,
                    );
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
                    mode,
                    result: Ok(()),
                } => {
                    self.added.insert(video_id);
                    self.key = 0;
                    let message = match mode {
                        PlayMode::Karaoke => "เพิ่มเข้าคิวแล้ว ✓ กำลังเตรียมเสียงร้อง",
                        PlayMode::Video => "เพิ่มเข้าคิวแล้ว ✓ โหมดวิดีโอ: พร้อมสตรีมวิดีโอ",
                        PlayMode::VideoKaraoke => "เพิ่มเข้าคิวแล้ว ✓ โหมดวิดีโอ: กำลังแยกเสียงร้อง",
                    };
                    self.set_status(message, StatusKind::Ok);
                }
                Msg::Added {
                    video_id,
                    result: Err(err),
                    ..
                } => {
                    if err.contains("อยู่ในคิวแล้ว") {
                        self.added.insert(video_id);
                    }
                    self.set_status(err, StatusKind::Error);
                }
                Msg::LinkAdded {
                    mode,
                    result: Ok(()),
                } => {
                    self.query.clear();
                    self.searched = None;
                    self.playlist = None;
                    self.results.clear();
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
                        summary.push_str(&format!(" · ข้าม {skipped} เพลง (ซ้ำ ยาวเกิน หรือไม่พบเพลง)"));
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

    fn submit(&mut self, ctx: &egui::Context, shared: &Arc<Shared>) {
        let query = self.query.trim().to_string();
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
        let mode = self.mode;
        let hub = shared.clone();
        self.playlist = None;
        self.results.clear();
        self.searched = Some((query.clone(), mode == PlayMode::Karaoke));
        self.set_status("กำลังค้นหา YouTube...", StatusKind::Info);
        self.spawn(ctx, shared, async move {
            Msg::Search(hub.search(&query, mode).await)
        });
    }

    /// Search again when the mode now lists the other kind of result.
    fn refresh_search(&mut self, ctx: &egui::Context, shared: &Arc<Shared>) {
        let songs = self.mode == PlayMode::Karaoke;
        if !self.busy
            && let Some((query, listed)) = &self.searched
            && *listed != songs
        {
            self.search(ctx, shared, query.clone());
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
        self.playlist = None;
        self.results.clear();
        self.searched = None;
        self.set_status("กำลังโหลด playlist...", StatusKind::Info);
        self.spawn(ctx, shared, async move {
            Msg::Playlist(hub.resolve_playlist(&url).await)
        });
    }

    /// Queue every listed playlist song, in order.
    fn add_all(&mut self, ctx: &egui::Context, shared: &Arc<Shared>) {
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
                } else {
                    Ok(video)
                };
                match meta.and_then(|meta| hub.enqueue_desktop(meta, mode, key).map(drop)) {
                    Ok(()) => added += 1,
                    Err(err) => {
                        skipped += 1;
                        if !err.contains("อยู่ในคิวแล้ว") {
                            continue;
                        }
                    }
                }
                video_ids.push(video_id);
            }
            Msg::AddedAll {
                video_ids,
                added,
                skipped,
            }
        });
    }

    fn add_result(&mut self, ctx: &egui::Context, shared: &Arc<Shared>, song: SearchResult) {
        let mode = self.mode;
        let key = self.key;
        let title = truncate_chars(&song.title, 48);
        // Playlist entries are picked videos, like a pasted link.
        let find_karaoke = mode.is_video() && self.playlist.is_none();
        let find_song = mode == PlayMode::Karaoke && self.playlist.is_some();
        let message = if find_karaoke {
            format!("กำลังค้นหาวิดีโอคาราโอเกะของ “{title}”...")
        } else {
            format!("กำลังเพิ่ม “{title}” เข้าคิว...")
        };
        self.set_status(message, StatusKind::Info);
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
                mode,
                result,
            }
        });
    }

    pub fn show(&mut self, ctx: &egui::Context, shared: &Arc<Shared>) {
        if !self.open {
            return;
        }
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
        }
        match action {
            Some(Action::Submit) => self.submit(ctx, shared),
            Some(Action::Add(song)) => self.add_result(ctx, shared, song),
            Some(Action::AddAll) => self.add_all(ctx, shared),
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
    }

    fn contents(&mut self, ui: &mut Ui) -> Option<Action> {
        let mut action = None;
        ui.label(text(
            format!("เพิ่มในชื่อ {DESKTOP_OWNER_NAME} · เครื่องหลักเพิ่มได้ไม่จำกัด"),
            12.5,
            MUTED,
        ));
        ui.add_space(10.0);
        let playlist_only =
            playlist_id_from_url(&self.query).is_some() && video_id_from_url(&self.query).is_none();
        let label = match (self.busy, is_youtube_url(&self.query)) {
            (true, true) => "กำลังโหลด...",
            (true, false) => "กำลังค้นหา...",
            (false, true) if playlist_only => "ดู playlist",
            (false, true) => "เพิ่มจากลิงก์",
            (false, false) => "ค้นหา",
        };
        let hint = "ค้นหาชื่อเพลง หรือวางลิงก์ YouTube";
        let (input, submitted) = search_row(ui, &mut self.query, hint, label, !self.busy);
        if std::mem::take(&mut self.focus_input) {
            input.request_focus();
        }
        if input.changed() {
            self.link_choice = None;
        }
        if submitted {
            action = Some(Action::Submit);
        }

        ui.add_space(6.0);
        self.mode_selector(ui);
        self.key_selector(ui);
        if let Some(status) = &self.status {
            status.show(ui);
        }
        if self.link_choice.is_some() {
            ui.label(text("ลิงก์นี้เป็นเพลงที่อยู่ใน playlist จะเพิ่มแบบไหน?", 12.5, TEXT));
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
                truncated(ui, text(summary, 13.0, TEXT));
            });
            ui.add_space(6.0);
        }
        let placeholder = match (self.results.is_empty(), self.busy) {
            (true, true) => Some("กำลังค้นหาเพลง..."),
            (true, false) => Some("พิมพ์ชื่อเพลงหรือวางลิงก์ YouTube แล้วกดค้นหา"),
            _ => None,
        };
        results_list(
            ui,
            "add_results_scroll",
            RESULTS_HEIGHT,
            placeholder,
            |ui| {
                for song in &self.results {
                    if self.song_row(ui, song) {
                        action = Some(Action::Add(song.clone()));
                    }
                }
            },
        );
        action
    }

    fn mode_selector(&mut self, ui: &mut Ui) {
        const MODES: [(&str, PlayMode); 3] = [
            ("คาราโอเกะ", PlayMode::Karaoke),
            ("วิดีโอ", PlayMode::Video),
            ("วิดีโอ + ตัดเสียงร้อง", PlayMode::VideoKaraoke),
        ];
        let options = MODES.map(|(label, mode)| (label, mode.label()));
        let selected = MODES.iter().position(|(_, mode)| *mode == self.mode);
        if let Some(index) = segmented(ui, &options, selected.unwrap_or(0)) {
            self.mode = MODES[index].1;
        }
        // Always one line, so the results do not jump when the mode changes.
        let hint = if self.mode.is_video() {
            "สตรีมวิดีโอคาราโอเกะจาก YouTube (เติมคำว่า “karaoke” ให้อัตโนมัติ ไม่มีเนื้อเพลง)"
        } else {
            "ตัดเสียงร้องออก และแสดงเนื้อเพลงตามจังหวะ"
        };
        truncated(ui, text(hint, 12.0, MUTED));
    }

    fn key_selector(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(text("คีย์ของเพลงที่จะเพิ่ม", 12.5, MUTED));
            if ui.add(small_btn(icons::MINUS)).clicked() {
                self.key = (self.key - 1).max(-MAX_KEY);
            }
            let color = if self.key == 0 { TEXT } else { ACCENT };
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

    /// Returns true when the add button was clicked.
    fn song_row(&self, ui: &mut Ui, song: &SearchResult) -> bool {
        let already = self.added.contains(&song.video_id);
        let mut clicked = false;
        result_row(
            ui,
            108.0,
            42.0,
            |ui| {
                truncated(ui, text(&song.title, 13.5, TEXT));
                let artist = artist_or_default(&song.artist).to_string();
                truncated(
                    ui,
                    text(with_duration(artist, song.duration_secs), 12.0, MUTED),
                );
            },
            |ui| {
                let size = [92.0, 32.0];
                let button = if already {
                    small_btn(format!("เพิ่มแล้ว {}", icons::CHECK)).min_size(size.into())
                } else if self.busy {
                    small_btn("รอสักครู่...").min_size(size.into())
                } else {
                    soft_btn("+ เข้าคิว", size)
                };
                clicked = ui.add_enabled(!already && !self.busy, button).clicked();
            },
        );
        clicked
    }
}
