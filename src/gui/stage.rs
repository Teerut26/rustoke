//! Main area while a song is playing: lyrics or video.

use eframe::egui::{
    self, Align2, CornerRadius, FontId, Sense, TextureHandle, TextureId, TextureOptions, Ui, Vec2,
};
use eframe::egui_wgpu::RenderState;
use egui_phosphor::regular as icons;

use super::beat_counter;
use super::cover::{self, Quality};
use super::karaoke::{self, Timeline};
use super::lyrics_dialog::LyricsTarget;
use super::qr_panel::QrPanel;
use super::singing;
use super::theme::*;
use super::up_next;
use super::widgets::*;
use super::yuv::YuvPicture;
use super::{Requests, View};
use crate::lyric_style::LyricLook;
use crate::lyrics::Translation;
use crate::model::{Heard, Song};
use crate::state::Shared;
use crate::video::Picture;

const VIDEO_ASPECT: f32 = 16.0 / 9.0;
/// Largest lyric line in the main window and in the separate window,
/// which is often shown much bigger.
const MAIN_MAX_LINE: f32 = 72.0;
const DISPLAY_MAX_LINE: f32 = 160.0;
const AI_LYRICS: &str = "เนื้อเพลงจาก AI";
const AI_LYRICS_HINT: &str = "ไม่พบเนื้อเพลง AI จึงฟังเสียงร้องแล้วเขียนให้ อาจมีคำที่ไม่ตรง";
/// Beside the title of the song.
const COVER_SIZE: f32 = 48.0;

pub fn show(
    ui: &mut Ui,
    view: &View,
    song: &Song,
    picture: &VideoPicture,
    qr: &mut QrPanel,
    requests: &mut Requests,
) {
    header(ui, view, song, requests);
    ui.add_space(12.0);
    let area = ui.available_rect_before_wrap();
    if song.mode.is_video() {
        picture.show(ui, view.shared.video.error().as_deref());
    } else {
        let hint = "กดปุ่ม “เนื้อเพลง” ด้านบนเพื่อค้นหา/โหลดใหม่";
        let position = view.engine.position_secs - song.lyrics_offset_secs();
        let translation = shown_translation(view, song);
        let look = view.shared.lyric_look();
        lyrics_view(
            ui,
            song,
            translation,
            position,
            MAIN_MAX_LINE,
            look,
            Some(hint),
        );
    }
    beat_counter::show(ui, area, view, song, true);
    up_next::show(ui, area, view);
    singing::show(ui, area, view);
    qr.show_on_stage(ui, area, view);
}

/// The stage without controls, for the separate karaoke window.
pub fn show_display(
    ui: &mut Ui,
    view: &View,
    song: &Song,
    picture: &VideoPicture,
    qr: &mut QrPanel,
) {
    ui.vertical_centered(|ui| {
        truncated(ui, heading(&song.title, 26.0));
        let mut meta = song_meta(song);
        if by_ai(song) {
            meta = format!("{} {AI_LYRICS} อาจไม่ตรง · {meta}", icons::WAVEFORM);
        }
        truncated(ui, text(meta, 17.0, pal().muted));
    });
    ui.add_space(12.0);
    let area = ui.available_rect_before_wrap();
    if song.mode.is_video() {
        picture.show(ui, view.shared.video.error().as_deref());
    } else {
        let position = view.engine.position_secs - song.lyrics_offset_secs();
        let translation = shown_translation(view, song);
        let look = view.shared.lyric_look();
        lyrics_view(
            ui,
            song,
            translation,
            position,
            DISPLAY_MAX_LINE,
            look,
            None,
        );
    }
    beat_counter::show(ui, area, view, song, false);
    up_next::show(ui, area, view);
    singing::show(ui, area, view);
    qr.show_on_stage(ui, area, view);
}

fn song_meta(song: &Song) -> String {
    let artist = artist_or_default(&song.artist, song.mode);
    format!("{artist} · เพิ่มโดย {}", song.owner_name)
}

/// Song cover, title and artist, with the lyrics button or video mode on the right.
fn header(ui: &mut Ui, view: &View, song: &Song, requests: &mut Requests) {
    let timing = !song.mode.is_video() && !song.lyrics.synced.is_empty();
    let side_width = if timing { 470.0 } else { 180.0 };
    ui.horizontal_top(|ui| {
        // In a small window beside an open panel, the title needs the space.
        if ui.available_width() - side_width - COVER_SIZE > 140.0 {
            cover::show(ui, &song.video_id, COVER_SIZE, Quality::Small);
        }
        title_and_buttons(ui, view, song, requests, timing, side_width);
    });
}

fn title_and_buttons(
    ui: &mut Ui,
    view: &View,
    song: &Song,
    requests: &mut Requests,
    timing: bool,
    side_width: f32,
) {
    split_row(
        ui,
        side_width,
        46.0,
        |ui| {
            truncated(ui, heading(&song.title, 18.0));
            truncated(ui, text(song_meta(song), 13.0, pal().muted));
        },
        |ui| {
            if song.mode.is_video() {
                badge(ui, song.mode.short_label(), pal().accent);
                return;
            }
            if ui
                .add(small_btn(format!("{}  เนื้อเพลง", icons::MUSIC_NOTE)))
                .on_hover_text("ค้นหา / โหลดเนื้อเพลงใหม่")
                .clicked()
            {
                requests.open_lyrics = Some(LyricsTarget {
                    song_id: song.id.clone(),
                    title: song.title.clone(),
                    artist: song.artist.clone(),
                    duration_secs: song.duration_secs,
                });
            }
            if timing {
                timing_buttons(ui, view, song);
            }
        },
    );
}

/// Nudge lyrics that run ahead of or behind the music. Laid out right to left.
fn timing_buttons(ui: &mut Ui, view: &View, song: &Song) {
    ui.add_space(8.0);
    if ui
        .add(small_btn("ช้าลง"))
        .on_hover_text("ให้เนื้อเพลงขึ้นช้าลง 0.5 วินาที")
        .clicked()
    {
        view.shared.shift_lyrics(&song.id, 1);
    }
    let (label, hint) = timing_label(song.lyrics_offset_ms, song.lyrics_heard);
    let changed = song.lyrics_offset_ms != 0 || song.lyrics_heard.is_some();
    let color = if changed { pal().accent } else { pal().muted };
    if ui
        .add(egui::Label::new(text(label, 12.0, color)).sense(Sense::click()))
        .on_hover_text(hint)
        .clicked()
    {
        view.shared.shift_lyrics(&song.id, 0);
    }
    if ui
        .add(small_btn("เร็วขึ้น"))
        .on_hover_text("ให้เนื้อเพลงขึ้นเร็วขึ้น 0.5 วินาที")
        .clicked()
    {
        view.shared.shift_lyrics(&song.id, -1);
    }
}

/// What is between the timing buttons, and its hint. `offset_ms` was set by hand.
fn timing_label(offset_ms: i64, heard: Option<Heard>) -> (String, String) {
    let secs = |ms: i64| format!("{:+.1} วิ", ms as f64 / 1000.0);
    let made = heard.map(|heard| match heard {
        Heard::Moved(most) => (
            "ปรับตามเสียงร้อง",
            format!("ปรับเวลาเนื้อเพลงตามเสียงร้องให้แล้ว (มากสุด {})", secs(most)),
        ),
        Heard::Timed => (
            "ใส่เวลาตามเสียงร้อง",
            "เนื้อเพลงนี้ไม่มีเวลา AI ฟังเสียงร้องแล้วใส่ให้".to_string(),
        ),
        Heard::Writing | Heard::Written => (AI_LYRICS, AI_LYRICS_HINT.to_string()),
    });
    match (offset_ms, made) {
        (0, None) => ("จังหวะเนื้อ".into(), "กดเพื่อคืนค่าเดิม".into()),
        (0, Some((label, hint))) => (
            format!("{} {label}", icons::WAVEFORM),
            format!("{hint} · ปิดได้ในหน้าตั้งค่า"),
        ),
        (by_hand, None) => (secs(by_hand), "กดเพื่อคืนค่าเดิม".into()),
        (by_hand, Some((_, hint))) => (
            format!("{} {}", icons::WAVEFORM, secs(by_hand)),
            format!(
                "{hint} · ปิดได้ในหน้าตั้งค่า\nเลื่อนเองเพิ่มอีก {} · กดเพื่อยกเลิกส่วนที่เลื่อนเอง",
                secs(by_hand)
            ),
        ),
    }
}

/// The lyrics shown were written down by listening.
fn by_ai(song: &Song) -> bool {
    matches!(song.lyrics_heard, Some(Heard::Writing | Heard::Written)) && !song.lyrics.is_empty()
}

/// Texture holding the newest video frame of the current song.
pub struct VideoPicture {
    song_id: Option<String>,
    seq: u64,
    /// What to paint; none until the song's first frame.
    texture: Option<TextureId>,
    /// Converts frames on the GPU; none when running on OpenGL.
    yuv: Option<YuvPicture>,
    rgb: Option<TextureHandle>,
}

impl VideoPicture {
    pub fn new(gpu: Option<RenderState>) -> Self {
        Self {
            song_id: None,
            seq: 0,
            texture: None,
            yuv: gpu.map(YuvPicture::new),
            rgb: None,
        }
    }

    pub fn accepts_yuv(&self) -> bool {
        self.yuv.is_some()
    }

    /// Upload the newest frame; forget the old picture when the song changes.
    pub fn update(&mut self, ctx: &egui::Context, shared: &Shared, current: Option<&Song>) {
        let song_id = current.map(|song| song.id.as_str());
        if self.song_id.as_deref() != song_id {
            self.song_id = song_id.map(str::to_string);
            self.seq = 0;
            self.texture = None;
        }
        if !current.is_some_and(|song| song.mode.is_video()) {
            return;
        }
        let Some(frame) = shared.video.take_frame_if_new(self.seq) else {
            return;
        };
        self.seq = frame.seq;
        self.texture = match (&frame.picture, &mut self.yuv, &mut self.rgb) {
            (Picture::Yuv(yuv), Some(converter), _) => Some(converter.upload(yuv)),
            // The decoder only produces YUV when there is a converter.
            (Picture::Yuv(_), None, _) => None,
            (Picture::Rgb(image), _, Some(texture)) => {
                texture.set(image.clone(), TextureOptions::LINEAR);
                Some(texture.id())
            }
            (Picture::Rgb(image), _, rgb) => {
                let name = "rustoke_video_frame";
                let texture = ctx.load_texture(name, image.clone(), TextureOptions::LINEAR);
                Some(rgb.insert(texture).id())
            }
        };
    }

    fn show(&self, ui: &mut Ui, error: Option<&str>) {
        // Leave a line for the error below the picture.
        let error_height = if error.is_some() { 28.0 } else { 0.0 };
        let available = Vec2::new(
            ui.available_width().max(160.0),
            (ui.available_height() - error_height).max(120.0),
        );
        let width = available.x.min(available.y * VIDEO_ASPECT);
        let size = Vec2::new(width, width / VIDEO_ASPECT);
        ui.add_space((available.y - size.y) / 2.0);
        ui.vertical_centered(|ui| {
            if let Some(texture) = self.texture {
                ui.image((texture, size));
                if let Some(error) = error {
                    ui.add_space(6.0);
                    wrapped(ui, warning(&format!("วิดีโอ: {error}"), 12.5));
                }
                return;
            }
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, CornerRadius::same(12), pal().card);
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                error.unwrap_or("กำลังโหลดวิดีโอจาก YouTube..."),
                FontId::proportional(14.0),
                if error.is_some() {
                    pal().red
                } else {
                    pal().muted
                },
            );
        });
    }
}

/// The translation, if the host wants one and it is in the chosen language.
fn shown_translation<'a>(view: &View, song: &'a Song) -> Option<&'a Translation> {
    let setting = view.shared.translation();
    let translation = song.translation.as_deref()?;
    (setting.on && translation.language == setting.language).then_some(translation)
}

/// `missing_hint` tells the operator how to load lyrics when there are none.
fn lyrics_view(
    ui: &mut Ui,
    song: &Song,
    translation: Option<&Translation>,
    position_secs: f64,
    max_line: f32,
    look: LyricLook,
    missing_hint: Option<&str>,
) {
    let lyrics = &song.lyrics;
    if !lyrics.synced.is_empty() {
        let timeline = Timeline::new(lyrics, song.duration_secs);
        karaoke::show(
            ui,
            lyrics,
            translation,
            &timeline,
            position_secs,
            max_line,
            look,
        );
    } else if let Some(plain) = lyrics.plain.as_deref().filter(|p| !p.trim().is_empty()) {
        // Plain lyrics grow with the window only in the separate window.
        let size = if max_line > MAIN_MAX_LINE {
            (ui.available_height() * 0.04).clamp(20.0, 48.0)
        } else {
            20.0
        };
        let meaning_size = size * 0.7 * f32::from(look.translation_size) / 100.0;
        let size = size * f32::from(look.style.size) / 100.0;
        let meaning_size = meaning_size.min(size);
        let color = lyric_color(look.style.unsung);
        egui::ScrollArea::vertical()
            .id_salt("plain_lyrics")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    for line in plain.lines() {
                        if line.trim().is_empty() {
                            ui.add_space(12.0);
                        } else {
                            wrapped(ui, text(line, size, color).font(lyric(size, look.font)));
                            if let Some(meaning) = translation.and_then(|t| t.line(line)) {
                                let size = meaning_size;
                                wrapped(
                                    ui,
                                    text(meaning, size, pal().muted).font(lyric(size, look.font)),
                                );
                                ui.add_space(size * 0.4);
                            }
                        }
                    }
                });
            });
    } else if song.lyrics_loading {
        centered_block(ui, "lyrics_loading", 480.0, |ui| {
            ui.label(text(icons::MUSIC_NOTES, 32.0, pal().dim));
            ui.label(heading("กำลังหาเนื้อเพลง...", 18.0));
        });
    } else if song.lyrics_heard == Some(Heard::Writing) {
        centered_block(ui, "lyrics_writing", 480.0, |ui| {
            ui.label(text(icons::WAVEFORM, 32.0, pal().dim));
            ui.label(heading("ไม่พบเนื้อเพลง · AI กำลังฟังเสียงร้อง...", 18.0));
            let note = "เนื้อเพลงจะขึ้นเมื่อฟังออก อาจมีคำที่ไม่ตรง";
            wrapped(ui, text(note, 13.0, pal().muted));
        });
    } else {
        centered_block(ui, "no_lyrics", 480.0, |ui| {
            ui.label(text(icons::MUSIC_NOTES, 32.0, pal().dim));
            ui.label(heading("ไม่พบเนื้อเพลงสำหรับเพลงนี้", 18.0));
            if let Some(hint) = missing_hint {
                wrapped(ui, text(hint, 13.0, pal().muted));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_timing_label_tells_what_was_moved() {
        let label = |offset, synced| timing_label(offset, synced).0;
        assert_eq!(label(0, None), "จังหวะเนื้อ");
        assert_eq!(label(-500, None), "-0.5 วิ");
        let synced = format!("{} ปรับตามเสียงร้อง", icons::WAVEFORM);
        assert_eq!(label(0, Some(Heard::Moved(600))), synced);
        assert_eq!(
            label(500, Some(Heard::Moved(600))),
            format!("{} +0.5 วิ", icons::WAVEFORM)
        );
        assert!(
            timing_label(0, Some(Heard::Moved(600)))
                .1
                .contains("+0.6 วิ")
        );
    }
}
