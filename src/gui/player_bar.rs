//! Bottom bar: seek bar, transport buttons and sound controls.
//!
//! Three columns of two rows each. The side columns have the same width, so
//! the transport buttons sit exactly in the middle of the window.

use eframe::egui::{Align, Layout, Rect, Sense, Slider, Ui, UiBuilder, Vec2, pos2};
use egui_phosphor::regular as icons;

use super::View;
use super::theme::*;
use super::widgets::*;
use crate::model::MAX_KEY;

const ROW_HEIGHT: f32 = 32.0;
const ROW_GAP: f32 = 8.0;
const SIDE_WIDTH: f32 = 290.0;
const LABEL_WIDTH: f32 = 62.0;
const VALUE_WIDTH: f32 = 42.0;
const SOUND_BTN: [f32; 2] = [116.0, 28.0];
const SKIP_BTN: f32 = 38.0;
const PLAY_BTN: f32 = 44.0;

const SPEED_STEP: f32 = 0.05;

pub fn show(ui: &mut Ui, view: &View) {
    ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
    // Buttons must not outgrow the sizes the columns are computed from.
    ui.spacing_mut().button_padding = Vec2::splat(4.0);
    let enabled = view.engine.has_track && view.songs.current.is_some();
    seek_bar(ui, view, enabled);
    ui.add_space(6.0);

    let size = Vec2::new(ui.available_width(), PLAY_BTN + ROW_GAP + SOUND_BTN[1]);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let side = Vec2::new(SIDE_WIDTH, ROW_HEIGHT * 2.0 + ROW_GAP);
    let top = rect.center().y - side.y / 2.0;
    let left = Rect::from_min_size(pos2(rect.left(), top), side);
    let right = Rect::from_min_size(pos2(rect.right() - side.x, top), side);
    let middle = Rect::from_x_y_ranges(left.right()..=right.left(), rect.y_range());

    column(ui, left, |ui| tempo_controls(ui, view, enabled));
    column(ui, middle, |ui| transport(ui, view, enabled));
    column(ui, right, |ui| volume_controls(ui, view, enabled));
}

fn column(ui: &mut Ui, rect: Rect, contents: impl FnOnce(&mut Ui)) {
    let builder = UiBuilder::new()
        .max_rect(rect)
        .layout(Layout::top_down(Align::Min));
    contents(&mut ui.new_child(builder));
}

fn seek_bar(ui: &mut Ui, view: &View, enabled: bool) {
    let engine = &view.engine;
    let duration = engine.duration_secs.max(0.01);
    let mut position = engine.position_secs.clamp(0.0, duration);
    ui.horizontal(|ui| {
        fixed_label(ui, VALUE_WIDTH, text(fmt_time(position), 12.0, pal().muted));
        right_aligned(ui, |ui| {
            let total = text(fmt_time(engine.duration_secs), 12.0, pal().muted);
            ui.allocate_ui_with_layout(
                Vec2::new(VALUE_WIDTH, ui.available_height()),
                Layout::right_to_left(Align::Center),
                |ui| {
                    ui.set_min_width(VALUE_WIDTH);
                    ui.label(total);
                },
            );
            ui.spacing_mut().slider_width = ui.available_width();
            let slider = Slider::new(&mut position, 0.0..=duration);
            if level_slider(ui, enabled, slider) {
                view.shared.engine.seek(position);
            }
        });
    });
}

fn transport(ui: &mut Ui, view: &View, enabled: bool) {
    let player = &view.shared.engine;
    let gap = ui.spacing().item_spacing.x;
    let icon = |icon| icon_btn(icon, 18.0, pal().text, [SKIP_BTN, SKIP_BTN]);
    let width = PLAY_BTN + (SKIP_BTN + gap) * 2.0;
    centered_row(ui, Vec2::new(width, PLAY_BTN), |ui| {
        if ui
            .add_enabled(enabled, icon(icons::ARROW_COUNTER_CLOCKWISE))
            .on_hover_text("เริ่มใหม่")
            .clicked()
        {
            player.seek(0.0);
            player.play();
        }
        let (symbol, hint) = if view.engine.playing {
            (icons::PAUSE, "หยุดชั่วคราว (Space)")
        } else {
            (icons::PLAY, "เล่น (Space)")
        };
        let play = primary_btn(symbol, 20.0, [PLAY_BTN, PLAY_BTN]).corner_radius(PLAY_BTN / 2.0);
        if ui.add_enabled(enabled, play).on_hover_text(hint).clicked() {
            player.toggle_play();
        }
        // Also available before the track is loaded, to skip a stuck song, and
        // while a score is shown, to go on without waiting.
        let can_skip = view.songs.current.is_some() || view.songs.score.is_some();
        if ui
            .add_enabled(can_skip, icon(icons::SKIP_FORWARD))
            .on_hover_text("ข้ามไปเพลงถัดไปในคิว")
            .clicked()
        {
            view.shared.skip_current();
        }
    });
    ui.add_space(ROW_GAP);

    if !cuts_vocals(view) {
        ui.vertical_centered(|ui| ui.label(text("เสียงต้นฉบับจากวิดีโอ", 12.0, pal().muted)));
        return;
    }
    let karaoke = view.engine.vocal_gain < 0.01;
    // The singer is still heard until this part is separated.
    let error = view.server.separation_error.as_deref();
    let (karaoke_label, karaoke_hint) = match (karaoke && view.engine.vocal_pending, error) {
        (false, _) => ("คาราโอเกะ", "ตัดเสียงร้องออก"),
        (true, None) => ("กำลังตัดเสียง…", "เสียงร้องจะหายไปเมื่อแยกช่วงนี้เสร็จ"),
        (true, Some(error)) => ("ตัดเสียงไม่ได้", error),
    };
    let width = SOUND_BTN[0] * 2.0 + gap;
    centered_row(ui, Vec2::new(width, SOUND_BTN[1]), |ui| {
        for (label, hint, selected, gain) in [
            (karaoke_label, karaoke_hint, karaoke, 0.0),
            ("เสียงต้นฉบับ", "เปิดเสียงร้องต้นฉบับ", !karaoke, 1.0),
        ] {
            let (label, hint) = if selected && view.engine.buffering {
                ("กำลังโหลด…", "เล่นต่อเมื่อดาวน์โหลดช่วงนี้แล้ว")
            } else {
                (label, hint)
            };
            let button = choice_btn(label, selected && enabled).min_size(SOUND_BTN.into());
            if ui
                .add_enabled(enabled, button)
                .on_hover_text(hint)
                .clicked()
            {
                player.set_vocal_gain(gain);
            }
        }
    });
}

/// False only for videos that play their original sound.
fn cuts_vocals(view: &View) -> bool {
    let current = view.songs.current.as_ref();
    current.is_none_or(|song| song.mode.cuts_vocals())
}

fn tempo_controls(ui: &mut Ui, view: &View, enabled: bool) {
    let player = &view.shared.engine;
    let pitch = view.engine.pitch_semitones.round() as i32;
    let set_pitch = |semitones: i32| player.set_pitch(semitones.clamp(-MAX_KEY, MAX_KEY) as f32);
    match stepper(ui, enabled, "คีย์", format!("{pitch:+}"), pitch != 0) {
        Some(Step::Down) => set_pitch(pitch - 1),
        Some(Step::Up) => set_pitch(pitch + 1),
        Some(Step::Reset) => set_pitch(0),
        None => {}
    }
    ui.add_space(ROW_GAP);
    let speed = (view.engine.speed * 100.0).round() / 100.0;
    let changed = (speed - 1.0).abs() > 0.001;
    match stepper(ui, enabled, "ความเร็ว", format!("{speed:.2}x"), changed) {
        Some(Step::Down) => player.set_speed(speed - SPEED_STEP),
        Some(Step::Up) => player.set_speed(speed + SPEED_STEP),
        Some(Step::Reset) => player.set_speed(1.0),
        None => {}
    }
}

fn volume_controls(ui: &mut Ui, view: &View, enabled: bool) {
    let player = &view.shared.engine;
    let vocals = enabled && cuts_vocals(view);
    if let Some(gain) = gain_slider(ui, vocals, "เสียงร้อง", view.engine.vocal_gain)
    {
        player.set_vocal_gain(gain);
    }
    ui.add_space(ROW_GAP);
    if let Some(volume) = gain_slider(ui, true, "เสียงรวม", view.engine.volume) {
        player.set_volume(volume);
    }
}

enum Step {
    Down,
    Up,
    Reset,
}

/// `label  −  value  +  [reset]`
fn stepper(ui: &mut Ui, enabled: bool, label: &str, value: String, changed: bool) -> Option<Step> {
    control_row(ui, |ui| {
        let mut step = None;
        fixed_label(ui, LABEL_WIDTH, text(label, 12.5, pal().muted));
        if ui.add_enabled(enabled, small_btn(icons::MINUS)).clicked() {
            step = Some(Step::Down);
        }
        let color = match (enabled, changed) {
            (false, _) => pal().dim,
            (true, true) => pal().accent,
            (true, false) => pal().text,
        };
        centered_label(ui, VALUE_WIDTH, heading(value, 13.0).color(color));
        if ui.add_enabled(enabled, small_btn(icons::PLUS)).clicked() {
            step = Some(Step::Up);
        }
        if changed {
            let reset = icon_btn(icons::ARROW_U_UP_LEFT, 14.0, pal().muted, [28.0, 28.0]);
            let reset = ui.add_enabled(enabled, reset);
            if reset.on_hover_text("คืนค่าเดิม").clicked() {
                step = Some(Step::Reset);
            }
        }
        step
    })
}

/// Percentage slider for a 0–1 gain. Returns the new gain when moved.
fn gain_slider(ui: &mut Ui, enabled: bool, label: &str, gain: f32) -> Option<f32> {
    control_row(ui, |ui| {
        fixed_label(ui, LABEL_WIDTH, text(label, 12.5, pal().muted));
        let mut percent = (gain * 100.0).clamp(0.0, 100.0);
        let gap = ui.spacing().item_spacing.x;
        ui.spacing_mut().slider_width = ui.available_width() - VALUE_WIDTH - gap;
        let moved = level_slider(ui, enabled, Slider::new(&mut percent, 0.0..=100.0));
        let color = if enabled { pal().text } else { pal().dim };
        right_aligned(ui, |ui| {
            ui.label(text(format!("{percent:.0}%"), 12.0, color))
        });
        moved.then_some(percent / 100.0)
    })
}

fn control_row<R>(ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> R {
    let size = Vec2::new(ui.available_width(), ROW_HEIGHT);
    let layout = Layout::left_to_right(Align::Center);
    ui.allocate_ui_with_layout(size, layout, |ui| {
        ui.set_min_height(ROW_HEIGHT);
        contents(ui)
    })
    .inner
}
