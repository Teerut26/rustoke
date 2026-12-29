//! Side panel: songs that were sung, to queue again.

use eframe::egui::{self, Ui};
use egui_phosphor::regular as icons;

use super::radio_panel::{RowClick, radio_btn};
use super::theme::*;
use super::widgets::*;
use super::{Requests, View};
use crate::state::HistoryEntry;

/// Newest entries listed.
const SHOWN: usize = 100;

#[derive(Default)]
pub struct HistoryPanel {
    status: Option<Status>,
    /// Clearing was pressed once and waits for confirmation.
    confirm_clear: bool,
}

impl HistoryPanel {
    pub fn show(&mut self, ui: &mut Ui, view: &View, requests: &mut Requests) {
        let entries = view.shared.history(SHOWN);
        if entries.is_empty() {
            ui.add_space(48.0);
            ui.vertical_centered(|ui| {
                ui.label(text(icons::CLOCK_COUNTER_CLOCKWISE, 32.0, pal().dim));
                ui.label(heading("ยังไม่มีเพลงที่ร้อง", 15.0));
            });
            return;
        }
        ui.horizontal(|ui| {
            let label = if self.confirm_clear {
                "กดอีกครั้งเพื่อล้างทั้งหมด"
            } else {
                "ล้างประวัติ"
            };
            if ui.add(small_btn(label)).clicked() {
                if self.confirm_clear {
                    view.shared.clear_history();
                    self.status = None;
                }
                self.confirm_clear = !self.confirm_clear;
            }
        });
        if let Some(status) = &self.status {
            status.show(ui);
        }
        ui.add_space(6.0);
        egui::ScrollArea::vertical()
            .id_salt("history_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for entry in &entries {
                    match row(ui, entry) {
                        Some(RowClick::Add) => self.again(view, entry),
                        Some(RowClick::Radio) => requests.radio = Some(entry.into()),
                        None => {}
                    }
                }
            });
    }

    fn again(&mut self, view: &View, entry: &HistoryEntry) {
        self.confirm_clear = false;
        let added = view
            .shared
            .enqueue_desktop(entry.meta(), entry.mode, entry.key);
        self.status = Some(match added {
            Ok(_) => Status::new("เพิ่มเข้าคิวแล้ว ✓", StatusKind::Ok),
            Err(err) => Status::new(err, StatusKind::Error),
        });
    }
}

/// `RowClick::Add` is "sing again".
fn row(ui: &mut Ui, entry: &HistoryEntry) -> Option<RowClick> {
    let mut clicked = None;
    result_row(
        ui,
        Some(&entry.video_id),
        76.0,
        52.0,
        |ui| {
            truncated(ui, text(&entry.title, 13.5, pal().text)).on_hover_text(&entry.title);
            let artist = artist_or_default(&entry.artist, entry.mode);
            truncated(
                ui,
                text(
                    format!("{artist} · {}", entry.owner_name),
                    12.0,
                    pal().muted,
                ),
            );
            let mut detail = entry.mode.short_label().to_string();
            if entry.key != 0 {
                detail.push_str(&format!(" · คีย์ {:+}", entry.key));
            }
            truncated(ui, text(detail, 12.0, pal().dim));
        },
        |ui| {
            let button = icon_btn(icons::PLUS, 14.0, pal().accent, [30.0, 30.0]);
            if ui.add(button).on_hover_text("ร้องอีก").clicked() {
                clicked = Some(RowClick::Add);
            }
            if radio_btn(ui, true, 30.0) {
                clicked = Some(RowClick::Radio);
            }
        },
    );
    clicked
}
