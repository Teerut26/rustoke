//! Loudness of the songs, equalizer and choice of speakers, shown both in the settings panel and in the
//! popups of the player bar, and the microphone of the settings panel.

use std::time::Duration;

use eframe::egui::{
    Align, Context, Id, Label, Layout, PointerButton, RadioButton, Rect, Sense, Slider, Stroke,
    TextWrapMode, Ui, Vec2,
};
use egui_phosphor::regular as icons;

use super::View;
use super::theme::*;
use super::widgets::*;
use crate::audio::{
    EQ_BANDS_HZ, EQ_RANGE_DB, EqPreset, EqSetting, MicDevice, MicList, Normalize, OutputDevice,
    OutputStatus,
};
use crate::config;
use crate::state::{Hearing, MicTest};

/// Width both places have for the controls.
pub const WIDTH: f32 = 320.0;

const EQ_STEP_DB: f32 = 0.5;
const EQ_SLIDER_HEIGHT: f32 = 120.0;
const EQ_LABEL_HEIGHT: f32 = 16.0;
/// Sliders of an equalizer that is off still work, because moving one turns it on.
const EQ_OFF_OPACITY: f32 = 0.5;

// ---------------------------------------------------------------------
// Loudness of the songs
// ---------------------------------------------------------------------

pub fn normalize(ui: &mut Ui, view: &View) {
    let current = view.shared.normalize();
    let song = view.engine.has_track.then_some(view.engine.normalized_db);
    if let Some(level) = normalize_controls(ui, current, song)
        && let Err(error) = view.shared.set_normalize(level)
    {
        eprintln!("[settings] {error}");
    }
}

/// `song` is what is done to the song that is playing. Returns the newly picked level.
fn normalize_controls(
    ui: &mut Ui,
    current: Normalize,
    song: Option<Option<f32>>,
) -> Option<Normalize> {
    let mut picked = None;
    ui.horizontal(|ui| {
        for level in Normalize::ALL {
            let selected = level == current;
            if ui.selectable_label(selected, level.label()).clicked() && !selected {
                picked = Some(level);
            }
        }
    });
    ui.add_space(4.0);
    wrapped(ui, text(normalize_hint(current), 12.0, pal().dim));
    if let Some(gain_db) = song.filter(|_| current != Normalize::Off) {
        ui.add_space(2.0);
        wrapped(ui, text(song_gain_label(gain_db), 12.0, pal().muted));
    }
    picked
}

fn normalize_hint(level: Normalize) -> &'static str {
    match level {
        Normalize::Off => "แต่ละเพลงดังเท่าต้นฉบับ จึงอาจดังไม่เท่ากัน",
        Normalize::Loud => "ทุกเพลงดังใกล้เคียงกัน ในระดับที่ดังกว่าปกติ 3 dB",
        Normalize::Normal => "ทุกเพลงดังใกล้เคียงกัน ในระดับเดียวกับ YouTube Music",
        Normalize::Quiet => "ทุกเพลงดังใกล้เคียงกัน ในระดับที่เบากว่าปกติ 5 dB",
    }
}

fn song_gain_label(gain_db: Option<f32>) -> String {
    match gain_db {
        None => "เพลงนี้: ยังไม่ทราบความดัง จึงเล่นตามเดิม".to_string(),
        Some(db) if db.abs() < 0.05 => "เพลงนี้: เล่นตามเดิม ไม่ต้องปรับ".to_string(),
        Some(db) if db > 0.0 => format!("เพลงนี้: เพิ่มขึ้น {db:.1} dB"),
        Some(db) => format!("เพลงนี้: ลดลง {:.1} dB", -db),
    }
}

// ---------------------------------------------------------------------
// Equalizer
// ---------------------------------------------------------------------

pub fn equalizer(ui: &mut Ui, view: &View) {
    let current = view.shared.equalizer();
    let mut wanted = current;
    equalizer_controls(ui, &mut wanted);
    if wanted != current {
        view.shared.set_equalizer(wanted);
        ui.data_mut(|data| data.insert_temp(unsaved_id(), true));
    }
    save_equalizer_when_settled(ui.ctx(), view);
}

/// Write a changed equalizer to the settings file once the mouse is released, not
/// on every frame of a drag. The player bar calls this too, because the controls
/// may be closed in the middle of a drag.
pub fn save_equalizer_when_settled(ctx: &Context, view: &View) {
    if take_settled(ctx, unsaved_id())
        && let Err(error) = view.shared.save_equalizer()
    {
        eprintln!("[settings] {error}");
    }
}

fn unsaved_id() -> Id {
    Id::unique("equalizer_unsaved")
}

/// True once after a change, as soon as no mouse button is down.
pub fn take_settled(ctx: &Context, unsaved: Id) -> bool {
    !ctx.input(|i| i.pointer.any_down())
        && ctx
            .data_mut(|data| data.remove_temp::<bool>(unsaved))
            .is_some()
}

fn equalizer_controls(ui: &mut Ui, eq: &mut EqSetting) {
    // A fixed id keeps a drag going when something above appears or goes away.
    ui.push_id("equalizer", |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().button_padding.y = 4.0;
            ui.set_min_height(28.0);
            ui.checkbox(&mut eq.on, text("เปิดใช้ EQ", 12.5, pal().text));
            right_aligned(ui, |ui| {
                let flat = EqSetting {
                    on: eq.on,
                    ..EqSetting::default()
                };
                let reset = ui.add_enabled(*eq != flat, small_btn("รีเซ็ต"));
                if reset
                    .on_hover_text("คืนทุกแถบเป็น 0 และล้างค่าที่ปรับเอง")
                    .clicked()
                {
                    *eq = flat;
                }
            });
        });
        ui.add_space(4.0);
        ui.scope(|ui| {
            if !eq.on {
                ui.multiply_opacity(EQ_OFF_OPACITY);
            }
            presets(ui, eq);
            ui.add_space(6.0);
            bands(ui, eq);
        });
        ui.add_space(4.0);
        let hint = "หน่วยเป็น dB · ดับเบิลคลิกแถบไหนเพื่อคืนแถบนั้นเป็น 0 · เมื่อเร่งบางย่าน เสียงรวมจะเบาลงเพื่อไม่ให้เสียงแตก";
        wrapped(ui, text(hint, 12.0, pal().dim));
    });
}

fn presets(ui: &mut Ui, eq: &mut EqSetting) {
    ui.horizontal_wrapped(|ui| {
        for preset in EqPreset::ALL {
            let selected = eq.preset == preset;
            if ui.selectable_label(selected, preset.label()).clicked() {
                eq.preset = preset;
                eq.on = true;
            }
        }
    });
}

/// One upright slider per band, with its gain above and its frequency below.
fn bands(ui: &mut Ui, eq: &mut EqSetting) {
    let gains = eq.gains();
    let width = ui.available_width() / gains.len() as f32;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        ui.spacing_mut().slider_width = EQ_SLIDER_HEIGHT;
        // The usual rail is hard to see on a dark card.
        ui.visuals_mut().widgets.inactive.bg_fill = pal().hover;
        let layout = Layout::top_down(Align::Center);
        let size = Vec2::new(width, EQ_SLIDER_HEIGHT + EQ_LABEL_HEIGHT * 2.0);
        for (band, gain) in gains.into_iter().enumerate() {
            ui.allocate_ui_with_layout(size, layout, |ui| {
                ui.set_width(width);
                if let Some(gain) = band_slider(ui, EQ_BANDS_HZ[band], gain) {
                    eq.set_band(band, gain);
                }
            });
        }
    });
}

/// Returns the new gain when moved, or 0 after a double-click.
fn band_slider(ui: &mut Ui, hz: f32, gain_db: f32) -> Option<f32> {
    // Rounded like the slider does, which would otherwise report a change by itself.
    let mut gain = (gain_db / EQ_STEP_DB).round() * EQ_STEP_DB;
    let label = |ui: &mut Ui, label, color| {
        let label = Label::new(text(label, 10.5, color)).extend();
        ui.add_sized([ui.available_width(), EQ_LABEL_HEIGHT], label);
    };
    let color = if gain == 0.0 { pal().dim } else { pal().accent };
    label(ui, gain_label(gain), color);

    let row = Vec2::new(ui.available_width(), EQ_SLIDER_HEIGHT);
    let (rect, _) = ui.allocate_exact_size(row, Sense::hover());
    // Mark 0 dB behind the sliders, joined into one line across all bands.
    let line = Stroke::new(1.0, pal().border_strong);
    ui.painter().hline(rect.x_range(), rect.center().y, line);
    let slider = Slider::new(&mut gain, -EQ_RANGE_DB..=EQ_RANGE_DB)
        .vertical()
        .step_by(EQ_STEP_DB.into())
        .show_value(false);
    // A slider starts at the left of its space, so give it no more than it needs.
    let size = Vec2::new(ui.spacing().interact_size.y, EQ_SLIDER_HEIGHT);
    let slider = ui.put(Rect::from_center_size(rect.center(), size), slider);
    label(ui, hz_label(hz), pal().muted);

    // Sliders only sense drags, so the double-click is taken from the pointer.
    if slider.hovered() && ui.input(|i| i.pointer.button_double_clicked(PointerButton::Primary)) {
        return Some(0.0);
    }
    slider.changed().then_some(gain)
}

/// `+3`, `-4.5` or `0`
fn gain_label(gain_db: f32) -> String {
    if gain_db == 0.0 {
        "0".to_string()
    } else {
        format!("{gain_db:+}")
    }
}

/// `125` or `16k`
fn hz_label(hz: f32) -> String {
    if hz < 1000.0 {
        format!("{hz}")
    } else {
        format!("{}k", hz / 1000.0)
    }
}

// ---------------------------------------------------------------------
// Output device
// ---------------------------------------------------------------------

pub fn output_device(ui: &mut Ui, view: &View) {
    view.audio.watch();
    let Some(device) = device_list(ui, &view.audio.status()) else {
        return;
    };
    let saved = config::save_output_device(device.as_ref());
    view.audio.choose(device);
    if let Err(error) = saved {
        eprintln!("[settings] {error}");
    }
}

/// Returns the newly picked device, where `Some(None)` follows the system.
fn device_list(ui: &mut Ui, status: &OutputStatus) -> Option<Option<OutputDevice>> {
    let mut picked = None;
    let chosen = status.chosen.as_ref();
    let is_chosen = |device: &OutputDevice| chosen.is_some_and(|c| c.id == device.id);
    ui.push_id("output_device", |ui| {
        let system = match &status.active {
            // Otherwise the device playing now need not be the one of the system.
            Some(active) if chosen.is_none() || status.fallback => format!("ตามระบบ ({active})"),
            _ => "ตามระบบ".to_string(),
        };
        if device_row(ui, &system, chosen.is_none(), true) {
            picked = Some(None);
        }
        for device in &status.devices {
            if device_row(ui, &device.name, is_chosen(device), true) {
                picked = Some(Some(device.clone()));
            }
        }
        if let Some(device) = chosen.filter(|_| !status.devices.iter().any(is_chosen)) {
            // The list may still be loading while the device already plays.
            device_row(ui, &device.name, true, !status.fallback);
        }
        if let Some(message) = device_problem(status) {
            ui.add_space(4.0);
            wrapped(ui, warning(&message, 12.0));
        }
    });
    picked
}

/// Returns true when a device that is not in use yet was clicked.
fn device_row(ui: &mut Ui, name: &str, selected: bool, connected: bool) -> bool {
    ui.horizontal(|ui| {
        right_aligned(ui, |ui| {
            if !connected {
                badge(ui, "ไม่ได้เชื่อมต่อ", pal().red);
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.style_mut().wrap_mode = Some(TextWrapMode::Truncate);
                let radio = RadioButton::new(selected, text(name, 12.5, pal().text));
                ui.add(radio).on_hover_text(name).clicked() && !selected
            })
            .inner
        })
    })
    .inner
}

// ---------------------------------------------------------------------
// Microphone
// ---------------------------------------------------------------------

const METER_HEIGHT: f32 = 8.0;
const METER_REPAINT: Duration = Duration::from_millis(33);

/// Choice of microphone, and a button that shows whether it hears anything.
pub fn microphone(ui: &mut Ui, view: &View) {
    view.shared.watch_microphones();
    let chosen = view.shared.microphone();
    if let Some(device) = mic_list(ui, &view.shared.mic_list(), chosen.as_ref())
        && let Err(error) = view.shared.set_microphone(device)
    {
        eprintln!("[settings] {error}");
    }
    ui.add_space(6.0);
    let test = view.shared.mic_test();
    if mic_test(ui, &test, view.engine.playing) {
        if test.running {
            view.shared.stop_mic_test();
        } else {
            view.shared.start_mic_test();
        }
    }
    if test.running {
        ui.ctx().request_repaint_after(METER_REPAINT);
    }
}

/// Returns the newly picked microphone, where `Some(None)` is the automatic one.
fn mic_list(ui: &mut Ui, list: &MicList, chosen: Option<&MicDevice>) -> Option<Option<MicDevice>> {
    let mut picked = None;
    let is_chosen = |device: &MicDevice| chosen.is_some_and(|c| c.id == device.id);
    ui.push_id("microphone", |ui| {
        let automatic = match &list.automatic {
            Some(name) => format!("อัตโนมัติ ({name})"),
            None => "อัตโนมัติ".to_string(),
        };
        if device_row(ui, &automatic, chosen.is_none(), true) {
            picked = Some(None);
        }
        for device in &list.devices {
            if device_row(ui, &device.name, is_chosen(device), true) {
                picked = Some(Some(device.clone()));
            }
        }
        if let Some(device) = chosen.filter(|_| !list.devices.iter().any(is_chosen)) {
            // Nothing is known before the first look.
            let looked = list.automatic.is_some() || !list.devices.is_empty();
            device_row(ui, &device.name, true, !looked);
            if let Some(name) = &list.automatic {
                let message = format!("ตอนนี้ใช้ “{name}” แทนชั่วคราว จนกว่าไมค์ที่เลือกจะกลับมา");
                wrapped(ui, warning(&message, 12.0));
            }
        }
    });
    picked
}

/// Returns true when the button was clicked.
fn mic_test(ui: &mut Ui, test: &MicTest, music: bool) -> bool {
    let label = if test.running {
        format!("{}  หยุดทดสอบ", icons::STOP)
    } else {
        format!("{}  ทดสอบไมค์", icons::MICROPHONE)
    };
    let clicked = ui.add(soft_btn(label, [120.0, 30.0])).clicked();
    if test.running {
        ui.add_space(6.0);
        meter(ui, test.level);
    }
    if let Some((message, good)) = test_result(test) {
        ui.add_space(4.0);
        if good {
            wrapped(ui, text(message, 12.5, pal().accent));
        } else {
            wrapped(ui, warning(&message, 12.0));
        }
    } else if test.running {
        ui.add_space(4.0);
        wrapped(ui, text("ลองพูดหรือร้องใส่ไมค์…", 12.5, pal().text));
    }
    if test.running && music {
        let hint = "มีเพลงเล่นอยู่ — ไมค์อาจได้ยินเสียงจากลำโพงด้วย หยุดเพลงก่อนจะเช็กได้แน่กว่า";
        wrapped(ui, text(hint, 12.0, pal().dim));
    }
    clicked
}

fn meter(ui: &mut Ui, level: f32) {
    let size = Vec2::new(ui.available_width(), METER_HEIGHT);
    let (rail, _) = ui.allocate_exact_size(size, Sense::hover());
    let radius = METER_HEIGHT / 2.0;
    ui.painter().rect_filled(rail, radius, pal().well);
    let mut filled = rail;
    filled.set_width(rail.width() * level.clamp(0.0, 1.0));
    ui.painter().rect_filled(filled, radius, pal().accent);
}

/// What the test found so far, and whether that is good. `None` while it is too
/// early to tell, and before the first test.
fn test_result(test: &MicTest) -> Option<(String, bool)> {
    if let Some(error) = &test.error {
        return Some((error.clone(), false));
    }
    let name = test.mic.as_ref()?;
    match test.hearing {
        Hearing::Voice => Some((format!("ได้ยินเสียงแล้ว — “{name}” ใช้งานได้"), true)),
        _ if test.running => None,
        Hearing::Quiet => Some((
            format!(
                "“{name}” ทำงานอยู่ แต่เสียงเบามาก — ลองพูดใกล้ไมค์ขึ้น หรือเพิ่มระดับเสียงไมค์ในตั้งค่าของเครื่อง"
            ),
            false,
        )),
        Hearing::Nothing => Some((
            format!("“{name}” ไม่มีเสียงเข้าเลย — ตรวจว่าอนุญาตให้แอปใช้ไมค์แล้ว และไมค์ไม่ได้ปิดเสียงอยู่"),
            false,
        )),
    }
}

fn device_problem(status: &OutputStatus) -> Option<String> {
    let chosen = status.chosen.as_ref().filter(|_| status.fallback);
    match (chosen, &status.active) {
        (Some(chosen), Some(active)) => Some(format!(
            "ตอนนี้เสียงออกที่ “{active}” ชั่วคราว · จะกลับไปที่ “{}” เองเมื่อใช้ได้อีกครั้ง",
            chosen.name
        )),
        (Some(chosen), None) => Some(format!(
            "ตอนนี้ไม่มีเสียงออก · จะเล่นที่ “{}” เองเมื่อใช้ได้อีกครั้ง",
            chosen.name
        )),
        (None, None) => Some("ไม่พบอุปกรณ์เสียงออก".to_string()),
        (None, Some(_)) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, Modifiers, Pos2, RawInput};

    /// Runs the controls the way the window would.
    struct Screen {
        ctx: Context,
        time: f64,
    }

    impl Screen {
        fn new() -> Self {
            let ctx = Context::default();
            setup(&ctx);
            Self { ctx, time: 0.0 }
        }

        /// Run a frame. Returns the space taken by the contents.
        fn frame(&mut self, events: Vec<Event>, mut contents: impl FnMut(&mut Ui)) -> Rect {
            self.time += 0.05;
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(WIDTH, 600.0))),
                time: Some(self.time),
                events,
                ..RawInput::default()
            };
            let mut used = Rect::NOTHING;
            let mut out = self.ctx.run_ui(input, |ui| {
                used = ui.scope(&mut contents).response.rect;
            });
            out.textures_delta.clear();
            used
        }

        fn click(&mut self, pos: Pos2, mut contents: impl FnMut(&mut Ui)) {
            self.frame(vec![Event::PointerMoved(pos)], &mut contents);
            self.frame(vec![button(pos, true)], &mut contents);
            self.frame(vec![button(pos, false)], &mut contents);
        }
    }

    fn button(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::default(),
        }
    }

    fn device(name: &str) -> OutputDevice {
        OutputDevice {
            id: format!("id of {name}"),
            name: name.to_string(),
        }
    }

    #[test]
    fn labels_are_short() {
        let hz = EQ_BANDS_HZ.map(hz_label);
        let expected = [
            "31", "62", "125", "250", "500", "1k", "2k", "4k", "8k", "16k",
        ];
        assert_eq!(hz, expected);
        assert_eq!([0.0, 3.0, -4.5].map(gain_label), ["0", "+3", "-4.5"]);
    }

    #[test]
    fn every_other_level_can_be_picked_and_the_song_is_explained() {
        let mut screen = Screen::new();
        let mut picks = Vec::new();
        for x in (4..WIDTH as i32).step_by(8) {
            screen.click(Pos2::new(x as f32, 10.0), |ui| {
                picks.extend(normalize_controls(ui, Normalize::Normal, Some(Some(-3.2))));
            });
        }
        picks.dedup();
        assert_eq!(picks, [Normalize::Off, Normalize::Loud, Normalize::Quiet]);
        assert!(!screen.ctx.egui_wants_keyboard_input());
        for level in Normalize::ALL {
            let used = screen.frame(vec![], |ui| {
                normalize_controls(ui, level, Some(None));
            });
            assert!(used.right() <= WIDTH + 0.5, "{level:?}: {used}");
        }
        assert!(song_gain_label(Some(-3.21)).ends_with("ลดลง 3.2 dB"));
        assert!(song_gain_label(Some(6.0)).ends_with("เพิ่มขึ้น 6.0 dB"));
        assert_eq!(song_gain_label(Some(-0.01)), song_gain_label(Some(0.0)));
    }

    #[test]
    fn dragging_a_band_applies_at_once_and_a_double_click_resets_it() {
        let mut screen = Screen::new();
        let mut eq = EqSetting {
            preset: EqPreset::Bass,
            ..EqSetting::default()
        };
        // Second band, on the 0 dB line.
        let middle = EQ_LABEL_HEIGHT + EQ_SLIDER_HEIGHT / 2.0;
        let start = Pos2::new(WIDTH * 0.15, middle);
        screen.frame(vec![], |ui| bands(ui, &mut eq));
        assert!(!eq.on, "nothing changes by itself");

        screen.frame(vec![Event::PointerMoved(start)], |ui| bands(ui, &mut eq));
        screen.frame(vec![button(start, true)], |ui| bands(ui, &mut eq));
        let end = start + Vec2::new(0.0, 25.0);
        screen.frame(vec![Event::PointerMoved(end)], |ui| bands(ui, &mut eq));
        assert!(eq.on && eq.preset == EqPreset::Custom);
        let gain = eq.custom[1];
        assert!((-10.0..-2.0).contains(&gain), "{gain}");
        assert_eq!(gain % EQ_STEP_DB, 0.0);
        assert_eq!(eq.custom[0], 6.0, "other bands keep the preset");
        screen.frame(vec![button(end, false)], |ui| bands(ui, &mut eq));

        screen.time += 1.0;
        screen.click(end, |ui| bands(ui, &mut eq));
        assert_eq!(eq.custom[1], gain);
        screen.click(end, |ui| bands(ui, &mut eq));
        assert_eq!(eq.custom[1], 0.0);
        // Space must go on playing and pausing the song.
        assert!(!screen.ctx.egui_wants_keyboard_input());
    }

    #[test]
    fn picking_a_preset_turns_the_equalizer_on() {
        let mut screen = Screen::new();
        let mut eq = EqSetting::default();
        for x in (4..WIDTH as i32).step_by(8) {
            screen.click(Pos2::new(x as f32, 15.0), |ui| presets(ui, &mut eq));
            if eq.preset != EqPreset::Flat {
                assert!(eq.on && eq.preset == EqPreset::Karaoke);
                assert!(!screen.ctx.egui_wants_keyboard_input());
                return;
            }
        }
        panic!("no preset was picked");
    }

    #[test]
    fn a_change_is_saved_once_when_the_mouse_is_released() {
        let mut screen = Screen::new();
        let pos = Pos2::new(5.0, 5.0);
        let ctx = screen.ctx.clone();
        let mut settled = |events| {
            let mut settled = false;
            screen.frame(events, |ui| settled |= take_settled(ui.ctx(), unsaved_id()));
            settled
        };
        assert!(!settled(vec![]));
        assert!(!settled(vec![button(pos, true)]));
        ctx.data_mut(|data| data.insert_temp(unsaved_id(), true));
        assert!(!settled(vec![]));
        assert!(settled(vec![button(pos, false)]));
        assert!(!settled(vec![]));
    }

    #[test]
    fn everything_fits_the_width() {
        let mut screen = Screen::new();
        let mut eq = EqSetting::default();
        for band in 0..EQ_BANDS_HZ.len() {
            eq.set_band(band, -11.5);
        }
        let long = "ลำโพงห้องนั่งเล่น Bluetooth Speaker ".repeat(5);
        let status = OutputStatus {
            devices: vec![device("Speakers"), device(&long)],
            chosen: Some(device(&format!("{long} 2"))),
            active: Some(long),
            fallback: true,
        };
        for _ in 0..3 {
            let used = screen.frame(vec![], |ui| equalizer_controls(ui, &mut eq));
            assert!(used.right() <= WIDTH + 0.5, "equalizer: {used}");
            let used = screen.frame(vec![], |ui| {
                device_list(ui, &status);
            });
            assert!(used.right() <= WIDTH + 0.5, "devices: {used}");
        }
    }

    #[test]
    fn only_another_device_is_picked() {
        let mut screen = Screen::new();
        let speakers = device("Speakers");
        let status = OutputStatus {
            devices: vec![speakers.clone(), device("TV")],
            chosen: Some(speakers),
            active: Some("Speakers".to_string()),
            fallback: false,
        };
        let mut picks = Vec::new();
        for y in (4..120).step_by(8) {
            screen.click(Pos2::new(10.0, y as f32), |ui| {
                picks.extend(device_list(ui, &status));
            });
        }
        picks.dedup();
        assert_eq!(picks, [None, Some(device("TV"))]);
    }

    #[test]
    fn the_microphone_test_tells_what_it_found_and_fits() {
        let mut test = MicTest::default();
        assert_eq!(test_result(&test), None, "nothing was tested");
        test.mic = Some("ไมค์ห้องนั่งเล่น Bluetooth ".repeat(5));
        test.running = true;
        assert_eq!(test_result(&test), None, "too early to tell");
        test.hearing = Hearing::Voice;
        assert!(test_result(&test).unwrap().1);

        let mut screen = Screen::new();
        for hearing in [Hearing::Nothing, Hearing::Quiet, Hearing::Voice] {
            for running in [true, false] {
                test = MicTest {
                    hearing,
                    running,
                    level: 2.0,
                    ..test
                };
                let used = screen.frame(vec![], |ui| {
                    mic_test(ui, &test, true);
                });
                assert!(used.right() <= WIDTH + 0.5, "{used}");
            }
            assert_eq!(test_result(&test).unwrap().1, hearing == Hearing::Voice);
        }
        test.error = Some("ไม่พบไมโครโฟน".to_string());
        assert_eq!(
            test_result(&test),
            Some(("ไม่พบไมโครโฟน".to_string(), false))
        );
    }

    #[test]
    fn only_another_microphone_is_picked() {
        let mic = |name: &str| MicDevice {
            id: name.to_string(),
            name: name.to_string(),
        };
        let list = MicList {
            devices: vec![mic("Built-in"), mic("USB")],
            automatic: Some("Built-in".to_string()),
        };
        let mut screen = Screen::new();
        let mut picks = Vec::new();
        for y in (4..120).step_by(8) {
            screen.click(Pos2::new(10.0, y as f32), |ui| {
                picks.extend(mic_list(ui, &list, Some(&mic("USB"))));
            });
        }
        picks.dedup();
        assert_eq!(picks, [None, Some(mic("Built-in"))]);
    }

    #[test]
    fn a_missing_device_is_explained() {
        let mut status = OutputStatus {
            active: Some("MacBook".to_string()),
            ..OutputStatus::default()
        };
        assert_eq!(device_problem(&status), None);
        status.chosen = Some(device("TV"));
        status.fallback = true;
        let message = device_problem(&status).unwrap();
        assert!(message.contains("MacBook") && message.contains("TV"));
        status.active = None;
        assert!(device_problem(&status).unwrap().contains("TV"));
    }
}
