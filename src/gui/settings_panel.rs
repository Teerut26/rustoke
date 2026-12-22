//! Side panel: separation model, YouTube login and audio effects.

use eframe::egui::{self, FontId, Label, RichText, Slider, Ui, Vec2};
use egui_phosphor::regular as icons;

use super::View;
use super::theme::*;
use super::widgets::*;
use crate::config::{self, SPLEETER_2STEMS_MODEL, UVR_MDXNET_9482_MODEL};
use crate::youtube_auth::Phase;

/// Selectable separation models (name, Thai description).
const MODEL_PRESETS: &[(&str, &str)] = &[
    ("htdemucs", "ค่าเริ่มต้นของ Demucs — สมดุลคุณภาพและความเร็ว"),
    ("htdemucs_ft", "คุณภาพสูงสุด — ช้ากว่า htdemucs ประมาณ 4 เท่า"),
    ("htdemucs_6s", "แยก 6 stems (ร้อง/เบส/กลอง/เปียโน/กีตาร์/อื่น ๆ)"),
    ("mdx_extra_q", "quantized — เบาและเร็วขึ้น คุณภาพต่ำกว่า htdemucs"),
    ("mdx_q", "quantized เล็กที่สุด — เร็วและเบาที่สุด"),
    ("mdx_extra", "MDX extra — คุณภาพสูงกว่าแบบ quantized แต่ช้ากว่า"),
    ("hdemucs_mmi", "รุ่นก่อนหน้า — เร็วกว่าแต่คุณภาพต่ำกว่า htdemucs"),
    (
        SPLEETER_2STEMS_MODEL,
        "Spleeter 2-stems (Sherpa-ONNX) — เร็วมาก แยก 2 stems ร้อง/ดนตรี",
    ),
    (
        UVR_MDXNET_9482_MODEL,
        "UVR_MDXNET_9482 (Sherpa-ONNX) — คุณภาพสูงกว่าแต่ช้ากว่า Spleeter",
    ),
];

const PITCH_RANGE: i32 = 6;
const SPEED_STEP: f32 = 0.05;

pub struct SettingsPanel {
    model_input: String,
    model_error: Option<String>,
}

impl SettingsPanel {
    pub fn new(model: String) -> Self {
        Self {
            model_input: model,
            model_error: None,
        }
    }

    pub fn show(&mut self, ui: &mut Ui, view: &View) {
        let height = ui.available_height().max(120.0);
        egui::ScrollArea::vertical()
            .id_salt("settings_scroll")
            .auto_shrink([false, false])
            .max_height(height)
            .show(ui, |ui| {
                self.model_section(ui, view);
                divider(ui, 12.0);
                youtube_section(ui, view);
                divider(ui, 12.0);
                effects_section(ui, view);
            });
    }

    fn model_section(&mut self, ui: &mut Ui, view: &View) {
        let current = &view.server.separation_model;
        let current_label = config::model_display_name(current);
        ui.horizontal(|ui| {
            ui.label(heading("โมเดลแยกเสียง", 13.5));
            right_aligned(ui, |ui| badge(ui, &current_label, ACCENT));
        });
        ui.add_space(4.0);

        let mut chosen: Option<String> = None;
        egui::ComboBox::from_id_salt("demucs_model_preset")
            .selected_text(text(&current_label, 12.5, TEXT))
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for (name, description) in MODEL_PRESETS {
                    let selected = current == name;
                    let option = ui
                        .selectable_label(selected, config::model_display_name(name))
                        .on_hover_text(*description);
                    if option.clicked() && !selected {
                        chosen = Some(name.to_string());
                    }
                }
            });

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let width = (ui.available_width() - 58.0).max(120.0);
            let hint = "หรือพิมพ์ชื่อโมเดลเอง";
            let (_, enter) = text_input(ui, &mut self.model_input, hint, width);
            let apply = ui
                .add(primary_btn("ใช้", 12.5, [48.0, 30.0]))
                .on_hover_text("ใช้โมเดลนี้กับเพลงถัดไป");
            if apply.clicked() || enter {
                chosen = Some(self.model_input.clone());
            }
        });

        let description = MODEL_PRESETS
            .iter()
            .find(|(name, _)| current == name)
            .map_or("โมเดลกำหนดเอง", |(_, description)| description);
        ui.label(text(description, 11.0, MUTED));
        wrapped(
            ui,
            text(
                "ใช้กับเพลงถัดไปทันที (เพลงที่กำลังแยกเสียงอยู่ใช้โมเดลเดิม) · ครั้งแรกที่ใช้โมเดลใหม่ ระบบจะติดตั้ง/ดาวน์โหลดโมเดลอัตโนมัติ ต้องต่ออินเทอร์เน็ต",
                10.5,
                DIM,
            ),
        );
        if let Some(name) = chosen {
            match view.shared.set_demucs_model(&name) {
                Ok(saved) => {
                    self.model_input = saved;
                    self.model_error = None;
                }
                Err(error) => self.model_error = Some(error),
            }
        }
        if let Some(error) = &self.model_error {
            wrapped(ui, warning(error, 11.0));
        }
    }
}

fn youtube_section(ui: &mut Ui, view: &View) {
    let shared = view.shared;
    let phase = shared.youtube_phase();
    ui.horizontal(|ui| {
        ui.label(heading("ล็อกอิน YouTube (แบบ Smart TV)", 13.5));
        right_aligned(ui, |ui| match phase {
            Phase::LoggedOut => badge(ui, "ยังไม่ล็อกอิน", MUTED),
            Phase::LoggedIn => badge(ui, "ล็อกอินแล้ว", ACCENT),
            Phase::Error(_) => badge(ui, "ผิดพลาด", RED),
            Phase::Starting | Phase::WaitingCode { .. } | Phase::Finishing => {
                badge(ui, "กำลังล็อกอิน", ACCENT);
            }
        });
    });
    ui.add_space(4.0);
    wrapped(
        ui,
        text(
            "ใช้บัญชี YouTube ผ่าน InnerTube โดยตรง (ไม่ใช้ yt-dlp) — ล็อกอินด้วยโค้ดจาก Smart TV ไม่ต้องส่งรหัสผ่านให้แอป และจำไว้จนกว่าจะออกจากระบบ",
            10.5,
            DIM,
        ),
    );
    ui.add_space(6.0);

    match phase {
        Phase::Starting => spinner_line(ui, "กำลังขอรหัสล็อกอินจาก Google..."),
        Phase::WaitingCode {
            user_code,
            verification_url,
        } => {
            login_code_card(ui, &user_code, &verification_url);
            ui.add_space(6.0);
            spinner_line(ui, "รอการยืนยันจากบัญชี Google...");
            ui.add_space(6.0);
            if ui.add(small_btn("ยกเลิก")).clicked() {
                shared.cancel_youtube_login();
            }
        }
        Phase::Finishing => spinner_line(ui, "กำลังบันทึกเซสชัน YouTube..."),
        Phase::LoggedIn => {
            ui.label(text(
                "ค้นหาและดาวน์โหลดจะใช้บัญชี YouTube นี้จนกว่าจะออกจากระบบ",
                11.0,
                MUTED,
            ));
            ui.add_space(6.0);
            if ui.add(small_btn("ออกจากระบบ")).clicked() {
                shared.logout_youtube();
            }
        }
        Phase::Error(error) => {
            wrapped(ui, warning(&error, 11.0));
            ui.add_space(6.0);
            if ui.add(small_btn("ลองอีกครั้ง")).clicked() {
                shared.start_youtube_login();
            }
        }
        Phase::LoggedOut => {
            if ui.add(small_btn("ล็อกอินด้วยโค้ดจาก TV")).clicked()
            {
                shared.start_youtube_login();
            }
        }
    }
    ui.add_space(4.0);
    ui.label(text(
        "ข้อมูลล็อกอินเก็บไว้ในเครื่องเท่านั้น (อ่านได้เฉพาะผู้ใช้ของคุณ)",
        10.5,
        DIM,
    ));
}

fn login_code_card(ui: &mut Ui, code: &str, url: &str) {
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(text("1) เปิดลิงก์นี้บนมือถือหรือคอม แล้วกรอกโค้ดด้านล่าง", 11.0, MUTED));
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(text(url, 12.0, ACCENT).monospace());
            if ui.add(small_btn("เปิด")).clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
            }
            if ui.add(small_btn("คัดลอกลิงก์")).clicked() {
                ui.ctx().copy_text(url.to_string());
            }
        });
        ui.add_space(8.0);
        ui.label(text(
            "2) กรอกโค้ดนี้ (หน้าจอ Google จะบอกว่าเป็นคำขอสำหรับ YouTube on TV)",
            11.0,
            MUTED,
        ));
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let code_text = RichText::new(code)
                .font(FontId::monospace(22.0))
                .color(TEXT);
            ui.add(Label::new(code_text.strong()).selectable(true));
            if ui.add(small_btn("คัดลอกโค้ด")).clicked() {
                ui.ctx().copy_text(code.to_string());
            }
        });
    });
}

fn effects_section(ui: &mut Ui, view: &View) {
    let player = &view.shared.engine;
    let engine = &view.engine;
    let mode = view.songs.current.as_ref().map(|song| song.mode);
    let enabled = engine.has_track && mode.is_some();
    ui.label(heading("เสียงและเอฟเฟกต์", 13.5));
    ui.add_space(6.0);

    let pitch = engine.pitch_semitones.round() as i32;
    let set_pitch =
        |semitones: i32| player.set_pitch(semitones.clamp(-PITCH_RANGE, PITCH_RANGE) as f32);
    match stepper(ui, enabled, "คีย์", format!("{pitch:+}"), pitch != 0) {
        Some(Step::Down) => set_pitch(pitch - 1),
        Some(Step::Up) => set_pitch(pitch + 1),
        Some(Step::Reset) => set_pitch(0),
        None => {}
    }
    ui.add_space(4.0);
    let speed = (engine.speed * 100.0).round() / 100.0;
    let changed = (speed - 1.0).abs() > 0.001;
    match stepper(ui, enabled, "ความเร็ว", format!("x{speed:.2}"), changed) {
        Some(Step::Down) => player.set_speed(speed - SPEED_STEP),
        Some(Step::Up) => player.set_speed(speed + SPEED_STEP),
        Some(Step::Reset) => player.set_speed(1.0),
        None => {}
    }

    ui.add_space(8.0);
    if mode.is_some_and(|m| !m.cuts_vocals()) {
        ui.label(text("โหมดวิดีโอ (ไม่ตัดเสียง): เล่นเสียงต้นฉบับจากวิดีโอ", 11.5, DIM));
    } else {
        let karaoke = engine.vocal_gain < 0.01;
        ui.horizontal(|ui| {
            let cut = choice_btn(format!("{} คาราโอเกะ", icons::MICROPHONE), karaoke);
            if ui
                .add_enabled(enabled, cut)
                .on_hover_text("ตัดเสียงร้องออก")
                .clicked()
            {
                player.set_vocal_gain(0.0);
            }
            let label = format!("{} เสียงต้นฉบับ", icons::MICROPHONE_STAGE);
            if ui
                .add_enabled(enabled, choice_btn(label, !karaoke))
                .on_hover_text("เปิดเสียงร้องต้นฉบับ")
                .clicked()
            {
                player.set_vocal_gain(1.0);
            }
        });
        ui.add_space(8.0);
        if let Some(gain) = gain_slider(ui, enabled, "เสียงร้อง", engine.vocal_gain)
        {
            player.set_vocal_gain(gain);
        }
    }
    ui.add_space(4.0);
    if let Some(volume) = gain_slider(ui, true, "ระดับเสียง", engine.volume) {
        player.set_volume(volume);
    }
}

enum Step {
    Down,
    Up,
    Reset,
}

/// `label  −  value  +  [reset]`
fn stepper(ui: &mut Ui, enabled: bool, label: &str, value: String, changed: bool) -> Option<Step> {
    ui.horizontal(|ui| {
        let mut step = None;
        ui.label(text(label, 12.0, MUTED));
        if ui.add_enabled(enabled, small_btn(icons::MINUS)).clicked() {
            step = Some(Step::Down);
        }
        let color = if changed { ACCENT } else { TEXT };
        let value = Label::new(heading(value, 13.0).color(color));
        ui.add_sized(Vec2::new(48.0, 26.0), value);
        if ui.add_enabled(enabled, small_btn(icons::PLUS)).clicked() {
            step = Some(Step::Up);
        }
        if changed && ui.add_enabled(enabled, small_btn("รีเซ็ต")).clicked() {
            step = Some(Step::Reset);
        }
        step
    })
    .inner
}

/// Percentage slider for a 0–1 gain. Returns the new gain when moved.
fn gain_slider(ui: &mut Ui, enabled: bool, label: &str, gain: f32) -> Option<f32> {
    ui.horizontal(|ui| {
        ui.label(text(label, 12.0, MUTED));
        let mut percent = (gain * 100.0).clamp(0.0, 100.0);
        ui.spacing_mut().slider_width = (ui.available_width() - 44.0).max(80.0);
        let slider = Slider::new(&mut percent, 0.0..=100.0).show_value(false);
        let moved = ui.add_enabled(enabled, slider).changed();
        ui.label(text(format!("{percent:.0}%"), 11.0, MUTED));
        moved.then_some(percent / 100.0)
    })
    .inner
}
