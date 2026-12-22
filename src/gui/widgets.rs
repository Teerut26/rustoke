//! Reusable buttons, labels and containers so every screen looks the same.

use eframe::egui::{
    self, Align, Button, Color32, CornerRadius, Frame, Label, Layout, Margin, Response, RichText,
    Sense, Stroke, TextStyle, TextWrapMode, Ui, Vec2, WidgetText,
};
use egui_phosphor::regular as icons;

use super::theme::*;

// ---------------------------------------------------------------------
// Text
// ---------------------------------------------------------------------

pub fn text(s: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(s).size(size).color(color)
}

pub fn heading(s: impl Into<String>, size: f32) -> RichText {
    RichText::new(s).font(bold(size)).color(TEXT)
}

pub fn wrapped(ui: &mut Ui, text: RichText) -> Response {
    ui.add(Label::new(text).wrap())
}

pub fn truncated(ui: &mut Ui, text: RichText) -> Response {
    ui.add(Label::new(text).truncate())
}

/// Red text with a warning icon.
pub fn warning(message: &str, size: f32) -> RichText {
    text(format!("{} {message}", icons::WARNING), size, RED)
}

pub fn fmt_time(secs: f64) -> String {
    let total = secs.max(0.0).round() as u64;
    format!("{}:{:02}", total / 60, total % 60)
}

/// `parts · m:ss`, leaving out an unknown duration.
pub fn with_duration(mut meta: String, duration_secs: Option<f64>) -> String {
    if let Some(secs) = duration_secs {
        meta.push_str(" · ");
        meta.push_str(&fmt_time(secs));
    }
    meta
}

pub fn artist_or_default(artist: &str) -> &str {
    if artist.is_empty() { "YouTube" } else { artist }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StatusKind {
    Info,
    Ok,
    Error,
}

/// One-line feedback shown inside a dialog.
pub struct Status {
    text: String,
    kind: StatusKind,
}

impl Status {
    pub fn new(text: impl Into<String>, kind: StatusKind) -> Self {
        Self {
            text: text.into(),
            kind,
        }
    }

    pub fn show(&self, ui: &mut Ui) {
        let color = match self.kind {
            StatusKind::Info => MUTED,
            StatusKind::Ok => ACCENT,
            StatusKind::Error => RED,
        };
        ui.add_space(6.0);
        wrapped(ui, text(&self.text, 12.5, color));
    }
}

pub fn spinner_line(ui: &mut Ui, message: &str) {
    ui.horizontal(|ui| {
        ui.add(egui::Spinner::new().size(13.0));
        ui.label(text(message, 12.0, MUTED));
    });
}

// ---------------------------------------------------------------------
// Buttons
// ---------------------------------------------------------------------

/// Main call-to-action.
pub fn primary_btn(label: impl Into<String>, size: f32, min_size: [f32; 2]) -> Button<'static> {
    let label = RichText::new(label).font(bold(size)).color(ACCENT_INK);
    Button::new(label)
        .fill(ACCENT)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(8))
        .min_size(min_size.into())
}

/// Borderless icon button.
pub fn icon_btn(icon: &str, size: f32, color: Color32, min_size: [f32; 2]) -> Button<'static> {
    Button::new(text(icon, size, color))
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::NONE)
        .min_size(min_size.into())
}

/// Outlined secondary button.
pub fn small_btn(label: impl Into<String>) -> Button<'static> {
    Button::new(text(label, 12.0, TEXT))
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(7))
        .min_size(Vec2::new(28.0, 26.0))
}

/// One choice out of several; the selected one is filled with the accent colour.
pub fn choice_btn(label: impl Into<String>, selected: bool) -> Button<'static> {
    let (fg, fill, border) = if selected {
        (ACCENT_INK, ACCENT, Color32::TRANSPARENT)
    } else {
        (MUTED, Color32::TRANSPARENT, BORDER)
    };
    Button::new(text(label, 12.0, fg))
        .fill(fill)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(7))
}

/// Top bar toggle.
pub fn tab_btn(label: String, active: bool) -> Button<'static> {
    let (fg, fill, border) = if active {
        (ACCENT, alpha(ACCENT, 16), alpha(ACCENT, 50))
    } else {
        (MUTED, Color32::TRANSPARENT, Color32::TRANSPARENT)
    };
    Button::new(text(label, 12.5, fg))
        .fill(fill)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(8))
        .min_size(Vec2::new(0.0, 30.0))
}

// ---------------------------------------------------------------------
// Containers
// ---------------------------------------------------------------------

pub fn badge(ui: &mut Ui, label: &str, color: Color32) {
    // Sized from its text, because a frame would stretch to the height of the row.
    let galley = WidgetText::from(text(label, 10.5, color).strong()).into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    );
    let size = galley.size() + Vec2::new(14.0, 4.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(20), alpha(color, 18));
    painter.galley(rect.center() - galley.size() / 2.0, galley, color);
}

pub fn card_frame() -> Frame {
    Frame::new()
        .fill(CARD)
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(14))
        .stroke(Stroke::new(1.0, BORDER))
}

/// Card for one entry of a result list.
pub fn row_frame() -> Frame {
    Frame::new()
        .fill(CARD2)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(10))
        .stroke(Stroke::new(1.0, BORDER))
}

/// Separator with even space around it.
pub fn divider(ui: &mut Ui, space: f32) {
    ui.add_space(space);
    ui.separator();
    ui.add_space(space);
}

/// Lay out `contents` from the right edge of the current row.
pub fn right_aligned<R>(ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> R {
    ui.with_layout(Layout::right_to_left(Align::Center), contents)
        .inner
}

/// Title row with a close button. Returns true when close was clicked.
pub fn title_row(ui: &mut Ui, title: RichText, close_hint: &str) -> bool {
    ui.horizontal(|ui| {
        ui.label(title);
        right_aligned(ui, |ui| {
            ui.add(icon_btn(icons::X, 12.0, MUTED, [28.0, 28.0]))
                .on_hover_text(close_hint)
                .clicked()
        })
    })
    .inner
}

/// Show a titled modal dialog. Returns true when it should close.
pub fn modal(
    ctx: &egui::Context,
    id: &'static str,
    width: f32,
    title: &str,
    contents: impl FnOnce(&mut Ui),
) -> bool {
    let response = egui::Modal::new(egui::Id::unique(id))
        .backdrop_color(Color32::from_black_alpha(190))
        .frame(
            Frame::new()
                .fill(CARD)
                .corner_radius(CornerRadius::same(16))
                .inner_margin(Margin::same(20))
                .stroke(Stroke::new(1.0, BORDER_STRONG)),
        )
        .show(ctx, |ui| {
            ui.set_width(width);
            let close = title_row(ui, heading(title, 18.0), "ปิด");
            contents(ui);
            close
        });
    response.should_close() || response.inner
}

/// Single-line text input. Returns its response and whether Enter was pressed.
pub fn text_input(ui: &mut Ui, value: &mut String, hint: &str, width: f32) -> (Response, bool) {
    let input = ui.add(
        egui::TextEdit::singleline(value)
            .hint_text(hint)
            .desired_width(width)
            .margin(Margin::symmetric(12, 8)),
    );
    let enter = input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    (input, enter)
}

/// Fixed-height scrolling list for modal results, or a centred `placeholder`.
///
/// `egui::Modal` lays out its first frame inside a default-sized area, and an
/// `Area` remembers that size. A plain `ScrollArea` that only had `max_height`
/// therefore got squeezed to whatever little space was left in the modal while
/// the list was still empty, and stayed at the tiny `min_scrolled_height`
/// default once results arrived. Allocating a fixed-size child first gives the
/// list its full height regardless of the modal's current size, so rows are
/// never clipped or squeezed to a sliver.
pub fn results_list(
    ui: &mut Ui,
    id_salt: &str,
    height: f32,
    placeholder: Option<&str>,
    rows: impl FnOnce(&mut Ui),
) {
    let size = Vec2::new(ui.available_width(), height);
    if let Some(message) = placeholder {
        let layout = Layout::centered_and_justified(egui::Direction::TopDown);
        ui.allocate_ui_with_layout(size, layout, |ui| {
            wrapped(ui, text(message, 12.0, DIM));
        });
        return;
    }
    ui.allocate_ui_with_layout(size, Layout::top_down(Align::Min), |ui| {
        egui::ScrollArea::vertical()
            .id_salt(id_salt)
            .max_height(height)
            .auto_shrink([false, false])
            .show(ui, rows);
    });
}

/// A result row: text column on the left, actions of `side_width` on the right.
pub fn result_row(
    ui: &mut Ui,
    side_width: f32,
    height: f32,
    main: impl FnOnce(&mut Ui),
    side: impl FnOnce(&mut Ui),
) {
    row_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            let width = (ui.available_width() - side_width).max(120.0);
            ui.allocate_ui_with_layout(
                Vec2::new(width, height),
                Layout::top_down(Align::Min),
                main,
            );
            right_aligned(ui, side);
        });
    });
    ui.add_space(6.0);
}
