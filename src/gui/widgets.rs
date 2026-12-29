//! Reusable buttons, labels and containers so every screen looks the same.

use eframe::egui::{
    self, Align, Align2, Button, Color32, CornerRadius, FontId, Frame, Label, Layout, Margin,
    Response, RichText, Role, Sense, Stroke, StrokeKind, TextStyle, TextWrapMode, Ui, UiBuilder,
    Vec2, ViewportCommand, WidgetInfo, WidgetText, text_edit::TextEditState,
};
use egui_phosphor::regular as icons;

use super::cover::{self, Quality};
use super::theme::*;
use crate::model::PlayMode;

// ---------------------------------------------------------------------
// Text
// ---------------------------------------------------------------------

pub fn text(s: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(s).size(size).color(color)
}

pub fn heading(s: impl Into<String>, size: f32) -> RichText {
    RichText::new(s).font(bold(size)).color(pal().text)
}

pub fn wrapped(ui: &mut Ui, text: RichText) -> Response {
    ui.add(Label::new(text).wrap())
}

pub fn truncated(ui: &mut Ui, text: RichText) -> Response {
    ui.add(Label::new(text).truncate())
}

/// Red text with a warning icon.
pub fn warning(message: &str, size: f32) -> RichText {
    text(format!("{} {message}", icons::WARNING), size, pal().red)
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

pub fn artist_or_default(artist: &str, mode: PlayMode) -> &str {
    match mode {
        _ if !artist.is_empty() => artist,
        PlayMode::Midi => "ไม่ทราบศิลปิน",
        _ => "YouTube",
    }
}

/// Whose turn it is with a song; none for one that was added by itself.
pub fn singer_line(singer: Option<&str>) -> String {
    match singer {
        Some(name) => format!("ร้องโดย {name}"),
        None => "เพลงจากคิวอัตโนมัติ".to_string(),
    }
}

/// What is being done to a song that cannot start yet.
pub fn preparing_label(mode: PlayMode) -> &'static str {
    // Nothing of a MIDI song is downloaded: its sound is made here.
    match mode {
        PlayMode::Midi => "กำลังเตรียมเสียง",
        _ => "กำลังโหลด",
    }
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
            StatusKind::Info => pal().muted,
            StatusKind::Ok => pal().accent,
            StatusKind::Error => pal().red,
        };
        ui.add_space(6.0);
        wrapped(ui, text(&self.text, 12.5, color));
    }
}

pub fn spinner_line(ui: &mut Ui, message: &str) {
    ui.horizontal(|ui| {
        ui.add(egui::Spinner::new().size(13.0));
        ui.label(text(message, 12.5, pal().muted));
    });
}

// ---------------------------------------------------------------------
// Buttons
// ---------------------------------------------------------------------

/// Main call-to-action.
pub fn primary_btn(label: impl Into<String>, size: f32, min_size: [f32; 2]) -> Button<'static> {
    let label = RichText::new(label)
        .font(bold(size))
        .color(pal().accent_ink);
    Button::new(label)
        .fill(pal().accent)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(8))
        .min_size(min_size.into())
}

/// Tinted action for repeated rows, where many filled buttons would be loud.
pub fn soft_btn(label: impl Into<String>, min_size: [f32; 2]) -> Button<'static> {
    Button::new(RichText::new(label).font(bold(12.5)).color(pal().accent))
        .fill(alpha(pal().accent, 22))
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(8))
        .min_size(min_size.into())
}

/// Slider whose rail is filled up to the handle. Returns true when moved.
pub fn level_slider(ui: &mut Ui, enabled: bool, slider: egui::Slider) -> bool {
    ui.scope(|ui| {
        ui.visuals_mut().selection.bg_fill = pal().accent;
        ui.spacing_mut().slider_rail_height = 4.0;
        let slider = slider.show_value(false).trailing_fill(true);
        ui.add_enabled(enabled, slider).changed()
    })
    .inner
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
    Button::new(text(label, 12.5, pal().text))
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::new(1.0, pal().border))
        .corner_radius(CornerRadius::same(7))
        .min_size(Vec2::new(28.0, 28.0))
}

/// One choice out of several; the selected one is filled with the accent colour.
pub fn choice_btn(label: impl Into<String>, selected: bool) -> Button<'static> {
    let (fg, fill, border) = if selected {
        (pal().accent_ink, pal().accent, Color32::TRANSPARENT)
    } else {
        (pal().muted, Color32::TRANSPARENT, pal().border)
    };
    Button::new(text(label, 12.5, fg))
        .fill(fill)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(7))
}

/// A switch with its label on the left, filling the row. All of it can be clicked.
/// Returns whether it was.
pub fn switch_row(ui: &mut Ui, on: bool, label: &str) -> bool {
    const TRACK: Vec2 = Vec2::new(36.0, 20.0);
    let size = Vec2::new(ui.available_width(), 28.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Switch, ui.is_enabled(), on, label));
    let painter = ui.painter();
    painter.text(
        rect.left_center(),
        Align2::LEFT_CENTER,
        label,
        bold(14.0),
        pal().text,
    );
    let track =
        egui::Rect::from_center_size(rect.right_center() - Vec2::new(TRACK.x / 2.0, 0.0), TRACK);
    let slide = ui.ctx().animate_bool_responsive(response.id, on);
    let fill = pal().border_strong.lerp_to_gamma(pal().accent, slide);
    let radius = TRACK.y / 2.0;
    painter.rect_filled(track, radius, fill);
    let x = egui::lerp(track.left() + radius..=track.right() - radius, slide);
    painter.circle_filled(egui::pos2(x, track.center().y), radius - 3.0, pal().bg);
    if response.has_focus() || response.hovered() {
        let stroke = Stroke::new(1.0, pal().muted);
        painter.rect_stroke(track, radius, stroke, StrokeKind::Outside);
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

/// Top bar toggle.
pub fn tab_btn(label: String, active: bool) -> Button<'static> {
    let (fg, fill, border) = if active {
        (
            pal().accent,
            alpha(pal().accent, 16),
            alpha(pal().accent, 50),
        )
    } else {
        (pal().muted, Color32::TRANSPARENT, Color32::TRANSPARENT)
    };
    Button::new(text(label, 13.0, fg))
        .fill(fill)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(8))
        .min_size(Vec2::new(0.0, 34.0))
}

// ---------------------------------------------------------------------
// Containers
// ---------------------------------------------------------------------

/// A row of known size in the middle of the available width.
///
/// `vertical_centered` cannot centre a `horizontal`, because a horizontal
/// layout always takes the full width.
pub fn centered_row(ui: &mut Ui, size: Vec2, contents: impl FnOnce(&mut Ui)) {
    let full = Vec2::new(ui.available_width(), size.y);
    let (rect, _) = ui.allocate_exact_size(full, Sense::hover());
    let builder = UiBuilder::new()
        .max_rect(egui::Rect::from_center_size(rect.center(), size))
        .layout(Layout::left_to_right(Align::Center));
    contents(&mut ui.new_child(builder));
}

/// Contents of at most `width`, centred both ways. Scrolls if it does not fit.
pub fn centered_block(ui: &mut Ui, id_salt: &str, width: f32, contents: impl FnOnce(&mut Ui)) {
    let id = ui.scope_id().with(id_salt);
    let last_height = ui.data(|data| data.get_temp::<f32>(id));
    let available = ui.available_size();
    egui::ScrollArea::vertical()
        .id_salt(id_salt)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(((available.y - last_height.unwrap_or(0.0)) / 2.0).max(0.0));
            let width = width.min(ui.available_width());
            let side = (ui.available_width() - width) / 2.0;
            let height = ui
                .horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.add_space(side);
                    let layout = Layout::top_down(Align::Center);
                    let block = ui.allocate_ui_with_layout(Vec2::new(width, 0.0), layout, |ui| {
                        ui.set_width(width);
                        contents(ui);
                    });
                    block.response.rect.height()
                })
                .inner;
            if last_height.is_none_or(|last| (last - height).abs() > 0.5) {
                ui.data_mut(|data| data.insert_temp(id, height));
                ui.ctx().request_discard("centre block of new height");
            }
        });
}

/// Left-aligned label that always takes `width`.
pub fn fixed_label(ui: &mut Ui, width: f32, label: RichText) {
    let size = Vec2::new(width, ui.available_height());
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
        ui.set_min_width(width);
        ui.label(label);
    });
}

/// Centred label that always takes `width`.
pub fn centered_label(ui: &mut Ui, width: f32, label: RichText) {
    let height = ui.spacing().interact_size.y;
    ui.add_sized([width, height], Label::new(label));
}

pub fn badge(ui: &mut Ui, label: &str, color: Color32) {
    // Sized from its text, because a frame would stretch to the height of the row.
    let galley = WidgetText::from(text(label, 11.0, color).strong()).into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    );
    let size = galley.size() + Vec2::new(16.0, 6.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(20), alpha(color, 18));
    painter.galley(rect.center() - galley.size() / 2.0, galley, color);
}

pub fn card_frame() -> Frame {
    Frame::new()
        .fill(pal().card)
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(14))
        .stroke(Stroke::new(1.0, pal().border))
}

/// Card for one entry of a result list.
pub fn row_frame() -> Frame {
    Frame::new()
        .fill(pal().card2)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(10))
        .stroke(Stroke::new(1.0, pal().border))
}

/// Equal-width choices filling the available width. Returns the clicked index.
pub fn segmented(ui: &mut Ui, options: &[(&str, &str)], selected: usize) -> Option<usize> {
    let gap = 6.0;
    let count = options.len() as f32;
    let width = (ui.available_width() - gap * (count - 1.0)) / count;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        let mut clicked = None;
        for (index, (label, hint)) in options.iter().enumerate() {
            let button = choice_btn(*label, index == selected);
            let button = ui.add_sized([width, 34.0], button).on_hover_text(*hint);
            if button.clicked() {
                clicked = Some(index);
            }
        }
        clicked
    })
    .inner
}

/// Equal-width tabs, each an icon above its name. Returns the clicked index.
pub fn icon_tabs(ui: &mut Ui, tabs: &[(&str, &str)], selected: usize) -> Option<usize> {
    let gap = 4.0;
    let count = tabs.len() as f32;
    let width = (ui.available_width() - gap * (count - 1.0)) / count;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        let mut clicked = None;
        for (index, (icon, label)) in tabs.iter().enumerate() {
            if icon_tab(ui, width, icon, label, index == selected).clicked() {
                clicked = Some(index);
            }
        }
        clicked
    })
    .inner
}

fn icon_tab(ui: &mut Ui, width: f32, icon: &str, label: &str, active: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 52.0), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Tab, true, active, label));
    let highlighted = response.hovered() || response.has_focus();
    let (color, fill, border) = if active {
        let accent = pal().accent;
        (accent, alpha(accent, 16), alpha(accent, 50))
    } else if highlighted {
        (pal().text, Color32::TRANSPARENT, pal().border)
    } else {
        (pal().muted, Color32::TRANSPARENT, Color32::TRANSPARENT)
    };
    let border = if response.has_focus() { color } else { border };
    let painter = ui.painter();
    let radius = CornerRadius::same(8);
    painter.rect(
        rect,
        radius,
        fill,
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    let centre = rect.center();
    for (y, words, size) in [(-9.0, icon, 20.0), (14.0, label, 12.5)] {
        let font = FontId::proportional(size);
        painter.text(
            centre + Vec2::new(0.0, y),
            Align2::CENTER_CENTER,
            words,
            font,
            color,
        );
    }
    response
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
        ui.set_min_height(30.0);
        ui.spacing_mut().button_padding = Vec2::splat(4.0);
        ui.label(title);
        right_aligned(ui, |ui| {
            ui.add(icon_btn(icons::X, 14.0, pal().muted, [30.0, 30.0]))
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
                .fill(pal().card)
                .corner_radius(CornerRadius::same(16))
                .inner_margin(Margin::same(20))
                .stroke(Stroke::new(1.0, pal().border_strong)),
        )
        .show(ctx, |ui| {
            ui.set_width(width);
            let close = title_row(ui, heading(title, 18.0), "ปิด");
            contents(ui);
            close
        });
    response.should_close() || response.inner
}

/// Show a text field with a right-click menu to cut, copy and paste.
/// `id_salt` must be unique among the fields of the same `ui`.
pub fn text_edit(ui: &mut Ui, id_salt: &str, edit: egui::TextEdit) -> Response {
    let ctx = ui.ctx().clone();
    let id = ui.make_persistent_id(id_salt);
    let menu_flag = id.with("menu_open");
    let menu_open = ctx.data(|d| d.get_temp(menu_flag)).unwrap_or(false);
    let right_button = ui.input(|i| {
        i.pointer.secondary_pressed()
            || i.pointer.secondary_down()
            || i.pointer.secondary_released()
    });
    let selection = || {
        TextEditState::load(&ctx, id)
            .and_then(|state| state.cursor.char_range())
            .filter(|range| !range.is_empty())
    };
    // egui moves the cursor on any mouse button, and a click on a menu item takes
    // the focus. Neither may lose the selection the menu is about.
    let had_focus = ctx.memory(|m| m.has_focus(id));
    let kept = ((right_button || menu_open) && had_focus)
        .then(selection)
        .flatten();

    let response = ui.add(edit.id(id));
    if menu_open && had_focus {
        response.request_focus();
    }
    if let Some(range) = kept.filter(|_| !response.changed())
        && let Some(mut state) = TextEditState::load(&ctx, id)
    {
        state.cursor.set_char_range(Some(range));
        state.store(&ctx, id);
    }
    if response.secondary_clicked() {
        response.request_focus();
    }

    let has_selection = selection().is_some();
    let menu = response.context_menu(|ui| {
        for (icon, label, enabled, command) in [
            (
                icons::SCISSORS,
                "ตัด",
                has_selection,
                ViewportCommand::RequestCut,
            ),
            (
                icons::COPY,
                "คัดลอก",
                has_selection,
                ViewportCommand::RequestCopy,
            ),
            (
                icons::CLIPBOARD_TEXT,
                "วาง",
                true,
                ViewportCommand::RequestPaste,
            ),
        ] {
            let button = Button::new(format!("{icon}  {label}"));
            if ui.add_enabled(enabled, button).clicked() {
                // Handled by the focused field on the next frame, like the shortcut.
                ctx.send_viewport_cmd(command);
                ui.close();
            }
        }
    });
    ctx.data_mut(|d| d.insert_temp(menu_flag, menu.is_some()));
    response
}

/// Single-line text input. Returns its response and whether Enter was pressed.
pub fn text_input(ui: &mut Ui, value: &mut String, hint: &str, width: f32) -> (Response, bool) {
    let edit = egui::TextEdit::singleline(value)
        .hint_text(hint)
        .desired_width(width)
        .margin(Margin::symmetric(12, 8));
    let input = text_edit(ui, hint, edit);
    let enter = input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    (input, enter)
}

/// Text input with its submit button. Returns the input and whether it was
/// submitted by button or Enter, which only happens while `enabled`.
pub fn search_row(
    ui: &mut Ui,
    value: &mut String,
    hint: &str,
    label: &str,
    enabled: bool,
) -> (Response, bool) {
    const BUTTON: [f32; 2] = [124.0, 36.0];
    ui.horizontal(|ui| {
        let width = ui.available_width() - BUTTON[0] - ui.spacing().item_spacing.x;
        let (input, enter) = text_input(ui, value, hint, width);
        let button = ui.add_enabled(enabled, primary_btn(label, 13.5, BUTTON));
        (input, enabled && (button.clicked() || enter))
    })
    .inner
}

/// Popular searches in a list over what is below `input`. The one at `picked` is marked.
/// Returns the place of the list, and the index of the one clicked.
pub fn suggestion_list(
    ui: &Ui,
    input: &Response,
    suggestions: &[String],
    picked: Option<usize>,
) -> (egui::Rect, Option<usize>) {
    let mut clicked = None;
    let shown = egui::Popup::from_response(input)
        // Not the default id, which is that of the field's own menu.
        .id(input.id.with("suggestions"))
        .open(true)
        .close_behavior(egui::PopupCloseBehavior::IgnoreClicks)
        .layout(Layout::top_down_justified(Align::Min))
        .gap(4.0)
        .frame(
            egui::Frame::popup(ui.style())
                .fill(pal().card2)
                .inner_margin(Margin::same(4)),
        )
        .show(|ui| {
            // The margins of the frame are inside the field's width.
            ui.set_width(input.rect.width() - 10.0);
            ui.spacing_mut().item_spacing.y = 2.0;
            for (index, words) in suggestions.iter().enumerate() {
                let label = format!("{}  {words}", icons::MAGNIFYING_GLASS);
                let mut row = Button::new(text(label, 13.5, pal().text))
                    .stroke(Stroke::NONE)
                    .corner_radius(CornerRadius::same(6))
                    .min_size(Vec2::new(0.0, 32.0))
                    .truncate();
                if picked == Some(index) {
                    row = row.fill(alpha(pal().accent, 40));
                } else {
                    row = row.frame_when_inactive(false);
                }
                if ui.add(row).clicked() {
                    clicked = Some(index);
                }
            }
        });
    let place = shown.map_or(egui::Rect::NOTHING, |shown| shown.response.rect);
    (place, clicked)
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
            wrapped(ui, text(message, 13.0, pal().dim));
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

/// Text column on the left, actions of `side_width` on the right.
pub fn split_row(
    ui: &mut Ui,
    side_width: f32,
    height: f32,
    main: impl FnOnce(&mut Ui),
    side: impl FnOnce(&mut Ui),
) {
    ui.horizontal(|ui| {
        let width = (ui.available_width() - side_width).max(120.0);
        ui.allocate_ui_with_layout(
            Vec2::new(width, height),
            Layout::top_down(Align::Min),
            |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing.y = 3.0;
                main(ui);
            },
        );
        right_aligned(ui, side);
    });
}

/// A `split_row` on its own card, for result lists. Songs have a cover in front,
/// found by their video id.
pub fn result_row(
    ui: &mut Ui,
    cover: Option<&str>,
    side_width: f32,
    height: f32,
    main: impl FnOnce(&mut Ui),
    side: impl FnOnce(&mut Ui),
) {
    row_frame().show(ui, |ui| {
        let Some(video_id) = cover else {
            return split_row(ui, side_width, height, main, side);
        };
        let size = height.clamp(40.0, 48.0);
        ui.horizontal_top(|ui| {
            cover::show(ui, video_id, size, Quality::Small);
            split_row(ui, side_width, height, main, side);
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::text::{CCursor, CCursorRange};
    use eframe::egui::{Context, Event, Modifiers, PointerButton, Pos2, RawInput, Rect};

    /// Drives one text field the way the window would.
    struct Field {
        ctx: Context,
        value: String,
        time: f64,
    }

    impl Field {
        fn new(value: &str) -> Self {
            let ctx = Context::default();
            setup(&ctx);
            let mut field = Self {
                ctx,
                value: value.to_owned(),
                time: 0.0,
            };
            field.frame(vec![]);
            field
        }

        /// Run a frame. Returns the field, the commands sent and the copied text.
        fn frame(
            &mut self,
            events: Vec<Event>,
        ) -> (Response, Vec<ViewportCommand>, Option<String>) {
            self.time += 0.05;
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::splat(600.0))),
                time: Some(self.time),
                events,
                ..RawInput::default()
            };
            let mut response = None;
            let value = &mut self.value;
            let mut out = self.ctx.run_ui(input, |ui| {
                response = Some(text_input(ui, value, "hint", 200.0).0);
            });
            out.textures_delta.clear();
            let copied = out.platform_output.commands.iter().find_map(|c| match c {
                egui::OutputCommand::CopyText(text) => Some(text.clone()),
                _ => None,
            });
            let commands = out
                .viewport_output
                .values()
                .flat_map(|v| v.commands.clone())
                .collect();
            (response.unwrap(), commands, copied)
        }

        fn click(&mut self, pos: Pos2, button: PointerButton) -> Vec<ViewportCommand> {
            let press = |pressed| Event::PointerButton {
                pos,
                button,
                pressed,
                modifiers: Modifiers::default(),
            };
            self.frame(vec![Event::PointerMoved(pos)]);
            let mut commands = self.frame(vec![press(true)]).1;
            commands.extend(self.frame(vec![]).1);
            commands.extend(self.frame(vec![press(false)]).1);
            commands
        }

        fn select(&mut self, from: usize, to: usize) {
            let (response, ..) = self.frame(vec![]);
            response.request_focus();
            self.frame(vec![]);
            let mut state = TextEditState::load(&self.ctx, response.id).unwrap();
            let range = CCursorRange::two(CCursor::new(from), CCursor::new(to));
            state.cursor.set_char_range(Some(range));
            state.store(&self.ctx, response.id);
        }

        /// Right-click the field, then click down the menu until `wanted` is sent.
        fn choose(&mut self, wanted: &ViewportCommand) {
            let pos = self.frame(vec![]).0.rect.center();
            for step in 1..40 {
                self.click(pos, PointerButton::Secondary);
                self.frame(vec![]);
                let item = pos + Vec2::new(20.0, step as f32 * 5.0);
                if self.click(item, PointerButton::Primary).contains(wanted) {
                    return;
                }
                assert!(self.value == "hello world", "the menu changed the text");
                self.select(0, 5);
            }
            panic!("{wanted:?} is not in the menu");
        }
    }

    #[test]
    fn right_click_menu_copies_the_selection() {
        let mut field = Field::new("hello world");
        field.select(0, 5);
        field.choose(&ViewportCommand::RequestCopy);
        let (response, _, copied) = field.frame(vec![Event::Copy]);
        assert!(response.has_focus());
        assert_eq!(copied.as_deref(), Some("hello"));
    }

    #[test]
    fn right_click_menu_pastes_over_the_selection() {
        let mut field = Field::new("hello world");
        field.select(0, 5);
        field.choose(&ViewportCommand::RequestPaste);
        field.frame(vec![Event::Paste("สวัสดี".into())]);
        assert_eq!(field.value, "สวัสดี world");
        // Typing goes on after the pasted text instead of replacing it.
        field.frame(vec![Event::Text("!".into())]);
        assert_eq!(field.value, "สวัสดี! world");
    }

    #[test]
    fn right_click_focuses_the_field_for_pasting() {
        let mut field = Field::new("");
        let pos = field.frame(vec![]).0.rect.center();
        field.click(pos, PointerButton::Secondary);
        field.frame(vec![Event::Paste("https://youtu.be/x".into())]);
        assert_eq!(field.value, "https://youtu.be/x");
    }
}
