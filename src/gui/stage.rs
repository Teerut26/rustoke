//! Main area while a song is playing: lyrics or video plus the transport bar.

use eframe::egui::{
    self, Align, Align2, CornerRadius, FontId, Frame, Layout, Margin, Sense, Slider, TextureHandle,
    TextureOptions, Ui, Vec2,
};
use egui_phosphor::regular as icons;

use super::lyrics_dialog::LyricsTarget;
use super::theme::*;
use super::widgets::*;
use super::{Requests, View};
use crate::model::{Lyrics, Song};
use crate::state::Shared;

const VIDEO_ASPECT: f32 = 16.0 / 9.0;

pub fn show(
    ui: &mut Ui,
    view: &View,
    song: &Song,
    picture: &VideoPicture,
    requests: &mut Requests,
) {
    // Pin the transport bar to the bottom of the stage; lyrics/video take the
    // remaining space above it instead of leaving a large empty area.
    egui::Panel::bottom("stage_transport")
        .resizable(false)
        .show_separator_line(false)
        .frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(0, 4)))
        .show(ui, |ui| transport(ui, view));

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        right_aligned(ui, |ui| {
            if song.mode.is_video() {
                badge(ui, song.mode.short_label(), ACCENT);
            } else if ui
                .add(small_btn(format!("{} เนื้อเพลง", icons::MUSIC_NOTE)))
                .on_hover_text("ค้นหา / โหลดเนื้อเพลงใหม่จาก LRCLIB")
                .clicked()
            {
                requests.open_lyrics = Some(LyricsTarget {
                    song_id: song.id.clone(),
                    title: song.title.clone(),
                    artist: song.artist.clone(),
                    duration_secs: song.duration_secs,
                });
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                truncated(
                    ui,
                    text(format!("{} · {}", song.title, song.artist), 12.5, DIM),
                );
            });
        });
    });
    ui.add_space(8.0);
    if song.mode.is_video() {
        picture.show(ui, view.shared.video.error().as_deref());
    } else {
        ui.vertical_centered(|ui| lyrics_view(ui, &song.lyrics, view.engine.position_secs));
    }
}

/// Texture holding the newest video frame of the current song.
#[derive(Default)]
pub struct VideoPicture {
    song_id: Option<String>,
    seq: u64,
    texture: Option<TextureHandle>,
}

impl VideoPicture {
    /// Upload the newest frame; forget the old picture when the song changes.
    pub fn update(&mut self, ctx: &egui::Context, shared: &Shared, current: Option<&Song>) {
        let song_id = current.map(|song| song.id.as_str());
        if self.song_id.as_deref() != song_id {
            *self = Self {
                song_id: song_id.map(str::to_string),
                ..Self::default()
            };
        }
        if !current.is_some_and(|song| song.mode.is_video()) {
            return;
        }
        let Some(frame) = shared.video.take_frame_if_new(self.seq) else {
            return;
        };
        self.seq = frame.seq;
        match &mut self.texture {
            Some(texture) => texture.set(frame.image, TextureOptions::LINEAR),
            None => {
                let name = "rustoke_video_frame";
                self.texture = Some(ctx.load_texture(name, frame.image, TextureOptions::LINEAR));
            }
        }
    }

    fn show(&self, ui: &mut Ui, error: Option<&str>) {
        let available = Vec2::new(
            ui.available_width().max(160.0),
            (ui.available_height() - 12.0).max(120.0),
        );
        let width = available.x.min(available.y * VIDEO_ASPECT);
        let size = Vec2::new(width, width / VIDEO_ASPECT);
        ui.add_space((available.y - size.y) * 0.35);
        ui.vertical_centered(|ui| {
            if let Some(texture) = &self.texture {
                ui.image((texture.id(), size));
                if let Some(error) = error {
                    ui.add_space(6.0);
                    wrapped(ui, warning(&format!("วิดีโอ: {error}"), 11.5));
                }
                return;
            }
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, CornerRadius::same(12), CARD);
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                error.unwrap_or("กำลังโหลดวิดีโอจาก YouTube..."),
                FontId::proportional(14.0),
                if error.is_some() { RED } else { MUTED },
            );
        });
    }
}

fn lyrics_view(ui: &mut Ui, lyrics: &Lyrics, position_secs: f64) {
    if !lyrics.synced.is_empty() {
        synced_lyrics(ui, lyrics, position_secs);
    } else if let Some(plain) = lyrics.plain.as_deref().filter(|p| !p.trim().is_empty()) {
        let height = (ui.available_height() - 10.0).max(80.0);
        egui::ScrollArea::vertical()
            .id_salt("plain_lyrics")
            .auto_shrink([false, false])
            .max_height(height)
            .show(ui, |ui| {
                for line in plain.lines() {
                    if line.trim().is_empty() {
                        ui.add_space(6.0);
                    } else {
                        ui.label(text(line, 17.0, TEXT));
                    }
                }
            });
    } else {
        ui.add_space(40.0);
        ui.label(text("ไม่พบเนื้อเพลงสำหรับเพลงนี้", 17.0, MUTED));
        ui.add_space(4.0);
        ui.label(text(
            "กดปุ่ม “เนื้อเพลง” ด้านบนเพื่อค้นหา/โหลดใหม่จาก LRCLIB",
            12.0,
            DIM,
        ));
    }
}

/// The line being sung, with two lines of context before and after it.
fn synced_lyrics(ui: &mut Ui, lyrics: &Lyrics, position_secs: f64) {
    // Number of lines already started; the last of them is the active one.
    let started = lyrics.lines_started(position_secs);
    let first = started.saturating_sub(3);
    let last = if started == 0 { 5 } else { started + 2 };
    ui.add_space(6.0);
    for (i, line) in lyrics.synced.iter().enumerate().take(last).skip(first) {
        if i + 1 == started {
            ui.add_space(10.0);
            wrapped(ui, heading(&line.text, 32.0).color(ACCENT));
            ui.add_space(10.0);
        } else if i == started {
            wrapped(ui, text(&line.text, 19.0, TEXT));
        } else {
            wrapped(ui, text(&line.text, 16.0, DIM));
        }
        ui.add_space(6.0);
    }
}

fn transport(ui: &mut Ui, view: &View) {
    let player = &view.shared.engine;
    let engine = &view.engine;
    let enabled = engine.has_track;
    let duration = engine.duration_secs.max(0.01);
    let mut position = engine.position_secs.clamp(0.0, duration);

    ui.horizontal(|ui| {
        ui.label(text(fmt_time(position), 11.5, DIM));
        ui.spacing_mut().slider_width = (ui.available_width() - 86.0).max(80.0);
        let slider = Slider::new(&mut position, 0.0..=duration).show_value(false);
        if ui.add_enabled(enabled, slider).changed() {
            player.seek(position);
        }
        ui.label(text(fmt_time(engine.duration_secs), 11.5, DIM));
    });

    ui.add_space(2.0);
    ui.vertical_centered(|ui| {
        ui.horizontal(|ui| {
            let icon = |icon| icon_btn(icon, 14.0, MUTED, [38.0, 38.0]);
            if ui
                .add_enabled(enabled, icon(icons::ARROW_COUNTER_CLOCKWISE))
                .on_hover_text("เริ่มใหม่")
                .clicked()
            {
                player.seek(0.0);
                player.play();
            }
            let label = if engine.playing {
                format!("{} หยุดชั่วคราว", icons::PAUSE)
            } else {
                format!("{} เล่น", icons::PLAY)
            };
            let play = primary_btn(label, 14.0, [150.0, 40.0]);
            if ui.add_enabled(enabled, play).clicked() {
                player.toggle_play();
            }
            if ui
                .add(icon(icons::SKIP_FORWARD))
                .on_hover_text("ข้ามไปเพลงถัดไปในคิว")
                .clicked()
            {
                view.shared.skip_current();
            }
        });
    });
}
