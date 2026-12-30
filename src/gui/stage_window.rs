//! Separate window for the singers: the song and its lyrics or video, without
//! any controls. Fills the second screen when there is one.

use eframe::egui::{
    self, CentralPanel, Frame, Key, Margin, PointerButton, Pos2, Ui, Vec2, ViewportBuilder,
    ViewportCommand, ViewportId,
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

const SIZE: [f32; 2] = [960.0, 600.0];
const MIN_SIZE: [f32; 2] = [480.0, 360.0];
/// From the corner of the screen to the window once it leaves fullscreen, in points.
const WINDOWED_OFFSET: f32 = 60.0;

pub struct StageWindow {
    /// Where to open in fullscreen. None opens an ordinary window.
    screen: Option<Screen>,
}

struct Screen {
    /// Among the monitors as winit lists them.
    index: usize,
    /// Its corner on the desktop, in pixels.
    corner: Pos2,
}

impl StageWindow {
    /// Pick a screen that the main window is not on.
    pub fn open(frame: &eframe::Frame) -> Self {
        let screen = frame.winit_window().and_then(|window| {
            let main = window.current_monitor()?;
            let (index, monitor) = window
                .available_monitors()
                .enumerate()
                .find(|(_, monitor)| *monitor != main)?;
            let corner = monitor.position();
            Some(Screen {
                index,
                corner: Pos2::new(corner.x as f32, corner.y as f32),
            })
        });
        Self { screen }
    }

    /// Show the window for this frame. Returns false once the user closes it.
    pub fn show(
        &self,
        ctx: &egui::Context,
        view: &View,
        picture: &VideoPicture,
        qr: &mut QrPanel,
        reactions: &[Reaction],
        opacity: f32,
    ) -> bool {
        let id = ViewportId::from_hash_of("stage_window");
        ctx.show_viewport_immediate(id, self.builder(ctx, id), |ui, _class| {
            handle_fullscreen(ui);
            CentralPanel::default()
                .frame(
                    Frame::new()
                        .fill(pal().bg)
                        .inner_margin(Margin::symmetric(32, 24)),
                )
                .show(ui, |ui| {
                    ui.set_opacity(opacity);
                    // Keeps layout memory apart from the same widgets in the main window.
                    ui.push_id("stage_window", |ui| match view.page() {
                        Page::Score(card) => score::show(ui, view, card, false),
                        Page::Song(song) => stage::show_display(ui, view, song, picture, qr),
                        Page::Next(song) => centered_block(ui, "stage_next", 900.0, |ui| {
                            next_song(ui, song, 1.7);
                        }),
                        Page::Idle => idle(ui, view, qr),
                    });
                });
            cheers::paint(ui.ctx(), ui.ctx().content_rect(), reactions);
            !ui.input(|i| i.viewport().close_requested())
        })
    }

    fn builder(&self, ctx: &egui::Context, id: ViewportId) -> ViewportBuilder {
        let builder = ViewportBuilder::default()
            .with_title("Rustoke — จอคาราโอเกะ")
            .with_app_id("rustoke");
        let Some(screen) = &self.screen else {
            return builder.with_inner_size(SIZE).with_min_inner_size(MIN_SIZE);
        };
        let builder = builder.with_monitor(screen.index);
        // Sizes are applied after fullscreen, and on Windows they would shrink the
        // window again. They wait until the user leaves fullscreen; egui applies each
        // only once, so the window can be moved and resized after that.
        let windowed_scale = ctx.input(|i| {
            let info = i.raw.viewports.get(&id)?;
            (info.fullscreen == Some(false)).then_some(info.native_pixels_per_point?)
        });
        let Some(scale) = windowed_scale else {
            return builder;
        };
        let builder = builder.with_inner_size(SIZE).with_min_inner_size(MIN_SIZE);
        if cfg!(target_os = "macos") {
            // Already leaves fullscreen on the same screen.
            return builder;
        }
        // Elsewhere it goes back to where it was created, on the main screen.
        let corner = screen.corner / (scale * ctx.zoom_factor());
        builder.with_position(corner + Vec2::splat(WINDOWED_OFFSET))
    }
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
