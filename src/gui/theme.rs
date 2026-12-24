//! Colours, fonts and global egui style.

use std::sync::Arc;

use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, Stroke, Vec2};

// Neutral dark palette with a single accent colour.
pub const BG: Color32 = Color32::from_rgb(10, 10, 11);
pub const PANEL: Color32 = Color32::from_rgb(15, 15, 17);
pub const CARD: Color32 = Color32::from_rgb(21, 21, 23);
pub const CARD2: Color32 = Color32::from_rgb(28, 28, 32);
pub const BORDER: Color32 = Color32::from_rgba_premultiplied(18, 18, 18, 18);
pub const BORDER_STRONG: Color32 = Color32::from_rgba_premultiplied(36, 36, 36, 36);
pub const TEXT: Color32 = Color32::from_rgb(244, 244, 245);
pub const MUTED: Color32 = Color32::from_rgb(161, 161, 170);
pub const DIM: Color32 = Color32::from_rgb(113, 113, 122);
pub const ACCENT: Color32 = Color32::from_rgb(199, 244, 100);
pub const ACCENT_INK: Color32 = Color32::from_rgb(16, 16, 17);
pub const RED: Color32 = Color32::from_rgb(248, 113, 113);

const SOLID_ICONS: &str = "phosphor-fill";

fn configure_fonts(fonts: &mut egui::FontDefinitions) {
    fonts.font_data.insert(
        "noto_thai".to_owned(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../../assets/NotoSansThai-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "noto_thai_bold".to_owned(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../../assets/NotoSansThai-Bold.ttf"
        ))),
    );
    egui_phosphor::add_to_fonts(fonts, egui_phosphor::Variant::Regular);

    let solid = egui_phosphor::Variant::Fill.font_bytes();
    egui_phosphor::add_font_bytes_as_family(fonts, SOLID_ICONS, solid);

    // The bundled Noto Sans Thai files only contain Thai glyphs (no Latin
    // letters, digits or `_`). Latin text must fall back to Ubuntu-Light
    // BEFORE the Phosphor icon font, whose ligature subset maps a-z to blank
    // glyphs and would otherwise make English model names invisible.
    let mut prop = fonts
        .families
        .remove(&FontFamily::Proportional)
        .unwrap_or_default();
    prop.retain(|name| name != "noto_thai" && name != "phosphor");
    prop.insert(0, "noto_thai".to_owned());
    prop.push("phosphor".to_owned());
    fonts.families.insert(FontFamily::Proportional, prop);

    let mono = fonts.families.entry(FontFamily::Monospace).or_default();
    if !mono.iter().any(|n| n == "noto_thai") {
        mono.push("noto_thai".to_owned());
    }

    let mut bold_list = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    bold_list.insert(0, "noto_thai_bold".to_owned());
    fonts.families.insert(bold_family(), bold_list);
}

fn bold_family() -> FontFamily {
    FontFamily::Name("bold".into())
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, bold_family())
}

/// Filled icons, for the same characters as the usual outlined ones.
pub fn solid_icon(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SOLID_ICONS.into()))
}

pub fn alpha(color: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

/// Install fonts and colours. Call once at startup.
pub fn setup(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    configure_fonts(&mut fonts);
    ctx.set_fonts(fonts);

    let mut visuals = egui::Visuals::dark();
    visuals.override_text_color = Some(TEXT);
    visuals.panel_fill = BG;
    visuals.window_fill = CARD;
    visuals.faint_bg_color = CARD;
    visuals.extreme_bg_color = Color32::from_rgb(12, 12, 14);
    visuals.widgets.noninteractive.bg_fill = CARD;
    visuals.widgets.noninteractive.weak_bg_fill = CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.inactive.bg_fill = CARD2;
    visuals.widgets.inactive.weak_bg_fill = CARD2;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(8);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(40, 40, 46);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(40, 40, 46);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);
    visuals.widgets.active.bg_fill = ACCENT;
    visuals.widgets.active.weak_bg_fill = ACCENT;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, ACCENT_INK);
    visuals.widgets.active.corner_radius = CornerRadius::same(8);
    visuals.selection.bg_fill = alpha(ACCENT, 45);
    visuals.selection.stroke = Stroke::new(1.0, ACCENT);
    visuals.handle_shape = egui::style::HandleShape::Circle;
    visuals.window_corner_radius = CornerRadius::same(14);

    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.all_styles_mut(|style| {
        style.visuals = visuals.clone();
        style.spacing.item_spacing = Vec2::new(10.0, 8.0);
        style.spacing.button_padding = Vec2::new(14.0, 8.0);
        style.spacing.slider_width = 160.0;
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_symbols_have_glyphs() {
        let ctx = egui::Context::default();
        setup(&ctx);
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.ctx().fonts_mut(|fonts| {
                let font = FontId::proportional(32.0);
                let icons = crate::gui::cheers::LOOK.map(|(icon, _)| icon);
                for symbol in icons.into_iter().chain([crate::gui::karaoke::BREAK_ICON]) {
                    assert!(fonts.has_glyphs(&font, symbol), "no glyph for {symbol:?}");
                }
            });
        });
        out.textures_delta.clear();
    }

    #[test]
    fn latin_font_precedes_icon_font() {
        let mut fonts = egui::FontDefinitions::default();
        configure_fonts(&mut fonts);
        let prop = &fonts.families[&FontFamily::Proportional];
        let thai = prop.iter().position(|n| n == "noto_thai").unwrap();
        let latin = prop.iter().position(|n| n == "Ubuntu-Light").unwrap();
        let icon = prop.iter().position(|n| n == "phosphor").unwrap();
        assert!(thai < latin && latin < icon, "proportional order: {prop:?}");

        let bold = &fonts.families[&bold_family()];
        let b_latin = bold.iter().position(|n| n == "Ubuntu-Light").unwrap();
        let b_icon = bold.iter().position(|n| n == "phosphor").unwrap();
        assert!(b_latin < b_icon, "bold order: {bold:?}");
    }
}
