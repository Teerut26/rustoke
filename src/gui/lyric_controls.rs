//! Controls for the look of the lyrics: ready-made styles, a sample, and
//! everything that can be changed in them.

use std::ops::RangeInclusive;

use eframe::egui::{Context, Id, Sense, Slider, Stroke, Ui, Vec2, text::LayoutJob};

use super::sound_controls::take_settled;
use super::theme::*;
use super::widgets::*;
use super::{View, sound_controls::WIDTH};
use crate::lyric_style::{
    BLUR_RANGE, GLOW_RANGE, LyricColor, LyricLayout, LyricLook, LyricPreset, LyricStyle,
    MOTION_RANGE, SIZE_RANGE, SPACING_RANGE, TRANSLATION_SIZE_RANGE, UNSUNG_RANGE,
};

/// Each size of a letter takes room in the font texture, so sliders move in steps.
const STEP: u16 = 5;
const LABEL_WIDTH: f32 = 116.0;
const VALUE_WIDTH: f32 = 42.0;
const SWATCH: f32 = 24.0;
const SAMPLE_SIZE: f32 = 22.0;

pub fn show(ui: &mut Ui, view: &View) {
    let current = view.shared.lyric_look();
    let mut style = current.style;
    ui.push_id("lyric_style", |ui| controls(ui, &mut style, current));
    if style != current.style {
        view.shared.set_lyric_style(style);
        ui.data_mut(|data| data.insert_temp(unsaved_id(), true));
    }
    save_when_settled(ui.ctx(), view);
}

/// Slider for the size of the translation.
pub fn translation_size(ui: &mut Ui, view: &View) {
    let current = view.shared.translation_size();
    let mut size = current;
    percent(ui, true, "ขนาดคำแปล", &mut size, TRANSLATION_SIZE_RANGE);
    if size != current {
        view.shared.set_translation_size(size);
        ui.data_mut(|data| data.insert_temp(unsaved_size_id(), true));
    }
    save_when_settled(ui.ctx(), view);
}

/// Write a changed look to the settings file once the mouse is released, not on
/// every frame of a drag. The player bar calls this too, because the panel may
/// be closed in the middle of a drag.
pub fn save_when_settled(ctx: &Context, view: &View) {
    if take_settled(ctx, unsaved_id())
        && let Err(error) = view.shared.save_lyric_style()
    {
        eprintln!("[settings] {error}");
    }
    if take_settled(ctx, unsaved_size_id())
        && let Err(error) = view.shared.save_translation_size()
    {
        eprintln!("[settings] {error}");
    }
}

fn unsaved_size_id() -> Id {
    Id::unique("translation_size_unsaved")
}

fn unsaved_id() -> Id {
    Id::unique("lyric_style_unsaved")
}

fn controls(ui: &mut Ui, style: &mut LyricStyle, shown: LyricLook) {
    let current = style.preset();
    ui.horizontal_wrapped(|ui| {
        for preset in LyricPreset::ALL {
            let selected = current == Some(preset);
            if ui.selectable_label(selected, preset.label()).clicked() {
                *style = preset.style();
            }
        }
        if current.is_none() {
            ui.label(text("ปรับเอง", 12.5, pal().accent));
        }
    });
    ui.add_space(4.0);
    sample(ui, shown);
    ui.add_space(6.0);

    ui.label(text("การแสดง", 12.5, pal().muted));
    ui.horizontal(|ui| {
        for layout in LyricLayout::ALL {
            ui.selectable_value(&mut style.layout, layout, layout.label());
        }
    });
    ui.add_space(4.0);
    swatches(ui, "สีคำที่ร้องแล้ว", &mut style.sung);
    swatches(ui, "สีคำที่ยังไม่ร้อง", &mut style.unsung);
    ui.add_space(4.0);

    let scrolls = style.layout == LyricLayout::Scroll;
    percent(
        ui,
        true,
        "ความชัดคำที่ยังไม่ร้อง",
        &mut style.unsung_strength,
        UNSUNG_RANGE,
    );
    percent(ui, true, "ขนาดตัวอักษร", &mut style.size, SIZE_RANGE);
    percent(ui, true, "ระยะบรรทัด", &mut style.spacing, SPACING_RANGE);
    percent(ui, true, "แสงเรือง", &mut style.glow, GLOW_RANGE);
    percent(ui, true, "การเด้งของตัวอักษร", &mut style.motion, MOTION_RANGE);
    // Two lines are both in focus.
    percent(ui, scrolls, "เบลอบรรทัดอื่น", &mut style.blur, BLUR_RANGE);
}

/// A line sung halfway, in the colours and font of the stage.
fn sample(ui: &mut Ui, look: LyricLook) {
    let font = lyric_bold(SAMPLE_SIZE, look.font);
    let strength = f32::from(look.style.unsung_strength) / 100.0;
    let unsung = lyric_color(look.style.unsung).gamma_multiply(strength);
    let mut job = LayoutJob::default();
    for (words, color) in [
        ("ร้องไปแล้ว ", lyric_color(look.style.sung)),
        ("ยังไม่ร้อง", unsung),
    ] {
        let format = eframe::egui::TextFormat::simple(font.clone(), color);
        job.append(words, 0.0, format);
    }
    ui.label(job);
}

fn swatches(ui: &mut Ui, label: &str, chosen: &mut LyricColor) {
    ui.label(text(label, 12.5, pal().muted));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        for color in LyricColor::ALL {
            let (rect, response) = ui.allocate_exact_size(Vec2::splat(SWATCH), Sense::click());
            let radius = SWATCH / 2.0;
            let painter = ui.painter();
            painter.circle_filled(rect.center(), radius - 4.0, lyric_color(color));
            if *chosen == color {
                let ring = Stroke::new(2.0, pal().text);
                painter.circle_stroke(rect.center(), radius - 1.0, ring);
            } else if response.hovered() {
                let ring = Stroke::new(1.0, pal().muted);
                painter.circle_stroke(rect.center(), radius - 1.0, ring);
            }
            if response.on_hover_text(color.label()).clicked() {
                *chosen = color;
            }
        }
    });
}

fn percent(ui: &mut Ui, enabled: bool, label: &str, value: &mut u16, range: RangeInclusive<u16>) {
    ui.horizontal(|ui| {
        fixed_label(ui, LABEL_WIDTH, text(label, 12.0, pal().muted));
        let gaps = ui.spacing().item_spacing.x * 2.0;
        let room = ui.available_width().min(WIDTH - LABEL_WIDTH);
        ui.spacing_mut().slider_width = (room - VALUE_WIDTH - gaps).max(60.0);
        // Rounded like the slider does, which would otherwise report a change by itself.
        let mut moved = (*value + STEP / 2) / STEP * STEP;
        let slider = Slider::new(&mut moved, range).step_by(STEP.into());
        if level_slider(ui, enabled, slider) {
            *value = moved;
        }
        let color = if enabled { pal().text } else { pal().dim };
        ui.label(text(format!("{value}%"), 12.0, color));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn showing_the_controls_changes_nothing() {
        let ctx = Context::default();
        setup(&ctx);
        for preset in LyricPreset::ALL {
            let look = LyricLook {
                style: preset.style(),
                ..LyricLook::default()
            };
            let mut style = look.style;
            for _ in 0..3 {
                let mut out = ctx.run_ui(Default::default(), |ui| controls(ui, &mut style, look));
                out.textures_delta.clear();
            }
            assert_eq!(style, look.style);
        }
    }
}
