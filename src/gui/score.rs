//! The page after a song: the singer's points, counted up from zero.

use eframe::egui::text::{LayoutJob, TextWrapping};
use eframe::egui::{Align, Color32, CursorIcon, FontId, Galley, Rect, Sense, Ui, pos2};
use egui_phosphor::regular as icons;
use std::sync::Arc;

use super::View;
use super::theme::*;
use super::widgets::artist_or_default;
use crate::score::{Outcome, ScoreCard};

const COUNT_SECS: f32 = 1.2;
const COMPLIMENT_FADE_SECS: f32 = 0.3;

/// Draw `card` over the whole stage. When `can_dismiss`, a click goes on to the
/// next song; the separate window has no controls.
pub fn show(ui: &mut Ui, view: &View, card: &ScoreCard, can_dismiss: bool) {
    let area = ui.available_rect_before_wrap();
    let secs = card.since.elapsed().as_secs_f32();
    let error = match card.outcome {
        Some(Outcome::NotHeard) => view.shared.mic_error(),
        _ => None,
    };
    paint(ui, area, card, secs, error.as_deref(), can_dismiss);
    if can_dismiss {
        let id = ui.scope_id().with("dismiss_score");
        let stage = ui.interact(area, id, Sense::click());
        if stage.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            view.shared.dismiss_score();
            ui.ctx().request_repaint();
        }
    }
}

/// The page moves by itself, so the stage has to be drawn smoothly. That includes
/// waiting for the points: noticed late, the count would start halfway.
pub fn is_animating(card: &ScoreCard) -> bool {
    match card.outcome {
        None => true,
        Some(Outcome::Points(_)) => {
            card.since.elapsed().as_secs_f32() < COUNT_SECS + COMPLIMENT_FADE_SECS
        }
        Some(Outcome::NotHeard | Outcome::Drowned | Outcome::TooLittle) => false,
    }
}

/// The number on the stage `secs` after the points came in: fast at first, then
/// settling on `points`.
fn counted(points: u8, secs: f32) -> u8 {
    let left = 1.0 - (secs / COUNT_SECS).clamp(0.0, 1.0);
    (f32::from(points) * (1.0 - left.powi(3))).round() as u8
}

/// Something kind for every result: this is a party.
fn compliment(points: u8) -> &'static str {
    match points {
        90.. => "สุดยอด! เวทีนี้เป็นของคุณ",
        75.. => "เพราะมาก! ขอเสียงปรบมือหน่อย",
        60.. => "เยี่ยมเลย! ร้องได้อารมณ์มาก",
        40.. => "สนุกมาก! ขอฟังอีกสักเพลง",
        _ => "ใจมาเต็ม! เพลงหน้าจัดมาอีก",
    }
}

/// Returns where the ink of each piece of text ended up, from top to bottom.
fn paint(
    ui: &Ui,
    area: Rect,
    card: &ScoreCard,
    secs: f32,
    error: Option<&str>,
    can_dismiss: bool,
) -> Vec<Rect> {
    // Everything is sized from the stage, so that the page always fits.
    let size = (area.height() / 28.0).min(area.width() / 24.0);
    let gap = size * 0.4;
    let painter = ui.painter();
    let lines = |text: &str, font: FontId, color: Color32, max_rows: usize| {
        let mut job = LayoutJob::simple(text.to_owned(), font, color, area.width() * 0.92);
        job.wrap = TextWrapping {
            max_rows,
            ..job.wrap
        };
        job.halign = Align::Center;
        painter.layout_job(job)
    };
    // Names come from YouTube and phones, and may contain line breaks.
    let line = |text: &str, font: FontId, color: Color32| {
        lines(&text.replace(['\n', '\r'], " "), font, color, 1)
    };
    let mut placed = Vec::new();
    let mut put = |top: f32, galley: Arc<Galley>, opacity: f32| {
        let at = pos2(area.center().x, top);
        placed.push(galley.mesh_bounds.translate(at.to_vec2()));
        let mut painter = painter.clone();
        painter.multiply_opacity(opacity);
        painter.galley(at, galley, pal().text);
    };

    let title = line(
        &format!("{}  คะแนนร้องเพลง", icons::MICROPHONE_STAGE),
        FontId::proportional(size * 1.2),
        pal().muted,
    );
    let points = match card.outcome {
        Some(Outcome::Points(points)) => points,
        _ => 0,
    };
    let number = line(
        &counted(points, secs).to_string(),
        bold(size * 7.0),
        pal().accent,
    );
    let out_of = line("เต็ม 100", FontId::proportional(size), pal().dim);
    let praise = line(compliment(points), bold(size * 1.9), pal().text);
    let names = [
        line(
            &format!("ร้องโดย {}", card.singer),
            FontId::proportional(size * 1.3),
            pal().text,
        ),
        line(&card.title, bold(size * 1.3), pal().text),
        line(
            artist_or_default(&card.artist),
            FontId::proportional(size),
            pal().muted,
        ),
    ];
    let hint = line("คลิกเพื่อไปต่อ", FontId::proportional(size), pal().dim);

    // Room for the points is kept in every state, so that nothing jumps when
    // they come in or when the compliment follows.
    // Digits leave the part of their row below the baseline empty.
    let number_height = number.size().y * 0.82;
    let result = number_height + out_of.size().y + gap * 2.0 + praise.size().y;
    let names_height: f32 = names.iter().map(|l| l.size().y + gap).sum();
    let height = title.size().y + gap + result + gap * 3.0 + names_height;
    let bottom = area.bottom() - hint.size().y;
    let mut top = area.top() + ((bottom - area.top() - height) / 2.0).max(0.0);

    let title_height = title.size().y;
    put(top, title, 1.0);
    top += title_height + gap;
    match card.outcome {
        Some(Outcome::Points(_)) => {
            let below_number = top + number_height;
            let below = below_number + out_of.size().y + gap * 2.0;
            put(top, number, 1.0);
            put(below_number, out_of, 1.0);
            let opacity = ((secs - COUNT_SECS) / COMPLIMENT_FADE_SECS).clamp(0.0, 1.0);
            put(below, praise, opacity);
        }
        outcome => {
            let explain = |icon: &str, what: &str, hint: &str| {
                vec![
                    line(icon, FontId::proportional(size * 3.0), pal().dim),
                    line(what, bold(size * 1.9), pal().text),
                    line(hint, FontId::proportional(size * 1.2), pal().muted),
                ]
            };
            let message = if outcome.is_none() {
                vec![line(
                    "กำลังรวมคะแนน…",
                    FontId::proportional(size * 1.6),
                    pal().muted,
                )]
            } else if outcome == Some(Outcome::TooLittle) {
                explain(
                    icons::HOURGLASS_LOW,
                    "ยังให้คะแนนไม่ได้",
                    "ได้ฟังช่วงที่มีเสียงร้องน้อยเกินไป ต้องมีอย่างน้อยราว 10 วินาที",
                )
            } else if outcome == Some(Outcome::Drowned) {
                explain(
                    icons::SPEAKER_HIGH,
                    "เพลงดังกลบเสียงร้อง",
                    "ลองลดเสียงลำโพง ร้องใกล้ไมค์ขึ้น หรือใช้หูฟัง",
                )
            } else {
                let mut message = explain(
                    icons::MICROPHONE_SLASH,
                    "ไม่ได้ยินเสียงร้อง",
                    "ลองร้องให้ใกล้ไมค์ขึ้น หรือลดเสียงลำโพงลง",
                );
                if let Some(error) = error {
                    let error = format!("{} {error}", icons::WARNING);
                    message.push(lines(&error, FontId::proportional(size), pal().red, 2));
                }
                message
            };
            let height: f32 = message.iter().map(|l| l.size().y).sum();
            let mut top = top + ((result - height) / 2.0).max(0.0);
            for galley in message {
                let height = galley.size().y;
                put(top, galley, 1.0);
                top += height;
            }
        }
    }
    top += result + gap * 3.0;
    for galley in names {
        let height = galley.size().y;
        put(top, galley, 1.0);
        top += height + gap;
    }
    if can_dismiss {
        put(bottom, hint, 1.0);
    }
    placed
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Rect, vec2};
    use std::time::Instant;

    fn card(outcome: Option<Outcome>) -> ScoreCard {
        ScoreCard {
            song_id: "a".into(),
            title: "ชื่อเพลงที่ยาวมาก ๆ\n".repeat(20),
            artist: "Artist ".repeat(60),
            singer: "สมชายสายร้องเพลง".repeat(20),
            outcome,
            since: Instant::now(),
        }
    }

    #[test]
    fn counts_up_to_the_points() {
        for points in 0..=100 {
            assert_eq!(counted(points, 0.0), 0);
            let mut last = 0;
            for step in 0..=200 {
                let now = counted(points, step as f32 * 0.01);
                assert!(now >= last && now <= points, "{now} of {points}");
                last = now;
            }
            assert_eq!(counted(points, COUNT_SECS), points);
            assert_eq!(counted(points, 60.0), points);
        }
    }

    #[test]
    fn everything_fits_and_nothing_overlaps_or_jumps() {
        let ctx = Context::default();
        setup(&ctx);
        let error = "ไมค์ไม่มีเสียงเข้าเลย — ตรวจว่าอนุญาตให้แอปใช้ไมค์แล้ว ".repeat(5);
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            for size in [
                vec2(416.0, 260.0),
                vec2(1870.0, 980.0),
                vec2(300.0, 900.0),
                vec2(1800.0, 200.0),
            ] {
                let area = Rect::from_min_size(pos2(32.0, 80.0), size);
                let mut names = Vec::new();
                for (outcome, error) in [
                    (None, None),
                    (Some(Outcome::Points(0)), None),
                    (Some(Outcome::Points(100)), None),
                    (Some(Outcome::TooLittle), None),
                    (Some(Outcome::Drowned), None),
                    (Some(Outcome::NotHeard), None),
                    (Some(Outcome::NotHeard), Some(error.as_str())),
                ] {
                    for secs in [0.0, 0.5, 5.0] {
                        let placed = paint(ui, area, &card(outcome), secs, error, true);
                        for rect in &placed {
                            assert!(
                                area.contains_rect(*rect),
                                "{outcome:?}: {rect:?} in {area:?}"
                            );
                        }
                        for pair in placed.windows(2) {
                            assert!(
                                pair[0].bottom() <= pair[1].top() + 0.5,
                                "{outcome:?} in {area:?}: {pair:?}"
                            );
                        }
                        let last = placed[placed.len() - 4..].to_vec();
                        if names.is_empty() {
                            names = last;
                        } else {
                            assert_eq!(names, last, "{outcome:?} moved the names");
                        }
                    }
                }
            }
        });
        out.textures_delta.clear();
    }

    #[test]
    fn icons_have_glyphs() {
        let ctx = Context::default();
        setup(&ctx);
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            ui.ctx().fonts_mut(|fonts| {
                let font = FontId::proportional(32.0);
                for icon in [
                    icons::MICROPHONE_STAGE,
                    icons::MICROPHONE_SLASH,
                    icons::HOURGLASS_LOW,
                    icons::SPEAKER_HIGH,
                    icons::WARNING,
                ] {
                    assert!(fonts.has_glyphs(&font, icon), "no glyph for {icon:?}");
                }
            });
        });
        out.textures_delta.clear();
    }
}
