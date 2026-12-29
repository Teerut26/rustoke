//! Side panel: upcoming and failed songs.

use eframe::egui::{self, Color32, CornerRadius, Rect, Ui, Vec2, vec2};
use egui_phosphor::regular as icons;

use super::cover::{self, Quality};
use super::lyrics_dialog::LyricsTarget;
use super::radio_panel::{RadioPanel, radio_btn};
use super::theme::*;
use super::widgets::*;
use super::{Requests, View};
use crate::model::{PlayMode, SongStatus};
use crate::state::{AUTO_QUEUE_SIZE, DESKTOP_CLIENT_ID, GuiQueueItem};

const COVER_SIZE: f32 = 44.0;

pub fn show(ui: &mut Ui, view: &View, radio: &mut RadioPanel, requests: &mut Requests) {
    let queue = &view.songs.queue;
    let failed = &view.songs.failed;
    auto_queue_switch(ui, view);
    ui.add_space(6.0);
    radio.show(ui, view, requests);
    divider(ui, 6.0);
    let summary = format!("{} เพลง · สลับรอบละ 1 เพลงต่อคน", queue.len());
    ui.label(text(summary, 12.5, pal().muted));
    ui.add_space(6.0);

    egui::ScrollArea::vertical()
        .id_salt("queue_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if queue.is_empty() && failed.is_empty() {
                empty_queue(ui, requests);
            }
            for (index, item) in queue.iter().enumerate() {
                queue_row(ui, view, item, Some(index + 1), requests);
            }
            if !failed.is_empty() {
                ui.add_space(6.0);
                ui.label(heading("เพิ่มเพลงไม่สำเร็จ", 13.0).color(pal().red));
                for item in failed {
                    queue_row(ui, view, item, None, requests);
                }
            }
        });
}

fn auto_queue_switch(ui: &mut Ui, view: &View) {
    let on = view.shared.auto_queue();
    if switch_row(ui, on, "คิวอัตโนมัติ")
        && let Err(error) = view.shared.set_auto_queue(!on)
    {
        eprintln!("[settings] {error}");
    }
    let nothing_picked = view.songs.current.is_none() && view.songs.queue.is_empty();
    let hint = if !on {
        format!("เปิดเพื่อเติมเพลงแนวเดียวกับในคิว ให้มีรอครบ {AUTO_QUEUE_SIZE} เพลงเสมอ")
    } else if view.shared.radio("").is_some() {
        "ตอนนี้เรดิโอเติมเพลงให้อยู่ คิวอัตโนมัติจะทำงานต่อเมื่อหยุดเรดิโอ".to_string()
    } else if view.shared.auto_queue_failed() {
        "หาเพลงมาเติมไม่สำเร็จ จะลองใหม่เอง".to_string()
    } else if nothing_picked {
        "เพิ่มเพลงแรกก่อน แล้วจะเติมเพลงแนวเดียวกันให้".to_string()
    } else {
        "เติมเพลงแนวเดียวกันให้เรื่อย ๆ · เพลงที่คนเลือกได้เล่นก่อนเสมอ".to_string()
    };
    wrapped(ui, text(hint, 12.0, pal().muted));
}

fn empty_queue(ui: &mut Ui, requests: &mut Requests) {
    ui.add_space(48.0);
    ui.vertical_centered(|ui| {
        ui.label(text(icons::QUEUE, 32.0, pal().dim));
        ui.label(heading("ยังไม่มีเพลงในคิว", 15.0));
        ui.add_space(6.0);
        let label = format!("{}  เพิ่มเพลง", icons::PLUS);
        if ui.add(small_btn(label)).clicked() {
            requests.open_add = true;
        }
    });
}

/// One song. `number` is its place in the queue, `None` for failed songs.
fn queue_row(
    ui: &mut Ui,
    view: &View,
    item: &GuiQueueItem,
    number: Option<usize>,
    requests: &mut Requests,
) {
    let has_lyrics = number.is_some() && !item.mode.is_video();
    let buttons = match (number, has_lyrics) {
        (Some(_), true) => 3.0,
        (Some(_), false) => 2.0,
        (None, _) => 1.0,
    };
    row_frame().show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.horizontal_top(|ui| {
            // Buttons must not outgrow the space kept for them.
            ui.spacing_mut().button_padding = Vec2::splat(4.0);
            let cover = cover::show(ui, &item.video_id, COVER_SIZE, Quality::Small);
            place_tag(ui, cover.rect, number);
            split_row(
                ui,
                buttons * 32.0 + 8.0,
                COVER_SIZE,
                |ui| song_names(ui, item),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let size = [30.0, 30.0];
                    let remove = icon_btn(icons::X, 14.0, pal().muted, size);
                    if ui.add(remove).on_hover_text("ลบเพลงนี้").clicked() {
                        let _ = view.shared.remove_song("", &item.id, true);
                    }
                    let lyrics = icon_btn(icons::MUSIC_NOTE, 14.0, pal().muted, size);
                    if has_lyrics
                        && ui
                            .add(lyrics)
                            .on_hover_text("ค้นหา / เปลี่ยนเนื้อเพลง")
                            .clicked()
                    {
                        requests.open_lyrics = Some(LyricsTarget {
                            song_id: item.id.clone(),
                            title: item.title.clone(),
                            artist: item.artist.clone(),
                            duration_secs: item.duration_secs,
                        });
                    }
                    if number.is_some() {
                        let color = if item.play_next {
                            pal().accent
                        } else {
                            pal().muted
                        };
                        let hint = if item.play_next {
                            "ยกเลิกเล่นถัดไป"
                        } else {
                            "เล่นเพลงนี้ถัดไป"
                        };
                        let next = icon_btn(icons::ARROW_LINE_UP, 14.0, color, size);
                        if ui.add(next).on_hover_text(hint).clicked() {
                            view.shared.toggle_play_next(&item.id);
                        }
                    }
                },
            );
        });
        song_status(ui, view, item, requests);
    });
}

/// The place in the queue, or a warning, on the corner of the cover.
fn place_tag(ui: &Ui, cover: Rect, number: Option<usize>) {
    let (label, color) = match number {
        Some(number) => (number.to_string(), pal().text),
        None => (icons::WARNING.to_string(), pal().red),
    };
    let painter = ui.painter();
    let galley = painter.layout_no_wrap(label, bold(11.0), color);
    let size = vec2((galley.size().x + 8.0).max(18.0), 18.0);
    let tag = Rect::from_min_size(cover.min, size);
    painter.rect_filled(tag, CornerRadius::same(5), alpha(pal().bg, 215));
    painter.galley(tag.center() - galley.size() / 2.0, galley, color);
}

/// Title, artist and owner.
fn song_names(ui: &mut Ui, item: &GuiQueueItem) {
    truncated(ui, text(&item.title, 13.5, pal().text)).on_hover_text(&item.title);
    let artist = artist_or_default(&item.artist, item.mode);
    // A long artist cuts off the rest, and these songs have to stand out.
    let names = if item.is_auto {
        format!("{} · {artist}", item.owner_name)
    } else {
        format!("{artist} · {}", item.owner_name)
    };
    let meta = with_duration(names, item.duration_secs);
    truncated(ui, text(meta, 12.0, pal().muted));
}

/// How far the song is and how it will be played, or why it failed.
fn song_status(ui: &mut Ui, view: &View, item: &GuiQueueItem, requests: &mut Requests) {
    if let Some(error) = item.status.error() {
        truncated(ui, text(error, 12.0, pal().red)).on_hover_text(error);
        return;
    }
    let (status, color) = status_label(item);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(6.0);
        badge(ui, &status, color);
        if item.mode != PlayMode::Karaoke {
            badge(ui, item.mode.short_label(), pal().muted);
        }
        if item.key != 0 {
            badge(ui, &format!("คีย์ {:+}", item.key), pal().muted);
        }
        if item.play_next {
            badge(ui, "เล่นถัดไป", pal().accent);
        }
        // Here, because the buttons above leave the title no more room.
        if radio_btn(ui, true, 22.0) {
            requests.radio = Some(item.into());
        }
    });
    // This machine's own songs can be reordered here, like on a phone.
    if !item.is_desktop || !(item.can_up || item.can_down) {
        return;
    }
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for (icon, up, enabled, hint) in [
            (icons::CARET_UP, true, item.can_up, "ร้องก่อนเพลงก่อนหน้าของฉัน"),
            (
                icons::CARET_DOWN,
                false,
                item.can_down,
                "ร้องหลังเพลงถัดไปของฉัน",
            ),
        ] {
            let button = small_btn(icon);
            if ui
                .add_enabled(enabled, button)
                .on_hover_text(hint)
                .clicked()
            {
                let _ = view.shared.move_song(DESKTOP_CLIENT_ID, &item.id, up);
            }
        }
    });
}

fn status_label(item: &GuiQueueItem) -> (String, Color32) {
    let working = |label: &str| {
        let label = with_duration(label.to_string(), item.elapsed_secs.map(|s| s as f64));
        (label, pal().accent)
    };
    match item.status {
        SongStatus::Ready => match item.progress_pct {
            Some(pct) if item.mode != PlayMode::Midi => {
                (format!("พร้อมเล่น · ตัดเสียงร้อง {pct}%"), pal().accent)
            }
            _ => ("พร้อมเล่น".to_string(), pal().accent),
        },
        SongStatus::Queued => ("รอคิว".to_string(), pal().muted),
        SongStatus::Downloading => match item.progress_pct {
            Some(pct) => working(&format!("{} {pct}%", preparing_label(item.mode))),
            None => working(preparing_label(item.mode)),
        },
        SongStatus::Failed(_) => ("ล้มเหลว".to_string(), pal().red),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Shared;
    use eframe::egui::{Pos2, RawInput, Shape};

    fn item(number: usize, is_auto: bool) -> GuiQueueItem {
        GuiQueueItem {
            id: number.to_string(),
            video_id: number.to_string(),
            title: format!("เพลงที่ {number}"),
            artist: "ศิลปินที่มีชื่อยาวมาก ".repeat(4),
            owner_name: if is_auto {
                "คิวอัตโนมัติ"
            } else {
                "สมชาย"
            }
            .into(),
            mode: PlayMode::Karaoke,
            status: SongStatus::Queued,
            duration_secs: Some(215.0),
            progress_pct: None,
            elapsed_secs: None,
            key: 0,
            play_next: false,
            is_desktop: false,
            is_auto,
            can_up: false,
            can_down: false,
        }
    }

    #[test]
    fn the_switch_and_the_songs_fit_the_panel() {
        let (engine, audio) = crate::audio::init_null_audio(None);
        let commands = tokio::sync::mpsc::unbounded_channel().0;
        let shared = Shared::new(Default::default(), engine, commands);
        for count in [0, 5] {
            let mut songs = shared.queue_snapshot();
            songs.queue = (1..=count).map(|n| item(n, n > 2)).collect();
            let view = View {
                shared: &shared,
                audio: &audio,
                engine: songs.engine.clone(),
                server: shared.server_dto(),
                songs,
            };
            let ctx = egui::Context::default();
            setup(&ctx);
            let mut texts = Vec::new();
            for _ in 0..2 {
                let input = RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, [320.0, 640.0].into())),
                    ..RawInput::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    let radio = &mut RadioPanel::default();
                    show(ui, &view, radio, &mut Requests::default());
                });
                out.textures_delta.clear();
                let shapes = out.shapes.iter().filter_map(|c| match &c.shape {
                    Shape::Text(t) if !t.galley.text().is_empty() => {
                        Some((t.galley.text().to_string(), t.visual_bounding_rect()))
                    }
                    _ => None,
                });
                texts = shapes.collect();
            }
            assert!(texts.iter().any(|(t, _)| t == "คิวอัตโนมัติ"));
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
        }
    }

    #[test]
    fn the_switch_can_be_clicked_anywhere() {
        let ctx = egui::Context::default();
        setup(&ctx);
        for x in [10.0, 160.0, 310.0] {
            let button = |pressed| egui::Event::PointerButton {
                pos: Pos2::new(x, 14.0),
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            };
            let mut clicked = false;
            let moved = egui::Event::PointerMoved(Pos2::new(x, 14.0));
            for event in [moved, button(true), button(false)] {
                let input = RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, [320.0, 100.0].into())),
                    events: vec![event],
                    ..RawInput::default()
                };
                let mut out = ctx.run_ui(input, |ui| clicked |= switch_row(ui, false, "คิว"));
                out.textures_delta.clear();
            }
            assert!(clicked, "at {x}");
        }
    }
}
