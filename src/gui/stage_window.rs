//! Separate window for the singers: the song and its lyrics or video, without
//! any controls. Meant to be dragged to a second screen. Dark in every theme.

use eframe::egui::{
    self, CentralPanel, Frame, Key, Margin, PointerButton, Ui, ViewportBuilder, ViewportCommand,
    ViewportId,
};

use super::cheers;
use super::idle::next_song;
use super::qr_panel::QrPanel;
use super::score;
use super::stage::{self, VideoPicture};
use super::theme::*;
use super::widgets::*;
use super::{Page, View};
use crate::state::Reaction;

const IDLE_QR_SIZE: f32 = 260.0;

/// Show the window for this frame. Returns false once the user closes it.
pub fn show(
    ctx: &egui::Context,
    view: &View,
    picture: &VideoPicture,
    qr: &mut QrPanel,
    reactions: &[Reaction],
    opacity: f32,
) -> bool {
    let builder = ViewportBuilder::default()
        .with_title("Rustoke — จอคาราโอเกะ")
        .with_app_id("rustoke")
        .with_inner_size([960.0, 600.0])
        .with_min_inner_size([480.0, 360.0]);
    let id = ViewportId::from_hash_of("stage_window");
    ctx.show_viewport_immediate(id, builder, |ui, _class| {
        handle_fullscreen(ui);
        CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(DARK.bg)
                    .inner_margin(Margin::symmetric(32, 24)),
            )
            .show(ui, |ui| {
                ui.set_opacity(opacity);
                // Keeps layout memory apart from the same widgets in the main window.
                ui.push_id("stage_window", |ui| {
                    dark(ui, |ui| match view.page() {
                        Page::Score(card) => score::show(ui, view, card, false),
                        Page::Song(song) => stage::show_display(ui, view, song, picture, qr),
                        Page::Next(song) => centered_block(ui, "stage_next", 900.0, |ui| {
                            next_song(ui, song, 1.7);
                        }),
                        Page::Idle => idle(ui, view, qr),
                    })
                });
            });
        with_palette(&DARK, || {
            cheers::paint(ui.ctx(), ui.ctx().content_rect(), reactions);
        });
        !ui.input(|i| i.viewport().close_requested())
    })
}

/// F11 or double-click toggles fullscreen on the window's own screen; Esc leaves it.
fn handle_fullscreen(ui: &Ui) {
    let (fullscreen, toggle, leave) = ui.input(|i| {
        (
            i.viewport().fullscreen.unwrap_or(false),
            i.key_pressed(Key::F11) || i.pointer.button_double_clicked(PointerButton::Primary),
            i.key_pressed(Key::Escape),
        )
    });
    if toggle || (leave && fullscreen) {
        ui.ctx()
            .send_viewport_cmd(ViewportCommand::Fullscreen(!fullscreen));
    }
}

fn idle(ui: &mut Ui, view: &View, qr: &mut QrPanel) {
    centered_block(ui, "stage_idle", 680.0, |ui| {
        ui.spacing_mut().item_spacing.y = 12.0;
        ui.label(heading("พร้อมร้องเพลง", 44.0));
        ui.label(text("สแกน QR เพื่อเพิ่มเพลงจากมือถือ", 20.0, pal().muted));
        ui.add_space(12.0);
        qr.show_code(ui, &view.server, IDLE_QR_SIZE);
    });
}
