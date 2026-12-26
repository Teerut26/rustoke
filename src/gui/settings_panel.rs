//! Side panel with the settings, grouped into tabs: sound, lyrics, screen and singing.

use eframe::egui::{self, FontId, Label, RichText, Ui};
use egui_phosphor::regular as icons;

use super::theme::*;
use super::widgets::*;
use super::{View, lyric_controls, sound_controls};
use crate::lyrics::Language;
use crate::model::{LyricFont, ThemeChoice};
use crate::score::SHOW_CHOICES;
use crate::sing::MODELS;
use crate::state::TranslationSetting;
use crate::video::VideoQuality;
use crate::youtube_auth::Phase;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Group {
    #[default]
    Sound,
    Lyrics,
    Screen,
    Singing,
}

impl Group {
    const ALL: [Self; 4] = [Self::Sound, Self::Lyrics, Self::Screen, Self::Singing];

    fn icon_and_label(self) -> (&'static str, &'static str) {
        match self {
            Self::Sound => (icons::SPEAKER_HIGH, "เสียง"),
            Self::Lyrics => (icons::TEXT_AA, "เนื้อเพลง"),
            Self::Screen => (icons::MONITOR, "หน้าจอ"),
            Self::Singing => (icons::MICROPHONE_STAGE, "ร้องเพลง"),
        }
    }
}

fn group_tabs(ui: &mut Ui, selected: &mut Group) {
    let tabs = Group::ALL.map(Group::icon_and_label);
    let index = Group::ALL.iter().position(|group| group == selected);
    if let Some(clicked) = icon_tabs(ui, &tabs, index.unwrap_or(0)) {
        *selected = Group::ALL[clicked];
    }
}

fn theme_section(ui: &mut Ui, view: &View) {
    ui.label(heading("ธีม", 14.0));
    ui.add_space(4.0);
    let current = view.shared.theme();
    ui.horizontal(|ui| {
        for theme in ThemeChoice::ALL {
            if ui
                .selectable_label(current == theme, theme.label())
                .clicked()
                && current != theme
                && let Err(error) = view.shared.set_theme(theme)
            {
                eprintln!("[settings] {error}");
            }
        }
    });
    ui.add_space(4.0);
    let hint = "มีผลทันที · เปลี่ยนทั้งจอหลักและจอคาราโอเกะ รวมถึงหน้าเนื้อเพลง · มือถือแต่ละเครื่องเลือกธีมของตัวเอง";
    wrapped(ui, text(hint, 12.0, pal().dim));
}

fn output_section(ui: &mut Ui, view: &View) {
    ui.label(heading("ลำโพง / อุปกรณ์เสียงออก", 14.0));
    ui.add_space(4.0);
    sound_controls::output_device(ui, view);
    ui.add_space(4.0);
    let hint = "มีผลทันที · ถ้าอุปกรณ์ที่เลือกหลุด เสียงจะย้ายไปอุปกรณ์หลักของระบบ แล้วกลับมาเองเมื่อเชื่อมต่ออีกครั้ง";
    wrapped(ui, text(hint, 12.0, pal().dim));
}

fn equalizer_section(ui: &mut Ui, view: &View) {
    ui.label(heading("EQ แต่งเสียงเพลง", 14.0));
    ui.add_space(4.0);
    sound_controls::equalizer(ui, view);
    ui.add_space(4.0);
    let hint = "มีผลทันทีกับทุกเพลง · แต่งเฉพาะเสียงเพลง ไม่มีผลกับไมค์";
    wrapped(ui, text(hint, 12.0, pal().dim));
}

fn cheers_section(ui: &mut Ui, view: &View) {
    ui.label(heading("อีโมจิเชียร์", 14.0));
    let mut on = view.shared.reactions_enabled();
    let label = text("ให้มือถือส่งอีโมจิขึ้นจอได้", 12.5, pal().text);
    if ui.checkbox(&mut on, label).changed() {
        view.shared.set_reactions_enabled(on);
    }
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
            pal().dim,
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
            pal().dim,
        ),
    );
}

fn lyric_font_section(ui: &mut Ui, view: &View) {
    ui.label(heading("ฟอนต์เนื้อเพลงภาษาไทย", 14.0));
    ui.add_space(4.0);
    let current = view.shared.lyric_font();
    ui.horizontal(|ui| {
        for font in LyricFont::ALL {
            if ui.selectable_label(current == font, font.label()).clicked()
                && current != font
                && let Err(error) = view.shared.set_lyric_font(font)
            {
                eprintln!("[settings] {error}");
            }
        }
    });
    ui.add_space(4.0);
    let sample = text("ตัวอย่างเนื้อเพลงภาษาไทย", 20.0, pal().text);
    wrapped(ui, sample.font(lyric_bold(20.0, current)));
    ui.add_space(4.0);
    let hint = "มีผลกับเนื้อร้องและคำแปลภาษาไทยทันที · ภาษาอื่นและส่วนอื่นของแอปเหมือนเดิม";
    wrapped(ui, text(hint, 12.0, pal().dim));
}

fn lyric_style_section(ui: &mut Ui, view: &View) {
    ui.label(heading("รูปแบบเนื้อเพลง", 14.0));
    ui.add_space(4.0);
    lyric_controls::show(ui, view);
    ui.add_space(4.0);
    let hint = "มีผลทันทีทั้งจอหลักและจอคาราโอเกะ · เลือกชุดสำเร็จรูปแล้วปรับต่อได้ กดชุดเดิมอีกครั้งเพื่อคืนค่า · เนื้อเพลงที่ไม่ซิงค์ใช้เฉพาะขนาดและสีของคำที่ยังไม่ร้อง";
    wrapped(ui, text(hint, 12.0, pal().dim));
}

fn beat_section(ui: &mut Ui, view: &View) {
    ui.label(heading("ตัวนับจังหวะ", 14.0));
    let mut on = view.shared.beat_counter();
    let label = text("แสดงกล่องนับจังหวะและ BPM ที่มุมล่างซ้าย", 12.5, pal().text);
    if ui.checkbox(&mut on, label).changed()
        && let Err(error) = view.shared.set_beat_counter(on)
    {
        eprintln!("[settings] {error}");
    }
    ui.add_space(4.0);
    let hint = "AI ในเครื่องฟังจังหวะจากเพลงเอง (โหลดโมเดล 10 MB ครั้งแรกครั้งเดียว) · ถ้านับจังหวะที่ 1 ผิด ให้คลิกกล่องที่ควรเป็นจังหวะที่ 1 บนจอหลัก";
    wrapped(ui, text(hint, 12.0, pal().dim));
}

fn stage_qr_section(ui: &mut Ui, view: &View) {
    ui.label(heading("QR Code ระหว่างร้องเพลง", 14.0));
    let mut on = view.shared.stage_qr();
    let label = text("แสดง QR Code ที่มุมบนซ้าย", 12.5, pal().text);
    if ui.checkbox(&mut on, label).changed()
        && let Err(error) = view.shared.set_stage_qr(on)
    {
        eprintln!("[settings] {error}");
    }
    ui.add_space(4.0);
    let hint = "ให้สแกนเพิ่มเพลงได้ตลอดทั้งเพลง · แสดงทั้งจอหลักและจอคาราโอเกะ มีผลทันที";
    wrapped(ui, text(hint, 12.0, pal().dim));
}

fn score_section(ui: &mut Ui, view: &View) {
    ui.label(heading("คะแนนร้องเพลง", 14.0));
    let mut on = view.shared.scoring();
    let label = text("ให้คะแนนเมื่อร้องจบเพลง", 12.5, pal().text);
    if ui.checkbox(&mut on, label).changed()
        && let Err(error) = view.shared.set_scoring(on)
    {
        eprintln!("[settings] {error}");
    }
    ui.add_space(4.0);
    ui.label(text("แสดงหน้าคะแนนนาน", 12.5, pal().muted));
    let current = view.shared.score_secs();
    ui.horizontal_wrapped(|ui| {
        for secs in SHOW_CHOICES {
            let label = match secs {
                0 => "จนกว่าจะกดไปต่อ".to_string(),
                n => format!("{n} วินาที"),
            };
            if ui.selectable_label(current == secs, label).clicked()
                && current != secs
                && let Err(error) = view.shared.set_score_secs(secs)
            {
                eprintln!("[settings] {error}");
            }
        }
    });
    let hint = "คลิกจอหลักหรือกดข้ามเพื่อไปต่อได้เลยเสมอ";
    wrapped(ui, text(hint, 12.0, pal().dim));
    ui.add_space(6.0);
    ui.label(text("ไมค์ที่ใช้ฟังคนร้อง", 12.5, pal().muted));
    sound_controls::microphone(ui, view);
    ui.add_space(6.0);
    let hint = "ฟังจากไมค์ที่เลือก เทียบทำนองและจังหวะกับนักร้องต้นฉบับ · เสียงประมวลผลในเครื่องและไม่ถูกเก็บไว้ · ใช้ได้เฉพาะโหมดที่ตัดเสียงร้อง (ไม่รวม “วิดีโอ (ไม่ตัดเสียง)”) · ยิ่งร้องใกล้ไมค์และเปิดลำโพงเบา คะแนนยิ่งแม่น · เปลี่ยนไมค์ระหว่างเพลง มีผลกับคะแนนเพลงถัดไป · ไมค์ของหูฟัง Bluetooth อาจทำให้เสียงเพลงในหูฟังแย่ลง";
    wrapped(ui, text(hint, 12.0, pal().dim));
    if view.shared.scoring()
        && let Some(error) = view.shared.mic_error()
    {
        wrapped(ui, warning(&error, 12.0));
    }
}

fn translation_section(ui: &mut Ui, view: &View) {
    ui.label(heading("แปลเนื้อเพลง", 14.0));
    let current = view.shared.translation();
    let mut wanted = current;
    let label = text("แสดงคำแปลใต้เนื้อเพลงแต่ละบรรทัด", 12.5, pal().text);
    ui.checkbox(&mut wanted.on, label);
    if current.on {
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(text("แปลเป็น", 12.5, pal().muted));
            for language in Language::ALL {
                ui.selectable_value(&mut wanted.language, language, language.label());
            }
        });
    }
    if wanted != current {
        change_translation(view, wanted);
    }
    ui.add_space(4.0);
    wrapped(
        ui,
        text(
            "เมื่อเปิด เนื้อเพลงจะถูกส่งไปแปลที่ Unison (Better Lyrics) และ Google Translate (ต้องต่ออินเทอร์เน็ต) · บรรทัดที่เป็นภาษานั้นอยู่แล้วไม่แสดงคำแปล",
            12.0,
            pal().dim,
        ),
    );
    if current.on
        && let Some(error) = view.shared.translation_error()
    {
        wrapped(ui, warning(&error, 12.0));
    }
}

fn change_translation(view: &View, wanted: TranslationSetting) {
    if let Err(error) = view.shared.set_translation(wanted) {
        eprintln!("[settings] {error}");
    }
}

#[derive(Default)]
pub struct SettingsPanel {
    /// Kept while the panel is closed, so it opens where it was left.
    group: Group,
    model_error: Option<String>,
}

impl SettingsPanel {
    pub fn show(&mut self, ui: &mut Ui, view: &View) {
        group_tabs(ui, &mut self.group);
        ui.add_space(12.0);
        let height = ui.available_height().max(120.0);
        // Each tab remembers how far it was scrolled.
        egui::ScrollArea::vertical()
            .id_salt(("settings_scroll", self.group as usize))
            .auto_shrink([false, false])
            .max_height(height)
            .show(ui, |ui| match self.group {
                Group::Sound => {
                    output_section(ui, view);
                    divider(ui, 16.0);
                    equalizer_section(ui, view);
                    divider(ui, 16.0);
                    self.model_section(ui, view);
                }
                Group::Lyrics => {
                    lyric_font_section(ui, view);
                    divider(ui, 16.0);
                    lyric_style_section(ui, view);
                    divider(ui, 16.0);
                    translation_section(ui, view);
                }
                Group::Screen => {
                    theme_section(ui, view);
                    divider(ui, 16.0);
                    video_section(ui, view);
                    divider(ui, 16.0);
                    beat_section(ui, view);
                    divider(ui, 16.0);
                    stage_qr_section(ui, view);
                }
                Group::Singing => {
                    score_section(ui, view);
                    divider(ui, 16.0);
                    queue_limit_section(ui, view);
                    divider(ui, 16.0);
                    cheers_section(ui, view);
                    divider(ui, 16.0);
                    youtube_section(ui, view);
                }
            });
    }

    fn model_section(&mut self, ui: &mut Ui, view: &View) {
        ui.label(heading("การตัดเสียงร้อง", 14.0));
        ui.add_space(4.0);
        let current = view.shared.separation_model();
        for model in &MODELS {
            let selected = model.id == current.id;
            let label = text(model.label, 12.5, pal().text);
            let option = ui.radio(selected, label).on_hover_text(model.id);
            if option.clicked() && !selected {
                self.model_error = view.shared.set_separation_model(model).err();
            }
        }
        ui.add_space(4.0);
        wrapped(ui, text(current.description, 12.0, pal().muted));
        wrapped(
            ui,
            text(
                "เปลี่ยนแล้วมีผลกับเพลงที่เล่นอยู่และเพลงในคิวด้วย · ครั้งแรกที่ใช้ ระบบจะดาวน์โหลดโมเดลให้ ต้องต่ออินเทอร์เน็ต",
                12.0,
                pal().dim,
            ),
        );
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
            Phase::LoggedOut => badge(ui, "ยังไม่ล็อกอิน", pal().muted),
            Phase::LoggedIn => badge(ui, "ล็อกอินแล้ว", pal().accent),
            Phase::Error(_) => badge(ui, "ผิดพลาด", pal().red),
            Phase::Starting | Phase::WaitingCode { .. } | Phase::Finishing => {
                badge(ui, "กำลังล็อกอิน", pal().accent);
            }
        });
    });
    ui.add_space(4.0);
    wrapped(
        ui,
        text(
            "ใช้บัญชี YouTube ผ่าน InnerTube โดยตรง (ไม่ใช้ yt-dlp) — ล็อกอินด้วยโค้ดจาก Smart TV ไม่ต้องส่งรหัสผ่านให้แอป และจำไว้จนกว่าจะออกจากระบบ",
            12.0,
            pal().dim,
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
                pal().muted,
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
        pal().dim,
    ));
}

fn login_code_card(ui: &mut Ui, code: &str, url: &str) {
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(text(
            "1) เปิดลิงก์นี้บนมือถือหรือคอม แล้วกรอกโค้ดด้านล่าง",
            12.0,
            pal().muted,
        ));
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(text(url, 12.0, pal().accent).monospace());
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
            pal().muted,
        ));
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let code_text = RichText::new(code)
                .font(FontId::monospace(22.0))
                .color(pal().text);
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
    fn every_tab_can_be_picked_and_fits_the_panel() {
        const WIDTH: f32 = 320.0;
        let ctx = egui::Context::default();
        setup(&ctx);
        let mut group = Group::default();
        let mut time = 0.0;
        let mut frame = |events, group: &mut Group| {
            time += 0.05;
            let input = RawInput {
                screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, [WIDTH, 400.0].into())),
                time: Some(time),
                events,
                ..RawInput::default()
            };
            let mut used = egui::Rect::NOTHING;
            let mut out = ctx.run_ui(input, |ui| {
                group_tabs(ui, group);
                used = ui.min_rect();
            });
            out.textures_delta.clear();
            assert!(used.right() <= WIDTH + 0.5, "{used}");
        };
        frame(vec![], &mut group);
        for (index, wanted) in Group::ALL.into_iter().enumerate().rev() {
            let pos = Pos2::new(WIDTH / 4.0 * (index as f32 + 0.5), 20.0);
            let button = |pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::default(),
            };
            frame(vec![Event::PointerMoved(pos)], &mut group);
            frame(vec![button(true)], &mut group);
            frame(vec![button(false)], &mut group);
            assert_eq!(group, wanted);
        }
    }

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
