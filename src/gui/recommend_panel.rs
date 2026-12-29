//! Suggested songs on the idle page, queued in karaoke mode with one click, and
//! the parts of it that the add dialog shows too.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};

use eframe::egui::{self, Align, Layout, Ui, Vec2};
use egui_phosphor::regular as icons;

use super::Requests;
use super::radio_panel::{RadioSeed, RowClick, radio_btn};
use super::theme::*;
use super::widgets::*;
use crate::model::{PlayMode, SearchResult};
use crate::state::{Recommendations, Shared};
use crate::util::truncate_chars;

/// Songs in one column.
const ROWS: usize = 3;
const COLUMN_GAP: f32 = 16.0;
pub const SIMILAR: &str = "คล้ายเพลงที่เคยร้อง";
pub const HITS: &str = "เพลงฮิตตอนนี้";

enum Action {
    Shuffle,
    Add(SearchResult),
    Radio(SearchResult),
}

#[derive(Default)]
pub struct RecommendPanel {
    /// The lists `round` counts for.
    rev: u64,
    /// How often other songs were asked for.
    round: usize,
    /// Answer for the song being added.
    adding: Option<Receiver<Result<(), String>>>,
    status: Option<Status>,
}

/// The `count` songs of `list` to show in `round`, starting over at its end.
fn page(list: &[SearchResult], round: usize, count: usize) -> Vec<&SearchResult> {
    let start = if list.len() > count { round * count } else { 0 };
    let songs = list.iter().cycle().skip(start % list.len().max(1));
    songs.take(count.min(list.len())).collect()
}

/// Why there is nothing to suggest, if there is something to say about it.
pub fn empty_note(lists: &Recommendations, failed: bool) -> Option<&'static str> {
    if failed {
        Some("ยังโหลดเพลงแนะนำไม่ได้ จะลองใหม่ให้เองในอีกสักครู่")
    } else {
        (lists.rev == 0).then_some("กำลังหาเพลงแนะนำ...")
    }
}

/// Two columns of equal width. `contents` gets the number of the column.
pub fn two_columns(ui: &mut Ui, mut contents: impl FnMut(&mut Ui, usize)) {
    let width = (ui.available_width() - COLUMN_GAP) / 2.0;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = COLUMN_GAP;
        for column in 0..2 {
            let layout = Layout::top_down(Align::Min);
            ui.allocate_ui_with_layout(Vec2::new(width, 0.0), layout, |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                contents(ui, column);
            });
        }
    });
}

impl RecommendPanel {
    pub fn show(&mut self, ui: &mut Ui, shared: &Arc<Shared>, requests: &mut Requests) {
        if let Some(answer) = self.adding.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.adding = None;
            self.status = answer.err().map(|e| Status::new(e, StatusKind::Error));
        }
        let lists = shared.recommendations();
        match self.contents(ui, &lists, shared.recommendations_failed()) {
            Some(Action::Shuffle) => {
                self.round += 1;
                self.status = None;
            }
            Some(Action::Add(song)) => self.add(ui.ctx(), shared, song),
            Some(Action::Radio(song)) => requests.radio = Some(RadioSeed::found(song, 0)),
            None => {}
        }
    }

    fn add(&mut self, ctx: &egui::Context, shared: &Arc<Shared>, song: SearchResult) {
        let title = truncate_chars(&song.title, 48);
        self.status = Some(Status::new(
            format!("กำลังเพิ่ม “{title}” เข้าคิว..."),
            StatusKind::Info,
        ));
        let (tx, rx) = channel();
        self.adding = Some(rx);
        let (hub, ctx) = (shared.clone(), ctx.clone());
        shared.spawn_bg(async move {
            let song = hub.song_for(&song).await;
            let added = song.and_then(|s| hub.enqueue_desktop(s, PlayMode::Karaoke, 0).map(drop));
            let _ = tx.send(added);
            ctx.request_repaint();
        });
    }

    fn contents(&mut self, ui: &mut Ui, lists: &Recommendations, failed: bool) -> Option<Action> {
        if self.rev != lists.rev {
            self.rev = lists.rev;
            self.round = 0;
        }
        let round = self.round;
        // A list on its own takes both columns.
        let (columns, more) = match (&lists.similar[..], &lists.hits[..]) {
            ([], []) => {
                if let Some(note) = empty_note(lists, failed) {
                    ui.label(text(note, 12.5, pal().dim));
                }
                return None;
            }
            (list, []) | ([], list) => {
                let title = if lists.hits.is_empty() { SIMILAR } else { HITS };
                let songs = page(list, round, ROWS * 2);
                let (left, right) = songs.split_at(songs.len().min(ROWS));
                let columns = [(title, left.to_vec()), ("", right.to_vec())];
                (columns, list.len() > ROWS * 2)
            }
            (similar, hits) => {
                let columns = [
                    (SIMILAR, page(similar, round, ROWS)),
                    (HITS, page(hits, round, ROWS)),
                ];
                (columns, similar.len().max(hits.len()) > ROWS)
            }
        };
        let mut action = None;
        ui.horizontal(|ui| {
            ui.set_min_height(28.0);
            ui.label(heading("เพลงแนะนำ", 16.0));
            ui.label(text("กดเพื่อเข้าคิวแบบคาราโอเกะ", 12.0, pal().dim));
            right_aligned(ui, |ui| {
                let label = format!("{}  สุ่มใหม่", icons::SHUFFLE);
                if more && ui.add(small_btn(label)).clicked() {
                    action = Some(Action::Shuffle);
                }
            });
        });
        if let Some(status) = &self.status {
            status.show(ui);
        }
        let busy = self.adding.is_some();
        two_columns(ui, |ui, column| {
            let (title, songs) = &columns[column];
            ui.label(text(*title, 13.0, pal().muted));
            for &song in songs {
                match row(ui, song, busy, false) {
                    Some(RowClick::Add) => action = Some(Action::Add(song.clone())),
                    Some(RowClick::Radio) => action = Some(Action::Radio(song.clone())),
                    None => {}
                }
            }
        });
        action
    }
}

/// `added` marks a song that was added already.
pub fn row(ui: &mut Ui, song: &SearchResult, busy: bool, added: bool) -> Option<RowClick> {
    let mut clicked = None;
    result_row(
        ui,
        Some(&song.video_id),
        76.0,
        36.0,
        |ui| {
            truncated(ui, text(&song.title, 13.5, pal().text)).on_hover_text(&song.title);
            let artist = artist_or_default(&song.artist, PlayMode::Karaoke).to_string();
            let meta = with_duration(artist, song.duration_secs);
            truncated(ui, text(meta, 12.0, pal().muted));
        },
        |ui| {
            let (icon, hint) = if added {
                (icons::CHECK, "เพิ่มเข้าคิวไปแล้ว กดเพื่อเพิ่มซ้ำ")
            } else {
                (icons::PLUS, "เพิ่มเข้าคิว")
            };
            let button = icon_btn(icon, 14.0, pal().accent, [30.0, 30.0]);
            if ui.add_enabled(!busy, button).on_hover_text(hint).clicked() {
                clicked = Some(RowClick::Add);
            }
            if radio_btn(ui, !busy, 30.0) {
                clicked = Some(RowClick::Radio);
            }
        },
    );
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape};

    const WIDTH: f32 = 600.0;

    fn songs(prefix: &str, count: usize) -> Vec<SearchResult> {
        (0..count)
            .map(|i| SearchResult {
                video_id: format!("{prefix}{i}"),
                title: format!("{prefix}{i} {}", "ชื่อยาวมาก ".repeat(20)),
                artist: "ศิลปิน ".repeat(30),
                duration_secs: Some(200.0),
                song: true,
            })
            .collect()
    }

    fn frame(
        ctx: &egui::Context,
        panel: &mut RecommendPanel,
        lists: &Recommendations,
        events: Vec<Event>,
    ) -> (Option<Action>, Vec<(String, Rect)>) {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, [WIDTH, 600.0].into())),
            events,
            ..RawInput::default()
        };
        let mut action = None;
        let mut out = ctx.run_ui(input, |ui| action = panel.contents(ui, lists, false));
        out.textures_delta.clear();
        let texts = out
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                Shape::Text(t) if !t.galley.text().is_empty() => {
                    Some((t.galley.text().to_string(), t.visual_bounding_rect()))
                }
                _ => None,
            })
            .collect();
        (action, texts)
    }

    fn click(
        ctx: &egui::Context,
        panel: &mut RecommendPanel,
        lists: &Recommendations,
        label: &str,
    ) -> Option<Action> {
        let texts = frame(ctx, panel, lists, vec![]).1;
        let found = texts.iter().find(|(text, _)| text.contains(label));
        let pos = found.unwrap_or_else(|| panic!("no “{label}”")).1.center();
        let button = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::default(),
        };
        frame(ctx, panel, lists, vec![Event::PointerMoved(pos)]);
        frame(ctx, panel, lists, vec![button(true)]);
        frame(ctx, panel, lists, vec![button(false)]).0
    }

    #[test]
    fn pages_move_on_and_start_over() {
        let list = songs("s", 7);
        let ids = |round| -> Vec<&str> {
            let page = page(&list, round, 3);
            page.iter().map(|s| s.video_id.as_str()).collect()
        };
        assert_eq!(ids(0), ["s0", "s1", "s2"]);
        assert_eq!(ids(1), ["s3", "s4", "s5"]);
        assert_eq!(ids(2), ["s6", "s0", "s1"]);
        assert_eq!(page(&list, 5, 10).len(), 7);
        assert!(page(&[], 1, 3).is_empty());
    }

    #[test]
    fn both_layouts_fit_and_their_buttons_work() {
        let ctx = egui::Context::default();
        setup(&ctx);
        for similar in [0, 20] {
            let mut panel = RecommendPanel::default();
            let lists = Recommendations {
                rev: 1,
                similar: songs("s", similar),
                hits: songs("h", 20),
            };
            frame(&ctx, &mut panel, &lists, vec![]);
            let texts = frame(&ctx, &mut panel, &lists, vec![]).1;
            let rows = texts.iter().filter(|(t, _)| t == icons::PLUS).count();
            assert_eq!(rows, ROWS * 2);
            assert_eq!(texts.iter().any(|(t, _)| t == SIMILAR), similar > 0);
            for (i, (text, rect)) in texts.iter().enumerate() {
                assert!(rect.min.x >= 0.0 && rect.max.x <= WIDTH, "{text} at {rect}");
                for (other, place) in &texts[..i] {
                    let shared = rect.intersect(*place);
                    let overlap = shared.width() > 0.5 && shared.height() > 0.5;
                    assert!(!overlap, "“{text}” at {rect} covers “{other}” at {place}");
                }
            }
            let action = click(&ctx, &mut panel, &lists, "สุ่มใหม่");
            assert!(matches!(action, Some(Action::Shuffle)));
            let first = if similar > 0 { "s0" } else { "h0" };
            match click(&ctx, &mut panel, &lists, icons::PLUS) {
                Some(Action::Add(song)) => assert_eq!(song.video_id, first),
                _ => panic!("nothing added"),
            }
            match click(&ctx, &mut panel, &lists, icons::RADIO) {
                Some(Action::Radio(song)) => assert_eq!(song.video_id, first),
                _ => panic!("no radio"),
            }
        }
    }
}
