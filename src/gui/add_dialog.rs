//! "Add song" dialog: YouTube search or pasted link.

use std::collections::HashSet;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use eframe::egui::{self, Ui};
use egui_phosphor::regular as icons;

use super::theme::*;
use super::widgets::*;
use crate::model::{MAX_KEY, PlayMode, SearchResult};
use crate::state::{DESKTOP_OWNER_NAME, Shared};
use crate::util::truncate_chars;
use crate::youtube::is_youtube_url;

const RESULTS_HEIGHT: f32 = 340.0;

enum Msg {
    Search(Result<Vec<SearchResult>, String>),
    Added {
        video_id: String,
        mode: PlayMode,
        result: Result<(), String>,
    },
    LinkAdded {
        mode: PlayMode,
        result: Result<(), String>,
    },
}

enum Action {
    Submit,
    Add(SearchResult),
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
                    self.results = results;
                    self.set_status(
                        format!("พบ {count} เพลง — เลือกเพลงที่ต้องการแล้วกด “+ เข้าคิว”"),
                        StatusKind::Info,
                    );
                }
                Msg::Search(Err(err)) => self.set_status(err, StatusKind::Error),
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
            }
        }
    }

    fn submit(&mut self, ctx: &egui::Context, shared: &Arc<Shared>) {
        let query = self.query.trim().to_string();
        if query.is_empty() {
            self.set_status("พิมพ์ชื่อเพลงหรือวางลิงก์ YouTube ก่อนนะ", StatusKind::Error);
            return;
        }
        let mode = self.mode;
        let key = self.key;
        let hub = shared.clone();
        if is_youtube_url(&query) {
            self.set_status("กำลังตรวจสอบลิงก์ YouTube...", StatusKind::Info);
            self.spawn(ctx, shared, async move {
                let result = match hub.resolve_link(&query).await {
                    Ok(meta) => hub.enqueue_desktop(meta, mode, key).map(drop),
                    Err(err) => Err(err),
                };
                Msg::LinkAdded { mode, result }
            });
        } else {
            self.results.clear();
            self.set_status("กำลังค้นหา YouTube...", StatusKind::Info);
            self.spawn(
                ctx,
                shared,
                async move { Msg::Search(hub.search(&query).await) },
            );
        }
    }

    fn add_result(&mut self, ctx: &egui::Context, shared: &Arc<Shared>, song: SearchResult) {
        let mode = self.mode;
        let key = self.key;
        let title = truncate_chars(&song.title, 48);
        let message = if mode.is_video() {
            format!("กำลังค้นหาวิดีโอคาราโอเกะของ “{title}”...")
        } else {
            format!("กำลังเพิ่ม “{title}” เข้าคิว...")
        };
        self.set_status(message, StatusKind::Info);
        let hub = shared.clone();
        self.spawn(ctx, shared, async move {
            let video_id = song.video_id.clone();
            let meta = if mode.is_video() {
                hub.resolve_karaoke_meta(&song).await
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
            None => {}
        }
    }

    fn contents(&mut self, ui: &mut Ui) -> Option<Action> {
        let mut action = None;
        ui.label(text(
            format!("เพิ่มในชื่อ {DESKTOP_OWNER_NAME} · เครื่องหลักเพิ่มได้ไม่จำกัด"),
            12.5,
            MUTED,
        ));
        ui.add_space(10.0);
        let label = match (self.busy, is_youtube_url(&self.query)) {
            (true, true) => "กำลังเพิ่ม...",
            (true, false) => "กำลังค้นหา...",
            (false, true) => "เพิ่มจากลิงก์",
            (false, false) => "ค้นหา",
        };
        let hint = "ค้นหาชื่อเพลง หรือวางลิงก์ YouTube";
        let (input, submitted) = search_row(ui, &mut self.query, hint, label, !self.busy);
        if std::mem::take(&mut self.focus_input) {
            input.request_focus();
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

        divider(ui, 10.0);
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
