//! Colours, fonts and global egui style.

use std::cell::Cell;
use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontFamily, FontId, Stroke, Theme, ThemePreference, Ui, Vec2,
    Visuals,
};

use crate::lyric_style::LyricColor;
use crate::model::{LyricFont, ThemeChoice};

/// Colours of one theme: neutral greys with a single accent colour.
pub struct Palette {
    pub bg: Color32,
    pub panel: Color32,
    pub card: Color32,
    pub card2: Color32,
    pub hover: Color32,
    /// Inside text fields and rails.
    pub well: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub dim: Color32,
    pub accent: Color32,
    /// Text on top of `accent`.
    pub accent_ink: Color32,
    pub red: Color32,
    /// Emoji sent from phones, in the order of `cheers::ICONS`.
    pub cheers: [Color32; 5],
    pub lyrics: LyricColors,
}

/// Shades of the colours lyrics can have.
pub struct LyricColors {
    blue: Color32,
    cyan: Color32,
    purple: Color32,
    pink: Color32,
    red: Color32,
    orange: Color32,
    yellow: Color32,
}

pub const DARK: Palette = Palette {
    bg: Color32::from_rgb(10, 10, 11),
    panel: Color32::from_rgb(15, 15, 17),
    card: Color32::from_rgb(21, 21, 23),
    card2: Color32::from_rgb(28, 28, 32),
    hover: Color32::from_rgb(40, 40, 46),
    well: Color32::from_rgb(12, 12, 14),
    border: Color32::from_rgba_premultiplied(18, 18, 18, 18),
    border_strong: Color32::from_rgba_premultiplied(36, 36, 36, 36),
    text: Color32::from_rgb(244, 244, 245),
    muted: Color32::from_rgb(161, 161, 170),
    dim: Color32::from_rgb(113, 113, 122),
    accent: Color32::from_rgb(199, 244, 100),
    accent_ink: Color32::from_rgb(16, 16, 17),
    red: Color32::from_rgb(248, 113, 113),
    cheers: [
        Color32::from_rgb(250, 204, 21),
        Color32::from_rgb(248, 113, 113),
        Color32::from_rgb(251, 146, 60),
        Color32::from_rgb(125, 211, 252),
        Color32::from_rgb(199, 244, 100),
    ],
    lyrics: LyricColors {
        blue: Color32::from_rgb(77, 159, 255),
        cyan: Color32::from_rgb(34, 211, 238),
        purple: Color32::from_rgb(180, 140, 255),
        pink: Color32::from_rgb(255, 92, 180),
        red: Color32::from_rgb(248, 113, 113),
        orange: Color32::from_rgb(251, 146, 60),
        yellow: Color32::from_rgb(255, 221, 51),
    },
};

/// The accent is a darker green, because the bright one is unreadable on white.
pub const LIGHT: Palette = Palette {
    bg: Color32::from_rgb(244, 244, 246),
    panel: Color32::from_rgb(250, 250, 251),
    card: Color32::from_rgb(255, 255, 255),
    card2: Color32::from_rgb(236, 236, 240),
    hover: Color32::from_rgb(222, 222, 228),
    well: Color32::from_rgb(228, 228, 233),
    border: Color32::from_rgba_premultiplied(0, 0, 0, 30),
    border_strong: Color32::from_rgba_premultiplied(0, 0, 0, 56),
    text: Color32::from_rgb(24, 24, 27),
    muted: Color32::from_rgb(82, 82, 91),
    dim: Color32::from_rgb(100, 100, 109),
    accent: Color32::from_rgb(68, 110, 14),
    accent_ink: Color32::from_rgb(255, 255, 255),
    red: Color32::from_rgb(185, 28, 28),
    // Deeper, because pale ones vanish on white.
    cheers: [
        Color32::from_rgb(178, 118, 4),
        Color32::from_rgb(220, 38, 38),
        Color32::from_rgb(224, 82, 10),
        Color32::from_rgb(2, 132, 199),
        Color32::from_rgb(68, 110, 14),
    ],
    lyrics: LyricColors {
        blue: Color32::from_rgb(29, 78, 216),
        cyan: Color32::from_rgb(14, 112, 140),
        purple: Color32::from_rgb(126, 34, 206),
        pink: Color32::from_rgb(190, 24, 93),
        red: Color32::from_rgb(185, 28, 28),
        orange: Color32::from_rgb(186, 60, 12),
        yellow: Color32::from_rgb(140, 82, 4),
    },
};

thread_local! {
    static CURRENT: Cell<&'static Palette> = const { Cell::new(&DARK) };
}

/// Colours to draw with right now.
pub fn pal() -> &'static Palette {
    CURRENT.get()
}

/// Pick the colours of this frame. Follows the system if the user chose so.
pub fn begin_frame(ui: &mut Ui, choice: ThemeChoice) {
    let ctx = ui.ctx().clone();
    ctx.set_theme(match choice {
        ThemeChoice::Dark => ThemePreference::Dark,
        ThemeChoice::Light => ThemePreference::Light,
        ThemeChoice::System => ThemePreference::System,
    });
    CURRENT.set(match ctx.theme() {
        Theme::Dark => &DARK,
        Theme::Light => &LIGHT,
    });
    // `ui` was made before the theme was set.
    ui.set_style(ctx.global_style());
}

const SOLID_ICONS: &str = "phosphor-fill";
const SARABUN: &str = "sarabun";
const SARABUN_BOLD: &str = "sarabun_bold";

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
    // Cut down to Thai too, so that other letters look the same in both.
    fonts.font_data.insert(
        SARABUN.to_owned(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../../assets/SarabunThai-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        SARABUN_BOLD.to_owned(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../../assets/SarabunThai-Bold.ttf"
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

    for (name, like) in [
        (SARABUN, FontFamily::Proportional),
        (SARABUN_BOLD, bold_family()),
    ] {
        let mut list = fonts.families[&like].clone();
        list.insert(0, name.to_owned());
        fonts.families.insert(FontFamily::Name(name.into()), list);
    }
}

fn bold_family() -> FontFamily {
    FontFamily::Name("bold".into())
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, bold_family())
}

/// Lyrics without times, which are shown as plain text.
pub fn lyric(size: f32, font: LyricFont) -> FontId {
    match font {
        LyricFont::Standard => FontId::proportional(size),
        LyricFont::Sarabun => FontId::new(size, FontFamily::Name(SARABUN.into())),
    }
}

pub fn lyric_bold(size: f32, font: LyricFont) -> FontId {
    match font {
        LyricFont::Standard => bold(size),
        LyricFont::Sarabun => FontId::new(size, FontFamily::Name(SARABUN_BOLD.into())),
    }
}

pub fn lyric_color(color: LyricColor) -> Color32 {
    let p = pal();
    match color {
        LyricColor::Text => p.text,
        LyricColor::Accent => p.accent,
        LyricColor::Blue => p.lyrics.blue,
        LyricColor::Cyan => p.lyrics.cyan,
        LyricColor::Purple => p.lyrics.purple,
        LyricColor::Pink => p.lyrics.pink,
        LyricColor::Red => p.lyrics.red,
        LyricColor::Orange => p.lyrics.orange,
        LyricColor::Yellow => p.lyrics.yellow,
    }
}

/// Filled icons, for the same characters as the usual outlined ones.
pub fn solid_icon(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SOLID_ICONS.into()))
}

pub fn alpha(color: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

fn visuals(palette: &Palette, theme: Theme) -> Visuals {
    let mut visuals = theme.default_visuals();
    visuals.override_text_color = Some(palette.text);
    visuals.panel_fill = palette.bg;
    visuals.window_fill = palette.card;
    visuals.faint_bg_color = palette.card;
    visuals.extreme_bg_color = palette.well;
    visuals.widgets.noninteractive.bg_fill = palette.card;
    visuals.widgets.noninteractive.weak_bg_fill = palette.card;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.border);
    // Also the rail of sliders, which would vanish on a light panel.
    visuals.widgets.inactive.bg_fill = match theme {
        Theme::Dark => palette.card2,
        Theme::Light => palette.hover,
    };
    visuals.widgets.inactive.weak_bg_fill = palette.card2;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, palette.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, palette.text);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(8);
    visuals.widgets.hovered.bg_fill = palette.hover;
    visuals.widgets.hovered.weak_bg_fill = palette.hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, palette.border_strong);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, palette.text);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);
    visuals.widgets.active.bg_fill = palette.accent;
    // Pressed buttons keep the text colour, which is too dark for the light theme's accent.
    visuals.widgets.active.weak_bg_fill = match theme {
        Theme::Dark => palette.accent,
        Theme::Light => palette.hover,
    };
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, palette.accent_ink);
    visuals.widgets.active.corner_radius = CornerRadius::same(8);
    visuals.selection.bg_fill = alpha(palette.accent, 45);
    visuals.selection.stroke = Stroke::new(1.0, palette.accent);
    visuals.handle_shape = egui::style::HandleShape::Circle;
    visuals.window_corner_radius = CornerRadius::same(14);
    visuals
}

/// Install fonts and colours. Call once at startup.
pub fn setup(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    configure_fonts(&mut fonts);
    ctx.set_fonts(fonts);

    ctx.set_theme(ThemePreference::Dark);
    ctx.set_visuals_of(Theme::Dark, visuals(&DARK, Theme::Dark));
    ctx.set_visuals_of(Theme::Light, visuals(&LIGHT, Theme::Light));
    ctx.all_styles_mut(|style| {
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
                let icons = crate::gui::cheers::ICONS;
                for symbol in icons.into_iter().chain([crate::gui::karaoke::BREAK_ICON]) {
                    assert!(fonts.has_glyphs(&font, symbol), "no glyph for {symbol:?}");
                }
            });
        });
        out.textures_delta.clear();
    }

    #[test]
    fn choice_sets_the_colours() {
        let ctx = egui::Context::default();
        setup(&ctx);
        for (choice, system, expected) in [
            (ThemeChoice::Dark, Theme::Light, &DARK),
            (ThemeChoice::Light, Theme::Dark, &LIGHT),
            (ThemeChoice::System, Theme::Dark, &DARK),
            (ThemeChoice::System, Theme::Light, &LIGHT),
        ] {
            let input = egui::RawInput {
                system_theme: Some(system),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                begin_frame(ui, choice);
                assert_eq!(pal().bg, expected.bg);
                assert_eq!(ui.visuals().panel_fill, expected.bg);
            });
            out.textures_delta.clear();
        }
    }

    #[test]
    fn light_text_is_readable() {
        let luminance = |c: Color32| {
            let c = egui::Rgba::from(c);
            0.2126 * c.r() + 0.7152 * c.g() + 0.0722 * c.b()
        };
        let p = &LIGHT;
        for back in [p.bg, p.panel, p.card, p.card2] {
            for front in [p.text, p.muted, p.dim, p.accent, p.red] {
                let contrast = (luminance(back) + 0.05) / (luminance(front) + 0.05);
                assert!(contrast >= 4.5, "{front:?} on {back:?}: {contrast}");
            }
        }
        // Large symbols need less.
        for front in p.cheers {
            let contrast = (luminance(p.bg) + 0.05) / (luminance(front) + 0.05);
            assert!(contrast >= 3.0, "{front:?}: {contrast}");
        }
    }

    #[test]
    fn lyric_colours_are_readable_in_both_themes() {
        let luminance = |c: Color32| {
            let c = egui::Rgba::from(c);
            0.2126 * c.r() + 0.7152 * c.g() + 0.0722 * c.b()
        };
        for palette in [&DARK, &LIGHT] {
            CURRENT.set(palette);
            for color in LyricColor::ALL {
                let (a, b) = (luminance(palette.bg), luminance(lyric_color(color)));
                let contrast = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                assert!(contrast >= 4.5, "{color:?}: {contrast}");
            }
        }
        CURRENT.set(&DARK);
    }

    #[test]
    fn sarabun_changes_thai_letters_only() {
        let ctx = egui::Context::default();
        setup(&ctx);
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            for look in [lyric, lyric_bold] {
                let width = |text: &str, font| {
                    let galley =
                        ui.painter()
                            .layout_no_wrap(text.into(), look(40.0, font), pal().text);
                    galley.size().x
                };
                let same =
                    |text| width(text, LyricFont::Standard) == width(text, LyricFont::Sarabun);
                assert!(same("Follow me, 1 2 3!"));
                assert!(!same("ที่นี่ไม่มีใครเข้าใจ"));
            }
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
