//! Main area while nothing is playing: welcome text, setup progress and warnings.

use eframe::egui::{self, Stroke, Ui};
use egui_phosphor::regular as icons;

use super::theme::*;
use super::widgets::*;
use super::{Requests, View};
use crate::config;
use crate::installer::{InstallDto, InstallStatus};
use crate::model::SongStatus;
use crate::state::{GuiQueueItem, ServerDto, Shared};
use crate::util::truncate_chars;
use std::sync::Arc;

const CARD_WIDTH: f32 = 520.0;

pub fn show(ui: &mut Ui, view: &View, requests: &mut Requests) {
    ui.add_space(84.0);
    ui.label(text(icons::CIRCLE, 9.0, ACCENT));
    ui.add_space(10.0);
    ui.label(heading("พร้อมร้องเพลง", 30.0));
    ui.add_space(8.0);
    ui.label(text(
        "ค้นหา YouTube ในโปรแกรม หรือสแกน QR Code เพื่อเพิ่มเพลงจากมือถือ",
        13.5,
        MUTED,
    ));
    ui.add_space(20.0);
    let label = format!("{} เพิ่มเพลงในโปรแกรม", icons::PLUS);
    if ui.add(primary_btn(label, 14.0, [210.0, 42.0])).clicked() {
        requests.open_add = true;
    }
    if !view.songs.queue.is_empty() {
        queue_summary(ui, &view.songs.queue);
    }

    // Shown once the background dependency check has completed.
    if view.server.deps.checked {
        let missing = missing_dependencies(&view.server);
        if !missing.is_empty() {
            ui.add_space(18.0);
            card_frame().show(ui, |ui| {
                ui.set_max_width(CARD_WIDTH);
                for message in missing {
                    wrapped(ui, warning(message, 12.0).color(MUTED));
                }
            });
        }
        install_card(ui, view.shared, &view.server.install);
        if view.engine.null_output {
            ui.add_space(8.0);
            ui.label(text(
                "โหมดทดสอบเสียง (ไม่พบอุปกรณ์เสียงออก) — คิวจะเล่นต่อแบบไม่มีเสียง",
                11.0,
                DIM,
            ));
        }
        if let Some(error) = &view.engine.device_error {
            ui.add_space(8.0);
            let error = truncate_chars(error, 140);
            ui.label(warning(&format!("อุปกรณ์เสียงมีปัญหา: {error}"), 11.0));
        }
    }
}

fn queue_summary(ui: &mut Ui, queue: &[GuiQueueItem]) {
    let ready = queue.iter().filter(|s| s.status.is_ready()).count();
    let working = queue
        .iter()
        .filter(|s| !s.status.is_ready() && s.status != SongStatus::Queued)
        .count();
    ui.add_space(16.0);
    ui.label(text(
        format!(
            "ในคิว {} เพลง · พร้อมเล่น {ready} · กำลังเตรียม {working}",
            queue.len()
        ),
        11.5,
        DIM,
    ));
    if working > 0 {
        ui.add_space(8.0);
        spinner_line(ui, "กำลังเตรียมเสียงร้อง เพลงแรกจะเริ่มอัตโนมัติเมื่อพร้อม");
    }
}

fn missing_dependencies(server: &ServerDto) -> Vec<&'static str> {
    let deps = &server.deps;
    let uses_sherpa = config::sherpa_model(&server.separation_model).is_some();
    let tunnel_disabled = server.tunnel_status.contains("ปิด");
    [
        (
            !deps.ffmpeg,
            "ไม่พบ ffmpeg — ดาวน์โหลด/แปลงเสียงจะไม่ทำงาน (ติดตั้ง ffmpeg)",
        ),
        (
            uses_sherpa && !deps.sherpa,
            "ไม่พบ Sherpa-ONNX — แยกเสียงร้อง/ดนตรีด้วย Spleeter/UVR ไม่ได้",
        ),
        (
            !uses_sherpa && !deps.demucs,
            "ไม่พบ Demucs — แยกเสียงร้อง/ดนตรีไม่ได้ (ติดตั้ง demucs)",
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
            card_frame().show(ui, |ui| {
                ui.set_max_width(CARD_WIDTH);
                spinner_line(ui, &install.message);
                ui.add_space(6.0);
                ui.add(
                    egui::ProgressBar::new(install.progress as f32 / 100.0)
                        .fill(ACCENT)
                        .desired_width(CARD_WIDTH - 40.0),
                );
                if let Some(detail) = &install.detail {
                    ui.add_space(4.0);
                    truncated(ui, text(detail, 10.5, MUTED));
                }
                ui.add_space(6.0);
                if ui.add(small_btn("ยกเลิกการติดตั้ง")).clicked() {
                    shared.cancel_install();
                }
            });
        }
        InstallStatus::Failed => {
            ui.add_space(10.0);
            let frame = card_frame().stroke(Stroke::new(1.0, alpha(RED, 70)));
            frame.show(ui, |ui| {
                ui.set_max_width(CARD_WIDTH);
                wrapped(ui, warning(&install.message, 12.0));
                if let Some(error) = &install.error {
                    ui.add_space(4.0);
                    wrapped(ui, text(error, 11.0, MUTED));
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
