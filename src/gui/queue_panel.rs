//! Side panel: upcoming and failed songs.

use eframe::egui::{self, Align, Color32, Layout, Ui};
use egui_phosphor::regular as icons;

use super::lyrics_dialog::LyricsTarget;
use super::theme::*;
use super::widgets::*;
use super::{Requests, View};
use crate::model::SongStatus;
use crate::state::GuiQueueItem;

pub fn show(ui: &mut Ui, view: &View, requests: &mut Requests) {
    let queue = &view.songs.queue;
    let failed = &view.songs.failed;
    ui.horizontal(|ui| {
        ui.label(heading("คิวถัดไป", 13.5));
        ui.label(text(format!("· {} เพลง", queue.len()), 12.0, DIM));
    });
    ui.label(text("สลับรอบละ 1 เพลงต่อคน", 11.0, DIM));
    ui.add_space(8.0);

    let height = (ui.available_height() - 4.0).max(120.0);
    egui::ScrollArea::vertical()
        .id_salt("queue_scroll")
        .auto_shrink([false, false])
        .max_height(height)
        .show(ui, |ui| {
            if queue.is_empty() && failed.is_empty() {
                ui.add_space(18.0);
                ui.label(text("ยังไม่มีเพลงในคิว", 13.0, MUTED));
            }
            for (index, item) in queue.iter().enumerate() {
                queue_row(ui, view, item, Some(index + 1), requests);
            }
            if !failed.is_empty() {
                ui.add_space(6.0);
                ui.label(heading("เพิ่มเพลงไม่สำเร็จ", 12.0).color(RED));
                for item in failed {
                    queue_row(ui, view, item, None, requests);
                }
            }
        });
}

/// One song. `number` is its place in the queue, `None` for failed songs.
fn queue_row(
    ui: &mut Ui,
    view: &View,
    item: &GuiQueueItem,
    number: Option<usize>,
    requests: &mut Requests,
) {
    let (status, status_color) = status_label(item);
    ui.horizontal(|ui| {
        let title_color = match number {
            Some(number) => {
                ui.label(heading(format!("{number:02}"), 11.0).color(DIM));
                TEXT
            }
            None => {
                ui.label(text(icons::WARNING, 12.0, RED));
                RED
            }
        };
        right_aligned(ui, |ui| {
            badge(ui, &status, status_color);
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                truncated(ui, text(&item.title, 13.0, title_color));
            });
        });
    });
    ui.horizontal(|ui| {
        right_aligned(ui, |ui| {
            let size = [24.0, 20.0];
            let remove = icon_btn(icons::X, 11.0, DIM, size);
            if ui.add(remove).on_hover_text("ลบเพลงนี้").clicked() {
                let _ = view.shared.remove_song("", &item.id, true);
            }
            if number.is_some() && !item.mode.is_video() {
                let lyrics = icon_btn(icons::MUSIC_NOTE, 11.0, MUTED, size);
                if ui
                    .add(lyrics)
                    .on_hover_text("ค้นหา / เปลี่ยนเนื้อเพลง")
                    .clicked()
                {
                    requests.open_lyrics = Some(LyricsTarget {
                        song_id: item.id.clone(),
                        title: item.title.clone(),
                        artist: item.artist.clone(),
                        duration_secs: item.duration_secs,
                    });
                }
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                if let Some(error) = item.status.error() {
                    truncated(ui, text(error, 11.0, RED)).on_hover_text(error);
                    return;
                }
                let meta = format!(
                    "{} · {} · เพิ่มโดย {}",
                    item.mode.short_label(),
                    artist_or_default(&item.artist),
                    item.owner_name
                );
                truncated(
                    ui,
                    text(with_duration(meta, item.duration_secs), 11.0, MUTED),
                );
            });
        });
    });
    divider(ui, 4.0);
}

fn status_label(item: &GuiQueueItem) -> (String, Color32) {
    let working = |label: &str| {
        let label = with_duration(label.to_string(), item.elapsed_secs.map(|s| s as f64));
        (label, ACCENT)
    };
    match item.status {
        SongStatus::Ready => ("พร้อมเล่น".to_string(), ACCENT),
        SongStatus::Queued => ("รอคิว".to_string(), MUTED),
        SongStatus::Downloading => match item.progress_pct {
            Some(pct) => working(&format!("กำลังโหลด {pct}%")),
            None => working("กำลังโหลด"),
        },
        SongStatus::Separating => working("กำลังแยกเสียงร้อง"),
        SongStatus::FetchingLyrics => working("กำลังโหลดเนื้อเพลง"),
        SongStatus::Failed(_) => ("ล้มเหลว".to_string(), RED),
    }
}
