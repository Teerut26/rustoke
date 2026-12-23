//! Main area while a song is playing: lyrics or video.

use std::sync::Arc;

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Galley, Rect, Sense, Shape, TextureHandle,
    TextureId, TextureOptions, Ui, Vec2, emath::TSTransform, pos2, text::LayoutJob,
};
use eframe::egui_wgpu::RenderState;
use egui_phosphor::regular as icons;

use super::lyrics_dialog::LyricsTarget;
use super::theme::*;
use super::widgets::*;
use super::yuv::YuvPicture;
use super::{Requests, View};
use crate::model::{Lyrics, Song};
use crate::state::Shared;
use crate::video::Picture;

const VIDEO_ASPECT: f32 = 16.0 / 9.0;
/// Most lyric lines shown on each side of the active one.
const CONTEXT_LINES: usize = 3;
/// Largest active lyric line in the main window and in the separate window,
/// which is often shown much bigger.
const MAIN_MAX_LINE: f32 = 72.0;
const DISPLAY_MAX_LINE: f32 = 160.0;
/// How far a long lyric line may shrink before it wraps.
const MIN_LINE_SCALE: f32 = 0.6;

pub fn show(
    ui: &mut Ui,
    view: &View,
    song: &Song,
    picture: &VideoPicture,
    requests: &mut Requests,
) {
    header(ui, view, song, requests);
    ui.add_space(12.0);
    if song.mode.is_video() {
        picture.show(ui, view.shared.video.error().as_deref());
    } else {
        let hint = "กดปุ่ม “เนื้อเพลง” ด้านบนเพื่อค้นหา/โหลดใหม่";
        let position = view.engine.position_secs - song.lyrics_offset_secs();
        lyrics_view(ui, song, position, MAIN_MAX_LINE, Some(hint));
    }
}

/// The stage without controls, for the separate karaoke window.
pub fn show_display(ui: &mut Ui, view: &View, song: &Song, picture: &VideoPicture) {
    ui.vertical_centered(|ui| {
        truncated(ui, heading(&song.title, 26.0));
        truncated(ui, text(song_meta(song), 17.0, MUTED));
    });
    ui.add_space(12.0);
    if song.mode.is_video() {
        picture.show(ui, view.shared.video.error().as_deref());
    } else {
        let position = view.engine.position_secs - song.lyrics_offset_secs();
        lyrics_view(ui, song, position, DISPLAY_MAX_LINE, None);
    }
}

fn song_meta(song: &Song) -> String {
    let artist = artist_or_default(&song.artist);
    format!("{artist} · เพิ่มโดย {}", song.owner_name)
}

/// Song title and artist, with the lyrics button or video mode on the right.
fn header(ui: &mut Ui, view: &View, song: &Song, requests: &mut Requests) {
    let timing = !song.mode.is_video() && !song.lyrics.synced.is_empty();
    split_row(
        ui,
        if timing { 470.0 } else { 180.0 },
        46.0,
        |ui| {
            truncated(ui, heading(&song.title, 18.0));
            truncated(ui, text(song_meta(song), 13.0, MUTED));
        },
        |ui| {
            if song.mode.is_video() {
                badge(ui, song.mode.short_label(), ACCENT);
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
    let offset = song.lyrics_offset_secs();
    if ui
        .add(small_btn("ตรงนี้"))
        .on_hover_text("กดตอนนักร้องเริ่มท่อน ให้เนื้อเพลงตั้งแต่ท่อนนั้นตรงกับเสียง")
        .clicked()
    {
        view.shared.sync_lyrics_now(&song.id);
    }
    if ui
        .add(small_btn("ช้าลง"))
        .on_hover_text("ให้เนื้อเพลงขึ้นช้าลง 0.5 วินาที")
        .clicked()
    {
        view.shared.shift_lyrics(&song.id, 1);
    }
    let label = if song.lyrics_offset_ms == 0 && song.unfixed_lyrics.is_none() {
        text("จังหวะเนื้อ", 12.0, MUTED)
    } else {
        text(format!("{offset:+.1} วิ"), 12.0, ACCENT)
    };
    if ui
        .add(egui::Label::new(label).sense(Sense::click()))
        .on_hover_text("กดเพื่อคืนค่าเดิม")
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

/// `missing_hint` tells the operator how to load lyrics when there are none.
fn lyrics_view(
    ui: &mut Ui,
    song: &Song,
    position_secs: f64,
    max_line: f32,
    missing_hint: Option<&str>,
) {
    let lyrics = &song.lyrics;
    if !lyrics.synced.is_empty() {
        synced_lyrics(ui, lyrics, position_secs, max_line);
    } else if let Some(plain) = lyrics.plain.as_deref().filter(|p| !p.trim().is_empty()) {
        // Plain lyrics grow with the window only in the separate window.
        let size = if max_line > MAIN_MAX_LINE {
            (ui.available_height() * 0.04).clamp(20.0, 48.0)
        } else {
            20.0
        };
        egui::ScrollArea::vertical()
            .id_salt("plain_lyrics")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    for line in plain.lines() {
                        if line.trim().is_empty() {
                            ui.add_space(12.0);
                        } else {
                            wrapped(ui, text(line, size, TEXT));
                        }
                    }
                });
            });
    } else if song.lyrics_loading {
        centered_block(ui, "lyrics_loading", 480.0, |ui| {
            ui.label(text(icons::MUSIC_NOTES, 32.0, DIM));
            ui.label(heading("กำลังหาเนื้อเพลง...", 18.0));
        });
    } else {
        centered_block(ui, "no_lyrics", 480.0, |ui| {
            ui.label(text(icons::MUSIC_NOTES, 32.0, DIM));
            ui.label(heading("ไม่พบเนื้อเพลงสำหรับเพลงนี้", 18.0));
            if let Some(hint) = missing_hint {
                wrapped(ui, text(hint, 13.0, MUTED));
            }
        });
    }
}

/// Width of the first `chars` characters, counted row after row.
fn sung_width(galley: &Galley, mut chars: f32) -> f32 {
    let mut width = 0.0;
    for row in &galley.rows {
        let glyphs = row.glyphs.len() as f32;
        if chars >= glyphs {
            width += row.rect().width();
            chars -= glyphs;
            continue;
        }
        if let Some(glyph) = row.glyphs.get(chars as usize) {
            width += glyph.pos.x + glyph.advance_width * chars.fract();
        }
        break;
    }
    width
}

/// The line being sung in the middle of the stage, with as many lines before
/// and after it as fit. Text grows with the window.
fn synced_lyrics(ui: &mut Ui, lyrics: &Lyrics, position_secs: f64, max_line: f32) {
    let (rect, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
    let painter = ui.painter_at(rect);
    let active_size = (rect.height() * 0.09).clamp(30.0, max_line);
    let context_size = active_size * 0.56;
    let gap = active_size * 0.5;

    let layout = |index: usize, font: FontId, color: Color32| {
        let line = lyrics.synced[index].text.trim();
        // An empty line marks an instrumental break.
        let line = if line.is_empty() {
            icons::MUSIC_NOTES
        } else {
            line
        };
        // Thai has no spaces between words, so wrapping can split a word.
        // Shrink a long line first and wrap only if it is still too wide.
        let max_width = rect.width() * 0.92;
        let full = painter.layout_no_wrap(line.to_owned(), font.clone(), color);
        let scale = (max_width / full.size().x).clamp(MIN_LINE_SCALE, 1.0);
        let font = FontId::new((font.size * scale).floor(), font.family);
        let mut job = LayoutJob::simple(line.to_owned(), font, color, max_width);
        job.halign = Align::Center;
        painter.layout_job(job)
    };

    // Before the first line starts it waits in the middle, not yet highlighted.
    let started = lyrics.lines_started(position_secs);
    let focus = started.saturating_sub(1);
    let galley = layout(focus, bold(active_size), TEXT);
    let height = galley.size().y;
    let mut above = rect.center().y - height / 2.0;
    let mut below = above + height;

    // When a line starts, everything glides up one place while the new line
    // grows and the sung one shrinks.
    let eased = 1.0 - (1.0 - lyrics.line_scroll(position_secs)).powi(3);
    let shift = (1.0 - eased) * (height / 2.0 + gap + context_size * 0.7);
    let small = context_size / active_size;
    let paint = |galley: Arc<Galley>, top: f32, scale: f32, color: Option<Color32>| {
        let top = top + shift;
        let pivot = pos2(rect.center().x, top + galley.size().y / 2.0);
        let zoom = TSTransform::new(pivot.to_vec2() * (1.0 - scale), scale);
        let pos = pos2(rect.center().x, top);
        let mut shape = match color {
            Some(color) => Shape::galley_with_override_text_color(pos, galley, color),
            None => Shape::galley(pos, galley, TEXT),
        };
        shape.transform(zoom);
        (shape, zoom)
    };

    let scale = small + (1.0 - small) * eased;
    let instrumental = lyrics.synced[focus].text.trim().is_empty();
    if started > 0 && instrumental {
        painter.add(paint(galley, above, scale, Some(ACCENT)).0);
    } else {
        painter.add(paint(galley.clone(), above, scale, None).0);
        // Colour the sung part from left to right, one wrapped row at a time.
        let total: f32 = galley.rows.iter().map(|row| row.rect().width()).sum();
        let mut left = match lyrics.sung_chars(position_secs) {
            Some(sung) => sung_width(&galley, sung),
            None => lyrics.line_progress(position_secs) * total,
        };
        let origin = pos2(rect.center().x, above + shift);
        for (index, row) in galley.rows.iter().enumerate() {
            if left <= 0.0 {
                break;
            }
            let row_rect = row.rect().translate(origin.to_vec2());
            // Tall Thai marks may reach past the first and last rows.
            let top = if index == 0 { gap } else { 0.0 };
            let bottom = if index + 1 == galley.rows.len() {
                gap
            } else {
                0.0
            };
            let sung = Rect::from_min_max(
                pos2(row_rect.left() - gap, row_rect.top() - top),
                pos2(
                    row_rect.left() + left.min(row_rect.width()),
                    row_rect.bottom() + bottom,
                ),
            );
            let (shape, zoom) = paint(galley.clone(), above, scale, Some(ACCENT));
            painter.with_clip_rect(zoom * sung).add(shape);
            left -= row_rect.width();
        }
    }

    // The countdown takes the place of the lines already sung.
    let countdown = lyrics.countdown(position_secs);
    if let Some(count) = countdown {
        let dots = vec!["•"; count.into()].join(" ");
        painter.text(
            pos2(rect.center().x, above - gap + shift),
            Align2::CENTER_BOTTOM,
            format!("{dots}   {count}"),
            bold(active_size),
            ACCENT,
        );
    }

    let context = if countdown.is_some() {
        focus..focus
    } else {
        focus.saturating_sub(CONTEXT_LINES)..focus
    };
    for index in context.rev() {
        let galley = layout(index, FontId::proportional(context_size), DIM);
        above -= gap + galley.size().y;
        if above < rect.top() {
            break;
        }
        let scale = if index + 1 == focus {
            1.0 / small + (1.0 - 1.0 / small) * eased
        } else {
            1.0
        };
        painter.add(paint(galley, above, scale, None).0);
    }
    let last = lyrics.synced.len().min(focus + 1 + CONTEXT_LINES);
    for index in focus + 1..last {
        let color = if index == focus + 1 { TEXT } else { MUTED };
        let galley = layout(index, FontId::proportional(context_size), color);
        below += gap;
        let bottom = below + galley.size().y;
        if bottom > rect.bottom() {
            break;
        }
        painter.add(paint(galley, below, 1.0, None).0);
        below = bottom;
    }
}
