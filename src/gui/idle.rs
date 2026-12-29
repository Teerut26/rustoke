//! Main area while nothing is playing: ways to add a song and suggested ones, or
//! the song being prepared, setup progress and warnings.

use eframe::egui::{self, Align, Frame, Layout, Sense, Stroke, Ui, UiBuilder, Vec2};
use egui_phosphor::regular as icons;

use super::cover::{self, Quality};
use super::qr_panel::QrPanel;
use super::recommend_panel::RecommendPanel;
use super::theme::*;
use super::widgets::*;
use super::{Requests, View};
use crate::installer::{InstallDto, InstallStatus};
use crate::state::{GuiQueueItem, ServerDto, Shared};
use crate::util::truncate_chars;
use std::sync::Arc;

const BLOCK_WIDTH: f32 = 680.0;
const CARD_HEIGHT: f32 = 292.0;
const CARD_GAP: f32 = 16.0;

/// `qr` is `None` while the QR code is already visible in the side panel.
pub fn show(
    ui: &mut Ui,
    view: &View,
    qr: Option<&mut QrPanel>,
    recommend: &mut RecommendPanel,
    requests: &mut Requests,
) {
    centered_block(ui, "idle", BLOCK_WIDTH, |ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        ui.label(heading("พร้อมร้องเพลง", 32.0));
        ui.label(text("เพิ่มเพลงแล้วเริ่มร้องได้เลย", 14.5, pal().muted));
        // Above the cards, so problems stay visible in a small window.
        notices(ui, view);
        ui.add_space(16.0);

        // Both cards have the same size; a single one is centred.
        let width = (ui.available_width() - CARD_GAP) / 2.0;
        let count = if qr.is_some() { 2.0 } else { 1.0 };
        let row = Vec2::new(width * count + CARD_GAP * (count - 1.0), CARD_HEIGHT);
        centered_row(ui, row, |ui| {
            ui.spacing_mut().item_spacing.x = CARD_GAP;
            let size = Vec2::new(width, CARD_HEIGHT);
            option_card(ui, size, |ui| add_here(ui, requests));
            if let Some(qr) = qr {
                option_card(ui, size, |ui| {
                    qr.show_compact(ui, &view.server);
                    ui.add_space(4.0);
                    ui.label(heading("เพิ่มจากมือถือ", 16.0));
                    ui.label(text("สแกน QR ด้วยกล้องมือถือ", 13.0, pal().muted));
                });
            }
        });
        ui.add_space(12.0);
        recommend.show(ui, view.shared, requests);
    });
}

/// Main area while the next song is still being prepared.
pub fn show_next(ui: &mut Ui, view: &View, song: &GuiQueueItem) {
    centered_block(ui, "next", BLOCK_WIDTH, |ui| {
        next_song(ui, song, 1.0);
        notices(ui, view);
    });
}

/// Who sings what next, and how far its download is.
pub fn next_song(ui: &mut Ui, song: &GuiQueueItem, scale: f32) {
    ui.spacing_mut().item_spacing.y = 8.0 * scale;
    ui.label(text("เพลงถัดไป", 16.0 * scale, pal().accent));
    // Smaller in a low window, so that the progress stays in view.
    let size = (150.0 * scale).min(ui.ctx().content_rect().height() * 0.28);
    cover::show(ui, &song.video_id, size, Quality::Large);
    truncated(ui, heading(&song.title, 32.0 * scale));
    let artist = artist_or_default(&song.artist, song.mode);
    truncated(ui, text(artist, 16.0 * scale, pal().muted));
    truncated(
        ui,
        text(singer_line(song.singer()), 16.0 * scale, pal().text),
    );
    ui.add_space(12.0 * scale);
    let percent = song.progress_pct.unwrap_or(0);
    ui.add(
        egui::ProgressBar::new(f32::from(percent) / 100.0)
            .fill(pal().accent)
            .desired_width(320.0 * scale)
            .desired_height(6.0 * scale),
    );
    let status = match song.progress_pct {
        Some(percent) => format!("{} {percent}%", preparing_label(song.mode)),
        None => "กำลังเตรียมเพลง...".to_string(),
    };
    ui.label(text(status, 13.0 * scale, pal().muted));
}

fn option_card(ui: &mut Ui, size: Vec2, contents: impl FnOnce(&mut Ui)) {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    // `Frame::paint` takes the content rectangle and adds its margin outside.
    let frame = card_frame();
    let content = rect - frame.total_margin();
    ui.painter().add(frame.paint(content));
    let builder = UiBuilder::new()
        .max_rect(content)
        .layout(Layout::top_down(Align::Center));
    // The space is already allocated, so the child must not move the cursor.
    let mut child = ui.new_child(builder);
    child.spacing_mut().item_spacing.y = 6.0;
    contents(&mut child);
}

fn add_here(ui: &mut Ui, requests: &mut Requests) {
    ui.add_space(44.0);
    ui.label(text(icons::MAGNIFYING_GLASS, 36.0, pal().accent));
    ui.add_space(6.0);
    ui.label(heading("เพิ่มจากเครื่องนี้", 16.0));
    ui.label(text(
        "ค้นหา YouTube วางลิงก์ หรือเลือกเพลง MIDI",
        13.0,
        pal().muted,
    ));
    ui.add_space(12.0);
    let label = format!("{}  เพิ่มเพลง", icons::PLUS);
    if ui.add(primary_btn(label, 14.0, [160.0, 40.0])).clicked() {
        requests.open_add = true;
    }
}

/// Setup problems, shown once the background dependency check has completed.
fn notices(ui: &mut Ui, view: &View) {
    if !view.server.deps.checked {
        return;
    }
    let missing = missing_dependencies(&view.server);
    if !missing.is_empty() {
        ui.add_space(8.0);
        notice_card(ui, card_frame(), |ui| {
            for message in missing {
                wrapped(ui, warning(message, 12.5).color(pal().muted));
            }
        });
    }
    install_card(ui, view.shared, &view.server.install);
    if view.engine.null_output {
        ui.add_space(8.0);
        let message = "ไม่มีอุปกรณ์เสียงออกที่ใช้ได้ — คิวเล่นต่อแบบไม่มีเสียง และเสียงจะกลับมาเองเมื่อมีอุปกรณ์";
        ui.label(text(message, 12.0, pal().muted));
    }
    if let Some(error) = &view.engine.device_error {
        ui.add_space(8.0);
        let error = truncate_chars(error, 140);
        wrapped(ui, warning(&format!("อุปกรณ์เสียงมีปัญหา: {error}"), 12.0));
    }
}

/// Left-aligned card as wide as the two option cards above it.
fn notice_card(ui: &mut Ui, frame: Frame, contents: impl FnOnce(&mut Ui)) {
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.with_layout(Layout::top_down(Align::Min), contents);
    });
}

fn missing_dependencies(server: &ServerDto) -> Vec<&'static str> {
    let deps = &server.deps;
    let tunnel_disabled = server.tunnel_status.contains("ปิด");
    [
        (
            !deps.separation,
            "ยังไม่มีตัวตัดเสียงร้อง — เพลงจะเล่นโดยมีเสียงร้องต้นฉบับจนกว่าจะติดตั้งเสร็จ",
        ),
        (
            !deps.cloudflared && !tunnel_disabled,
            "ไม่พบ cloudflared — เปิด Cloudflare Quick Tunnel ไม่ได้ (ใช้ LAN แทนได้)",
        ),
    ]
    .into_iter()
    .filter_map(|(missing, message)| missing.then_some(message))
    .collect()
}

/// Automatic installation: progress while running, retry after a failure.
fn install_card(ui: &mut Ui, shared: &Arc<Shared>, install: &InstallDto) {
    match install.status {
        InstallStatus::Idle | InstallStatus::Success => {}
        InstallStatus::Installing => {
            ui.add_space(10.0);
            notice_card(ui, card_frame(), |ui| {
                spinner_line(ui, &install.message);
                ui.add_space(6.0);
                ui.add(
                    egui::ProgressBar::new(install.progress as f32 / 100.0)
                        .fill(pal().accent)
                        .desired_width(ui.available_width())
                        .desired_height(6.0),
                );
                ui.add_space(6.0);
                if ui.add(small_btn("ยกเลิกการติดตั้ง")).clicked() {
                    shared.cancel_install();
                }
            });
        }
        InstallStatus::Failed => {
            ui.add_space(10.0);
            let frame = card_frame().stroke(Stroke::new(1.0, alpha(pal().red, 70)));
            notice_card(ui, frame, |ui| {
                wrapped(ui, warning(&install.message, 12.5));
                if let Some(error) = &install.error {
                    ui.add_space(4.0);
                    wrapped(ui, text(error, 12.0, pal().muted));
                }
                ui.add_space(6.0);
                let retry = primary_btn("ลองติดตั้งอีกครั้ง", 12.5, [0.0, 30.0]);
                if ui.add(retry).clicked() {
                    let _ = shared.start_install();
                }
            });
        }
    }
}
