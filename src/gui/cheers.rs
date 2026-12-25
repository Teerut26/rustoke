//! Cheers from phones, floating up over the karaoke picture.

use eframe::egui::{self, Align2, Color32, FontId, Id, LayerId, Order, Painter, Rect, pos2};
use egui_phosphor::regular as icons;

use super::theme::*;
use crate::state::{REACTION_LIFE, Reaction};

/// Icon and colour of each kind, in the order of `reactions::KINDS`. The app's
/// fonts have no emoji, so the screen draws the matching icons.
pub const LOOK: [(&str, Color32); 5] = [
    (icons::HANDS_CLAPPING, Color32::from_rgb(250, 204, 21)),
    (icons::HEART, Color32::from_rgb(248, 113, 113)),
    (icons::FIRE, Color32::from_rgb(251, 146, 60)),
    (icons::SMILEY, Color32::from_rgb(125, 211, 252)),
    (icons::CONFETTI, DARK.accent),
];

/// Draw over the lyrics or video in `area`, on top of what is there.
pub fn paint(ctx: &egui::Context, area: Rect, reactions: &[Reaction]) {
    if reactions.is_empty() {
        return;
    }
    let layer = LayerId::new(Order::Foreground, Id::unique("cheers"));
    let painter: Painter = ctx.layer_painter(layer);
    let size = (area.height() * 0.08).clamp(32.0, 96.0);
    for reaction in reactions {
        let age = reaction.born.elapsed().as_secs_f32() / REACTION_LIFE.as_secs_f32();
        let age = age.clamp(0.0, 1.0);
        let (emoji, color) = LOOK[reaction.kind];
        // Spread the cheers over the width; the same one keeps its column.
        let column = (reaction.seq as f32 * 0.618_034).fract();
        let x = area.left() + area.width() * (0.08 + 0.84 * column);
        let y = area.bottom() - area.height() * (0.1 + 0.7 * age);
        // Fade out over the last third.
        let fade = ((1.0 - age) * 3.0).min(1.0);
        painter.text(
            pos2(x, y),
            Align2::CENTER_BOTTOM,
            emoji,
            FontId::proportional(size),
            color.gamma_multiply(fade),
        );
        painter.text(
            pos2(x, y + 2.0),
            Align2::CENTER_TOP,
            &reaction.name,
            bold(size * 0.3),
            pal().text.gamma_multiply(fade),
        );
    }
    ctx.request_repaint();
}
