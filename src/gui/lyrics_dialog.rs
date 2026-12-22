//! Lyrics dialog: pick lyrics from LRCLIB for a queued or playing song.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use eframe::egui::{self, Ui};
use egui_phosphor::regular as icons;

use super::theme::*;
use super::widgets::*;
use crate::lyrics::{self, LyricsCandidate};
use crate::state::Shared;

const RESULTS_HEIGHT: f32 = 360.0;
const SEARCHING: &str = "กำลังค้นหาเนื้อเพลงจาก LRCLIB...";

/// The song whose lyrics are being changed.
#[derive(Clone, Debug)]
pub struct LyricsTarget {
    pub song_id: String,
    pub title: String,
    pub artist: String,
    pub duration_secs: Option<f64>,
}

enum Msg {
    Search(Result<Vec<LyricsCandidate>, String>),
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
    query: String,
    results: Vec<LyricsCandidate>,
    status: Option<Status>,
    busy: Busy,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
}

impl LyricsDialog {
    /// Open the dialog and immediately search with the song's own title.
    pub fn open(ctx: &egui::Context, shared: &Arc<Shared>, target: LyricsTarget) -> Self {
        let (tx, rx) = channel();
        let (title, embedded_artist) = lyrics::clean_youtube_title(&target.title);
        let artist = embedded_artist.as_ref().unwrap_or(&target.artist);
        let query = format!("{title} {artist}").trim().to_string();
        let mut dialog = Self {
            target,
            query,
            results: Vec::new(),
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
        self.set_status(SEARCHING, StatusKind::Info);
        let http = shared.http.clone();
        let query = self.query.clone();
        let duration_secs = self.target.duration_secs;
        self.spawn(ctx, shared, async move {
            Msg::Search(lyrics::search_lyrics(&http, &query, duration_secs).await)
        });
    }

    fn reload(&mut self, ctx: &egui::Context, shared: &Arc<Shared>) {
        self.busy = Busy::Reloading;
        self.set_status("กำลังโหลดเนื้อเพลงอัตโนมัติจาก LRCLIB...", StatusKind::Info);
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
                Msg::Search(Ok(results)) if results.is_empty() => {
                    self.set_status("ไม่พบเนื้อเพลงจาก LRCLIB — ลองแก้คำค้นหา", StatusKind::Error)
                }
                Msg::Search(Ok(results)) => {
                    self.set_status(
                        format!("พบ {} รายการ — เลือกเนื้อเพลงที่ต้องการ", results.len()),
                        StatusKind::Ok,
                    );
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
        let title = format!("{} เนื้อเพลง · LRCLIB", icons::MUSIC_NOTES);
        let mut action = None;
        let close = modal(ctx, "lyrics_modal", 580.0, &title, |ui| {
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
        let song = format!("เพลง: {} · {}", self.target.title, self.target.artist);
        truncated(ui, text(song, 12.0, MUTED));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let reload = small_btn(format!("{} โหลดใหม่อัตโนมัติ", icons::ARROWS_CLOCKWISE));
            if ui
                .add_enabled(idle, reload)
                .on_hover_text("ค้นหาด้วยชื่อเพลง/ศิลปินของเพลงนี้อีกครั้ง")
                .clicked()
            {
                action = Some(Action::Reload);
            }
            ui.label(text("หรือค้นหาด้วยข้อความเองด้านล่าง", 11.0, DIM));
        });
        ui.add_space(8.0);

        let (_, enter) = text_input(ui, &mut self.query, "ชื่อเพลง ศิลปิน", f32::INFINITY);
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let can_search = idle && !self.query.trim().is_empty();
            let label = format!("{} ค้นหาเนื้อเพลง", icons::MAGNIFYING_GLASS);
            let search = primary_btn(label, 12.5, [140.0, 32.0]);
            let clicked = ui.add_enabled(can_search, search).clicked();
            if can_search && (clicked || enter) {
                action = Some(Action::Search);
            }
            match self.busy {
                Busy::No => {}
                Busy::Searching => spinner_line(ui, "กำลังค้นหา..."),
                Busy::Reloading => spinner_line(ui, "กำลังโหลดเนื้อเพลง..."),
            }
        });
        if let Some(status) = &self.status {
            status.show(ui);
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
                    if candidate_row(ui, candidate, idle) {
                        action = Some(Action::Apply(index));
                    }
                }
            },
        );
        action
    }
}

/// Returns true when "use these lyrics" was clicked.
fn candidate_row(ui: &mut Ui, candidate: &LyricsCandidate, enabled: bool) -> bool {
    let mut clicked = false;
    result_row(
        ui,
        178.0,
        56.0,
        |ui| {
            truncated(ui, text(&candidate.track_name, 13.5, TEXT));
            let mut meta = candidate.artist_name.clone();
            if !candidate.album_name.trim().is_empty() {
                meta = format!("{meta} · {}", candidate.album_name);
            }
            truncated(
                ui,
                text(with_duration(meta, candidate.duration_secs), 11.5, MUTED),
            );
            let mut detail = if candidate.has_synced() {
                format!("ซิงค์ {} บรรทัด", candidate.synced.len())
            } else {
                let lines = candidate.plain.as_deref().unwrap_or("").lines().count();
                format!("เนื้อเพลงธรรมดา {lines} บรรทัด")
            };
            if let Some(id) = candidate.id {
                detail = format!("{detail} · #{id}");
            }
            ui.label(text(detail, 10.5, DIM));
        },
        |ui| {
            let apply = primary_btn("ใช้เนื้อเพลงนี้", 12.5, [112.0, 32.0]);
            clicked = ui.add_enabled(enabled, apply).clicked();
            if candidate.has_synced() {
                badge(ui, "ซิงค์", ACCENT);
            } else {
                badge(ui, "ไม่ซิงค์", MUTED);
            }
        },
    );
    clicked
}
