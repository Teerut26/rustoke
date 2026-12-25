//! The note in the top right corner of the stage that tells the singer whether the
//! microphone hears them, early enough to do something about it.

use eframe::egui::{CornerRadius, FontId, Rect, Ui, vec2};
use egui_phosphor::regular as icons;

use super::View;
use super::theme::*;
use crate::score::Singing;

pub fn show(ui: &Ui, area: Rect, view: &View) {
    if let Some(singing) = view.shared.singing() {
        paint(ui, area, singing);
    }
}

fn paint(ui: &Ui, area: Rect, singing: Singing) -> Rect {
    let (icon, what, color) = match singing {
        Singing::Heard => (icons::MICROPHONE, "ได้ยินเสียงร้อง", pal().accent),
        Singing::Drowned => (
            icons::SPEAKER_HIGH,
            "เพลงดังกลบเสียงร้อง ลองลดเสียงลำโพง",
            pal().red,
        ),
        Singing::Missing => (icons::MICROPHONE_SLASH, "ยังไม่ได้ยินเสียงร้อง", pal().muted),
    };
    let size = (area.height() * 0.026).clamp(11.0, 28.0);
    let painter = ui.painter();
    let font = FontId::proportional(size);
    let label = painter.layout_no_wrap(format!("{icon}  {what}"), font, color);
    let pad = vec2(size * 0.8, size * 0.4);
    let panel = label.size() + pad * 2.0;
    let panel = Rect::from_min_size(area.right_top() - vec2(panel.x, 0.0), panel);
    // Keeps it readable over lyrics and video.
    painter.rect_filled(panel, CornerRadius::same(10), alpha(pal().bg, 205));
    painter.galley(panel.min + pad, label, color);
    panel
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, pos2};

    #[test]
    fn stays_inside_the_corner() {
        let ctx = Context::default();
        setup(&ctx);
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            for icon in [icons::MICROPHONE, icons::MICROPHONE_SLASH] {
                let font = FontId::proportional(20.0);
                assert!(ui.ctx().fonts_mut(|fonts| fonts.has_glyphs(&font, icon)));
            }
            for size in [vec2(416.0, 260.0), vec2(1870.0, 980.0)] {
                let area = Rect::from_min_size(pos2(32.0, 80.0), size);
                for singing in [Singing::Heard, Singing::Drowned, Singing::Missing] {
                    let panel = paint(ui, area, singing);
                    assert!(area.contains_rect(panel), "{panel:?} in {area:?}");
                    assert!(panel.width() < area.width() * 0.7);
                }
            }
        });
        out.textures_delta.clear();
    }
}
