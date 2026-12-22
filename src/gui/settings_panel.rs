//! Side panel: separation, video quality, cheers and YouTube login.

use eframe::egui::{self, FontId, Label, RichText, Ui};

use super::View;
use super::theme::*;
use super::widgets::*;
use crate::config::{self, SPLEETER_2STEMS_MODEL, UVR_MDXNET_9482_MODEL};
use crate::video::VideoQuality;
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

fn cheers_section(ui: &mut Ui, view: &View) {
    ui.label(heading("อีโมจิเชียร์", 14.0));
    let mut on = view.shared.reactions_enabled();
    let label = text("ให้มือถือส่งอีโมจิขึ้นจอได้", 12.5, TEXT);
    if ui.checkbox(&mut on, label).changed() {
        view.shared.set_reactions_enabled(on);
    }
}

fn parallel_section(ui: &mut Ui, view: &View) {
    ui.label(heading("แยกเสียงพร้อมกัน", 14.0));
    ui.add_space(4.0);
    let current = view.shared.parallel_separations();
    ui.horizontal(|ui| {
        for count in 1..=config::MAX_PARALLEL_SEPARATIONS {
            let label = format!("{count} เพลง");
            if ui.selectable_label(current == count, label).clicked()
                && current != count
                && let Err(error) = view.shared.set_parallel_separations(count)
            {
                eprintln!("[settings] {error}");
            }
        }
    });
    ui.add_space(4.0);
    wrapped(
        ui,
        text(
            "ใช้กับทุกโหมดที่ตัดเสียง · ยิ่งมากเครื่องยิ่งทำงานหนัก ถ้าเพลงที่เล่นอยู่กระตุกให้ลดลง · เพลงที่กำลังแยกอยู่จะทำต่อจนเสร็จ",
            12.0,
            DIM,
        ),
    );
}

fn queue_limit_section(ui: &mut Ui, view: &View) {
    ui.label(heading("โควตาคิวของมือถือ", 14.0));
    ui.add_space(4.0);
    let current = view.shared.queue_limit();
    ui.horizontal_wrapped(|ui| {
        for limit in [0, 1, 2, 3, 5, 10] {
            let label = match limit {
                0 => "ไม่จำกัด".to_string(),
                n => format!("{n} เพลง"),
            };
            if ui.selectable_label(current == limit, label).clicked()
                && current != limit
                && let Err(error) = view.shared.set_queue_limit(limit)
            {
                eprintln!("[settings] {error}");
            }
        }
    });
    ui.add_space(4.0);
    wrapped(
        ui,
        text(
            "จำนวนเพลงที่แต่ละคนรอในคิวได้ · เครื่องหลักเพิ่มได้ไม่จำกัดเสมอ · เพลงที่อยู่ในคิวแล้วไม่ถูกลบ",
            12.0,
            DIM,
        ),
    );
}

fn video_section(ui: &mut Ui, view: &View) {
    ui.label(heading("ความละเอียดวิดีโอ", 14.0));
    ui.add_space(4.0);
    let current = view.shared.video_quality();
    ui.horizontal(|ui| {
        for quality in VideoQuality::ALL {
            let label = format!("{}p", quality.height());
            if ui.selectable_label(current == quality, label).clicked()
                && current != quality
                && let Err(error) = view.shared.set_video_quality(quality)
            {
                eprintln!("[settings] {error}");
            }
        }
    });
    ui.add_space(4.0);
    wrapped(
        ui,
        text(
            "720p คมชัดกว่าบนจอใหญ่ แต่ใช้อินเทอร์เน็ตและเครื่องทำงานมากกว่า · มีผลกับวิดีโอเพลงถัดไป",
            12.0,
            DIM,
        ),
    );
}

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
                divider(ui, 16.0);
                parallel_section(ui, view);
                divider(ui, 16.0);
                queue_limit_section(ui, view);
                divider(ui, 16.0);
                video_section(ui, view);
                divider(ui, 16.0);
                cheers_section(ui, view);
                divider(ui, 16.0);
                youtube_section(ui, view);
            });
    }

    fn model_section(&mut self, ui: &mut Ui, view: &View) {
        let current = &view.server.separation_model;
        let current_label = config::model_display_name(current);
        ui.horizontal(|ui| {
            ui.label(heading("โมเดลแยกเสียง", 14.0));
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
            let width = (ui.available_width() - 66.0).max(120.0);
            let hint = "หรือพิมพ์ชื่อโมเดลเอง";
            let (_, enter) = text_input(ui, &mut self.model_input, hint, width);
            let apply = ui
                .add(primary_btn("ใช้", 13.0, [56.0, 34.0]))
                .on_hover_text("ใช้โมเดลนี้กับเพลงถัดไป");
            if apply.clicked() || enter {
                chosen = Some(self.model_input.clone());
            }
        });

        let description = MODEL_PRESETS
            .iter()
            .find(|(name, _)| current == name)
            .map_or("โมเดลกำหนดเอง", |(_, description)| description);
        wrapped(ui, text(description, 12.0, MUTED));
        wrapped(
            ui,
            text(
                "ใช้กับเพลงถัดไปทันที (เพลงที่กำลังแยกเสียงอยู่ใช้โมเดลเดิม) · ครั้งแรกที่ใช้โมเดลใหม่ ระบบจะติดตั้ง/ดาวน์โหลดโมเดลอัตโนมัติ ต้องต่ออินเทอร์เน็ต",
                12.0,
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
            wrapped(ui, warning(error, 12.0));
        }
    }
}

fn youtube_section(ui: &mut Ui, view: &View) {
    let shared = view.shared;
    let phase = shared.youtube_phase();
    ui.horizontal(|ui| {
        ui.label(heading("บัญชี YouTube", 14.0));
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
            12.0,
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
                12.0,
                MUTED,
            ));
            ui.add_space(6.0);
            if ui.add(small_btn("ออกจากระบบ")).clicked() {
                shared.logout_youtube();
            }
        }
        Phase::Error(error) => {
            wrapped(ui, warning(&error, 12.0));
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
        12.0,
        DIM,
    ));
}

fn login_code_card(ui: &mut Ui, code: &str, url: &str) {
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(text("1) เปิดลิงก์นี้บนมือถือหรือคอม แล้วกรอกโค้ดด้านล่าง", 12.0, MUTED));
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(text(url, 12.0, ACCENT).monospace());
            let open = ui
                .add(small_btn("เปิด + คัดลอกโค้ด"))
                .on_hover_text("เปิดหน้า Google ในเบราว์เซอร์ และคัดลอกโค้ดไว้ให้วางได้ทันที");
            if open.clicked() {
                ui.ctx().copy_text(code.to_string());
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
            }
            if ui.add(small_btn("คัดลอกลิงก์")).clicked() {
                ui.ctx().copy_text(url.to_string());
            }
        });
        ui.add_space(8.0);
        ui.label(text(
            "2) กรอกโค้ดนี้ (หน้าจอ Google จะบอกว่าเป็นคำขอสำหรับ YouTube on TV)",
            12.0,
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

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, Modifiers, OutputCommand, PointerButton, Pos2, RawInput};

    #[test]
    fn opening_the_login_page_also_copies_the_code() {
        const URL: &str = "https://www.google.com/device";
        let ctx = egui::Context::default();
        setup(&ctx);
        let mut time = 0.0;
        let mut frame = |events| {
            time += 0.05;
            let input = RawInput {
                screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, [320.0, 400.0].into())),
                time: Some(time),
                events,
                ..RawInput::default()
            };
            let mut out = ctx.run_ui(input, |ui| login_code_card(ui, "ABC-DEF", URL));
            out.textures_delta.clear();
            out.platform_output.commands
        };
        // Click all over the card until the page opens.
        for y in (0..200).step_by(8) {
            for x in (10..310).step_by(20) {
                let pos = Pos2::new(x as f32, y as f32);
                let button = |pressed| Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::default(),
                };
                frame(vec![Event::PointerMoved(pos)]);
                frame(vec![button(true)]);
                let commands = frame(vec![button(false)]);
                let opened = commands
                    .iter()
                    .any(|c| matches!(c, OutputCommand::OpenUrl(open) if open.url == URL));
                if opened {
                    assert!(commands.contains(&OutputCommand::CopyText("ABC-DEF".into())));
                    return;
                }
            }
        }
        panic!("no button opens the login page");
    }
}
