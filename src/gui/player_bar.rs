//! Bottom bar: seek bar, transport buttons and sound controls.
//!
//! Three columns of two rows each. The side columns have the same width, so
//! the transport buttons sit exactly in the middle of the window.
//! The loudness of the songs with the equalizer, and the choice of speakers, open above the bar.

use eframe::egui::{
    Align, Button, Color32, Layout, Popup, PopupCloseBehavior, Rect, RectAlign, Response,
    ScrollArea, Sense, Slider, Stroke, Ui, UiBuilder, Vec2, pos2,
};
use egui_phosphor::regular as icons;

use super::theme::*;
use super::widgets::*;
use super::{View, lyric_controls, sound_controls};
use crate::audio::EngineSnapshot;
use crate::model::{MAX_KEY, PlayMode, Song};

const ROW_HEIGHT: f32 = 32.0;
const ROW_GAP: f32 = 8.0;
const SIDE_WIDTH: f32 = 290.0;
const LABEL_WIDTH: f32 = 62.0;
const VALUE_WIDTH: f32 = 42.0;
const SOUND_BTN: [f32; 2] = [116.0, 28.0];
const SKIP_BTN: f32 = 38.0;
const PLAY_BTN: f32 = 44.0;
const POPUP_BTN: f32 = 28.0;
/// Between a popup and its button, and between a popup and the top of the window.
const POPUP_GAP: f32 = 12.0;

const SPEED_STEP: f32 = 0.05;

pub fn show(ui: &mut Ui, view: &View) {
    sound_controls::save_equalizer_when_settled(ui.ctx(), view);
    lyric_controls::save_when_settled(ui.ctx(), view);
    ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
    // Buttons must not outgrow the sizes the columns are computed from.
    ui.spacing_mut().button_padding = Vec2::splat(4.0);
    let enabled = view.engine.has_track && view.songs.current.is_some();
    seek_bar(ui, view, enabled);
    ui.add_space(6.0);

    let size = Vec2::new(ui.available_width(), PLAY_BTN + ROW_GAP + SOUND_BTN[1]);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let side = Vec2::new(SIDE_WIDTH, ROW_HEIGHT * 2.0 + ROW_GAP);
    let top = rect.center().y - side.y / 2.0;
    let left = Rect::from_min_size(pos2(rect.left(), top), side);
    let right = Rect::from_min_size(pos2(rect.right() - side.x, top), side);
    let middle = Rect::from_x_y_ranges(left.right()..=right.left(), rect.y_range());

    column(ui, left, |ui| tempo_controls(ui, view, enabled));
    column(ui, middle, |ui| transport(ui, view, enabled));
    column(ui, right, |ui| volume_controls(ui, view, enabled));
}

fn column(ui: &mut Ui, rect: Rect, contents: impl FnOnce(&mut Ui)) {
    let builder = UiBuilder::new()
        .max_rect(rect)
        .layout(Layout::top_down(Align::Min));
    contents(&mut ui.new_child(builder));
}

fn seek_bar(ui: &mut Ui, view: &View, enabled: bool) {
    let engine = &view.engine;
    let duration = engine.duration_secs.max(0.01);
    let mut position = engine.position_secs.clamp(0.0, duration);
    ui.horizontal(|ui| {
        fixed_label(ui, VALUE_WIDTH, text(fmt_time(position), 12.0, pal().muted));
        right_aligned(ui, |ui| {
            let total = text(fmt_time(engine.duration_secs), 12.0, pal().muted);
            ui.allocate_ui_with_layout(
                Vec2::new(VALUE_WIDTH, ui.available_height()),
                Layout::right_to_left(Align::Center),
                |ui| {
                    ui.set_min_width(VALUE_WIDTH);
                    ui.label(total);
                },
            );
            ui.spacing_mut().slider_width = ui.available_width();
            let slider = Slider::new(&mut position, 0.0..=duration);
            if level_slider(ui, enabled, slider) {
                view.shared.engine.seek(position);
            }
        });
    });
}

fn transport(ui: &mut Ui, view: &View, enabled: bool) {
    let player = &view.shared.engine;
    let gap = ui.spacing().item_spacing.x;
    let icon = |icon| icon_btn(icon, 18.0, pal().text, [SKIP_BTN, SKIP_BTN]);
    let width = PLAY_BTN + (SKIP_BTN + gap) * 2.0;
    centered_row(ui, Vec2::new(width, PLAY_BTN), |ui| {
        if ui
            .add_enabled(enabled, icon(icons::ARROW_COUNTER_CLOCKWISE))
            .on_hover_text("เริ่มใหม่")
            .clicked()
        {
            player.seek(0.0);
            player.play();
        }
        let (symbol, hint) = if view.engine.playing {
            (icons::PAUSE, "หยุดชั่วคราว (Space)")
        } else {
            (icons::PLAY, "เล่น (Space)")
        };
        let play = primary_btn(symbol, 20.0, [PLAY_BTN, PLAY_BTN]).corner_radius(PLAY_BTN / 2.0);
        if ui.add_enabled(enabled, play).on_hover_text(hint).clicked() {
            player.toggle_play();
        }
        // Also available before the track is loaded, to skip a stuck song, and
        // while a score is shown, to go on without waiting.
        let can_skip = view.songs.current.is_some() || view.songs.score.is_some();
        if ui
            .add_enabled(can_skip, icon(icons::SKIP_FORWARD))
            .on_hover_text("ข้ามไปเพลงถัดไปในคิว")
            .clicked()
        {
            view.shared.skip_current();
        }
    });
    ui.add_space(ROW_GAP);

    if !cuts_vocals(view) {
        let note = if plays_midi(view) {
            "เพลงนี้ไม่มีทำนองนำ"
        } else {
            "เสียงต้นฉบับจากวิดีโอ"
        };
        ui.vertical_centered(|ui| ui.label(text(note, 12.0, pal().muted)));
        return;
    }
    let muted = view.engine.vocal_gain < 0.01;
    let error = view.server.separation_error.as_deref();
    let [off, on] = vocal_choices(plays_midi(view), &view.engine, error);
    let width = SOUND_BTN[0] * 2.0 + gap;
    centered_row(ui, Vec2::new(width, SOUND_BTN[1]), |ui| {
        for ((label, hint), selected, gain) in [(off, muted, 0.0), (on, !muted, 1.0)] {
            let button = choice_btn(label, selected && enabled).min_size(SOUND_BTN.into());
            if ui
                .add_enabled(enabled, button)
                .on_hover_text(hint)
                .clicked()
            {
                player.set_vocal_gain(gain);
            }
        }
    });
}

/// Label and hint of the buttons that silence the vocal and bring it back.
fn vocal_choices<'a>(
    midi: bool,
    engine: &EngineSnapshot,
    error: Option<&'a str>,
) -> [(&'a str, &'a str); 2] {
    // All of a MIDI song is there before it starts, so it never has to wait.
    if midi {
        return [
            ("ปิดทำนองนำ", "ปิดเสียงทำนองนำร้อง เหลือแต่ดนตรี"),
            ("เปิดทำนองนำ", "เปิดเสียงทำนองนำร้องไปพร้อมดนตรี"),
        ];
    }
    let muted = engine.vocal_gain < 0.01;
    // The singer is still heard until this part is separated.
    let karaoke = match (muted && engine.vocal_pending, error) {
        (false, _) => ("คาราโอเกะ", "ตัดเสียงร้องออก"),
        (true, None) => ("กำลังตัดเสียง…", "เสียงร้องจะหายไปเมื่อแยกช่วงนี้เสร็จ"),
        (true, Some(error)) => ("ตัดเสียงไม่ได้", error),
    };
    let mut choices = [karaoke, ("เสียงต้นฉบับ", "เปิดเสียงร้องต้นฉบับ")];
    if engine.buffering {
        choices[usize::from(!muted)] = ("กำลังโหลด…", "เล่นต่อเมื่อดาวน์โหลดช่วงนี้แล้ว");
    }
    choices
}

/// The vocal is a guide melody.
fn plays_midi(view: &View) -> bool {
    let current = view.songs.current.as_ref();
    current.is_some_and(|song| song.mode == PlayMode::Midi)
}

/// False for videos that play their original sound and MIDI songs without a melody.
fn cuts_vocals(view: &View) -> bool {
    let current = view.songs.current.as_ref();
    current.is_none_or(Song::has_vocal_level)
}

fn tempo_controls(ui: &mut Ui, view: &View, enabled: bool) {
    let player = &view.shared.engine;
    let pitch = view.engine.pitch_semitones.round() as i32;
    let set_pitch = |semitones: i32| player.set_pitch(semitones.clamp(-MAX_KEY, MAX_KEY) as f32);
    match stepper(ui, enabled, "คีย์", format!("{pitch:+}"), pitch != 0) {
        Some(Step::Down) => set_pitch(pitch - 1),
        Some(Step::Up) => set_pitch(pitch + 1),
        Some(Step::Reset) => set_pitch(0),
        None => {}
    }
    ui.add_space(ROW_GAP);
    let speed = (view.engine.speed * 100.0).round() / 100.0;
    let changed = (speed - 1.0).abs() > 0.001;
    match stepper(ui, enabled, "ความเร็ว", format!("{speed:.2}x"), changed) {
        Some(Step::Down) => player.set_speed(speed - SPEED_STEP),
        Some(Step::Up) => player.set_speed(speed + SPEED_STEP),
        Some(Step::Reset) => player.set_speed(1.0),
        None => {}
    }
}

fn volume_controls(ui: &mut Ui, view: &View, enabled: bool) {
    let player = &view.shared.engine;
    let vocals = enabled && cuts_vocals(view);
    let eq_on = view.shared.equalizer().on;
    let color = if eq_on { pal().accent } else { pal().muted };
    let (gain, button) = gain_slider(
        ui,
        vocals,
        if plays_midi(view) {
            "ทำนองนำ"
        } else {
            "เสียงร้อง"
        },
        view.engine.vocal_gain,
        popup_btn(icons::SLIDERS, color),
    );
    if let Some(gain) = gain {
        player.set_vocal_gain(gain);
    }
    let hint = if eq_on {
        "ปรับความดังเพลง / EQ (เปิดอยู่)"
    } else {
        "ปรับความดังเพลง / EQ"
    };
    popup_above(
        &button.on_hover_text(hint),
        "ปรับความดังเพลงให้เท่ากัน",
        |ui| {
            sound_controls::normalize(ui, view);
            divider(ui, 12.0);
            ui.label(heading("EQ แต่งเสียงเพลง", 14.0));
            ui.add_space(4.0);
            sound_controls::equalizer(ui, view);
        },
    );

    ui.add_space(ROW_GAP);
    let fallback = view.audio.status().fallback;
    let color = if fallback { pal().red } else { pal().muted };
    let (volume, button) = gain_slider(
        ui,
        true,
        "เสียงรวม",
        view.engine.volume,
        popup_btn(icons::SPEAKER_HIGH, color),
    );
    if let Some(volume) = volume {
        player.set_volume(volume);
    }
    let hint = if fallback {
        "ลำโพงที่เลือกยังใช้ไม่ได้ · กดเพื่อดูหรือเลือกใหม่"
    } else {
        "เลือกลำโพง / อุปกรณ์เสียงออก"
    };
    popup_above(
        &button.on_hover_text(hint),
        "ลำโพง / อุปกรณ์เสียงออก",
        |ui| sound_controls::output_device(ui, view),
    );
}

fn popup_btn(icon: &str, color: Color32) -> Button<'static> {
    icon_btn(icon, 17.0, color, [POPUP_BTN, POPUP_BTN])
}

/// Controls opened and closed by `button`, right-aligned above it.
fn popup_above(button: &Response, title: &str, contents: impl FnOnce(&mut Ui)) {
    let frame = card_frame().stroke(Stroke::new(1.0, pal().border_strong));
    let top = button.ctx.content_rect().top();
    let space = button.rect.top() - top - POPUP_GAP * 2.0 - frame.total_margin().sum().y;
    Popup::from_toggle_button_response(button)
        .align(RectAlign::TOP_END)
        .align_alternatives(&[])
        .gap(POPUP_GAP)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .frame(frame)
        .show(|ui| {
            ui.set_width(sound_controls::WIDTH);
            // The popup remembers its last size, which must not limit a longer list.
            ui.set_max_height(space);
            ScrollArea::vertical().max_height(space).show(ui, |ui| {
                ui.label(heading(title, 14.0));
                ui.add_space(4.0);
                contents(ui);
            });
        });
}

enum Step {
    Down,
    Up,
    Reset,
}

/// `label  −  value  +  [reset]`
fn stepper(ui: &mut Ui, enabled: bool, label: &str, value: String, changed: bool) -> Option<Step> {
    control_row(ui, |ui| {
        let mut step = None;
        fixed_label(ui, LABEL_WIDTH, text(label, 12.5, pal().muted));
        if ui.add_enabled(enabled, small_btn(icons::MINUS)).clicked() {
            step = Some(Step::Down);
        }
        let color = match (enabled, changed) {
            (false, _) => pal().dim,
            (true, true) => pal().accent,
            (true, false) => pal().text,
        };
        centered_label(ui, VALUE_WIDTH, heading(value, 13.0).color(color));
        if ui.add_enabled(enabled, small_btn(icons::PLUS)).clicked() {
            step = Some(Step::Up);
        }
        if changed {
            let reset = icon_btn(icons::ARROW_U_UP_LEFT, 14.0, pal().muted, [28.0, 28.0]);
            let reset = ui.add_enabled(enabled, reset);
            if reset.on_hover_text("คืนค่าเดิม").clicked() {
                step = Some(Step::Reset);
            }
        }
        step
    })
}

/// Percentage slider for a 0–1 gain, with a button at its end. Returns the new gain
/// when moved, and the button.
fn gain_slider(
    ui: &mut Ui,
    enabled: bool,
    label: &str,
    gain: f32,
    button: Button,
) -> (Option<f32>, Response) {
    control_row(ui, |ui| {
        fixed_label(ui, LABEL_WIDTH, text(label, 12.5, pal().muted));
        let mut percent = (gain * 100.0).clamp(0.0, 100.0);
        let gap = ui.spacing().item_spacing.x;
        ui.spacing_mut().slider_width = ui.available_width() - VALUE_WIDTH - POPUP_BTN - gap * 2.0;
        let moved = level_slider(ui, enabled, Slider::new(&mut percent, 0.0..=100.0));
        let color = if enabled { pal().text } else { pal().dim };
        let button = right_aligned(ui, |ui| {
            let button = ui.add(button);
            ui.label(text(format!("{percent:.0}%"), 12.0, color));
            button
        });
        (moved.then_some(percent / 100.0), button)
    })
}

fn control_row<R>(ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> R {
    let size = Vec2::new(ui.available_width(), ROW_HEIGHT);
    let layout = Layout::left_to_right(Align::Center);
    ui.allocate_ui_with_layout(size, layout, |ui| {
        ui.set_min_height(ROW_HEIGHT);
        contents(ui)
    })
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, PointerButton, Pos2, RawInput};

    /// Runs one popup button in the corner where the bar has it.
    struct Bar {
        ctx: Context,
        time: f64,
        rows: usize,
    }

    impl Bar {
        const SCREEN: Vec2 = Vec2::new(1020.0, 700.0);
        const BUTTON: Pos2 = pos2(980.0, 626.0);

        /// Run a frame. Returns the space the popup takes, if it is open.
        fn frame(&mut self, events: Vec<Event>) -> Option<Rect> {
            self.time += 0.05;
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Self::SCREEN)),
                time: Some(self.time),
                events,
                ..RawInput::default()
            };
            let rows = self.rows;
            let mut popup = None;
            let mut out = self.ctx.run_ui(input, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let rect = Rect::from_center_size(Self::BUTTON, Vec2::splat(POPUP_BTN));
                let button = ui.put(rect, popup_btn(icons::SLIDERS, pal().muted));
                let mut open = false;
                popup_above(&button, "title", |ui| {
                    open = true;
                    assert!(ui.spacing().item_spacing.y > 0.0, "normal spacing");
                    for _ in 0..rows {
                        let _ = ui.button("row");
                    }
                });
                let area = Popup::default_response_id(&button);
                popup = ui.memory(|m| m.area_rect(area)).filter(|_| open);
            });
            out.textures_delta.clear();
            popup
        }

        fn click(&mut self, pos: Pos2) -> Option<Rect> {
            let button = |pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::default(),
            };
            self.frame(vec![Event::PointerMoved(pos)]);
            self.frame(vec![button(true)]);
            self.frame(vec![button(false)]);
            self.frame(vec![])
        }
    }

    #[test]
    fn a_guide_melody_is_never_being_removed() {
        let engine = EngineSnapshot {
            has_track: true,
            playing: true,
            paused: false,
            ended: false,
            position_secs: 1.0,
            duration_secs: 200.0,
            pitch_semitones: 0.0,
            speed: 1.0,
            vocal_gain: 0.0,
            vocal_pending: true,
            buffering: false,
            volume: 1.0,
            normalized_db: None,
            device_error: None,
            null_output: false,
        };
        let labels = |midi, engine: &EngineSnapshot, error| {
            vocal_choices(midi, engine, error).map(|(label, _)| label)
        };
        let guide = ["ปิดทำนองนำ", "เปิดทำนองนำ"];
        assert_eq!(labels(true, &engine, Some("error")), guide);
        assert_eq!(labels(false, &engine, None), ["กำลังตัดเสียง…", "เสียงต้นฉบับ"]);
        assert_eq!(labels(false, &engine, Some("error"))[0], "ตัดเสียงไม่ได้");
        let loading = EngineSnapshot {
            vocal_gain: 1.0,
            buffering: true,
            ..engine
        };
        assert_eq!(labels(true, &loading, None), guide);
        assert_eq!(labels(false, &loading, None), ["คาราโอเกะ", "กำลังโหลด…"]);
    }

    #[test]
    fn popup_stays_in_the_window_and_closes_on_a_click_outside() {
        let ctx = Context::default();
        setup(&ctx);
        let mut bar = Bar {
            ctx,
            time: 0.0,
            rows: 1,
        };
        assert_eq!(bar.frame(vec![]), None);
        let small = bar.click(Bar::BUTTON).expect("opens");
        assert!(small.bottom() < Bar::BUTTON.y);

        // More devices than fit.
        bar.rows = 60;
        for _ in 0..3 {
            bar.frame(vec![]);
        }
        let large = bar.frame(vec![]).unwrap();
        assert!(large.height() > small.height() + 200.0, "{small} {large}");
        assert!(large.top() >= 0.0 && large.bottom() < Bar::BUTTON.y);
        assert!(large.left() >= 0.0 && large.right() <= Bar::SCREEN.x);

        // A click inside keeps it open, and leaves Space to the player.
        assert!(bar.click(large.center()).is_some());
        assert!(!bar.ctx.egui_wants_keyboard_input());
        assert_eq!(bar.click(pos2(100.0, 100.0)), None);

        assert!(bar.click(Bar::BUTTON).is_some());
        assert_eq!(bar.click(Bar::BUTTON), None, "the button closes it too");
        bar.click(Bar::BUTTON);
        let escape = Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::default(),
        };
        bar.frame(vec![escape]);
        assert_eq!(bar.frame(vec![]), None);
    }
}
