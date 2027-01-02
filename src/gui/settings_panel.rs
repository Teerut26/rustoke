//! Side panel with the settings, grouped into tabs: sound, MIDI, lyrics, screen and singing.

use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use eframe::egui::{self, FontId, Label, RichText, Ui};
use egui_phosphor::regular as icons;

use super::theme::*;
use super::widgets::*;
use super::{View, lyric_controls, sound_controls};
use crate::lyric_sync::Writer;
use crate::lyrics::Language;
use crate::model::{LyricFont, ThemeChoice};
use crate::score::SHOW_CHOICES;
use crate::sing::MODELS;
use crate::state::{MidiStatus, Shared, TranslationSetting};
use crate::video::VideoQuality;
use crate::youtube_auth::Phase;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Group {
    #[default]
    Sound,
    Midi,
    Lyrics,
    Screen,
    Singing,
}

impl Group {
    const ALL: [Self; 5] = [
        Self::Sound,
        Self::Midi,
        Self::Lyrics,
        Self::Screen,
        Self::Singing,
    ];

    fn icon_and_label(self) -> (&'static str, &'static str) {
        match self {
            Self::Sound => (icons::SPEAKER_HIGH, "เสียง"),
            Self::Midi => (icons::PIANO_KEYS, "MIDI"),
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

fn normalize_section(ui: &mut Ui, view: &View) {
    ui.label(heading("ปรับความดังเพลงให้เท่ากัน", 14.0));
    ui.add_space(4.0);
    sound_controls::normalize(ui, view);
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

fn lyric_sync_section(ui: &mut Ui, view: &View) {
    ui.label(heading("ปรับเวลาเนื้อเพลงอัตโนมัติ", 14.0));
    let mut on = view.shared.lyric_sync();
    let label = text("เลื่อนเนื้อเพลงให้ตรงกับเสียงร้องจริง", 12.5, pal().text);
    if ui.checkbox(&mut on, label).changed()
        && let Err(error) = view.shared.set_lyric_sync(on)
    {
        eprintln!("[settings] {error}");
    }
    ui.add_space(4.0);
    let hint = "AI ในเครื่องฟังเสียงร้องแล้วปรับเฉพาะเวลาของท่อนที่ยังไม่ถึง ไม่แก้คำร้อง · เพลงไทยและอังกฤษในโหมดคาราโอเกะ (โหลดโมเดลราว 35 MB ต่อภาษาครั้งแรกครั้งเดียว) · ถ้าฟังไม่ออกหรือเนื้อไม่ตรงเพลงจะใช้เวลาเดิม";
    wrapped(ui, text(hint, 12.0, pal().dim));
}

fn lyric_writing_section(ui: &mut Ui, view: &View) {
    ui.label(heading("ทำเนื้อเพลงจากเสียงร้อง", 14.0));
    let mut on = view.shared.lyric_writing();
    let label = text("ให้ AI ทำเนื้อเพลงไปก่อน เมื่อหาเนื้อไม่เจอ", 12.5, pal().text);
    if ui.checkbox(&mut on, label).changed()
        && let Err(error) = view.shared.set_lyric_writing(on)
    {
        eprintln!("[settings] {error}");
    }
    if on {
        ui.add_space(4.0);
        ui.label(text("โมเดลสำหรับเพลงไทย", 12.5, pal().muted));
        let current = view.shared.lyric_writer();
        for writer in Writer::ALL {
            let label = text(writer.label(), 12.5, pal().text);
            if ui.radio(writer == current, label).clicked()
                && writer != current
                && let Err(error) = view.shared.set_lyric_writer(writer)
            {
                eprintln!("[settings] {error}");
            }
        }
        ui.add_space(4.0);
        wrapped(ui, text(current.description(), 12.0, pal().muted));
        let hint = "เปลี่ยนแล้วจะเขียนเนื้อใหม่ให้เพลงที่เล่นอยู่และเพลงในคิวทันที · ครั้งแรกที่ใช้แต่ละโมเดลต้องต่ออินเทอร์เน็ตเพื่อดาวน์โหลด";
        wrapped(ui, text(hint, 12.0, pal().dim));
    }
    ui.add_space(4.0);
    let hint = "AI ในเครื่องฟังเสียงร้องแล้วเขียนเนื้อให้ อาจมีคำเพี้ยนหรือหายบ้าง โดยเฉพาะเพลงไทย · ถ้าเจอเนื้อที่ไม่มีเวลา จะใช้คำเดิมแล้วใส่เวลาให้ · เพลงไทยและอังกฤษในโหมดคาราโอเกะ";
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
    let hint = "ฟังจากไมค์ที่เลือก เทียบทำนองและจังหวะกับนักร้องต้นฉบับ (เพลง MIDI เทียบกับทำนองนำ) · เสียงประมวลผลในเครื่องและไม่ถูกเก็บไว้ · ใช้ได้เฉพาะโหมดที่ตัดเสียงร้อง (ไม่รวม “วิดีโอ (ไม่ตัดเสียง)”) · ยิ่งร้องใกล้ไมค์และเปิดลำโพงเบา คะแนนยิ่งแม่น · เปลี่ยนไมค์ระหว่างเพลง มีผลกับคะแนนเพลงถัดไป · ไมค์ของหูฟัง Bluetooth อาจทำให้เสียงเพลงในหูฟังแย่ลง";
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
        ui.add_space(4.0);
        lyric_controls::translation_size(ui, view);
        let hint = "ขนาดมีผลทันที แยกจากขนาดเนื้อเพลง และไม่ใหญ่เกินเนื้อเพลงบรรทัดนั้น";
        wrapped(ui, text(hint, 12.0, pal().dim));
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

/// What a file dialog was opened to choose.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pick {
    Library,
    SoundFont,
}

#[derive(Debug, PartialEq, Eq)]
enum MidiAction {
    PickLibrary,
    Rescan,
    ForgetLibrary,
    PickSoundFont,
    DefaultSoundFont,
}

/// `picking`: a file dialog is open, and only one may be.
fn library_section(ui: &mut Ui, library: &MidiStatus, picking: bool) -> Option<MidiAction> {
    let mut action = None;
    ui.label(heading("คลังเพลง MIDI (NCN / EMK)", 14.0));
    ui.add_space(4.0);
    match &library.folder {
        Some(folder) => {
            let path = folder.display().to_string();
            truncated(ui, text(&path, 12.5, pal().text)).on_hover_text(&path);
            if library.scanning {
                spinner_line(ui, "กำลังสแกนเพลง...");
            } else if library.error.is_none() {
                let mut found = format!("พบ {} เพลง", library.songs);
                if library.skipped > 0 {
                    found.push_str(&format!(" · อ่านไม่ได้ {} ไฟล์", library.skipped));
                }
                wrapped(ui, text(found, 12.5, pal().muted));
            }
        }
        None => {
            wrapped(ui, text("ยังไม่ได้เลือกโฟลเดอร์", 12.5, pal().muted));
        }
    }
    if let Some(error) = &library.error {
        wrapped(ui, warning(error, 12.0));
    }
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        if ui.add_enabled(!picking, small_btn("เลือกโฟลเดอร์")).clicked()
        {
            action = Some(MidiAction::PickLibrary);
        }
        if library.folder.is_none() {
            return;
        }
        let rescan = ui.add_enabled(!library.scanning, small_btn("สแกนใหม่"));
        let rescan = rescan.on_hover_text("อ่านโฟลเดอร์อีกครั้ง หลังเพิ่มหรือลบไฟล์เพลง");
        if rescan.clicked() {
            action = Some(MidiAction::Rescan);
        }
        let forget = ui.add_enabled(!picking, small_btn("เลิกใช้"));
        if forget
            .on_hover_text("เลิกใช้โฟลเดอร์นี้ ไฟล์เพลงไม่ถูกลบ")
            .clicked()
        {
            action = Some(MidiAction::ForgetLibrary);
        }
    });
    ui.add_space(4.0);
    let hint = "รวมโฟลเดอร์ย่อยด้วย · ค้นหาและเพิ่มเพลงได้ในโหมด “MIDI” ทั้งจากเครื่องนี้และมือถือ";
    wrapped(ui, text(hint, 12.0, pal().dim));
    action
}

/// `file`: the host's own SoundFont.
fn soundfont_section(ui: &mut Ui, file: Option<&Path>, picking: bool) -> Option<MidiAction> {
    let mut action = None;
    ui.label(heading("ชุดเสียงดนตรี (SoundFont)", 14.0));
    ui.add_space(4.0);
    match file {
        Some(file) => {
            let name = file.file_name().unwrap_or(file.as_os_str());
            truncated(ui, text(name.to_string_lossy(), 12.5, pal().text))
                .on_hover_text(file.display().to_string());
        }
        None => {
            truncated(
                ui,
                text("GeneralUser GS (โปรแกรมเตรียมให้)", 12.5, pal().text),
            );
        }
    }
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(!picking, small_btn("เลือกไฟล์ .sf2"))
            .clicked()
        {
            action = Some(MidiAction::PickSoundFont);
        }
        let own = ui.add_enabled(file.is_some() && !picking, small_btn("ใช้ชุดของโปรแกรม"));
        if own.clicked() {
            action = Some(MidiAction::DefaultSoundFont);
        }
    });
    ui.add_space(4.0);
    let hint = "มีผลกับเพลง MIDI ถัดไปที่เตรียมเสียง · ชุดของโปรแกรม (32 MB) จะดาวน์โหลดให้เองตอนเล่นเพลง MIDI ครั้งแรก";
    wrapped(ui, text(hint, 12.0, pal().dim));
    action
}

#[derive(Default)]
pub struct SettingsPanel {
    /// Kept while the panel is closed, so it opens where it was left.
    group: Group,
    model_error: Option<String>,
    /// The file dialog that is open, and where its answer comes in.
    picking: Option<(Pick, Receiver<Option<PathBuf>>)>,
    library_error: Option<String>,
    soundfont_error: Option<String>,
}

impl SettingsPanel {
    /// Apply what was chosen in a file dialog, even if the panel was closed since.
    pub fn poll(&mut self, shared: &Arc<Shared>) {
        let Some((pick, chosen)) = &self.picking else {
            return;
        };
        let pick = *pick;
        let chosen = match chosen.try_recv() {
            Err(TryRecvError::Empty) => return,
            Ok(chosen) => chosen,
            Err(TryRecvError::Disconnected) => None,
        };
        self.picking = None;
        // `None`: cancelled.
        let Some(path) = chosen else {
            return;
        };
        match pick {
            Pick::Library => self.library_error = shared.set_midi_folder(Some(path)).err(),
            Pick::SoundFont => self.soundfont_error = shared.set_soundfont(Some(path)).err(),
        }
    }

    /// Open a file dialog. `poll` gets its answer.
    fn pick(&mut self, ctx: &egui::Context, shared: &Shared, pick: Pick) {
        if self.picking.is_some() {
            return;
        }
        let mut dialog = rfd::AsyncFileDialog::new();
        let current = match pick {
            Pick::Library => shared.midi_status().folder,
            Pick::SoundFont => shared
                .soundfont()
                .and_then(|file| file.parent().map(Path::to_path_buf)),
        };
        if let Some(folder) = current.filter(|folder| folder.is_dir()) {
            dialog = dialog.set_directory(folder);
        }
        // macOS wants the dialog made on this thread; only its answer is awaited elsewhere.
        let chosen: Pin<Box<dyn Future<Output = Option<rfd::FileHandle>> + Send>> = match pick {
            Pick::Library => Box::pin(dialog.set_title("เลือกโฟลเดอร์เพลง MIDI").pick_folder()),
            Pick::SoundFont => Box::pin(
                dialog
                    .set_title("เลือกชุดเสียงดนตรี")
                    .add_filter("SoundFont", &["sf2", "SF2"])
                    .pick_file(),
            ),
        };
        let (tx, rx) = channel();
        self.picking = Some((pick, rx));
        let ctx = ctx.clone();
        shared.spawn_bg(async move {
            let path = chosen.await.map(|file| file.path().to_path_buf());
            let _ = tx.send(path);
            ctx.request_repaint();
        });
    }

    fn midi_sections(&mut self, ui: &mut Ui, view: &View) {
        let shared = view.shared;
        let picking = self.picking.is_some();
        let library = library_section(ui, &shared.midi_status(), picking);
        if let Some(error) = &self.library_error {
            wrapped(ui, warning(error, 12.0));
        }
        divider(ui, 16.0);
        let soundfont = soundfont_section(ui, shared.soundfont().as_deref(), picking);
        if let Some(error) = &self.soundfont_error {
            wrapped(ui, warning(error, 12.0));
        }
        match library.or(soundfont) {
            Some(MidiAction::PickLibrary) => self.pick(ui.ctx(), shared, Pick::Library),
            Some(MidiAction::Rescan) => shared.scan_midi(),
            Some(MidiAction::ForgetLibrary) => {
                self.library_error = shared.set_midi_folder(None).err();
            }
            Some(MidiAction::PickSoundFont) => self.pick(ui.ctx(), shared, Pick::SoundFont),
            Some(MidiAction::DefaultSoundFont) => {
                self.soundfont_error = shared.set_soundfont(None).err();
            }
            None => {}
        }
    }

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
                    normalize_section(ui, view);
                    divider(ui, 16.0);
                    equalizer_section(ui, view);
                    divider(ui, 16.0);
                    self.model_section(ui, view);
                }
                Group::Midi => self.midi_sections(ui, view),
                Group::Lyrics => {
                    lyric_font_section(ui, view);
                    divider(ui, 16.0);
                    lyric_style_section(ui, view);
                    divider(ui, 16.0);
                    lyric_sync_section(ui, view);
                    divider(ui, 16.0);
                    lyric_writing_section(ui, view);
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
            let pos = Pos2::new(WIDTH / Group::ALL.len() as f32 * (index as f32 + 0.5), 20.0);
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

    /// Draw something in the panel's width. Returns the texts with their places.
    fn drawn(mut contents: impl FnMut(&mut Ui)) -> Vec<(String, egui::Rect)> {
        let ctx = egui::Context::default();
        setup(&ctx);
        let mut texts = Vec::new();
        for _ in 0..2 {
            let input = RawInput {
                screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, [320.0, 700.0].into())),
                ..RawInput::default()
            };
            let mut out = ctx.run_ui(input, |ui| contents(ui));
            out.textures_delta.clear();
            texts = out
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(t) => {
                        Some((t.galley.text().to_string(), t.visual_bounding_rect()))
                    }
                    _ => None,
                })
                .filter(|(text, _)| !text.is_empty())
                .collect();
        }
        for (i, (text, rect)) in texts.iter().enumerate() {
            assert!(
                rect.min.x >= -1.0 && rect.max.x <= 321.0,
                "{text} at {rect}"
            );
            for (other, place) in &texts[..i] {
                let shared = rect.intersect(*place);
                let overlap = shared.width() > 0.5 && shared.height() > 0.5;
                assert!(!overlap, "“{text}” at {rect} covers “{other}” at {place}");
            }
        }
        texts
    }

    #[test]
    fn names_of_the_tabs_do_not_touch() {
        drawn(|ui| group_tabs(ui, &mut Group::default()));
    }

    #[test]
    fn midi_sections_fit_and_say_what_was_found() {
        let long = PathBuf::from(format!("/Users/{}", "เพลงคาราโอเกะ".repeat(20)));
        let shown = |library: &MidiStatus, font: Option<&Path>| {
            let texts = drawn(|ui| {
                library_section(ui, library, false);
                soundfont_section(ui, font, false);
            });
            texts.into_iter().map(|(text, _)| text).collect::<Vec<_>>()
        };
        let empty = shown(&MidiStatus::default(), None);
        assert!(empty.contains(&"ยังไม่ได้เลือกโฟลเดอร์".to_string()));
        assert!(!empty.contains(&"เลิกใช้".to_string()));
        let mut library = MidiStatus {
            folder: Some(long.clone()),
            songs: 1200,
            skipped: 3,
            ..MidiStatus::default()
        };
        let found = shown(&library, Some(&long.join("Thai.sf2")));
        assert!(found.contains(&"พบ 1200 เพลง · อ่านไม่ได้ 3 ไฟล์".to_string()));
        assert!(found.contains(&"เลิกใช้".to_string()) && found.contains(&"Thai.sf2".to_string()));
        library.scanning = true;
        assert!(shown(&library, None).contains(&"กำลังสแกนเพลง...".to_string()));
        library.scanning = false;
        library.error = Some("เปิดโฟลเดอร์ไม่ได้ ".repeat(10));
        shown(&library, None);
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
