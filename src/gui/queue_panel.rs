//! Side panel: upcoming and failed songs.

use eframe::egui::{self, Color32, Ui};
use egui_phosphor::regular as icons;

use super::lyrics_dialog::LyricsTarget;
use super::theme::*;
use super::widgets::*;
use super::{Requests, View};
use crate::model::{PlayMode, SongStatus};
use crate::state::{DESKTOP_CLIENT_ID, GuiQueueItem};

pub fn show(ui: &mut Ui, view: &View, requests: &mut Requests) {
    let queue = &view.songs.queue;
    let failed = &view.songs.failed;
    let summary = format!("{} เพลง · สลับรอบละ 1 เพลงต่อคน", queue.len());
    ui.label(text(summary, 12.5, pal().muted));
    ui.add_space(6.0);

    egui::ScrollArea::vertical()
        .id_salt("queue_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if queue.is_empty() && failed.is_empty() {
                empty_queue(ui, requests);
            }
            for (index, item) in queue.iter().enumerate() {
                queue_row(ui, view, item, Some(index + 1), requests);
            }
            if !failed.is_empty() {
                ui.add_space(6.0);
                ui.label(heading("เพิ่มเพลงไม่สำเร็จ", 13.0).color(pal().red));
                for item in failed {
                    queue_row(ui, view, item, None, requests);
                }
            }
        });
}

fn empty_queue(ui: &mut Ui, requests: &mut Requests) {
    ui.add_space(48.0);
    ui.vertical_centered(|ui| {
        ui.label(text(icons::QUEUE, 32.0, pal().dim));
        ui.label(heading("ยังไม่มีเพลงในคิว", 15.0));
        ui.add_space(6.0);
        let label = format!("{}  เพิ่มเพลง", icons::PLUS);
        if ui.add(small_btn(label)).clicked() {
            requests.open_add = true;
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
    let has_lyrics = number.is_some() && !item.mode.is_video();
    let actions_width = match (number, has_lyrics) {
        (Some(_), true) => 104.0,
        (Some(_), false) => 72.0,
        (None, _) => 40.0,
    };
    row_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            let marker = match number {
                Some(number) => heading(number.to_string(), 13.0).color(pal().dim),
                None => text(icons::WARNING, 14.0, pal().red),
            };
            centered_label(ui, 20.0, marker);
            split_row(
                ui,
                actions_width,
                64.0,
                |ui| song_details(ui, view, item),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let size = [30.0, 30.0];
                    let remove = icon_btn(icons::X, 14.0, pal().muted, size);
                    if ui.add(remove).on_hover_text("ลบเพลงนี้").clicked() {
                        let _ = view.shared.remove_song("", &item.id, true);
                    }
                    let lyrics = icon_btn(icons::MUSIC_NOTE, 14.0, pal().muted, size);
                    if has_lyrics
                        && ui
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
                    if number.is_some() {
                        let color = if item.play_next {
                            pal().accent
                        } else {
                            pal().muted
                        };
                        let hint = if item.play_next {
                            "ยกเลิกเล่นถัดไป"
                        } else {
                            "เล่นเพลงนี้ถัดไป"
                        };
                        let next = icon_btn(icons::ARROW_LINE_UP, 14.0, color, size);
                        if ui.add(next).on_hover_text(hint).clicked() {
                            view.shared.toggle_play_next(&item.id);
                        }
                    }
                },
            );
        });
    });
}

/// Title, artist and owner, then the status (or why the song failed).
fn song_details(ui: &mut Ui, view: &View, item: &GuiQueueItem) {
    truncated(ui, text(&item.title, 13.5, pal().text)).on_hover_text(&item.title);
    let artist = artist_or_default(&item.artist, item.mode);
    let meta = with_duration(
        format!("{artist} · {}", item.owner_name),
        item.duration_secs,
    );
    truncated(ui, text(meta, 12.0, pal().muted));
    if let Some(error) = item.status.error() {
        truncated(ui, text(error, 12.0, pal().red)).on_hover_text(error);
        return;
    }
    let (status, color) = status_label(item);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        badge(ui, &status, color);
        if item.mode != PlayMode::Karaoke {
            badge(ui, item.mode.short_label(), pal().muted);
        }
        if item.key != 0 {
            badge(ui, &format!("คีย์ {:+}", item.key), pal().muted);
        }
        if item.play_next {
            badge(ui, "เล่นถัดไป", pal().accent);
        }
    });
    // This machine's own songs can be reordered here, like on a phone.
    if !item.is_desktop || !(item.can_up || item.can_down) {
        return;
    }
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for (icon, up, enabled, hint) in [
            (icons::CARET_UP, true, item.can_up, "ร้องก่อนเพลงก่อนหน้าของฉัน"),
            (
                icons::CARET_DOWN,
                false,
                item.can_down,
                "ร้องหลังเพลงถัดไปของฉัน",
            ),
        ] {
            let button = small_btn(icon);
            if ui
                .add_enabled(enabled, button)
                .on_hover_text(hint)
                .clicked()
            {
                let _ = view.shared.move_song(DESKTOP_CLIENT_ID, &item.id, up);
            }
        }
    });
}

fn status_label(item: &GuiQueueItem) -> (String, Color32) {
    let working = |label: &str| {
        let label = with_duration(label.to_string(), item.elapsed_secs.map(|s| s as f64));
        (label, pal().accent)
    };
    match item.status {
        SongStatus::Ready => match item.progress_pct {
            Some(pct) if item.mode != PlayMode::Midi => {
                (format!("พร้อมเล่น · ตัดเสียงร้อง {pct}%"), pal().accent)
            }
            _ => ("พร้อมเล่น".to_string(), pal().accent),
        },
        SongStatus::Queued => ("รอคิว".to_string(), pal().muted),
        SongStatus::Downloading => match item.progress_pct {
            Some(pct) => working(&format!("{} {pct}%", preparing_label(item.mode))),
            None => working(preparing_label(item.mode)),
        },
        SongStatus::Failed(_) => ("ล้มเหลว".to_string(), pal().red),
    }
}
