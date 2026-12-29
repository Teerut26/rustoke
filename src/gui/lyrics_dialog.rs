//! Lyrics dialog: pick lyrics from any provider for a queued or playing song.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use eframe::egui::{self, Ui};
use egui_phosphor::regular as icons;

use super::theme::*;
use super::widgets::*;
use crate::lyrics::{self, LyricsCandidate, Provider, Query};
use crate::state::Shared;

const RESULTS_HEIGHT: f32 = 360.0;
const SEARCHING: &str = "กำลังค้นหาเนื้อเพลงจากทุกแหล่ง...";

/// The song whose lyrics are being changed.
#[derive(Clone, Debug)]
pub struct LyricsTarget {
    pub song_id: String,
    pub title: String,
    pub artist: String,
    pub duration_secs: Option<f64>,
}

enum Msg {
    Search(Result<(Vec<LyricsCandidate>, Vec<Provider>), String>),
    Reloaded(Result<(), String>),
}

#[derive(Clone, Copy)]
enum Action {
    Search,
    Reload,
    Apply(usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Busy {
    No,
    Searching,
    Reloading,
}

pub struct LyricsDialog {
    target: LyricsTarget,
    title: String,
    artist: String,
    results: Vec<LyricsCandidate>,
    /// Show only this provider's results.
    filter: Option<Provider>,
    status: Option<Status>,
    busy: Busy,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
}

impl LyricsDialog {
    /// Open the dialog and immediately search with the song's own title.
    pub fn open(ctx: &egui::Context, shared: &Arc<Shared>, target: LyricsTarget) -> Self {
        let (tx, rx) = channel();
        let Query { title, artist, .. } =
            Query::from_video(&target.title, &target.artist, target.duration_secs);
        let mut dialog = Self {
            target,
            title,
            artist,
            results: Vec::new(),
            filter: None,
            status: None,
            busy: Busy::No,
            tx,
            rx,
        };
        dialog.search(ctx, shared);
        dialog
    }

    fn set_status(&mut self, text: impl Into<String>, kind: StatusKind) {
        self.status = Some(Status::new(text, kind));
    }

    fn spawn(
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

    fn search(&mut self, ctx: &egui::Context, shared: &Arc<Shared>) {
        self.busy = Busy::Searching;
        self.results.clear();
        self.filter = None;
        self.set_status(SEARCHING, StatusKind::Info);
        let http = shared.http.clone();
        let query = Query {
            title: self.title.trim().to_string(),
            artist: self.artist.trim().to_string(),
            duration_secs: self.target.duration_secs,
        };
        self.spawn(ctx, shared, async move {
            Msg::Search(lyrics::search_lyrics(&http, query).await)
        });
    }

    fn reload(&mut self, ctx: &egui::Context, shared: &Arc<Shared>) {
        self.busy = Busy::Reloading;
        self.set_status("กำลังเลือกเนื้อเพลงที่ดีที่สุดจากทุกแหล่ง...", StatusKind::Info);
        let hub = shared.clone();
        let song_id = self.target.song_id.clone();
        self.spawn(ctx, shared, async move {
            Msg::Reloaded(hub.reload_song_lyrics(&song_id).await)
        });
    }

    /// Apply finished background requests. Returns true when the dialog is done.
    fn poll(&mut self) -> bool {
        while let Ok(msg) = self.rx.try_recv() {
            self.busy = Busy::No;
            match msg {
                Msg::Search(Ok((results, failed))) => {
                    let (mut status, kind) = if results.is_empty() {
                        ("ไม่พบเนื้อเพลง — ลองแก้คำค้นหา".to_string(), StatusKind::Error)
                    } else {
                        (
                            format!("พบ {} รายการ — เลือกเนื้อเพลงที่ต้องการ", results.len()),
                            StatusKind::Ok,
                        )
                    };
                    if !failed.is_empty() {
                        let names: Vec<_> = failed.iter().map(|p| p.name()).collect();
                        status = format!("{status}\nไม่ตอบสนองตอนนี้: {}", names.join(", "));
                    }
                    self.set_status(status, kind);
                    self.results = results;
                }
                Msg::Reloaded(Ok(())) => return true,
                Msg::Search(Err(err)) | Msg::Reloaded(Err(err)) => {
                    self.set_status(err, StatusKind::Error);
                }
            }
        }
        false
    }

    /// Show the dialog. Returns false once it should be closed.
    pub fn show(&mut self, ctx: &egui::Context, shared: &Arc<Shared>) -> bool {
        if self.poll() {
            return false;
        }
        let title = format!("{}  เนื้อเพลง", icons::MUSIC_NOTES);
        let mut action = None;
        let close = modal(ctx, "lyrics_modal", 600.0, &title, |ui| {
            action = self.contents(ui);
        });
        if close {
            return false;
        }
        match action {
            Some(Action::Search) => self.search(ctx, shared),
            Some(Action::Reload) => self.reload(ctx, shared),
            Some(Action::Apply(index)) => {
                let lyrics = self.results[index].to_lyrics();
                match shared.set_song_lyrics(&self.target.song_id, lyrics) {
                    Ok(()) => return false,
                    Err(err) => self.set_status(err, StatusKind::Error),
                }
            }
            None => {}
        }
        true
    }

    fn contents(&mut self, ui: &mut Ui) -> Option<Action> {
        let mut action = None;
        let idle = self.busy == Busy::No;
        let song = format!("{} · {}", self.target.title, self.target.artist);
        truncated(ui, text(song, 12.5, pal().muted));
        ui.add_space(10.0);

        let label = if self.busy == Busy::Searching {
            "กำลังค้นหา..."
        } else {
            "ค้นหา"
        };
        let can_search = idle && !self.title.trim().is_empty();
        if search_row(ui, &mut self.title, "ชื่อเพลง", label, can_search).1 {
            action = Some(Action::Search);
        }
        ui.add_space(4.0);
        let artist = egui::TextEdit::singleline(&mut self.artist)
            .hint_text("ศิลปิน (ไม่ใส่ก็ได้)")
            .desired_width(f32::INFINITY);
        let response = text_edit(ui, "artist", artist);
        if can_search && response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            action = Some(Action::Search);
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let reload = small_btn(format!("{}  เลือกให้อัตโนมัติ", icons::ARROWS_CLOCKWISE));
            if ui
                .add_enabled(idle, reload)
                .on_hover_text("ค้นหาด้วยชื่อเพลง/ศิลปินของเพลงนี้อีกครั้ง แล้วใช้ผลที่ตรงที่สุด")
                .clicked()
            {
                action = Some(Action::Reload);
            }
            if !idle {
                ui.add(egui::Spinner::new().size(14.0));
            }
        });
        if let Some(status) = &self.status {
            status.show(ui);
        }

        if !self.results.is_empty() {
            ui.add_space(4.0);
            self.filter_row(ui);
        }
        divider(ui, 10.0);
        let placeholder = match (self.results.is_empty(), idle) {
            (true, false) => Some("กำลังค้นหาเนื้อเพลง..."),
            (true, true) => Some("ยังไม่มีรายการเนื้อเพลง — ลองแก้คำค้นหาแล้วกดค้นหา"),
            _ => None,
        };
        results_list(
            ui,
            "lyrics_results_scroll",
            RESULTS_HEIGHT,
            placeholder,
            |ui| {
                for (index, candidate) in self.results.iter().enumerate() {
                    if self.filter.is_some_and(|only| only != candidate.source) {
                        continue;
                    }
                    if candidate_row(ui, candidate, idle) {
                        action = Some(Action::Apply(index));
                    }
                }
            },
        );
        action
    }

    /// One button per provider that found something.
    fn filter_row(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            let all = format!("ทั้งหมด {}", self.results.len());
            ui.selectable_value(&mut self.filter, None, all);
            for provider in Provider::ALL {
                let count = self.results.iter().filter(|c| c.source == provider).count();
                if count > 0 {
                    let label = format!("{} {count}", provider.name());
                    ui.selectable_value(&mut self.filter, Some(provider), label);
                }
            }
        });
    }
}

/// Returns true when "use these lyrics" was clicked.
fn candidate_row(ui: &mut Ui, candidate: &LyricsCandidate, enabled: bool) -> bool {
    let mut clicked = false;
    let found = &candidate.found;
    let (badge_text, badge_color) = if found.has_words() {
        ("ทีละคำ", pal().accent)
    } else if !found.synced.is_empty() {
        ("ซิงค์", pal().accent)
    } else {
        ("ไม่ซิงค์", pal().muted)
    };
    result_row(
        ui,
        None,
        190.0,
        62.0,
        |ui| {
            let name = if found.title.trim().is_empty() {
                "(ไม่ทราบชื่อเพลง)"
            } else {
                &found.title
            };
            truncated(ui, text(name, 13.5, pal().text));
            let mut meta = if found.artist.trim().is_empty() {
                "ไม่ทราบศิลปิน".to_string()
            } else {
                found.artist.clone()
            };
            if !found.album.trim().is_empty() {
                meta = format!("{meta} · {}", found.album);
            }
            truncated(
                ui,
                text(with_duration(meta, found.duration_secs), 12.0, pal().muted),
            );
            let lines = if found.synced.is_empty() {
                found.plain.as_deref().unwrap_or("").lines().count()
            } else {
                found.synced.len()
            };
            let detail = format!("{} · {lines} บรรทัด", candidate.source.name());
            ui.label(text(detail, 12.0, pal().dim));
        },
        |ui| {
            let apply = soft_btn("ใช้เนื้อเพลงนี้", [112.0, 32.0]);
            clicked = ui.add_enabled(enabled, apply).clicked();
            badge(ui, badge_text, badge_color);
        },
    );
    clicked
}
