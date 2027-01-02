//! Card in the bottom right corner of the stage that announces the next song
//! shortly before the current one ends.

use eframe::egui::text::{LayoutJob, TextWrapping};
use eframe::egui::{Color32, CornerRadius, FontId, Rect, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};

use super::View;
use super::cover::{self, Quality};
use super::theme::*;
use super::widgets::{artist_or_default, singer_line};
use crate::audio::EngineSnapshot;
use crate::state::GuiQueueItem;

/// How long before the end the card appears, in seconds as heard.
const NOTICE_SECS: f64 = 20.0;
const FADE_SECS: f64 = 0.6;

/// Paint the card over `area` when the song is about to end.
pub fn show(ui: &Ui, area: Rect, view: &View) {
    let opacity = opacity(&view.engine);
    if let Some(song) = view.songs.next.as_ref().filter(|_| opacity > 0.0) {
        paint(ui, area, song, opacity);
    }
}

/// The card is fading in, so the stage has to be drawn smoothly.
pub fn is_fading(view: &View) -> bool {
    let opacity = opacity(&view.engine);
    view.songs.next.is_some() && opacity > 0.0 && opacity < 1.0
}

/// Follows from the position alone, so that seeking back hides the card again.
fn opacity(engine: &EngineSnapshot) -> f32 {
    if !engine.has_track || engine.duration_secs <= 0.0 {
        return 0.0;
    }
    let speed = f64::from(engine.speed.max(0.1));
    let left = (engine.duration_secs - engine.position_secs) / speed;
    ((NOTICE_SECS - left) / FADE_SECS).clamp(0.0, 1.0) as f32
}

fn paint(ui: &Ui, area: Rect, song: &GuiQueueItem, opacity: f32) -> Rect {
    let size = (area.height() * 0.03).clamp(11.0, 32.0);
    let pad = size;
    let gap = size * 0.3;
    // Leaves room for the beat counter in the other corner.
    let widest = (area.width() * 0.45).min(size * 28.0) - pad * 2.0;
    let cover = size * 5.0;
    let widest = widest - cover - pad;

    let mut painter = ui.painter().clone();
    painter.multiply_opacity(opacity);
    let line = |text: &str, font: FontId, color: Color32| {
        let mut job = LayoutJob::simple_singleline(text.to_owned(), font, color);
        job.wrap = TextWrapping::truncate_at_width(widest);
        painter.layout_job(job)
    };
    let lines = [
        line("เพลงถัดไป", FontId::proportional(size * 0.9), pal().accent),
        line(&song.title, bold(size * 1.3), pal().text),
        line(
            artist_or_default(&song.artist, song.mode),
            FontId::proportional(size),
            pal().muted,
        ),
        line(
            &singer_line(song.singer()),
            FontId::proportional(size),
            pal().text,
        ),
    ];
    let width = lines.iter().map(|l| l.size().x).fold(0.0, f32::max);
    let height: f32 = lines.iter().map(|l| l.size().y).sum();
    let height = height + gap * (lines.len() - 1) as f32;
    let content = vec2(cover + pad + width, height.max(cover));
    let card = content + Vec2::splat(pad * 2.0);
    let card = Rect::from_min_size(area.right_bottom() - card, card);

    // Keeps it readable over lyrics and video.
    painter.rect(
        card,
        CornerRadius::same(10),
        alpha(pal().bg, 225),
        Stroke::new(1.0, pal().border_strong),
        StrokeKind::Inside,
    );
    let inside = card.shrink(pad);
    let square = Rect::from_center_size(
        pos2(inside.left() + cover / 2.0, inside.center().y),
        Vec2::splat(cover),
    );
    cover::paint(&painter, square, &song.video_id, Quality::Large);
    let mut at = pos2(square.right() + pad, inside.center().y - height / 2.0);
    for galley in lines {
        let height = galley.size().y;
        painter.galley(at, galley, pal().text);
        at.y += height + gap;
    }
    card
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{PlayMode, SongStatus};
    use eframe::egui::{Context, RawInput};

    fn engine(position_secs: f64, speed: f32) -> EngineSnapshot {
        EngineSnapshot {
            has_track: true,
            playing: true,
            paused: false,
            ended: false,
            position_secs,
            duration_secs: 200.0,
            pitch_semitones: 0.0,
            speed,
            vocal_gain: 0.0,
            vocal_pending: false,
            buffering: false,
            volume: 1.0,
            normalized_db: None,
            device_error: None,
            null_output: false,
        }
    }

    #[test]
    fn appears_for_the_last_seconds() {
        assert_eq!(opacity(&engine(0.0, 1.0)), 0.0);
        assert_eq!(opacity(&engine(179.9, 1.0)), 0.0);
        let fading = opacity(&engine(180.3, 1.0));
        assert!(fading > 0.0 && fading < 1.0);
        assert_eq!(opacity(&engine(181.0, 1.0)), 1.0);
        assert_eq!(opacity(&engine(200.0, 1.0)), 1.0);
        // At half speed, 15 seconds of the song last 30.
        assert_eq!(opacity(&engine(185.0, 0.5)), 0.0);
        assert_eq!(opacity(&engine(191.0, 0.5)), 1.0);
        let nothing = EngineSnapshot {
            has_track: false,
            ..engine(190.0, 1.0)
        };
        assert_eq!(opacity(&nothing), 0.0);
    }

    #[test]
    fn long_names_stay_inside_the_corner() {
        let ctx = Context::default();
        setup(&ctx);
        let song = GuiQueueItem {
            id: "a".into(),
            video_id: "a".into(),
            title: "ชื่อเพลงที่ยาวมาก ๆ ".repeat(20),
            artist: "Artist ".repeat(40),
            owner_name: "สมชาย".into(),
            mode: PlayMode::Karaoke,
            status: SongStatus::Ready,
            duration_secs: None,
            progress_pct: None,
            elapsed_secs: None,
            key: 0,
            play_next: false,
            is_desktop: false,
            is_auto: false,
            can_up: false,
            can_down: false,
        };
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            for size in [vec2(416.0, 260.0), vec2(1870.0, 980.0)] {
                let area = Rect::from_min_size(pos2(32.0, 80.0), size);
                let card = paint(ui, area, &song, 1.0);
                assert!(area.contains_rect(card), "{card:?} in {area:?}");
                assert!(card.width() <= area.width() * 0.451);
                assert!(card.height() < area.height() * 0.6);
            }
        });
        out.textures_delta.clear();
    }
}
