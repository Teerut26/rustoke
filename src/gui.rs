use std::collections::HashSet;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender};
use std::time::Duration;

use eframe::egui::{self, Align, Color32, FontFamily, FontId, Layout, Margin, RichText, Stroke, Vec2};

use crate::audio::{AudioHost, EngineSnapshot};
use crate::config::{self, SPLEETER_2STEMS_MODEL, UVR_MDXNET_9482_MODEL};
use crate::installer;
use crate::lyrics::{self as lrclib, LyricsCandidate};
use crate::media::is_youtube_url;
use crate::model::{Lyrics, PlayMode, SearchResult, Song, SongStatus};
use crate::state::{self, Cmd, GuiQueueItem, Shared, StateDto, DESKTOP_OWNER_NAME};
use egui_phosphor::regular as icons;

// Neutral dark palette with a single accent colour.
const BG: Color32 = Color32::from_rgb(10, 10, 11);
const PANEL: Color32 = Color32::from_rgb(15, 15, 17);
const CARD: Color32 = Color32::from_rgb(21, 21, 23);
const CARD2: Color32 = Color32::from_rgb(28, 28, 32);
const BORDER: Color32 = Color32::from_rgba_premultiplied(18, 18, 18, 18);
const BORDER_STRONG: Color32 = Color32::from_rgba_premultiplied(36, 36, 36, 36);
const TEXT: Color32 = Color32::from_rgb(244, 244, 245);
const MUTED: Color32 = Color32::from_rgb(161, 161, 170);
const DIM: Color32 = Color32::from_rgb(113, 113, 122);
const ACCENT: Color32 = Color32::from_rgb(199, 244, 100);
const ACCENT_INK: Color32 = Color32::from_rgb(16, 16, 17);
const WHITE: Color32 = Color32::from_rgb(255, 255, 255);
const RED: Color32 = Color32::from_rgb(248, 113, 113);

fn configure_fonts(fonts: &mut egui::FontDefinitions) {
    fonts.font_data.insert(
        "noto_thai".to_owned(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/NotoSansThai-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "noto_thai_bold".to_owned(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/NotoSansThai-Bold.ttf"
        ))),
    );
    egui_phosphor::add_to_fonts(fonts, egui_phosphor::Variant::Regular);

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

#[cfg(test)]
mod tests {
    use super::*;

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

fn bold(size: f32) -> FontId {
    FontId::new(size, bold_family())
}

fn alpha(color: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

const LYRICS_RESULTS_HEIGHT: f32 = 360.0;
const ADD_RESULTS_HEIGHT: f32 = 340.0;

/// Fixed-height scrolling list for modal results.
///
/// `egui::Modal` lays out its first frame inside a default-sized area, and an
/// `Area` remembers that size. A plain `ScrollArea` that only had `max_height`
/// therefore got squeezed to whatever little space was left in the modal while
/// the list was still empty, and stayed at the tiny `min_scrolled_height`
/// default once results arrived. Allocating a fixed-size child first gives the
/// list its full height regardless of the modal's current size, so rows are
/// never clipped or squeezed to a sliver.
fn results_panel(
    ui: &mut egui::Ui,
    id_salt: &str,
    height: f32,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), height),
        Layout::top_down(Align::Min),
        |ui| {
            egui::ScrollArea::vertical()
                .id_salt(id_salt)
                .max_height(height)
                .auto_shrink([false, false])
                .show(ui, add_contents);
        },
    );
}

fn results_placeholder(ui: &mut egui::Ui, height: f32, text: &str) {
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), height),
        Layout::centered_and_justified(egui::Direction::TopDown),
        |ui| {
            ui.add(egui::Label::new(RichText::new(text).size(12.0).color(DIM)).wrap());
        },
    );
}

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
    visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(8);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(40, 40, 46);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(40, 40, 46);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(8);
    visuals.widgets.active.bg_fill = ACCENT;
    visuals.widgets.active.weak_bg_fill = ACCENT;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, ACCENT_INK);
    visuals.widgets.active.corner_radius = egui::CornerRadius::same(8);
    visuals.selection.bg_fill = alpha(ACCENT, 45);
    visuals.selection.stroke = Stroke::new(1.0, ACCENT);
    visuals.window_corner_radius = egui::CornerRadius::same(14);

    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.all_styles_mut(|style| {
        style.visuals = visuals.clone();
        style.spacing.item_spacing = Vec2::new(10.0, 8.0);
        style.spacing.button_padding = Vec2::new(14.0, 8.0);
        style.spacing.slider_width = 160.0;
    });
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AddStatusKind {
    Info,
    Ok,
    Error,
}

enum AddMsg {
    Search(Result<Vec<SearchResult>, String>),
    Add {
        video_id: Option<String>,
        mode: PlayMode,
        result: Result<(), String>,
    },
    Link {
        mode: PlayMode,
        result: Result<(), String>,
    },
}

enum AddAction {
    Submit(String),
    Add(SearchResult),
    Close,
}

struct AddSongState {
    open: bool,
    focus_input: bool,
    query: String,
    mode: PlayMode,
    busy: bool,
    status: Option<(String, AddStatusKind)>,
    results: Vec<SearchResult>,
    added: HashSet<String>,
    tx: Sender<AddMsg>,
    rx: Receiver<AddMsg>,
}

impl AddSongState {
    fn new() -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        Self {
            open: false,
            focus_input: false,
            query: String::new(),
            mode: PlayMode::Karaoke,
            busy: false,
            status: None,
            results: Vec::new(),
            added: HashSet::new(),
            tx,
            rx,
        }
    }

    fn set_status(&mut self, text: impl Into<String>, kind: AddStatusKind) {
        self.status = Some((text.into(), kind));
    }
}

#[derive(Clone, Debug)]
struct LyricsTarget {
    song_id: String,
    title: String,
    artist: String,
    duration_secs: Option<f64>,
}

enum LyricsMsg {
    Search(Result<Vec<LyricsCandidate>, String>),
    Reload(Result<Lyrics, String>),
}

enum LyricsAction {
    Close,
    Search,
    Reload,
    Apply(usize),
}

struct LyricsDialog {
    target: LyricsTarget,
    query: String,
    results: Vec<LyricsCandidate>,
    status: Option<(String, AddStatusKind)>,
    busy_search: bool,
    busy_reload: bool,
    tx: Sender<LyricsMsg>,
    rx: Receiver<LyricsMsg>,
}

impl LyricsDialog {
    fn set_status(&mut self, text: impl Into<String>, kind: AddStatusKind) {
        self.status = Some((text.into(), kind));
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PanelTab {
    Queue,
    Qr,
    Settings,
}

pub struct RustokeApp {
    shared: Arc<Shared>,
    _audio: AudioHost,
    fullscreen: bool,
    add: AddSongState,
    lyrics: Option<LyricsDialog>,
    model_input: String,
    model_error: Option<String>,
    panel: Option<PanelTab>,
    video_tex: Option<egui::TextureHandle>,
    video_seq: u64,
    video_song_id: Option<String>,
}

impl RustokeApp {
    pub fn new(shared: Arc<Shared>, audio: AudioHost) -> Self {
        let model_input = shared.demucs_model();
        Self {
            shared,
            _audio: audio,
            fullscreen: false,
            add: AddSongState::new(),
            lyrics: None,
            model_input,
            model_error: None,
            panel: None,
            video_tex: None,
            video_seq: 0,
            video_song_id: None,
        }
    }

    fn poll_add_messages(&mut self) {
        while let Ok(msg) = self.add.rx.try_recv() {
            self.add.busy = false;
            match msg {
                AddMsg::Search(Ok(results)) => {
                    if results.is_empty() {
                        self.add.results.clear();
                        self.add
                            .set_status("ไม่พบผลการค้นหา ลองคำอื่นดูนะ", AddStatusKind::Error);
                    } else {
                        let count = results.len();
                        self.add.results = results;
                        self.add.set_status(
                            format!("พบ {count} เพลง — เลือกเพลงที่ต้องการแล้วกด “+ เข้าคิว”"),
                            AddStatusKind::Info,
                        );
                    }
                }
                AddMsg::Search(Err(err)) => {
                    self.add.results.clear();
                    self.add.set_status(err, AddStatusKind::Error);
                }
                AddMsg::Add {
                    video_id,
                    mode,
                    result,
                } => match result {
                    Ok(()) => {
                        if let Some(vid) = video_id {
                            self.add.added.insert(vid);
                        }
                        let msg = if mode == PlayMode::Video {
                            "เพิ่มเข้าคิวแล้ว ✓ โหมดวิดีโอ: พร้อมสตรีมวิดีโอ"
                        } else if mode == PlayMode::VideoKaraoke {
                            "เพิ่มเข้าคิวแล้ว ✓ โหมดวิดีโอ: กำลังแยกเสียงร้อง"
                        } else {
                            "เพิ่มเข้าคิวแล้ว ✓ กำลังเตรียมเสียงร้อง"
                        };
                        self.add.set_status(msg, AddStatusKind::Ok);
                    }
                    Err(err) => {
                        if let Some(vid) = &video_id {
                            if err.contains("อยู่ในคิวแล้ว") {
                                self.add.added.insert(vid.clone());
                            }
                        }
                        self.add.set_status(err, AddStatusKind::Error);
                    }
                },
                AddMsg::Link { mode, result } => match result {
                    Ok(()) => {
                        self.add.query.clear();
                        self.add.results.clear();
                        let msg = if mode.is_video() {
                            "เพิ่มเข้าคิวแล้ว! โหมดวิดีโอจะสตรีมวิดีโอจาก YouTube..."
                        } else {
                            "เพิ่มเข้าคิวแล้ว! ระบบกำลังดาวน์โหลดและแยกเสียงร้อง..."
                        };
                        self.add.set_status(msg, AddStatusKind::Ok);
                    }
                    Err(err) => self.add.set_status(err, AddStatusKind::Error),
                },
            }
        }
    }

    fn poll_lyrics_messages(&mut self) {
        let mut close = false;
        if let Some(dialog) = self.lyrics.as_mut() {
            while let Ok(msg) = dialog.rx.try_recv() {
                match msg {
                    LyricsMsg::Search(result) => {
                        dialog.busy_search = false;
                        match result {
                            Ok(results) if results.is_empty() => {
                                dialog.results.clear();
                                dialog.set_status(
                                    "ไม่พบเนื้อเพลงจาก LRCLIB — ลองแก้คำค้นหา",
                                    AddStatusKind::Error,
                                );
                            }
                            Ok(results) => {
                                let count = results.len();
                                dialog.results = results;
                                dialog.set_status(
                                    format!("พบ {count} รายการ — เลือกเนื้อเพลงที่ต้องการ"),
                                    AddStatusKind::Ok,
                                );
                            }
                            Err(err) => {
                                dialog.results.clear();
                                dialog.set_status(err, AddStatusKind::Error);
                            }
                        }
                    }
                    LyricsMsg::Reload(result) => {
                        dialog.busy_reload = false;
                        match result {
                            Ok(_) => {
                                close = true;
                                break;
                            }
                            Err(err) => dialog.set_status(err, AddStatusKind::Error),
                        }
                    }
                }
            }
        }
        if close {
            self.lyrics = None;
        }
    }

    fn spawn_lyrics_search(
        &self,
        ctx: &egui::Context,
        tx: Sender<LyricsMsg>,
        query: String,
        duration_secs: Option<f64>,
    ) {
        let shared = self.shared.clone();
        let ctx = ctx.clone();
        self.shared.spawn_bg(async move {
            let result = lrclib::search_lyrics(&shared.http, &query, duration_secs).await;
            let _ = tx.send(LyricsMsg::Search(result));
            ctx.request_repaint();
        });
    }

    fn open_lyrics_dialog(&mut self, ctx: &egui::Context, target: LyricsTarget) {
        let (tx, rx) = std::sync::mpsc::channel();
        let (clean_title, embedded_artist) = lrclib::clean_youtube_title(&target.title);
        let artist = embedded_artist.unwrap_or_else(|| target.artist.clone());
        let query = format!(
            "{} {}",
            clean_title,
            if artist.is_empty() { "" } else { &artist }
        )
        .trim()
        .to_string();
        let duration_secs = target.duration_secs;
        self.lyrics = Some(LyricsDialog {
            target,
            query: query.clone(),
            results: Vec::new(),
            status: Some((
                "กำลังค้นหาเนื้อเพลงจาก LRCLIB...".to_string(),
                AddStatusKind::Info,
            )),
            busy_search: true,
            busy_reload: false,
            tx: tx.clone(),
            rx,
        });
        self.spawn_lyrics_search(ctx, tx, query, duration_secs);
    }

    fn show_lyrics_modal(&mut self, ctx: &egui::Context) {
        let mut action: Option<LyricsAction> = None;
        let modal = {
            let Some(dialog) = self.lyrics.as_mut() else {
                return;
            };
            egui::Modal::new(egui::Id::unique("lyrics_modal"))
                .backdrop_color(Color32::from_black_alpha(190))
                .frame(
                    egui::Frame::new()
                        .fill(CARD)
                        .corner_radius(egui::CornerRadius::same(16))
                        .inner_margin(Margin::same(20))
                        .stroke(Stroke::new(1.0, BORDER_STRONG)),
                )
                .show(ctx, |ui| {
                    ui.set_width(580.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("{} เนื้อเพลง · LRCLIB", icons::MUSIC_NOTES))
                                .font(bold(18.0))
                                .color(TEXT),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let close = egui::Button::new(
                                RichText::new(icons::X).size(12.0).color(MUTED),
                            )
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE)
                            .min_size(Vec2::new(28.0, 28.0));
                            if ui.add(close).on_hover_text("ปิด").clicked() {
                                action = Some(LyricsAction::Close);
                            }
                        });
                    });
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!(
                                "เพลง: {} · {}",
                                dialog.target.title, dialog.target.artist
                            ))
                            .size(11.5)
                            .color(MUTED),
                        )
                        .truncate(),
                    );
                    ui.add_space(8.0);

                    let busy = dialog.busy_search || dialog.busy_reload;
                    ui.horizontal(|ui| {
                        let reload = egui::Button::new(
                            RichText::new(format!(
                                "{} โหลดใหม่อัตโนมัติ",
                                icons::ARROWS_CLOCKWISE
                            ))
                            .size(12.0)
                            .color(TEXT),
                        )
                        .fill(CARD2)
                        .stroke(Stroke::new(1.0, BORDER))
                        .corner_radius(egui::CornerRadius::same(8));
                        if ui
                            .add_enabled(!busy, reload)
                            .on_hover_text("ค้นหาด้วยชื่อเพลง/ศิลปินของเพลงนี้อีกครั้ง")
                            .clicked()
                        {
                            action = Some(LyricsAction::Reload);
                        }
                        ui.label(
                            RichText::new("หรือค้นหาด้วยข้อความเองด้านล่าง")
                                .size(11.0)
                                .color(DIM),
                        );
                    });
                    ui.add_space(8.0);

                    let input = ui.add(
                        egui::TextEdit::singleline(&mut dialog.query)
                            .hint_text("ชื่อเพลง ศิลปิน")
                            .desired_width(f32::INFINITY)
                            .margin(Margin::symmetric(10, 8)),
                    );
                    let enter =
                        input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let can_search = !busy && !dialog.query.trim().is_empty();
                        let search_btn = egui::Button::new(
                            RichText::new(format!("{} ค้นหาเนื้อเพลง", icons::MAGNIFYING_GLASS))
                                .font(bold(12.5))
                                .color(ACCENT_INK),
                        )
                        .fill(ACCENT)
                        .stroke(Stroke::NONE)
                        .corner_radius(egui::CornerRadius::same(8))
                        .min_size(Vec2::new(140.0, 32.0));
                        if ui.add_enabled(can_search, search_btn).clicked()
                            || (enter && can_search)
                        {
                            action = Some(LyricsAction::Search);
                        }
                        if busy {
                            ui.add(egui::Spinner::new().size(13.0));
                            ui.label(
                                RichText::new(if dialog.busy_reload {
                                    "กำลังโหลดเนื้อเพลง..."
                                } else {
                                    "กำลังค้นหา..."
                                })
                                .size(11.5)
                                .color(MUTED),
                            );
                        }
                    });

                    if let Some((msg, kind)) = dialog.status.as_ref() {
                        let color = match kind {
                            AddStatusKind::Info => MUTED,
                            AddStatusKind::Ok => ACCENT,
                            AddStatusKind::Error => RED,
                        };
                        ui.add_space(6.0);
                        ui.add(
                            egui::Label::new(RichText::new(msg).size(12.0).color(color)).wrap(),
                        );
                    }

                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(8.0);
                    results_panel(ui, "lyrics_results_scroll", LYRICS_RESULTS_HEIGHT, |ui| {
                        if dialog.results.is_empty() {
                            results_placeholder(
                                ui,
                                LYRICS_RESULTS_HEIGHT,
                                if busy {
                                    "กำลังค้นหาเนื้อเพลง..."
                                } else {
                                    "ยังไม่มีรายการเนื้อเพลง — ลองแก้คำค้นหาแล้วกดค้นหา"
                                },
                            );
                            return;
                        }
                        for (i, cand) in dialog.results.iter().enumerate() {
                            egui::Frame::new()
                                .fill(CARD2)
                                .corner_radius(egui::CornerRadius::same(10))
                                .inner_margin(Margin::same(10))
                                .stroke(Stroke::new(1.0, BORDER))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let main_w =
                                            (ui.available_width() - 178.0).max(140.0);
                                        ui.allocate_ui_with_layout(
                                            Vec2::new(main_w, 56.0),
                                            Layout::top_down(Align::Min),
                                            |ui| {
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(&cand.track_name)
                                                            .size(13.0)
                                                            .color(TEXT),
                                                    )
                                                    .truncate(),
                                                );
                                                let mut meta = cand.artist_name.clone();
                                                if !cand.album_name.trim().is_empty() {
                                                    meta.push_str(&format!(
                                                        " · {}",
                                                        cand.album_name
                                                    ));
                                                }
                                                if let Some(d) = cand.duration_secs {
                                                    meta.push_str(&format!(
                                                        " · {}",
                                                        fmt_time(d)
                                                    ));
                                                }
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(meta)
                                                            .size(11.0)
                                                            .color(MUTED),
                                                    )
                                                    .truncate(),
                                                );
                                                let mut detail = if cand.has_synced() {
                                                    format!(
                                                        "ซิงค์ {} บรรทัด",
                                                        cand.synced.len()
                                                    )
                                                } else {
                                                    format!(
                                                        "เนื้อเพลงธรรมดา {} บรรทัด",
                                                        cand.plain
                                                            .as_deref()
                                                            .unwrap_or("")
                                                            .lines()
                                                            .count()
                                                    )
                                                };
                                                if let Some(id) = cand.id {
                                                    detail.push_str(&format!(" · #{id}"));
                                                }
                                                ui.label(
                                                    RichText::new(detail)
                                                        .size(10.5)
                                                        .color(DIM),
                                                );
                                            },
                                        );
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                let apply = egui::Button::new(
                                                    RichText::new("ใช้เนื้อเพลงนี้")
                                                        .size(12.0)
                                                        .color(ACCENT_INK),
                                                )
                                                .fill(ACCENT)
                                                .stroke(Stroke::NONE)
                                                .corner_radius(
                                                    egui::CornerRadius::same(8),
                                                )
                                                .min_size(Vec2::new(112.0, 32.0));
                                                if ui
                                                    .add_enabled(!busy, apply)
                                                    .clicked()
                                                {
                                                    action =
                                                        Some(LyricsAction::Apply(i));
                                                }
                                                let (label, fg, bg) = if cand.has_synced()
                                                {
                                                    ("ซิงค์", ACCENT, alpha(ACCENT, 18))
                                                } else {
                                                    ("plain", MUTED, alpha(MUTED, 16))
                                                };
                                                badge(ui, label, fg, bg);
                                            },
                                        );
                                    });
                                });
                            ui.add_space(6.0);
                        }
                    });
                })
        };

        if modal.should_close() && action.is_none() {
            action = Some(LyricsAction::Close);
        }
        match action {
            Some(LyricsAction::Close) => self.lyrics = None,
            Some(LyricsAction::Search) => {
                let mut start = None;
                if let Some(dialog) = self.lyrics.as_mut() {
                    if !dialog.busy_search && !dialog.busy_reload {
                        let query = dialog.query.trim().to_string();
                        if query.is_empty() {
                            dialog.set_status(
                                "กรุณาพิมพ์ชื่อเพลงหรือศิลปินก่อนค้นหา",
                                AddStatusKind::Error,
                            );
                        } else {
                            dialog.busy_search = true;
                            dialog.results.clear();
                            dialog.set_status(
                                "กำลังค้นหาเนื้อเพลงจาก LRCLIB...",
                                AddStatusKind::Info,
                            );
                            start = Some((
                                dialog.tx.clone(),
                                query,
                                dialog.target.duration_secs,
                            ));
                        }
                    }
                }
                if let Some((tx, query, duration_secs)) = start {
                    self.spawn_lyrics_search(ctx, tx, query, duration_secs);
                }
            }
            Some(LyricsAction::Reload) => {
                let spawn_info = if let Some(dialog) = self.lyrics.as_mut() {
                    if dialog.busy_search || dialog.busy_reload {
                        None
                    } else {
                        dialog.busy_reload = true;
                        dialog.set_status(
                            "กำลังโหลดเนื้อเพลงอัตโนมัติจาก LRCLIB...",
                            AddStatusKind::Info,
                        );
                        Some((dialog.target.song_id.clone(), dialog.tx.clone()))
                    }
                } else {
                    None
                };
                if let Some((song_id, tx)) = spawn_info {
                    let shared = self.shared.clone();
                    let ctx = ctx.clone();
                    self.shared.spawn_bg(async move {
                        let result = shared.reload_song_lyrics(&song_id).await;
                        let _ = tx.send(LyricsMsg::Reload(result));
                        ctx.request_repaint();
                    });
                }
            }
            Some(LyricsAction::Apply(idx)) => {
                let apply_info = self.lyrics.as_ref().and_then(|d| {
                    d.results
                        .get(idx)
                        .map(|c| (d.target.song_id.clone(), c.to_lyrics()))
                });
                if let Some((song_id, lyrics)) = apply_info {
                    match self.shared.set_song_lyrics(&song_id, lyrics) {
                        Ok(()) => self.lyrics = None,
                        Err(err) => {
                            if let Some(dialog) = self.lyrics.as_mut() {
                                dialog.set_status(err, AddStatusKind::Error);
                            }
                        }
                    }
                }
            }
            None => {}
        }
    }

    fn submit_add_query(&mut self, ctx: &egui::Context, raw: String) {
        if self.add.busy {
            return;
        }
        let q = raw.trim().to_string();
        if q.is_empty() {
            self.add
                .set_status("พิมพ์ชื่อเพลงหรือวางลิงก์ YouTube ก่อนนะ", AddStatusKind::Error);
            return;
        }
        self.add.busy = true;
        let mode = self.add.mode;
        let shared = self.shared.clone();
        let tx = self.add.tx.clone();
        let ctx = ctx.clone();
        if is_youtube_url(&q) {
            self.add
                .set_status("กำลังตรวจสอบลิงก์ YouTube...", AddStatusKind::Info);
            self.shared.spawn_bg(async move {
                let result = match shared.resolve_link(&q).await {
                    Ok(meta) => shared.enqueue_desktop(meta, mode).map(|_| ()),
                    Err(err) => Err(err),
                };
                let _ = tx.send(AddMsg::Link { mode, result });
                ctx.request_repaint();
            });
        } else {
            self.add.results.clear();
            self.add
                .set_status("กำลังค้นหา YouTube...", AddStatusKind::Info);
            self.shared.spawn_bg(async move {
                let result = shared.search(&q).await;
                let _ = tx.send(AddMsg::Search(result));
                ctx.request_repaint();
            });
        }
    }

    fn add_search_result(&mut self, ctx: &egui::Context, result: SearchResult) {
        if self.add.busy {
            return;
        }
        self.add.busy = true;
        let mode = self.add.mode;
        let query = self.add.query.clone();
        if mode.is_video() {
            self.add.set_status(
                format!(
                    "กำลังค้นหาวิดีโอ “{} karaoke”...",
                    truncate_chars(&query, 40)
                ),
                AddStatusKind::Info,
            );
        } else {
            self.add.set_status(
                format!("กำลังเพิ่ม “{}” เข้าคิว...", truncate_chars(&result.title, 48)),
                AddStatusKind::Info,
            );
        }
        let video_id = Some(result.video_id.clone());
        let shared = self.shared.clone();
        let tx = self.add.tx.clone();
        let ctx = ctx.clone();
        self.shared.spawn_bg(async move {
            let result = if mode.is_video() {
                match shared
                    .resolve_karaoke_meta(&result, Some(query.as_str()))
                    .await
                {
                    Ok(meta) => shared.enqueue_desktop(meta, mode).map(|_| ()),
                    Err(err) => Err(err),
                }
            } else {
                shared.enqueue_desktop(result, mode).map(|_| ())
            };
            let _ = tx.send(AddMsg::Add {
                video_id,
                mode,
                result,
            });
            ctx.request_repaint();
        });
    }

    fn show_add_modal(&mut self, ctx: &egui::Context) {
        let AddSongState {
            open,
            focus_input,
            query,
            mode,
            busy,
            status,
            results,
            added,
            ..
        } = &mut self.add;
        let is_url = is_youtube_url(query);
        let mut action: Option<AddAction> = None;

        let modal = egui::Modal::new(egui::Id::unique("add_song_modal"))
            .backdrop_color(Color32::from_black_alpha(190))
            .frame(
                egui::Frame::new()
                    .fill(CARD)
                    .corner_radius(egui::CornerRadius::same(16))
                    .inner_margin(Margin::same(20))
                    .stroke(Stroke::new(1.0, BORDER_STRONG)),
            )
            .show(ctx, |ui| {
                ui.set_width(540.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("เพิ่มเพลงเข้าคิว").font(bold(18.0)).color(TEXT));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let close = egui::Button::new(RichText::new(icons::X).size(12.0).color(MUTED))
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE)
                            .min_size(Vec2::new(28.0, 28.0));
                        if ui.add(close).on_hover_text("ปิด").clicked() {
                            action = Some(AddAction::Close);
                        }
                    });
                });
                ui.label(
                    RichText::new(format!(
                        "เพิ่มในชื่อ {} · เครื่องหลักเพิ่มได้ไม่จำกัด",
                        DESKTOP_OWNER_NAME
                    ))
                    .size(12.0)
                    .color(MUTED),
                );
                ui.add_space(10.0);

                let input = ui.add(
                    egui::TextEdit::singleline(query)
                        .hint_text("ค้นหาชื่อเพลง หรือวางลิงก์ YouTube")
                        .desired_width(f32::INFINITY)
                        .margin(Margin::symmetric(12, 10)),
                );
                if *focus_input {
                    input.request_focus();
                    *focus_input = false;
                }
                let enter =
                    input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("โหมด").size(12.0).color(MUTED));
                    for (label, m) in [
                        ("คาราโอเกะ", PlayMode::Karaoke),
                        ("วิดีโอ", PlayMode::Video),
                        ("วิดีโอ + ตัดเสียงร้อง", PlayMode::VideoKaraoke),
                    ] {
                        let selected = *mode == m;
                        let btn = egui::Button::new(
                            RichText::new(label)
                                .size(12.0)
                                .color(if selected { ACCENT_INK } else { MUTED }),
                        )
                        .fill(if selected { ACCENT } else { Color32::TRANSPARENT })
                        .stroke(Stroke::new(
                            1.0,
                            if selected { Color32::TRANSPARENT } else { BORDER },
                        ))
                        .corner_radius(egui::CornerRadius::same(7));
                        if ui
                            .add(btn)
                            .on_hover_text(m.label())
                            .clicked()
                        {
                            *mode = m;
                        }
                    }
                });
                if mode.is_video() {
                    ui.label(
                        RichText::new(
                            "โหมดวิดีโอ: สตรีมวิดีโอจาก YouTube โดยค้นหาแบบเติมคำว่า “karaoke” ต่อท้ายอัตโนมัติ (ไม่มีเนื้อเพลง)",
                        )
                        .size(11.0)
                        .color(DIM),
                    );
                }

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let label = if *busy {
                        if is_url { "กำลังเพิ่ม..." } else { "กำลังค้นหา..." }
                    } else if is_url {
                        "เพิ่มจากลิงก์"
                    } else {
                        "ค้นหา"
                    };
                    let submit = egui::Button::new(
                        RichText::new(label).font(bold(14.0)).color(ACCENT_INK),
                    )
                    .fill(ACCENT)
                    .stroke(Stroke::NONE)
                    .corner_radius(egui::CornerRadius::same(8))
                    .min_size(Vec2::new(140.0, 38.0));
                    if ui.add_enabled(!*busy, submit).clicked() || (enter && !*busy) {
                        action = Some(AddAction::Submit(query.clone()));
                    }
                    ui.label(
                        RichText::new("รองรับ YouTube (ค้นหาหรือวางลิงก์)")
                            .size(11.5)
                            .color(DIM),
                    );
                });

                if let Some((msg, kind)) = status.as_ref() {
                    let color = match kind {
                        AddStatusKind::Info => MUTED,
                        AddStatusKind::Ok => ACCENT,
                        AddStatusKind::Error => RED,
                    };
                    ui.add_space(6.0);
                    ui.add(egui::Label::new(RichText::new(msg).size(13.0).color(color)).wrap());
                }

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(8.0);
                let is_busy = *busy;
                results_panel(ui, "add_results_scroll", ADD_RESULTS_HEIGHT, |ui| {
                    if results.is_empty() {
                        results_placeholder(
                            ui,
                            ADD_RESULTS_HEIGHT,
                            if is_busy {
                                "กำลังค้นหาเพลง..."
                            } else {
                                "พิมพ์ชื่อเพลงหรือวางลิงก์ YouTube แล้วกดค้นหา"
                            },
                        );
                        return;
                    }
                    for r in results.iter() {
                        let already = added.contains(&r.video_id);
                        let mut add_clicked = false;
                        egui::Frame::new()
                            .fill(CARD2)
                            .corner_radius(egui::CornerRadius::same(10))
                            .inner_margin(Margin::same(10))
                            .stroke(Stroke::new(1.0, BORDER))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let main_w = (ui.available_width() - 108.0).max(120.0);
                                    ui.allocate_ui_with_layout(
                                        Vec2::new(main_w, 40.0),
                                        Layout::top_down(Align::Min),
                                        |ui| {
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(&r.title)
                                                        .size(13.5)
                                                        .color(TEXT),
                                                )
                                                .truncate(),
                                            );
                                            let mut meta = if r.artist.is_empty() {
                                                "YouTube".to_string()
                                            } else {
                                                r.artist.clone()
                                            };
                                            if let Some(d) = r.duration_secs {
                                                meta.push_str(&format!(
                                                    " · {}",
                                                    fmt_time(d)
                                                ));
                                            }
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(meta)
                                                        .size(11.5)
                                                        .color(MUTED),
                                                )
                                                .truncate(),
                                            );
                                        },
                                    );
                                    ui.with_layout(
                                        Layout::right_to_left(Align::Center),
                                        |ui| {
                                            let label = if already {
                                                format!("เพิ่มแล้ว {}", icons::CHECK)
                                            } else if *busy {
                                                "กำลังเพิ่ม...".to_string()
                                            } else {
                                                "+ เข้าคิว".to_string()
                                            };
                                            let (fg, fill) = if already {
                                                (ACCENT, alpha(ACCENT, 22))
                                            } else if *busy {
                                                (MUTED, CARD)
                                            } else {
                                                (ACCENT_INK, ACCENT)
                                            };
                                            let btn = egui::Button::new(
                                                RichText::new(label)
                                                    .size(12.5)
                                                    .color(fg),
                                            )
                                            .fill(fill)
                                            .stroke(Stroke::NONE)
                                            .corner_radius(egui::CornerRadius::same(8))
                                            .min_size(Vec2::new(92.0, 32.0));
                                            if ui
                                                .add_enabled(!already && !*busy, btn)
                                                .clicked()
                                            {
                                                add_clicked = true;
                                            }
                                        },
                                    );
                                });
                            });
                        if add_clicked {
                            action = Some(AddAction::Add(r.clone()));
                        }
                        ui.add_space(6.0);
                    }
                });
            });

        if modal.should_close() || matches!(action, Some(AddAction::Close)) {
            *open = false;
        }
        match action {
            Some(AddAction::Submit(q)) => self.submit_add_query(ctx, q),
            Some(AddAction::Add(r)) => self.add_search_result(ctx, r),
            Some(AddAction::Close) | None => {}
        }
    }
}

fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max).collect();
        out.push('…');
        out
    }
}

impl eframe::App for RustokeApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        self.poll_add_messages();
        self.poll_lyrics_messages();

        // Keyboard shortcuts: F11 fullscreen, Space play/pause (not while typing or in a modal).
        if ctx.input(|i| i.key_pressed(egui::Key::F11)) {
            self.fullscreen = !self.fullscreen;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
        }
        if !self.add.open
            && self.lyrics.is_none()
            && !ctx.egui_wants_keyboard_input()
            && ctx.input(|i| i.key_pressed(egui::Key::Space))
        {
            let snap = self.shared.engine.snapshot();
            if snap.has_track {
                self.shared.engine.toggle_play();
            }
        }

        let engine = self.shared.engine.snapshot();
        let dto = self.shared.state_dto("");
        let (queue, failed, current) = state::gui_queue_snapshot(&self.shared);

        // Reset the video texture when the current song changes / ends.
        let current_id = current.as_ref().map(|s| s.id.clone());
        if self.video_song_id != current_id {
            self.video_song_id = current_id;
            self.video_seq = 0;
            self.video_tex = None;
        }
        if current.as_ref().is_some_and(|s| s.mode.is_video()) {
            if let Some(frame) = self.shared.video.take_frame_if_new(self.video_seq) {
                let image = egui::ColorImage::from_rgb([frame.width, frame.height], &frame.rgb);
                self.video_seq = frame.seq;
                match &mut self.video_tex {
                    Some(tex) => tex.set(image, egui::TextureOptions::LINEAR),
                    None => {
                        self.video_tex = Some(ctx.load_texture(
                            "rustoke_video_frame",
                            image,
                            egui::TextureOptions::LINEAR,
                        ));
                    }
                }
            }
        }
        let video_error = self.shared.video.error();
        let current_mode = current.as_ref().map(|s| s.mode);

        let mut open_add = false;
        let mut open_lyrics: Option<LyricsTarget> = None;
        let mut panel = self.panel;
        egui::Panel::top("top_bar")
            .frame(
                egui::Frame::new()
                    .fill(BG)
                    .inner_margin(Margin::symmetric(20, 10)),
            )
            .resizable(false)
            .show(ui, |ui| {
                if top_bar(ui, queue.len(), &mut panel) {
                    open_add = true;
                }
            });

        if let Some(tab) = panel {
            let shared = self.shared.clone();
            egui::Panel::right("side_panel")
                .resizable(false)
                .exact_size(360.0)
                .frame(
                    egui::Frame::new()
                        .fill(PANEL)
                        .inner_margin(Margin::same(16))
                        .stroke(Stroke::new(1.0, BORDER)),
                )
                .show(ui, |ui| {
                    side_panel(
                        ui,
                        tab,
                        &shared,
                        &dto,
                        &queue,
                        &failed,
                        &engine,
                        current_mode,
                        &mut self.model_input,
                        &mut self.model_error,
                        &mut panel,
                        &mut open_lyrics,
                    );
                });
        }
        self.panel = panel;

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BG)
                    .inner_margin(Margin::symmetric(28, 18)),
            )
            .show(ui, |ui| {
                stage(
                    ui,
                    &self.shared,
                    &engine,
                    current.as_ref(),
                    &queue,
                    &dto,
                    &mut open_add,
                    &mut open_lyrics,
                    self.video_tex.as_ref(),
                    video_error.as_deref(),
                );
            });

        if open_add {
            self.add.open = true;
            self.add.focus_input = true;
        }
        if self.add.open {
            self.show_add_modal(&ctx);
        }
        if let Some(target) = open_lyrics {
            self.open_lyrics_dialog(&ctx, target);
        }
        if self.lyrics.is_some() {
            self.show_lyrics_modal(&ctx);
        }

        let delay = if engine.playing || engine.has_track {
            Duration::from_millis(33)
        } else {
            Duration::from_millis(200)
        };
        ctx.request_repaint_after(delay);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        BG.to_normalized_gamma_f32()
    }
}

fn tab_btn(ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
    ui.add(
        egui::Button::new(
            RichText::new(label)
                .size(12.5)
                .color(if active { ACCENT } else { MUTED }),
        )
        .fill(if active {
            alpha(ACCENT, 16)
        } else {
            Color32::TRANSPARENT
        })
        .stroke(Stroke::new(
            1.0,
            if active {
                alpha(ACCENT, 50)
            } else {
                Color32::TRANSPARENT
            },
        ))
        .corner_radius(egui::CornerRadius::same(8))
        .min_size(Vec2::new(0.0, 30.0)),
    )
}

fn top_bar(ui: &mut egui::Ui, queue_len: usize, panel: &mut Option<PanelTab>) -> bool {
    let mut open_add = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(icons::CIRCLE).size(9.0).color(ACCENT));
        ui.label(RichText::new("RUSTOKE").font(bold(17.0)).color(TEXT));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let add_btn =
                egui::Button::new(RichText::new(format!("{} เพิ่มเพลง", icons::PLUS)).font(bold(13.0)).color(ACCENT_INK))
                    .fill(ACCENT)
                    .stroke(Stroke::NONE)
                    .corner_radius(egui::CornerRadius::same(8))
                    .min_size(Vec2::new(116.0, 32.0));
            if ui
                .add(add_btn)
                .on_hover_text("ค้นหาเพลงจาก YouTube หรือวางลิงก์เพื่อเพิ่มเข้าคิว")
                .clicked()
            {
                open_add = true;
            }
            ui.add_space(8.0);
            if tab_btn(ui, "ตั้งค่า", *panel == Some(PanelTab::Settings)).clicked() {
                *panel = if *panel == Some(PanelTab::Settings) {
                    None
                } else {
                    Some(PanelTab::Settings)
                };
            }
            if tab_btn(ui, "QR", *panel == Some(PanelTab::Qr)).clicked() {
                *panel = if *panel == Some(PanelTab::Qr) {
                    None
                } else {
                    Some(PanelTab::Qr)
                };
            }
            if tab_btn(ui, &format!("คิว {queue_len}"), *panel == Some(PanelTab::Queue)).clicked()
            {
                *panel = if *panel == Some(PanelTab::Queue) {
                    None
                } else {
                    Some(PanelTab::Queue)
                };
            }
        });
    });
    open_add
}

fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(CARD)
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(Margin::same(14))
        .stroke(Stroke::new(1.0, BORDER))
}

/// Preset Demucs models (name, Thai description).
const DEMUCS_PRESETS: &[(&str, &str)] = &[
    ("htdemucs", "ค่าเริ่มต้น — สมดุลคุณภาพและความเร็ว"),
    ("htdemucs_ft", "คุณภาพสูงสุด — ช้ากว่าค่าเริ่มต้นประมาณ 4 เท่า"),
    ("htdemucs_6s", "แยก 6 stems (ร้อง/เบส/กลอง/เปียโน/กีตาร์/อื่น ๆ)"),
    ("mdx_extra_q", "quantized — เบาและเร็วขึ้น คุณภาพต่ำกว่า htdemucs"),
    ("mdx_q", "quantized เล็กที่สุด — เร็วและเบาที่สุด"),
    ("mdx_extra", "MDX extra — คุณภาพสูงกว่าแบบ quantized แต่ช้ากว่า"),
    ("hdemucs_mmi", "รุ่นก่อนหน้า — เร็วกว่าแต่คุณภาพต่ำกว่า htdemucs"),
];

/// Sherpa-ONNX source-separation models (shown in the same model selector).
const SHERPA_PRESETS: &[(&str, &str)] = &[
    (
        SPLEETER_2STEMS_MODEL,
        "Spleeter 2-stems (Sherpa-ONNX) — เร็วมาก แยก 2 stems ร้อง/ดนตรี",
    ),
    (
        UVR_MDXNET_9482_MODEL,
        "UVR_MDXNET_9482 (Sherpa-ONNX) — คุณภาพสูงกว่าแต่ช้ากว่า Spleeter",
    ),
];

fn demucs_model_section(
    ui: &mut egui::Ui,
    shared: &Arc<Shared>,
    model_input: &mut String,
    error: &mut Option<String>,
) {
    let current = shared.demucs_model();
    let current_label = config::model_display_name(&current);
    ui.horizontal(|ui| {
        ui.label(RichText::new("โมเดลแยกเสียง").font(bold(13.5)).color(TEXT));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            badge(ui, &current_label, ACCENT, alpha(ACCENT, 18));
        });
    });
    ui.add_space(4.0);

    let mut chosen: Option<String> = None;
    egui::ComboBox::from_id_salt("demucs_model_preset")
        .selected_text(RichText::new(&current_label).size(12.5).color(TEXT))
        .width(ui.available_width())
        .show_ui(ui, |ui| {
            for (name, desc) in DEMUCS_PRESETS.iter().chain(SHERPA_PRESETS.iter()) {
                let selected = current == *name;
                let label = config::model_display_name(name);
                if ui
                    .selectable_label(selected, label)
                    .on_hover_text(*desc)
                    .clicked()
                    && !selected
                {
                    chosen = Some((*name).to_string());
                }
            }
        });

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let edit_w = (ui.available_width() - 58.0).max(120.0);
        let resp = ui.add(
            egui::TextEdit::singleline(model_input)
                .hint_text("หรือพิมพ์ชื่อโมเดลเอง")
                .desired_width(edit_w)
                .margin(Margin::symmetric(10, 7)),
        );
        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let apply_btn = egui::Button::new(RichText::new("ใช้").font(bold(12.0)).color(ACCENT_INK))
            .fill(ACCENT)
            .stroke(Stroke::NONE)
            .corner_radius(egui::CornerRadius::same(8))
            .min_size(Vec2::new(48.0, 30.0));
        if ui
            .add(apply_btn)
            .on_hover_text("ใช้โมเดลนี้กับเพลงถัดไป")
            .clicked()
            || enter
        {
            chosen = Some(model_input.trim().to_string());
        }
    });

    let desc = DEMUCS_PRESETS
        .iter()
        .chain(SHERPA_PRESETS.iter())
        .find(|(name, _)| *name == current)
        .map(|(_, desc)| *desc)
        .unwrap_or("โมเดลกำหนดเอง");
    ui.label(RichText::new(desc).size(11.0).color(MUTED));
    ui.add(
        egui::Label::new(
            RichText::new(
                "ใช้กับเพลงถัดไปทันที (เพลงที่กำลังแยกเสียงอยู่ใช้โมเดลเดิม) · ครั้งแรกที่ใช้โมเดลใหม่ ระบบจะติดตั้ง/ดาวน์โหลดโมเดลอัตโนมัติ ต้องต่ออินเทอร์เน็ต",
            )
            .size(10.5)
            .color(DIM),
        )
        .wrap(),
    );
    if let Some(err) = error.as_ref() {
        ui.label(RichText::new(format!("{} {err}", icons::WARNING)).size(11.0).color(RED));
    }

    if let Some(name) = chosen {
        match shared.set_demucs_model(&name) {
            Ok(saved) => {
                *model_input = saved;
                *error = None;
            }
            Err(e) => *error = Some(e),
        }
    }
}

fn side_panel(
    ui: &mut egui::Ui,
    tab: PanelTab,
    shared: &Arc<Shared>,
    dto: &StateDto,
    queue: &[GuiQueueItem],
    failed: &[GuiQueueItem],
    engine: &EngineSnapshot,
    current_mode: Option<PlayMode>,
    model_input: &mut String,
    model_error: &mut Option<String>,
    panel: &mut Option<PanelTab>,
    open_lyrics: &mut Option<LyricsTarget>,
) {
    let title = match tab {
        PanelTab::Queue => "คิว",
        PanelTab::Qr => "QR Code",
        PanelTab::Settings => "ตั้งค่า",
    };
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).font(bold(15.0)).color(TEXT));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let close = egui::Button::new(RichText::new(icons::X).size(11.0).color(DIM))
                .fill(Color32::TRANSPARENT)
                .stroke(Stroke::NONE)
                .min_size(Vec2::new(26.0, 26.0));
            if ui.add(close).on_hover_text("ปิดแผง").clicked() {
                *panel = None;
            }
        });
    });
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(10.0);

    match tab {
        PanelTab::Queue => panel_queue(ui, shared, queue, failed, open_lyrics),
        PanelTab::Qr => panel_qr(ui, dto),
        PanelTab::Settings => {
            panel_settings(ui, shared, engine, current_mode, model_input, model_error);
        }
    }
}

fn panel_queue(
    ui: &mut egui::Ui,
    shared: &Arc<Shared>,
    queue: &[GuiQueueItem],
    failed: &[GuiQueueItem],
    open_lyrics: &mut Option<LyricsTarget>,
) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("คิวถัดไป").font(bold(14.0)).color(TEXT));
        ui.label(
            RichText::new(format!("· {} เพลง", queue.len()))
                .size(12.0)
                .color(DIM),
        );
    });
    ui.label(RichText::new("สลับรอบละ 1 เพลง/คน").size(11.0).color(DIM));
    ui.add_space(8.0);

    let scroll_h = (ui.available_height() - 4.0).max(120.0);
    egui::ScrollArea::vertical()
        .id_salt("queue_scroll")
        .auto_shrink([false, false])
        .max_height(scroll_h)
        .show(ui, |ui| {
            if queue.is_empty() && failed.is_empty() {
                ui.add_space(18.0);
                ui.label(RichText::new("ยังไม่มีเพลงในคิว").size(13.0).color(MUTED));
            }
            let mut remove_id: Option<String> = None;
            for (idx, item) in queue.iter().enumerate() {
                queue_row(ui, idx, item, false, &mut remove_id, open_lyrics);
            }
            if !failed.is_empty() {
                ui.add_space(6.0);
                ui.label(
                    RichText::new("เพิ่มเพลงไม่สำเร็จ")
                        .font(bold(12.0))
                        .color(RED),
                );
                for item in failed {
                    queue_row(ui, 0, item, true, &mut remove_id, open_lyrics);
                }
            }
            if let Some(id) = remove_id {
                let _ = shared.remove_song("", &id, true);
            }
        });
}

fn queue_row(
    ui: &mut egui::Ui,
    idx: usize,
    item: &GuiQueueItem,
    is_failed: bool,
    remove_id: &mut Option<String>,
    open_lyrics: &mut Option<LyricsTarget>,
) {
    let (status_text, fg, bg) = status_visual(item);
    ui.horizontal(|ui| {
        if !is_failed {
            ui.label(
                RichText::new(format!("{:02}", idx + 1))
                    .font(bold(11.0))
                    .color(DIM),
            );
        } else {
            ui.label(RichText::new(icons::WARNING).size(12.0).color(RED));
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            badge(ui, &status_text, fg, bg);
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(&item.title)
                            .size(13.0)
                            .color(if is_failed { RED } else { TEXT }),
                    )
                    .truncate(),
                );
            });
        });
    });
    ui.horizontal(|ui| {
        let mut meta = format!(
            "{} · {} · เพิ่มโดย {}",
            item.mode.short_label(),
            if item.artist.is_empty() { "YouTube" } else { &item.artist },
            item.owner_name
        );
        if let Some(d) = item.duration_secs {
            meta.push_str(&format!(" · {}", fmt_time(d)));
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let btn = egui::Button::new(RichText::new(icons::X).size(11.0).color(DIM))
                .fill(Color32::TRANSPARENT)
                .stroke(Stroke::NONE)
                .min_size(Vec2::new(24.0, 20.0));
            if ui.add(btn).on_hover_text("ลบเพลงนี้").clicked() {
                *remove_id = Some(item.id.clone());
            }
            if !is_failed && !item.mode.is_video() {
                let lyrics_btn = egui::Button::new(
                    RichText::new(icons::MUSIC_NOTE).size(11.0).color(MUTED),
                )
                .fill(Color32::TRANSPARENT)
                .stroke(Stroke::NONE)
                .min_size(Vec2::new(24.0, 20.0));
                if ui
                    .add(lyrics_btn)
                    .on_hover_text("ค้นหา / เปลี่ยนเนื้อเพลง")
                    .clicked()
                {
                    *open_lyrics = Some(LyricsTarget {
                        song_id: item.id.clone(),
                        title: item.title.clone(),
                        artist: item.artist.clone(),
                        duration_secs: item.duration_secs,
                    });
                }
            }
            if let Some(err) = item.status.error() {
                let short: String = err.chars().take(60).collect();
                ui.add(
                    egui::Label::new(RichText::new(short).size(10.5).color(RED)).truncate(),
                )
                .on_hover_text(err);
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add(
                    egui::Label::new(RichText::new(meta).size(11.0).color(MUTED))
                        .truncate(),
                );
            });
        });
    });
    ui.add_space(4.0);
    ui.separator();
    ui.add_space(4.0);
}

fn panel_qr(ui: &mut egui::Ui, dto: &StateDto) {
    let tunnel_url = dto.server.tunnel_url.clone();
    let tunnel_failed = dto.server.tunnel_error.is_some()
        || dto.server.tunnel_status.contains("ปิด")
        || dto.server.tunnel_status.contains("LAN");
    let qr_target: Option<(String, bool)> = match &tunnel_url {
        Some(url) => Some((url.clone(), true)),
        None if tunnel_failed => Some((dto.server.local_url.clone(), false)),
        None => None,
    };

    ui.label(RichText::new("เพิ่มเพลงจากมือถือ").font(bold(14.0)).color(TEXT));
    ui.add_space(10.0);
    match qr_target {
        Some((url, is_tunnel)) => {
            ui.vertical_centered(|ui| {
                draw_qr(ui, &url, 184.0);
                ui.add_space(10.0);
                if is_tunnel {
                    ui.label(RichText::new("Cloudflare Quick Tunnel").size(12.0).color(ACCENT));
                } else {
                    ui.label(RichText::new("Wi-Fi / LAN (สำรอง)").size(12.0).color(MUTED));
                    if let Some(err) = &dto.server.tunnel_error {
                        let short: String = err.chars().take(110).collect();
                        ui.add(
                            egui::Label::new(RichText::new(short).size(10.5).color(DIM)).wrap(),
                        );
                    }
                }
                ui.add_space(4.0);
                ui.label(RichText::new("สแกนเพื่อเพิ่มเพลงเข้าคิว").size(11.5).color(MUTED));
                ui.add_space(2.0);
                ui.add(egui::Label::new(RichText::new(&url).size(10.5).color(DIM)).wrap());
            });
        }
        None => {
            ui.vertical_centered(|ui| {
                ui.add_space(24.0);
                ui.add(egui::Spinner::new().size(26.0));
                ui.add_space(8.0);
                ui.label(
                    RichText::new(&dto.server.tunnel_status)
                        .size(12.0)
                        .color(MUTED),
                );
                ui.label(
                    RichText::new("QR Code จะแสดงอัตโนมัติเมื่อได้ลิงก์")
                        .size(11.0)
                        .color(DIM),
                );
                ui.add_space(24.0);
            });
        }
    }

    ui.add_space(12.0);
    ui.separator();
    ui.add_space(10.0);
    let (status_text, dot) = if dto.server.tunnel_url.is_some() {
        ("Cloudflare Tunnel ออนไลน์".to_string(), ACCENT)
    } else if tunnel_failed {
        ("LAN / localhost".to_string(), MUTED)
    } else {
        (dto.server.tunnel_status.clone(), MUTED)
    };
    ui.horizontal(|ui| {
        ui.label(RichText::new(icons::CIRCLE).size(8.0).color(dot));
        ui.label(RichText::new(status_text).size(11.5).color(MUTED));
    });
    ui.add_space(4.0);
    ui.label(
        RichText::new(format!("คิวต่อคน {} เพลง", dto.me.limit))
            .size(11.5)
            .color(DIM),
    );
}

fn panel_settings(
    ui: &mut egui::Ui,
    shared: &Arc<Shared>,
    engine: &EngineSnapshot,
    current_mode: Option<PlayMode>,
    model_input: &mut String,
    model_error: &mut Option<String>,
) {
    let scroll_h = ui.available_height().max(120.0);
    egui::ScrollArea::vertical()
        .id_salt("settings_scroll")
        .auto_shrink([false, false])
        .max_height(scroll_h)
        .show(ui, |ui| {
            demucs_model_section(ui, shared, model_input, model_error);
            ui.add_space(12.0);
            ui.separator();
            ui.add_space(12.0);
            youtube_login_section(ui, shared);
            ui.add_space(12.0);
            ui.separator();
            ui.add_space(12.0);
            ui.label(RichText::new("เสียงและเอฟเฟกต์").font(bold(13.5)).color(TEXT));
            ui.add_space(6.0);
            let enabled = engine.has_track && current_mode.is_some();
            effects_panel(ui, shared, engine, enabled, current_mode);
        });
}

fn youtube_login_section(ui: &mut egui::Ui, shared: &Arc<Shared>) {
    let st = shared.youtube_auth_dto();
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("ล็อกอิน YouTube (แบบ Smart TV)")
                .font(bold(13.5))
                .color(TEXT),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let (label, fg, bg) = match st.phase.as_str() {
                "logged_in" => ("ล็อกอินแล้ว", ACCENT, alpha(ACCENT, 18)),
                "error" => ("ผิดพลาด", RED, alpha(RED, 20)),
                "starting" | "waiting_code" | "finishing" => {
                    ("กำลังล็อกอิน", ACCENT, alpha(ACCENT, 14))
                }
                _ => ("ยังไม่ล็อกอิน", MUTED, alpha(MUTED, 16)),
            };
            badge(ui, label, fg, bg);
        });
    });
    ui.add_space(4.0);
    ui.add(
        egui::Label::new(
            RichText::new(
                "ใช้บัญชี YouTube ผ่าน InnerTube โดยตรง (ไม่ใช้ yt-dlp) — ล็อกอินด้วยโค้ดจาก Smart TV ไม่ต้องส่งรหัสผ่านให้แอป และจำไว้จนกว่าจะออกจากระบบ",
            )
            .size(10.5)
            .color(DIM),
        )
        .wrap(),
    );
    ui.add_space(6.0);

    match st.phase.as_str() {
        "starting" => {
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(13.0));
                ui.label(
                    RichText::new("กำลังขอรหัสล็อกอินจาก Google...")
                        .size(12.0)
                        .color(MUTED),
                );
            });
        }
        "waiting_code" => {
            let code = st.user_code.unwrap_or_default();
            let url = st
                .verification_url
                .unwrap_or_else(|| "https://www.google.com/device".to_string());
            card_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("1) เปิดลิงก์นี้บนมือถือหรือคอม แล้วกรอกโค้ดด้านล่าง")
                        .size(11.0)
                        .color(MUTED),
                );
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(&url)
                            .size(12.0)
                            .color(ACCENT)
                            .monospace(),
                    );
                    if ui.add(small_btn("เปิด")).clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(url.clone()));
                    }
                    if ui.add(small_btn("คัดลอกลิงก์")).clicked() {
                        ui.ctx().copy_text(url.clone());
                    }
                });
                ui.add_space(8.0);
                ui.label(
                    RichText::new(
                        "2) กรอกโค้ดนี้ (หน้าจอ Google จะบอกว่าเป็นคำขอสำหรับ YouTube on TV)",
                    )
                    .size(11.0)
                    .color(MUTED),
                );
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(&code)
                                .font(FontId::monospace(22.0))
                                .color(TEXT)
                                .strong(),
                        )
                        .selectable(true),
                    );
                    if ui.add(small_btn("คัดลอกโค้ด")).clicked() {
                        ui.ctx().copy_text(code.clone());
                    }
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(12.0));
                ui.label(
                    RichText::new("รอการยืนยันจากบัญชี Google...")
                        .size(11.5)
                        .color(MUTED),
                );
            });
            ui.add_space(6.0);
            if ui.add(small_btn("ยกเลิก")).clicked() {
                shared.cancel_youtube_login();
            }
        }
        "finishing" => {
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(13.0));
                ui.label(
                    RichText::new("กำลังรับคุกกี้ YouTube และบันทึกเซสชัน...")
                        .size(12.0)
                        .color(MUTED),
                );
            });
        }
        "logged_in" => {
            ui.label(
                RichText::new("ค้นหาและดาวน์โหลดจะใช้บัญชี YouTube นี้จนกว่าจะออกจากระบบ")
                    .size(11.0)
                    .color(MUTED),
            );
            ui.add_space(6.0);
            if ui.add(small_btn("ออกจากระบบ")).clicked() {
                shared.logout_youtube();
            }
        }
        "error" => {
            if let Some(err) = st.error.as_ref() {
                ui.add(
                    egui::Label::new(
                        RichText::new(format!("{} {err}", icons::WARNING))
                            .size(11.0)
                            .color(RED),
                    )
                    .wrap(),
                );
            }
            ui.add_space(6.0);
            if ui.add(small_btn("ลองอีกครั้ง")).clicked() {
                shared.start_youtube_login();
            }
        }
        _ => {
            if ui.add(small_btn("ล็อกอินด้วยโค้ดจาก TV")).clicked() {
                shared.start_youtube_login();
            }
        }
    }
    ui.add_space(4.0);
    ui.label(
        RichText::new("ข้อมูลล็อกอินเก็บไว้ในเครื่องเท่านั้น (อ่านได้เฉพาะผู้ใช้ของคุณ)")
            .size(10.0)
            .color(DIM),
    );
}

fn small_btn(text: &str) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.to_string()).size(12.5).color(TEXT))
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(egui::CornerRadius::same(7))
        .min_size(Vec2::new(28.0, 26.0))
}

fn effects_panel(
    ui: &mut egui::Ui,
    shared: &Arc<Shared>,
    engine: &EngineSnapshot,
    enabled: bool,
    current_mode: Option<PlayMode>,
) {

    // Key shift
    ui.horizontal(|ui| {
        ui.label(RichText::new("คีย์").size(12.0).color(MUTED));
        let pitch = engine.pitch_semitones.round() as i32;
        if ui.add_enabled(enabled, small_btn(icons::MINUS)).clicked() {
            shared.engine.set_pitch((pitch - 1).clamp(-6, 6) as f32);
        }
        ui.add_sized(
            Vec2::new(36.0, 26.0),
            egui::Label::new(
                RichText::new(format!("{:+.0}", pitch))
                    .font(bold(13.0))
                    .color(if pitch == 0 { TEXT } else { ACCENT }),
            ),
        );
        if ui.add_enabled(enabled, small_btn("+")).clicked() {
            shared.engine.set_pitch((pitch + 1).clamp(-6, 6) as f32);
        }
        if pitch != 0 && ui.add_enabled(enabled, small_btn("0")).clicked() {
            shared.engine.set_pitch(0.0);
        }
    });

    ui.add_space(4.0);
    // Speed
    ui.horizontal(|ui| {
        ui.label(RichText::new("ความเร็ว").size(12.0).color(MUTED));
        let speed = (engine.speed * 100.0).round() / 100.0;
        if ui.add_enabled(enabled, small_btn(icons::MINUS)).clicked() {
            shared.engine.set_speed((speed - 0.05).clamp(0.5, 1.5));
        }
        ui.add_sized(
            Vec2::new(48.0, 26.0),
            egui::Label::new(
                RichText::new(format!("x{:.2}", speed))
                    .font(bold(13.0))
                    .color(if (speed - 1.0).abs() < 0.001 { TEXT } else { ACCENT }),
            ),
        );
        if ui.add_enabled(enabled, small_btn("+")).clicked() {
            shared.engine.set_speed((speed + 0.05).clamp(0.5, 1.5));
        }
        if (speed - 1.0).abs() > 0.001 && ui.add_enabled(enabled, small_btn("1x")).clicked()
        {
            shared.engine.set_speed(1.0);
        }
    });

    ui.add_space(8.0);
    if current_mode.is_some_and(|m| !m.cuts_vocals()) {
        ui.label(
            RichText::new("โหมดวิดีโอ (ไม่ตัดเสียง): เล่นเสียงต้นฉบับจากวิดีโอ")
                .size(11.5)
                .color(DIM),
        );
    } else {
        // Vocal / karaoke
        let karaoke = engine.vocal_gain < 0.01;
        ui.horizontal(|ui| {
            let karaoke_btn = egui::Button::new(
                RichText::new(format!("{} คาราโอเกะ", icons::MICROPHONE))
                    .size(12.0)
                    .color(if karaoke { ACCENT_INK } else { MUTED }),
            )
            .fill(if karaoke { ACCENT } else { Color32::TRANSPARENT })
            .stroke(Stroke::new(
                1.0,
                if karaoke { Color32::TRANSPARENT } else { BORDER },
            ))
            .corner_radius(egui::CornerRadius::same(7));
            if ui
                .add_enabled(enabled, karaoke_btn)
                .on_hover_text("ตัดเสียงร้องออก")
                .clicked()
            {
                shared.engine.set_vocal_gain(0.0);
            }
            let original_btn = egui::Button::new(
                RichText::new(format!("{} เสียงต้นฉบับ", icons::MICROPHONE_STAGE))
                    .size(12.0)
                    .color(if !karaoke { ACCENT_INK } else { MUTED }),
            )
            .fill(if !karaoke { ACCENT } else { Color32::TRANSPARENT })
            .stroke(Stroke::new(
                1.0,
                if !karaoke { Color32::TRANSPARENT } else { BORDER },
            ))
            .corner_radius(egui::CornerRadius::same(7));
            if ui
                .add_enabled(enabled, original_btn)
                .on_hover_text("เปิดเสียงร้องต้นฉบับ")
                .clicked()
            {
                shared.engine.set_vocal_gain(1.0);
            }
        });

        ui.add_space(8.0);
        // Vocal level
        ui.horizontal(|ui| {
            ui.label(RichText::new("เสียงร้อง").size(12.0).color(MUTED));
            let mut vocal_pct = (engine.vocal_gain * 100.0).clamp(0.0, 150.0);
            ui.spacing_mut().slider_width = (ui.available_width() - 44.0).max(80.0);
            if ui
                .add_enabled(
                    enabled,
                    egui::Slider::new(&mut vocal_pct, 0.0..=100.0).show_value(false),
                )
                .changed()
            {
                shared.engine.set_vocal_gain(vocal_pct / 100.0);
            }
            ui.label(RichText::new(format!("{:.0}%", vocal_pct)).size(11.0).color(MUTED));
        });
    }

    ui.add_space(4.0);
    // Master volume
    ui.horizontal(|ui| {
        ui.label(RichText::new("เสียง").size(12.0).color(MUTED));
        let mut vol_pct = (engine.volume * 100.0).clamp(0.0, 100.0);
        ui.spacing_mut().slider_width = (ui.available_width() - 44.0).max(80.0);
        if ui
            .add(egui::Slider::new(&mut vol_pct, 0.0..=100.0).show_value(false))
            .changed()
        {
            shared.engine.set_volume(vol_pct / 100.0);
        }
        ui.label(RichText::new(format!("{:.0}%", vol_pct)).size(11.0).color(MUTED));
    });
}

fn badge(ui: &mut egui::Ui, text: &str, fg: Color32, bg: Color32) {
    egui::Frame::new()
        .fill(bg)
        .corner_radius(egui::CornerRadius::same(20))
        .inner_margin(Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(10.5).color(fg).strong());
        });
}

fn status_visual(item: &GuiQueueItem) -> (String, Color32, Color32) {
    let elapsed = item
        .elapsed_secs
        .map(|s| format!(" · {}", fmt_time(s as f64)))
        .unwrap_or_default();
    match item.status {
        SongStatus::Ready => ("พร้อมเล่น".to_string(), ACCENT, alpha(ACCENT, 18)),
        SongStatus::Queued => ("รอคิว".to_string(), MUTED, alpha(MUTED, 16)),
        SongStatus::Downloading => {
            let pct = item
                .progress_pct
                .map(|p| format!(" {p}%"))
                .unwrap_or_default();
            (
                format!("กำลังโหลด{pct}{elapsed}"),
                ACCENT,
                alpha(ACCENT, 14),
            )
        }
        SongStatus::Separating => (
            format!("กำลังแยกเสียงร้อง{elapsed}"),
            ACCENT,
            alpha(ACCENT, 14),
        ),
        SongStatus::FetchingLyrics => (
            format!("กำลังโหลดเนื้อเพลง{elapsed}"),
            ACCENT,
            alpha(ACCENT, 14),
        ),
        SongStatus::Failed(_) => ("ล้มเหลว".to_string(), RED, alpha(RED, 20)),
    }
}

fn draw_qr(ui: &mut egui::Ui, data: &str, size: f32) {
    match qrcode::QrCode::new(data.as_bytes()) {
        Ok(code) => {
            let colors = code.to_colors();
            let width = code.width();
            let quiet = 2usize;
            let total = (width + quiet * 2) as f32;
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, egui::CornerRadius::same(10), WHITE);
            let cell = size / total;
            let origin = rect.min + Vec2::splat(cell * quiet as f32);
            let dark = Color32::from_rgb(10, 10, 11);
            for y in 0..width {
                for x in 0..width {
                    if colors[y * width + x] == qrcode::Color::Dark {
                        let r = egui::Rect::from_min_size(
                            origin + Vec2::new(x as f32 * cell, y as f32 * cell),
                            Vec2::splat(cell + 0.25),
                        );
                        painter.rect_filled(r, egui::CornerRadius::ZERO, dark);
                    }
                }
            }
        }
        Err(_) => {
            ui.label(RichText::new("สร้าง QR Code ไม่สำเร็จ").size(12.0).color(RED));
        }
    }
}

fn stage(
    ui: &mut egui::Ui,
    shared: &Arc<Shared>,
    engine: &EngineSnapshot,
    current: Option<&Song>,
    queue: &[GuiQueueItem],
    dto: &StateDto,
    open_add: &mut bool,
    open_lyrics: &mut Option<LyricsTarget>,
    video_tex: Option<&egui::TextureHandle>,
    video_error: Option<&str>,
) {
    if let Some(song) = current {
        // Pin the transport bar to the bottom of the stage; lyrics/video take the
        // remaining space above it instead of leaving a large empty area.
        egui::Panel::bottom("stage_transport")
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(BG)
                    .inner_margin(Margin::symmetric(0, 4)),
            )
            .show(ui, |ui| {
                transport(ui, shared, engine, true);
            });

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if !song.mode.is_video() {
                    let lyrics_btn = egui::Button::new(
                        RichText::new(format!("{} เนื้อเพลง", icons::MUSIC_NOTE))
                            .size(11.5)
                            .color(MUTED),
                    )
                    .fill(Color32::TRANSPARENT)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(egui::CornerRadius::same(7))
                    .min_size(Vec2::new(0.0, 26.0));
                    if ui
                        .add(lyrics_btn)
                        .on_hover_text("ค้นหา / โหลดเนื้อเพลงใหม่จาก LRCLIB")
                        .clicked()
                    {
                        *open_lyrics = Some(LyricsTarget {
                            song_id: song.id.clone(),
                            title: song.title.clone(),
                            artist: song.artist.clone(),
                            duration_secs: song.duration_secs,
                        });
                    }
                } else {
                    badge(
                        ui,
                        song.mode.short_label(),
                        ACCENT,
                        alpha(ACCENT, 18),
                    );
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!("{} · {}", song.title, song.artist))
                                .size(12.5)
                                .color(DIM),
                        )
                        .truncate(),
                    );
                });
            });
        });
        ui.add_space(8.0);
        if song.mode.is_video() {
            draw_video(ui, video_tex, video_error);
        } else {
            ui.vertical_centered(|ui| {
                draw_lyrics(ui, &song.lyrics, engine.position_secs);
            });
        }
    } else {
        idle_view(ui, shared, dto, queue, engine, open_add);
    }
}

fn draw_video(
    ui: &mut egui::Ui,
    video_tex: Option<&egui::TextureHandle>,
    video_error: Option<&str>,
) {
    let avail = ui.available_size();
    let avail_w = avail.x.max(160.0);
    let avail_h = (avail.y - 12.0).max(120.0);
    let aspect = 16.0 / 9.0;
    let mut w = avail_w;
    let mut h = w / aspect;
    if h > avail_h {
        h = avail_h;
        w = h * aspect;
    }
    ui.add_space(((avail_h - h) * 0.35).max(0.0));
    ui.vertical_centered(|ui| {
        if let Some(tex) = video_tex {
            ui.add(egui::Image::new(egui::load::SizedTexture::new(
                tex.id(),
                Vec2::new(w, h),
            )));
            if let Some(err) = video_error {
                ui.add_space(6.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(format!("{} วิดีโอ: {err}", icons::WARNING))
                            .size(11.5)
                            .color(RED),
                    )
                    .wrap(),
                );
            }
        } else {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), egui::Sense::hover());
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, egui::CornerRadius::same(12), CARD);
            let msg = video_error.unwrap_or("กำลังโหลดวิดีโอจาก YouTube...");
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                msg,
                FontId::proportional(14.0),
                if video_error.is_some() { RED } else { MUTED },
            );
        }
    });
}

fn idle_view(
    ui: &mut egui::Ui,
    shared: &Arc<Shared>,
    dto: &StateDto,
    queue: &[GuiQueueItem],
    engine: &EngineSnapshot,
    open_add: &mut bool,
) {
    ui.add_space(84.0);
    ui.label(RichText::new(icons::CIRCLE).size(9.0).color(ACCENT));
    ui.add_space(10.0);
    ui.label(RichText::new("พร้อมร้องเพลง").font(bold(30.0)).color(TEXT));
    ui.add_space(8.0);
    if dto.server.tunnel_url.is_some() {
        ui.label(
            RichText::new("ค้นหา YouTube ในโปรแกรม หรือสแกน QR Code เพื่อเพิ่มเพลงจากมือถือ")
                .size(13.5)
                .color(MUTED),
        );
    } else {
        ui.label(
            RichText::new("ค้นหา YouTube ในโปรแกรม หรือสแกน QR Code เพื่อเพิ่มเพลงจากมือถือ")
                .size(13.5)
                .color(MUTED),
        );
    }
    ui.add_space(20.0);
    let add_btn = egui::Button::new(
        RichText::new(format!("{} เพิ่มเพลงในโปรแกรม", icons::PLUS))
            .font(bold(14.0))
            .color(ACCENT_INK),
    )
    .fill(ACCENT)
    .stroke(Stroke::NONE)
    .corner_radius(egui::CornerRadius::same(10))
    .min_size(Vec2::new(210.0, 42.0));
    if ui.add(add_btn).clicked() {
        *open_add = true;
    }

    if !queue.is_empty() {
        let ready = queue
            .iter()
            .filter(|s| matches!(s.status, SongStatus::Ready))
            .count();
        let working = queue
            .iter()
            .filter(|s| {
                matches!(
                    s.status,
                    SongStatus::Downloading | SongStatus::Separating | SongStatus::FetchingLyrics
                )
            })
            .count();
        ui.add_space(16.0);
        ui.label(
            RichText::new(format!(
                "ในคิว {} เพลง · พร้อมเล่น {} · กำลังเตรียม {}",
                queue.len(),
                ready,
                working
            ))
            .size(11.5)
            .color(DIM),
        );
        if working > 0 {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(12.0));
                ui.label(
                    RichText::new("กำลังเตรียมเสียงร้อง เพลงแรกจะเริ่มอัตโนมัติเมื่อพร้อม")
                        .size(11.5)
                        .color(MUTED),
                );
            });
        }
    }

    // Dependency warnings (shown once the background check has completed).
    let deps = &dto.server.deps;
    if deps.checked {
        let mut missing = Vec::new();
        if !deps.ffmpeg {
            missing.push("ไม่พบ ffmpeg — ดาวน์โหลด/แปลงเสียงจะไม่ทำงาน (ติดตั้ง ffmpeg)");
        }
        let current_model = shared.demucs_model();
        if config::sherpa_model(&current_model).is_some() {
            if !installer::sherpa_available() {
                missing.push("ไม่พบ Sherpa-ONNX — แยกเสียงร้อง/ดนตรีด้วย Spleeter/UVR ไม่ได้");
            }
        } else if !deps.demucs {
            missing.push("ไม่พบ Demucs — แยกเสียงร้อง/ดนตรีไม่ได้ (ติดตั้ง demucs)");
        }
        if !deps.cloudflared && !dto.server.tunnel_status.contains("ปิด") {
            missing.push("ไม่พบ cloudflared — เปิด Cloudflare Quick Tunnel ไม่ได้ (ใช้ LAN แทนได้)");
        }
        if !missing.is_empty() {
            ui.add_space(18.0);
            card_frame().show(ui, |ui| {
                ui.set_max_width(520.0);
                for m in missing {
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!("{} {m}", icons::WARNING)).size(12.0).color(MUTED),
                        )
                        .wrap(),
                    );
                }
            });
        }

        // Auto-install progress / retry panel.
        let install = &dto.server.install;
        if install.status == "installing" {
            ui.add_space(10.0);
            card_frame().show(ui, |ui| {
                ui.set_max_width(520.0);
                ui.horizontal(|ui| {
                    ui.add(egui::Spinner::new().size(14.0));
                    ui.add(
                        egui::Label::new(RichText::new(&install.message).size(12.0).color(TEXT))
                            .wrap(),
                    );
                });
                ui.add_space(6.0);
                ui.add(
                    egui::ProgressBar::new(install.progress as f32 / 100.0)
                        .fill(ACCENT)
                        .desired_width(480.0),
                );
                if let Some(detail) = install.detail.as_deref().filter(|d| !d.is_empty()) {
                    ui.add_space(4.0);
                    ui.add(
                        egui::Label::new(RichText::new(detail).size(10.5).color(MUTED))
                            .truncate(),
                    );
                }
                ui.add_space(6.0);
                let cancel_btn =
                    egui::Button::new(RichText::new("ยกเลิกการติดตั้ง").size(12.0).color(MUTED));
                if ui.add(cancel_btn).clicked() {
                    shared.cancel_install();
                }
            });
        } else if install.status == "failed" {
            ui.add_space(10.0);
            egui::Frame::new()
                .fill(CARD)
                .corner_radius(egui::CornerRadius::same(12))
                .inner_margin(Margin::same(14))
                .stroke(Stroke::new(1.0, alpha(RED, 70)))
                .show(ui, |ui| {
                    ui.set_max_width(520.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!("{} {}", icons::WARNING, install.message)).size(12.0).color(RED),
                        )
                        .wrap(),
                    );
                    if let Some(err) = install.error.as_deref().filter(|e| !e.is_empty()) {
                        ui.add_space(4.0);
                        ui.add(
                            egui::Label::new(RichText::new(err).size(11.0).color(MUTED)).wrap(),
                        );
                    }
                    ui.add_space(6.0);
                    let retry_btn = egui::Button::new(
                        RichText::new("ลองติดตั้งอีกครั้ง").size(12.0).color(ACCENT_INK),
                    )
                    .fill(ACCENT)
                    .stroke(Stroke::NONE)
                    .corner_radius(egui::CornerRadius::same(8));
                    if ui.add(retry_btn).clicked() {
                        let _ = shared.start_install();
                    }
                });
        }
        if engine.null_output {
            ui.add_space(8.0);
            ui.label(
                RichText::new("โหมดทดสอบเสียง (ไม่พบอุปกรณ์เสียงออก) — คิวจะเล่นต่อแบบไม่มีเสียง")
                    .size(11.0).color(DIM),
            );
        }
        if let Some(err) = &engine.device_error {
            ui.add_space(8.0);
            let short: String = err.chars().take(140).collect();
            ui.label(RichText::new(format!("{} อุปกรณ์เสียงมีปัญหา: {short}", icons::WARNING)).size(11.0).color(RED));
        }
    }
}

fn draw_lyrics(ui: &mut egui::Ui, lyrics: &Lyrics, position_secs: f64) {
    if !lyrics.synced.is_empty() {
        let pos_ms = (position_secs.max(0.0) * 1000.0) as i64;
        let upto = lyrics.synced.partition_point(|l| l.t_ms <= pos_ms + 20);
        let active: Option<usize> = if upto == 0 { None } else { Some(upto - 1) };

        let (start, end) = match active {
            Some(a) => (a.saturating_sub(2), (a + 3).min(lyrics.synced.len())),
            None => (0, 5.min(lyrics.synced.len())),
        };
        ui.add_space(6.0);
        for i in start..end {
            let line = &lyrics.synced[i];
            let is_active = active == Some(i);
            if is_active {
                ui.add_space(10.0);
                ui.add(
                    egui::Label::new(RichText::new(&line.text).font(bold(32.0)).color(ACCENT))
                        .wrap(),
                );
                ui.add_space(10.0);
            } else {
                let is_next = active.map(|a| i == a + 1).unwrap_or(i == 0);
                let color = if is_next { TEXT } else { DIM };
                let size = if is_next { 19.0 } else { 16.0 };
                ui.add(
                    egui::Label::new(RichText::new(&line.text).size(size).color(color)).wrap(),
                );
            }
            ui.add_space(6.0);
        }
    } else if let Some(plain) = lyrics.plain.as_deref().filter(|p| !p.trim().is_empty()) {
        let h = (ui.available_height() - 10.0).max(80.0);
        egui::ScrollArea::vertical()
            .id_salt("plain_lyrics")
            .auto_shrink([false, false])
            .max_height(h)
            .show(ui, |ui| {
                for line in plain.lines() {
                    if line.trim().is_empty() {
                        ui.add_space(6.0);
                    } else {
                        ui.label(RichText::new(line).size(17.0).color(TEXT));
                    }
                }
            });
    } else {
        ui.add_space(40.0);
        ui.label(
            RichText::new("ไม่พบเนื้อเพลงสำหรับเพลงนี้")
                .size(17.0)
                .color(MUTED),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new("กดปุ่ม “เนื้อเพลง” ด้านบนเพื่อค้นหา/โหลดใหม่จาก LRCLIB")
                .size(12.0)
                .color(DIM),
        );
    }
}

fn transport(
    ui: &mut egui::Ui,
    shared: &Arc<Shared>,
    engine: &EngineSnapshot,
    has_current: bool,
) {
    let enabled = engine.has_track && has_current;
    let dur = engine.duration_secs.max(0.01);
    let mut pos = engine.position_secs.clamp(0.0, dur);

    ui.horizontal(|ui| {
        ui.label(RichText::new(fmt_time(pos)).size(11.5).color(DIM));
        let remaining = (ui.available_width() - 86.0).max(80.0);
        ui.spacing_mut().slider_width = remaining;
        let resp = ui.add_enabled(
            enabled,
            egui::Slider::new(&mut pos, 0.0..=dur).show_value(false),
        );
        if resp.changed() {
            shared.engine.seek(pos);
        }
        ui.label(
            RichText::new(fmt_time(engine.duration_secs))
                .size(11.5)
                .color(DIM),
        );
    });

    ui.add_space(2.0);
    ui.vertical_centered(|ui| {
        ui.horizontal(|ui| {
            let restart = egui::Button::new(RichText::new(icons::ARROW_COUNTER_CLOCKWISE).size(14.0).color(MUTED))
                .fill(Color32::TRANSPARENT)
                .stroke(Stroke::NONE)
                .min_size(Vec2::new(38.0, 38.0));
            if ui
                .add_enabled(enabled, restart)
                .on_hover_text("เริ่มใหม่")
                .clicked()
            {
                shared.engine.seek(0.0);
                if engine.paused && engine.has_track && !engine.ended {
                    shared.engine.play();
                }
            }

            let label = if engine.playing {
                format!("{} หยุดชั่วคราว", icons::PAUSE)
            } else {
                format!("{} เล่น", icons::PLAY)
            };
            let play_btn = egui::Button::new(
                RichText::new(label).font(bold(14.5)).color(ACCENT_INK),
            )
            .fill(ACCENT)
            .stroke(Stroke::NONE)
            .corner_radius(egui::CornerRadius::same(10))
            .min_size(Vec2::new(150.0, 40.0));
            if ui.add_enabled(enabled, play_btn).clicked() {
                shared.engine.toggle_play();
            }

            let skip = egui::Button::new(RichText::new(icons::SKIP_FORWARD).size(14.0).color(MUTED))
                .fill(Color32::TRANSPARENT)
                .stroke(Stroke::NONE)
                .min_size(Vec2::new(38.0, 38.0));
            if ui
                .add_enabled(has_current, skip)
                .on_hover_text("ข้ามไปเพลงถัดไปในคิว")
                .clicked()
            {
                let _ = shared.cmd_tx.send(Cmd::Skip);
            }
        });
    });
}

fn fmt_time(secs: f64) -> String {
    let total = secs.max(0.0).round() as u64;
    format!("{}:{:02}", total / 60, total % 60)
}
