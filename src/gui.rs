use std::collections::HashSet;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender};
use std::time::Duration;

use eframe::egui::{self, Align, Color32, FontFamily, FontId, Layout, Margin, RichText, Stroke, Vec2};

use crate::audio::{AudioHost, EngineSnapshot};
use crate::media::is_youtube_url;
use crate::model::{Lyrics, SearchResult, Song, SongStatus};
use crate::state::{self, Cmd, GuiQueueItem, Shared, StateDto, DESKTOP_OWNER_NAME};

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

fn bold_family() -> FontFamily {
    FontFamily::Name("bold".into())
}

fn bold(size: f32) -> FontId {
    FontId::new(size, bold_family())
}

fn alpha(color: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

pub fn setup(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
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

    let prop = fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default();
    prop.insert(0, "noto_thai".to_owned());
    let mono = fonts.families.entry(FontFamily::Monospace).or_default();
    mono.push("noto_thai".to_owned());

    let mut bold_list = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    bold_list.insert(0, "noto_thai_bold".to_owned());
    fonts.families.insert(bold_family(), bold_list);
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
        result: Result<(), String>,
    },
    Link(Result<(), String>),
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
    model_input: String,
    model_error: Option<String>,
    panel: Option<PanelTab>,
}

impl RustokeApp {
    pub fn new(shared: Arc<Shared>, audio: AudioHost) -> Self {
        let model_input = shared.demucs_model();
        Self {
            shared,
            _audio: audio,
            fullscreen: false,
            add: AddSongState::new(),
            model_input,
            model_error: None,
            panel: None,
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
                AddMsg::Add { video_id, result } => match result {
                    Ok(()) => {
                        if let Some(vid) = video_id {
                            self.add.added.insert(vid);
                        }
                        self.add.set_status(
                            "เพิ่มเข้าคิวแล้ว ✓ กำลังเตรียมเสียงร้อง",
                            AddStatusKind::Ok,
                        );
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
                AddMsg::Link(result) => match result {
                    Ok(()) => {
                        self.add.query.clear();
                        self.add.results.clear();
                        self.add.set_status(
                            "เพิ่มเข้าคิวแล้ว! ระบบกำลังดาวน์โหลดและแยกเสียงร้อง...",
                            AddStatusKind::Ok,
                        );
                    }
                    Err(err) => self.add.set_status(err, AddStatusKind::Error),
                },
            }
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
        let shared = self.shared.clone();
        let tx = self.add.tx.clone();
        let ctx = ctx.clone();
        if is_youtube_url(&q) {
            self.add
                .set_status("กำลังตรวจสอบลิงก์ YouTube...", AddStatusKind::Info);
            self.shared.spawn_bg(async move {
                let result = match shared.resolve_link(&q).await {
                    Ok(meta) => shared.enqueue_desktop(meta).map(|_| ()),
                    Err(err) => Err(err),
                };
                let _ = tx.send(AddMsg::Link(result));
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
        self.add.set_status(
            format!("กำลังเพิ่ม “{}” เข้าคิว...", truncate_chars(&result.title, 48)),
            AddStatusKind::Info,
        );
        let video_id = Some(result.video_id.clone());
        let shared = self.shared.clone();
        let tx = self.add.tx.clone();
        let ctx = ctx.clone();
        self.shared.spawn_bg(async move {
            let result = shared.enqueue_desktop(result).map(|_| ());
            let _ = tx.send(AddMsg::Add { video_id, result });
            ctx.request_repaint();
        });
    }

    fn show_add_modal(&mut self, ctx: &egui::Context) {
        let AddSongState {
            open,
            focus_input,
            query,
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
                        let close = egui::Button::new(RichText::new("✕").size(12.0).color(MUTED))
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

                if !results.is_empty() {
                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(8.0);
                    let scroll_h = (results.len() as f32 * 62.0).min(340.0);
                    egui::ScrollArea::vertical()
                        .id_salt("add_results_scroll")
                        .max_height(scroll_h)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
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
                                                        "เพิ่มแล้ว ✓"
                                                    } else if *busy {
                                                        "กำลังเพิ่ม..."
                                                    } else {
                                                        "+ เข้าคิว"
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
                }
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

        // Keyboard shortcuts: F11 fullscreen, Space play/pause (not while typing or in a modal).
        if ctx.input(|i| i.key_pressed(egui::Key::F11)) {
            self.fullscreen = !self.fullscreen;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
        }
        if !self.add.open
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

        let mut open_add = false;
        egui::Panel::top("top_bar")
            .frame(
                egui::Frame::new()
                    .fill(PANEL)
                    .inner_margin(Margin::symmetric(20, 12))
                    .stroke(Stroke::new(1.0, BORDER)),
            )
            .resizable(false)
            .show(ui, |ui| {
                if top_bar(ui, &dto) {
                    open_add = true;
                }
            });

        egui::Panel::right("side_panel")
            .resizable(false)
            .exact_size(380.0)
            .frame(
                egui::Frame::new()
                    .fill(PANEL)
                    .inner_margin(Margin::same(14))
                    .stroke(Stroke::new(1.0, BORDER)),
            )
            .show(ui, |ui| {
                sidebar(
                    ui,
                    &self.shared,
                    &dto,
                    &queue,
                    &failed,
                    &mut self.model_input,
                    &mut self.model_error,
                );
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BG)
                    .inner_margin(Margin::symmetric(28, 20)),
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
                );
            });

        if open_add {
            self.add.open = true;
            self.add.focus_input = true;
        }
        if self.add.open {
            self.show_add_modal(&ctx);
        }

        let delay = if engine.playing || engine.has_track {
            Duration::from_millis(50)
        } else {
            Duration::from_millis(200)
        };
        ctx.request_repaint_after(delay);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        BG.to_normalized_gamma_f32()
    }
}

fn top_bar(ui: &mut egui::Ui, dto: &StateDto) -> bool {
    let mut open_add = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new("●").size(10.0).color(ACCENT));
        ui.label(RichText::new("RUSTOKE").font(bold(18.0)).color(TEXT));
        ui.label(RichText::new("คาราโอเกะปาร์ตี้").size(12.0).color(DIM));
        ui.add_space(14.0);
        let add_btn = egui::Button::new(
            RichText::new("＋ เพิ่มเพลง").font(bold(13.5)).color(ACCENT_INK),
        )
        .fill(ACCENT)
        .stroke(Stroke::NONE)
        .corner_radius(egui::CornerRadius::same(8))
        .min_size(Vec2::new(120.0, 34.0));
        if ui
            .add(add_btn)
            .on_hover_text("ค้นหาเพลงจาก YouTube หรือวางลิงก์เพื่อเพิ่มเข้าคิว")
            .clicked()
        {
            open_add = true;
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(format!("คิวต่อคน {} เพลง", dto.me.limit))
                    .size(12.0)
                    .color(DIM),
            );
            ui.add_space(6.0);
            let (text, dot) = if dto.server.tunnel_url.is_some() {
                ("Cloudflare Tunnel ออนไลน์".to_string(), ACCENT)
            } else if dto.server.tunnel_error.is_some()
                || dto.server.tunnel_status.contains("ปิด")
                || dto.server.tunnel_status.contains("LAN")
            {
                ("LAN / localhost".to_string(), MUTED)
            } else {
                (dto.server.tunnel_status.clone(), MUTED)
            };
            ui.label(RichText::new(text).size(12.0).color(MUTED));
            ui.label(RichText::new("●").size(9.0).color(dot));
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

fn demucs_model_card(
    ui: &mut egui::Ui,
    shared: &Arc<Shared>,
    model_input: &mut String,
    error: &mut Option<String>,
) {
    let current = shared.demucs_model();
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(RichText::new("โมเดลแยกเสียง").font(bold(14.0)).color(TEXT));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                badge(ui, &current, ACCENT, alpha(ACCENT, 20));
            });
        });
        ui.add_space(4.0);

        let mut chosen: Option<String> = None;
        egui::ComboBox::from_id_salt("demucs_model_preset")
            .selected_text(RichText::new(&current).size(12.5).color(TEXT))
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for (name, desc) in DEMUCS_PRESETS {
                    let selected = current == *name;
                    if ui
                        .selectable_label(selected, *name)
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
            let edit_w = (ui.available_width() - 62.0).max(120.0);
            let resp = ui.add(
                egui::TextEdit::singleline(model_input)
                    .hint_text("หรือพิมพ์ชื่อโมเดลเอง")
                    .desired_width(edit_w)
                    .margin(Margin::symmetric(10, 7)),
            );
            let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let apply_btn = egui::Button::new(RichText::new("ใช้").font(bold(12.5)).color(ACCENT_INK))
                .fill(ACCENT)
                .stroke(Stroke::NONE)
                .corner_radius(egui::CornerRadius::same(8))
                .min_size(Vec2::new(52.0, 30.0));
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
            .find(|(name, _)| *name == current)
            .map(|(_, desc)| *desc)
            .unwrap_or("โมเดลกำหนดเอง");
        ui.label(RichText::new(desc).size(11.0).color(MUTED));
        ui.add(
            egui::Label::new(
                RichText::new(
                    "ใช้กับเพลงถัดไปทันที (เพลงที่กำลังแยกเสียงอยู่ใช้โมเดลเดิม) · ครั้งแรกที่ใช้โมเดลใหม่ ระบบจะดาวน์โหลดโมเดลอัตโนมัติ ต้องต่ออินเทอร์เน็ต",
                )
                .size(10.5)
                .color(DIM),
            )
            .wrap(),
        );
        if let Some(err) = error.as_ref() {
            ui.label(RichText::new(format!("⚠ {err}")).size(11.0).color(RED));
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
    });
}

fn qr_card(ui: &mut egui::Ui, dto: &StateDto) {
    let tunnel_url = dto.server.tunnel_url.clone();
    let tunnel_failed = dto.server.tunnel_error.is_some()
        || dto.server.tunnel_status.contains("ปิด")
        || dto.server.tunnel_status.contains("LAN");
    let qr_target: Option<(String, bool)> = match &tunnel_url {
        Some(url) => Some((url.clone(), true)),
        None if tunnel_failed => Some((dto.server.local_url.clone(), false)),
        None => None,
    };

    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new("เพิ่มเพลงจากมือถือ").font(bold(14.0)).color(TEXT));
        ui.add_space(6.0);
        match qr_target {
            Some((url, is_tunnel)) => {
                ui.horizontal(|ui| {
                    draw_qr(ui, &url, 128.0);
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.add_space(2.0);
                        if is_tunnel {
                            ui.label(RichText::new("Cloudflare Quick Tunnel").size(11.5).color(ACCENT));
                        } else {
                            ui.label(RichText::new("Wi-Fi / LAN (สำรอง)").size(11.5).color(MUTED));
                            if let Some(err) = &dto.server.tunnel_error {
                                let short: String = err.chars().take(90).collect();
                                ui.add(
                                    egui::Label::new(RichText::new(short).size(10.5).color(DIM))
                                        .wrap(),
                                );
                            }
                        }
                        ui.add_space(4.0);
                        ui.label(RichText::new("สแกนเพื่อเพิ่มเพลงเข้าคิว").size(11.5).color(MUTED));
                        ui.add_space(2.0);
                        ui.add(
                            egui::Label::new(RichText::new(&url).size(10.5).color(MUTED)).wrap(),
                        );
                    });
                });
            }
            None => {
                ui.vertical_centered(|ui| {
                    ui.add_space(14.0);
                    ui.add(egui::Spinner::new().size(28.0));
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(&dto.server.tunnel_status)
                            .size(12.5)
                            .color(MUTED),
                    );
                    ui.label(
                        RichText::new("QR Code จะแสดงอัตโนมัติเมื่อได้ลิงก์")
                            .size(11.0)
                            .color(DIM),
                    );
                    ui.add_space(14.0);
                });
            }
        }
    });
}

fn sidebar(
    ui: &mut egui::Ui,
    shared: &Arc<Shared>,
    dto: &StateDto,
    queue: &[GuiQueueItem],
    failed: &[GuiQueueItem],
    model_input: &mut String,
    model_error: &mut Option<String>,
) {
    // Queue card takes the flexible top region; QR + model cards sit below it.
    let queue_h = (ui.available_height() - 392.0).max(190.0);
    card_frame().show(ui, |ui| {
        ui.set_min_size(Vec2::new(ui.available_width(), (queue_h - 28.0).max(140.0)));
        ui.horizontal(|ui| {
            ui.label(RichText::new("คิวถัดไป").font(bold(14.0)).color(TEXT));
            badge(ui, &format!("{} เพลง", queue.len()), MUTED, alpha(MUTED, 18));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new("สลับรอบละ 1 เพลง/คน").size(10.5).color(DIM));
            });
        });
        ui.add_space(4.0);

        let scroll_h = (queue_h - 68.0).max(90.0);
        egui::ScrollArea::vertical()
            .id_salt("queue_scroll")
            .auto_shrink([false, false])
            .max_height(scroll_h)
            .show(ui, |ui| {
                if queue.is_empty() && failed.is_empty() {
                    ui.add_space(22.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new("ยังไม่มีเพลงในคิว")
                                .size(13.5)
                                .color(MUTED),
                        );
                        ui.label(
                            RichText::new("กด “＋ เพิ่มเพลง” หรือสแกน QR")
                                .size(11.5)
                                .color(DIM),
                        );
                    });
                }
                let mut remove_id: Option<String> = None;
                for (idx, item) in queue.iter().enumerate() {
                    queue_row(ui, idx, item, false, &mut remove_id);
                }
                if !failed.is_empty() {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("เพิ่มเพลงไม่สำเร็จ")
                            .font(bold(12.0))
                            .color(RED),
                    );
                    for item in failed {
                        queue_row(ui, 0, item, true, &mut remove_id);
                    }
                }
                if let Some(id) = remove_id {
                    let _ = shared.remove_song("", &id, true);
                }
            });
    });

    ui.add_space(10.0);
    qr_card(ui, dto);
    ui.add_space(10.0);
    demucs_model_card(ui, shared, model_input, model_error);
}

fn queue_row(
    ui: &mut egui::Ui,
    idx: usize,
    item: &GuiQueueItem,
    is_failed: bool,
    remove_id: &mut Option<String>,
) {
    let (status_text, fg, bg) = status_visual(&item.status);
    egui::Frame::new()
        .fill(CARD2)
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(Margin::same(10))
        .stroke(Stroke::new(1.0, alpha(fg, 36)))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                if !is_failed {
                    ui.label(
                        RichText::new(format!("{:02}", idx + 1))
                            .font(bold(11.0))
                            .color(DIM),
                    );
                } else {
                    ui.label(RichText::new("⚠").size(13.0).color(RED));
                }
                ui.add(
                    egui::Label::new(
                        RichText::new(&item.title)
                            .size(13.0)
                            .color(if is_failed { RED } else { TEXT }),
                    )
                    .truncate(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    badge(ui, &status_text, fg, bg);
                });
            });
            ui.horizontal(|ui| {
                let mut meta = format!(
                    "{} · เพิ่มโดย {}",
                    if item.artist.is_empty() { "YouTube" } else { &item.artist },
                    item.owner_name
                );
                if let Some(d) = item.duration_secs {
                    meta.push_str(&format!(" · {}", fmt_time(d)));
                }
                ui.add(
                    egui::Label::new(RichText::new(meta).size(11.0).color(MUTED)).truncate(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let btn = egui::Button::new(RichText::new("✕").size(11.0).color(DIM))
                        .fill(Color32::TRANSPARENT)
                        .stroke(Stroke::NONE)
                        .min_size(Vec2::new(24.0, 20.0));
                    if ui.add(btn).on_hover_text("ลบเพลงนี้").clicked() {
                        *remove_id = Some(item.id.clone());
                    }
                    if let Some(err) = item.status.error() {
                        let short: String = err.chars().take(60).collect();
                        ui.add(
                            egui::Label::new(RichText::new(short).size(10.5).color(RED))
                                .truncate(),
                        );
                    }
                });
            });
        });
    ui.add_space(6.0);
}

fn badge(ui: &mut egui::Ui, text: &str, fg: Color32, bg: Color32) {
    egui::Frame::new()
        .fill(bg)
        .corner_radius(egui::CornerRadius::same(20))
        .inner_margin(Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(10.5).color(fg).strong());
        });
}

fn status_visual(status: &SongStatus) -> (String, Color32, Color32) {
    match status {
        SongStatus::Ready => ("พร้อมเล่น".to_string(), ACCENT, alpha(ACCENT, 22)),
        SongStatus::Queued => ("รอคิว".to_string(), MUTED, alpha(MUTED, 18)),
        SongStatus::Downloading => ("กำลังโหลด".to_string(), ACCENT, alpha(ACCENT, 18)),
        SongStatus::Separating => ("กำลังแยกเสียงร้อง".to_string(), ACCENT, alpha(ACCENT, 18)),
        SongStatus::FetchingLyrics => ("กำลังโหลดเนื้อเพลง".to_string(), ACCENT, alpha(ACCENT, 18)),
        SongStatus::Failed(_) => ("ล้มเหลว".to_string(), RED, alpha(RED, 22)),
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
) {
    let controls_h = 196.0;
    let top_h = (ui.available_height() - controls_h).max(240.0);
    let avail_w = ui.available_width();

    ui.allocate_ui_with_layout(
        Vec2::new(avail_w, top_h),
        Layout::top_down(Align::Center),
        |ui| {
            if let Some(song) = current {
                ui.add_space(6.0);
                ui.label(
                    RichText::new("กำลังเล่น")
                        .size(11.0)
                        .color(ACCENT)
                        .strong(),
                );
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(RichText::new(&song.title).font(bold(27.0)).color(TEXT))
                        .wrap(),
                );
                ui.add_space(4.0);
                let mut meta = format!("{}  ·  เพิ่มโดย {}", song.artist, song.owner_name);
                if let Some(d) = song.duration_secs {
                    meta.push_str(&format!("  ·  {}", fmt_time(d)));
                }
                ui.label(RichText::new(meta).size(13.0).color(MUTED));
                let next_text = match queue.first() {
                    Some(next) => format!("ถัดไป: {}  ·  {}", next.title, next.owner_name),
                    None => "ยังไม่มีเพลงถัดไปในคิว".to_string(),
                };
                ui.add_space(2.0);
                ui.add(
                    egui::Label::new(RichText::new(next_text).size(12.0).color(DIM)).truncate(),
                );
                ui.add_space(10.0);

                let lyric_h = ui.available_height().max(120.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(ui.available_width(), lyric_h),
                    Layout::top_down(Align::Center),
                    |ui| {
                        draw_lyrics(ui, &song.lyrics, engine.position_secs);
                    },
                );
            } else {
                idle_view(ui, shared, dto, queue, engine, open_add);
            }
        },
    );

    ui.add_space(6.0);
    controls(ui, shared, engine, current.is_some(), queue);
}

fn idle_view(
    ui: &mut egui::Ui,
    shared: &Arc<Shared>,
    dto: &StateDto,
    queue: &[GuiQueueItem],
    engine: &EngineSnapshot,
    open_add: &mut bool,
) {
    ui.add_space(56.0);
    ui.label(RichText::new("●").size(12.0).color(ACCENT));
    ui.add_space(8.0);
    ui.label(RichText::new("พร้อมร้องเพลง").font(bold(32.0)).color(TEXT));
    ui.add_space(6.0);
    if dto.server.tunnel_url.is_some() {
        ui.label(
            RichText::new("ค้นหา YouTube ในโปรแกรม หรือสแกน QR Code เพื่อเพิ่มเพลงจากมือถือ")
                .size(14.5)
                .color(MUTED),
        );
        ui.label(
            RichText::new("เลือกเพลงจาก YouTube แล้วระบบจะดาวน์โหลด + แยกเสียงร้องให้อัตโนมัติ")
                .size(12.0)
                .color(DIM),
        );
    } else {
        ui.label(
            RichText::new("ค้นหา YouTube ในโปรแกรม หรือสแกน QR Code เพื่อเพิ่มเพลงจากมือถือ")
                .size(14.5)
                .color(MUTED),
        );
    }
    ui.add_space(18.0);
    let add_btn = egui::Button::new(
        RichText::new("＋ เพิ่มเพลงในโปรแกรม").font(bold(14.5)).color(ACCENT_INK),
    )
    .fill(ACCENT)
    .stroke(Stroke::NONE)
    .corner_radius(egui::CornerRadius::same(10))
    .min_size(Vec2::new(220.0, 44.0));
    if ui.add(add_btn).clicked() {
        *open_add = true;
    }
    ui.add_space(16.0);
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
        badge(
            ui,
            &format!(
                "ในคิว {} เพลง · พร้อมเล่น {} · กำลังเตรียม {}",
                queue.len(),
                ready,
                working
            ),
            MUTED,
            alpha(MUTED, 16),
        );
        if working > 0 {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(14.0));
                ui.label(
                    RichText::new("กำลังเตรียมเสียงร้อง เพลงแรกจะเริ่มอัตโนมัติเมื่อพร้อม")
                        .size(12.0)
                        .color(MUTED),
                );
            });
        }
    }

    // Dependency warnings (shown once the background check has completed).
    let deps = &dto.server.deps;
    if deps.checked {
        let mut missing = Vec::new();
        if !deps.yt_dlp {
            missing.push("ไม่พบ yt-dlp — ค้นหา/ดาวน์โหลดเพลงจะไม่ทำงาน (ติดตั้ง yt-dlp + ffmpeg)");
        }
        if !deps.demucs {
            missing.push("ไม่พบ Demucs — แยกเสียงร้อง/ดนตรีไม่ได้ (ติดตั้ง demucs)");
        }
        if !deps.cloudflared && !dto.server.tunnel_status.contains("ปิด") {
            missing.push("ไม่พบ cloudflared — เปิด Cloudflare Quick Tunnel ไม่ได้ (ใช้ LAN แทนได้)");
        }
        if !missing.is_empty() {
            ui.add_space(18.0);
            egui::Frame::new()
                .fill(CARD)
                .corner_radius(egui::CornerRadius::same(12))
                .inner_margin(Margin::same(12))
                .stroke(Stroke::new(1.0, alpha(ACCENT, 60)))
                .show(ui, |ui| {
                    ui.set_max_width(520.0);
                    for m in missing {
                        ui.add(
                            egui::Label::new(
                                RichText::new(format!("⚠ {m}")).size(12.0).color(MUTED),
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
            egui::Frame::new()
                .fill(CARD)
                .corner_radius(egui::CornerRadius::same(12))
                .inner_margin(Margin::same(12))
                .stroke(Stroke::new(1.0, BORDER))
                .show(ui, |ui| {
                    ui.set_max_width(520.0);
                    ui.horizontal(|ui| {
                        ui.add(egui::Spinner::new().size(14.0));
                        ui.add(
                            egui::Label::new(
                                RichText::new(&install.message).size(12.0).color(TEXT),
                            )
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
                .inner_margin(Margin::same(12))
                .stroke(Stroke::new(1.0, alpha(RED, 70)))
                .show(ui, |ui| {
                    ui.set_max_width(520.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!("⚠ {}", install.message)).size(12.0).color(RED),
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
                    .size(11.0)
                    .color(DIM),
            );
        }
        if let Some(err) = &engine.device_error {
            ui.add_space(8.0);
            let short: String = err.chars().take(140).collect();
            ui.label(RichText::new(format!("⚠ อุปกรณ์เสียงมีปัญหา: {short}")).size(11.0).color(RED));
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
                ui.add_space(8.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(&line.text).font(bold(30.0)).color(ACCENT),
                    )
                    .wrap(),
                );
                ui.add_space(8.0);
            } else {
                let is_next = active.map(|a| i == a + 1).unwrap_or(i == 0);
                let color = if is_next { TEXT } else { DIM };
                let size = if is_next { 18.0 } else { 15.0 };
                ui.add(
                    egui::Label::new(RichText::new(&line.text).size(size).color(color)).wrap(),
                );
            }
            ui.add_space(5.0);
        }
    } else if let Some(plain) = lyrics.plain.as_deref().filter(|p| !p.trim().is_empty()) {
        ui.label(RichText::new("เนื้อเพลง").size(12.0).color(MUTED));
        ui.add_space(4.0);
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
                .size(18.0)
                .color(MUTED),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new("ระบบจะแสดงเนื้อเพลงซิงค์เมื่อพบในฐานข้อมูล LRCLIB")
                .size(12.0)
                .color(DIM),
        );
    }
}

fn controls(
    ui: &mut egui::Ui,
    shared: &Arc<Shared>,
    engine: &EngineSnapshot,
    has_current: bool,
    _queue: &[GuiQueueItem],
) {
    let enabled = engine.has_track && has_current;
    let dur = engine.duration_secs.max(0.01);
    let mut pos = engine.position_secs.clamp(0.0, dur);

    egui::Frame::new()
        .fill(CARD)
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(Margin::symmetric(16, 12))
        .stroke(Stroke::new(1.0, BORDER))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());

            // Progress / seek row.
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(fmt_time(pos))
                        .font(bold(12.0))
                        .color(MUTED),
                );
                let remaining = (ui.available_width() - 92.0).max(100.0);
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
                        .font(bold(12.0))
                        .color(MUTED),
                );
            });

            ui.add_space(6.0);

            // Transport buttons row.
            ui.vertical_centered(|ui| {
                ui.horizontal(|ui| {
                    let restart =
                        egui::Button::new(RichText::new("↺ เริ่มใหม่").size(13.0).color(MUTED))
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::new(1.0, BORDER))
                            .corner_radius(egui::CornerRadius::same(10))
                            .min_size(Vec2::new(108.0, 42.0));
                    if ui.add_enabled(enabled, restart).clicked() {
                        shared.engine.seek(0.0);
                        if engine.paused && engine.has_track && !engine.ended {
                            shared.engine.play();
                        }
                    }

                    let label = if engine.playing {
                        "⏸ หยุดชั่วคราว"
                    } else {
                        "▶ เล่น"
                    };
                    let play_btn =
                        egui::Button::new(RichText::new(label).font(bold(16.0)).color(ACCENT_INK))
                            .fill(ACCENT)
                            .stroke(Stroke::NONE)
                            .corner_radius(egui::CornerRadius::same(10))
                            .min_size(Vec2::new(172.0, 44.0));
                    if ui.add_enabled(enabled, play_btn).clicked() {
                        shared.engine.toggle_play();
                    }

                    let skip_btn =
                        egui::Button::new(RichText::new("⏭ ข้ามเพลง").size(13.0).color(MUTED))
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::new(1.0, BORDER))
                            .corner_radius(egui::CornerRadius::same(10))
                            .min_size(Vec2::new(108.0, 42.0));
                    if ui
                        .add_enabled(has_current, skip_btn)
                        .on_hover_text("ข้ามไปเพลงถัดไปในคิว")
                        .clicked()
                    {
                        let _ = shared.cmd_tx.send(Cmd::Skip);
                    }
                });
            });

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);

            // Effects / key / speed / vocal / volume row(s).
            ui.horizontal_wrapped(|ui| {
                // Key shift
                ui.label(RichText::new("คีย์").size(12.0).color(MUTED));
                let pitch = engine.pitch_semitones.round() as i32;
                if ui.add_enabled(enabled, egui::Button::new("−")).clicked() {
                    shared.engine.set_pitch((pitch - 1).clamp(-6, 6) as f32);
                }
                ui.add_sized(
                    Vec2::new(38.0, 26.0),
                    egui::Label::new(
                        RichText::new(format!("{:+.0}", pitch))
                            .font(bold(13.5))
                            .color(if pitch == 0 { TEXT } else { ACCENT }),
                    ),
                );
                if ui.add_enabled(enabled, egui::Button::new("+")).clicked() {
                    shared.engine.set_pitch((pitch + 1).clamp(-6, 6) as f32);
                }
                if pitch != 0
                    && ui
                        .add_enabled(enabled, egui::Button::new("0").small())
                        .clicked()
                {
                    shared.engine.set_pitch(0.0);
                }

                ui.add_space(8.0);
                // Speed
                ui.label(RichText::new("ความเร็ว").size(12.0).color(MUTED));
                let speed = (engine.speed * 100.0).round() / 100.0;
                if ui.add_enabled(enabled, egui::Button::new("−")).clicked() {
                    shared.engine.set_speed((speed - 0.05).clamp(0.5, 1.5));
                }
                ui.add_sized(
                    Vec2::new(54.0, 26.0),
                    egui::Label::new(
                        RichText::new(format!("x{:.2}", speed))
                            .font(bold(13.5))
                            .color(if (speed - 1.0).abs() < 0.001 { TEXT } else { ACCENT }),
                    ),
                );
                if ui.add_enabled(enabled, egui::Button::new("+")).clicked() {
                    shared.engine.set_speed((speed + 0.05).clamp(0.5, 1.5));
                }
                if (speed - 1.0).abs() > 0.001
                    && ui
                        .add_enabled(enabled, egui::Button::new("1x").small())
                        .clicked()
                {
                    shared.engine.set_speed(1.0);
                }

                ui.add_space(8.0);
                // Vocal / karaoke
                let karaoke = engine.vocal_gain < 0.01;
                let karaoke_btn = egui::Button::new(
                    RichText::new("🎤 คาราโอเกะ")
                        .size(12.0)
                        .color(if karaoke { ACCENT_INK } else { MUTED }),
                )
                .fill(if karaoke { ACCENT } else { CARD2 })
                .stroke(Stroke::new(
                    1.0,
                    if karaoke { Color32::TRANSPARENT } else { BORDER },
                ))
                .corner_radius(egui::CornerRadius::same(8));
                if ui
                    .add_enabled(enabled, karaoke_btn)
                    .on_hover_text("ตัดเสียงร้องออก")
                    .clicked()
                {
                    shared.engine.set_vocal_gain(0.0);
                }
                let original_btn = egui::Button::new(
                    RichText::new("🎙 เสียงต้นฉบับ")
                        .size(12.0)
                        .color(if !karaoke { ACCENT_INK } else { MUTED }),
                )
                .fill(if !karaoke { ACCENT } else { CARD2 })
                .stroke(Stroke::new(
                    1.0,
                    if !karaoke { Color32::TRANSPARENT } else { BORDER },
                ))
                .corner_radius(egui::CornerRadius::same(8));
                if ui
                    .add_enabled(enabled, original_btn)
                    .on_hover_text("เปิดเสียงร้องต้นฉบับ")
                    .clicked()
                {
                    shared.engine.set_vocal_gain(1.0);
                }

                ui.add_space(8.0);
                // Vocal level
                ui.label(RichText::new("เสียงร้อง").size(12.0).color(MUTED));
                let mut vocal_pct = (engine.vocal_gain * 100.0).clamp(0.0, 150.0);
                ui.spacing_mut().slider_width = 80.0;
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

                ui.add_space(8.0);
                // Master volume
                ui.label(RichText::new("เสียง").size(12.0).color(MUTED));
                let mut vol_pct = (engine.volume * 100.0).clamp(0.0, 100.0);
                ui.spacing_mut().slider_width = 80.0;
                if ui
                    .add(egui::Slider::new(&mut vol_pct, 0.0..=100.0).show_value(false))
                    .changed()
                {
                    shared.engine.set_volume(vol_pct / 100.0);
                }
                ui.label(RichText::new(format!("{:.0}%", vol_pct)).size(11.0).color(MUTED));
            });
        });
}

fn fmt_time(secs: f64) -> String {
    let total = secs.max(0.0).round() as u64;
    format!("{}:{:02}", total / 60, total % 60)
}
