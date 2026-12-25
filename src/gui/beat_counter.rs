//! The beat counter in the bottom left corner of the stage: the tempo, and a row
//! of joined boxes, one for each beat of the bar.

use std::time::Duration;

use eframe::egui::{
    Align2, Color32, CornerRadius, CursorIcon, FontId, Rect, Sense, Stroke, StrokeKind, Ui, Vec2,
    pos2, vec2,
};

use super::View;
use super::theme::*;
use crate::beat::Now;
use crate::model::Song;

/// Boxes shown before the beats are known.
const USUAL_BAR: usize = 4;

/// Paint the counter over `area`. When `fix`, clicking a box makes its beat the
/// first of the bar.
pub fn show(ui: &mut Ui, area: Rect, view: &View, song: &Song, fix: bool) {
    if !view.shared.beat_counter() || song.beats.failed() {
        return;
    }
    let secs = view.engine.position_secs;
    let now = song.beats.now(secs);
    let speed = f64::from(view.engine.speed);
    if let Some(place) = paint(ui, area, now, speed, fix) {
        song.beats.set_first(secs, place);
    }
}

/// Time until the next box lights up.
pub fn until_next(view: &View, song: &Song) -> Option<Duration> {
    if !view.shared.beat_counter() {
        return None;
    }
    let secs = view.engine.position_secs;
    let left = song.beats.now(secs).next_secs? - secs;
    let speed = f64::from(view.engine.speed.max(0.1));
    Some(Duration::from_secs_f64(left.max(0.0) / speed))
}

/// Returns the box that was clicked.
pub fn paint(ui: &mut Ui, area: Rect, now: Now, speed: f64, fix: bool) -> Option<usize> {
    let side = (area.height() * 0.055).clamp(22.0, 64.0);
    let count = if now.bar > 0 { now.bar } else { USUAL_BAR };
    let pad = side * 0.4;
    let number = side * 1.0;
    let row = vec2(side * count as f32, side);
    let size = row + vec2(pad * 2.0, pad * 2.0 + number * 1.25);
    let panel = Rect::from_min_size(area.left_bottom() - vec2(0.0, size.y), size);
    let painter = ui.painter().clone();
    // Keeps it readable over lyrics and video.
    painter.rect_filled(panel, CornerRadius::same(10), alpha(pal().bg, 205));

    let left = panel.min + Vec2::splat(pad);
    let (label, color) = match now.bpm {
        Some(bpm) => (format!("{:.0}", bpm * speed), pal().text),
        None => ("–".to_string(), pal().dim),
    };
    let middle = left.y + number * 0.45;
    let font = bold(number);
    let label = painter.text(
        pos2(left.x, middle),
        Align2::LEFT_CENTER,
        label,
        font,
        color,
    );
    painter.text(
        pos2(label.right() + side * 0.25, middle),
        Align2::LEFT_CENTER,
        "BPM",
        FontId::proportional(number * 0.55),
        pal().muted,
    );

    let row = Rect::from_min_size(pos2(left.x, panel.bottom() - pad - side), row);
    let line = Stroke::new(
        (side * 0.06).max(1.5),
        alpha(pal().text, if now.bar > 0 { 150 } else { 50 }),
    );
    let mut clicked = None;
    for place in 0..count {
        let min = row.min + vec2(side * place as f32, 0.0);
        let square = Rect::from_min_size(min, Vec2::splat(side));
        let fill = match now.place {
            Some(lit) if lit == place && place == 0 => pal().accent,
            Some(lit) if lit == place => pal().text,
            _ => Color32::TRANSPARENT,
        };
        painter.rect(square, 0.0, fill, line, StrokeKind::Middle);
        if fix && now.place.is_some() {
            let id = ui.scope_id().with(("beat", place));
            let hint = "คลิกกล่องที่ควรเป็นจังหวะที่ 1";
            let response = ui.interact(square, id, Sense::click()).on_hover_text(hint);
            if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                clicked = Some(place);
            }
        }
    }
    clicked
}
