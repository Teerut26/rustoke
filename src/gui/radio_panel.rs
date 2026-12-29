//! The radio on the queue panel: what it was made from, its styles, and a button
//! to make one from the playing song. Also the button for that on other rows.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};

use eframe::egui::{self, ScrollArea, Ui};
use egui_phosphor::regular as icons;

use super::theme::*;
use super::widgets::*;
use super::{Requests, View};
use crate::model::{PlayMode, SearchResult};
use crate::state::{GuiQueueItem, HistoryEntry, RadioDto, Shared};

const MAKE: &str = "สร้างเรดิโอจากเพลงนี้";

/// A song to make a radio from.
pub struct RadioSeed {
    /// Queued like this, if it does not play or wait already.
    song: SearchResult,
    mode: PlayMode,
    key: i32,
    /// Not queued before, so a music video is still to be swapped for its song.
    found: bool,
}

impl RadioSeed {
    /// A song that was found or suggested, to be sung in karaoke mode.
    pub fn found(song: SearchResult, key: i32) -> Self {
        Self {
            song,
            mode: PlayMode::Karaoke,
            key,
            found: true,
        }
    }

    pub async fn start(self, shared: Arc<Shared>) -> Result<(), String> {
        let song = if self.found {
            shared.song_for(&self.song).await?
        } else {
            self.song
        };
        shared
            .start_radio_desktop(song, (self.mode, self.key))
            .await
    }
}

impl From<&GuiQueueItem> for RadioSeed {
    fn from(item: &GuiQueueItem) -> Self {
        Self {
            song: SearchResult {
                video_id: item.video_id.clone(),
                title: item.title.clone(),
                artist: item.artist.clone(),
                duration_secs: item.duration_secs,
                song: false,
            },
            mode: item.mode,
            key: item.key,
            found: false,
        }
    }
}

impl From<&HistoryEntry> for RadioSeed {
    fn from(entry: &HistoryEntry) -> Self {
        Self {
            song: entry.meta(),
            mode: entry.mode,
            key: entry.key,
            found: false,
        }
    }
}

/// What was clicked on the row of a song.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowClick {
    Add,
    Radio,
}

/// Returns true when a radio should be made from the song of the row.
pub fn radio_btn(ui: &mut Ui, enabled: bool, size: f32) -> bool {
    let button = icon_btn(icons::RADIO, 15.0, pal().muted, [size, size]);
    let button = ui.add_enabled(enabled, button);
    button.on_hover_text(MAKE).clicked()
}

enum Action {
    Stop,
    Pick(usize),
}

#[derive(Default)]
pub struct RadioPanel {
    /// Answer for the radio being made, or the style being picked.
    answer: Option<Receiver<Result<(), String>>>,
    /// It is a radio being made.
    making: bool,
    error: Option<Status>,
}

impl RadioPanel {
    fn run(
        &mut self,
        ctx: &egui::Context,
        shared: &Shared,
        request: impl Future<Output = Result<(), String>> + Send + 'static,
    ) {
        let (tx, rx) = channel();
        self.answer = Some(rx);
        self.error = None;
        let ctx = ctx.clone();
        shared.spawn_bg(async move {
            let _ = tx.send(request.await);
            ctx.request_repaint();
        });
    }

    pub fn start(&mut self, ctx: &egui::Context, shared: &Arc<Shared>, seed: RadioSeed) {
        self.making = true;
        let hub = shared.clone();
        self.run(ctx, shared, seed.start(hub));
    }

    pub fn show(&mut self, ui: &mut Ui, view: &View, requests: &mut Requests) {
        if let Some(answer) = self.answer.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.answer = None;
            self.making = false;
            self.error = answer.err().map(|e| Status::new(e, StatusKind::Error));
        }
        let shared = view.shared;
        let radio = shared.radio("");
        if let Some(radio) = &radio {
            match card(ui, radio) {
                Some(Action::Stop) => {
                    // Gone already is as good as stopped.
                    let _ = shared.stop_radio("", radio.id, true);
                    self.error = None;
                }
                Some(Action::Pick(index)) => {
                    let (hub, id) = (shared.clone(), radio.id);
                    self.run(ui.ctx(), shared, async move {
                        hub.pick_radio_style("", id, index, true).await
                    });
                }
                None => {}
            }
        }
        if self.making {
            spinner_line(ui, "กำลังสร้างเรดิโอ...");
        } else if let Some(song) = &view.songs.current
            && radio.is_none_or(|radio| radio.video_id != song.video_id)
        {
            let label = format!("{}  สร้างเรดิโอจากเพลงที่กำลังเล่น", icons::RADIO);
            if ui.add(small_btn(label)).clicked() {
                requests.radio = Some((&GuiQueueItem::from(song)).into());
            }
        }
        if let Some(error) = &self.error {
            error.show(ui);
        }
    }
}

fn card(ui: &mut Ui, radio: &RadioDto) -> Option<Action> {
    let mut action = None;
    ui.horizontal(|ui| {
        ui.set_min_height(28.0);
        right_aligned(ui, |ui| {
            let stop = small_btn(format!("{}  หยุด", icons::STOP));
            let hint = "หยุดเรดิโอ และนำเพลงที่เติมไว้แต่ยังไม่ได้เล่นออก";
            if ui.add(stop).on_hover_text(hint).clicked() {
                action = Some(Action::Stop);
            }
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.label(text(icons::RADIO, 16.0, pal().accent));
                let title = format!("เรดิโอ: {}", radio.title);
                truncated(ui, heading(title, 14.0)).on_hover_text(&radio.title);
            });
        });
    });
    let hint = if radio.failed {
        "หาเพลงมาเติมไม่สำเร็จ จะลองใหม่เอง".to_string()
    } else {
        format!("สร้างโดย {} · เพลงที่คนเลือกได้เล่นก่อนเสมอ", radio.owner_name)
    };
    wrapped(ui, text(hint, 12.0, pal().muted));
    if radio.styles.len() > 1 {
        // The mouse wheel scrolls it sideways.
        ui.style_mut().always_scroll_the_only_direction = true;
        ScrollArea::horizontal()
            .id_salt(("radio_styles", radio.id))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for (index, style) in radio.styles.iter().enumerate() {
                        let label = if style.loading {
                            format!("{}…", style.title)
                        } else {
                            style.title.clone()
                        };
                        let button = choice_btn(label, style.selected);
                        if ui.add_enabled(!style.loading, button).clicked() {
                            action = Some(Action::Pick(index));
                        }
                    }
                });
                // Room for the scroll bar.
                ui.add_space(8.0);
            });
    }
    action
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::StyleDto;
    use eframe::egui::{Context, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape};

    fn frame(
        ctx: &Context,
        radio: &RadioDto,
        events: Vec<Event>,
    ) -> (Option<Action>, Vec<(String, Rect)>) {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, [320.0, 640.0].into())),
            events,
            ..RawInput::default()
        };
        let mut action = None;
        let mut out = ctx.run_ui(input, |ui| action = card(ui, radio));
        out.textures_delta.clear();
        let texts = out.shapes.iter().filter_map(|c| match &c.shape {
            Shape::Text(t) => Some((t.galley.text().to_string(), t.visual_bounding_rect())),
            _ => None,
        });
        (action, texts.collect())
    }

    #[test]
    fn the_card_fits_and_its_buttons_work() {
        let ctx = Context::default();
        setup(&ctx);
        let styles = ["ทั้งหมด", "ยอดนิยม", "ค้นพบเพลงใหม่", "Adult contemporary music"];
        let radio = RadioDto {
            id: 1,
            video_id: "a".to_string(),
            title: "ชื่อเพลงยาวมาก ".repeat(10),
            artist: "A".to_string(),
            owner_name: "สมชาย".to_string(),
            is_mine: false,
            failed: false,
            styles: styles
                .iter()
                .map(|title| StyleDto {
                    title: title.to_string(),
                    selected: *title == "ทั้งหมด",
                    loading: false,
                })
                .collect(),
        };
        frame(&ctx, &radio, vec![]);
        let texts = frame(&ctx, &radio, vec![]).1;
        let find = |label: &str| {
            let found = texts.iter().find(|(text, _)| text.contains(label));
            found.unwrap_or_else(|| panic!("no “{label}”")).1
        };
        let (title, stop) = (find("เรดิโอ:"), find("หยุด"));
        assert!(title.max.x < stop.min.x && stop.max.x <= 320.0);
        let click = |label: &str| {
            let pos = find(label).center();
            let button = |pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::default(),
            };
            frame(&ctx, &radio, vec![Event::PointerMoved(pos)]);
            frame(&ctx, &radio, vec![button(true)]);
            frame(&ctx, &radio, vec![button(false)]).0
        };
        assert!(matches!(click("หยุด"), Some(Action::Stop)));
        assert!(matches!(click("ยอดนิยม"), Some(Action::Pick(1))));
    }
}
