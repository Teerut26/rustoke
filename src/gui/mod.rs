//! Desktop window (egui): stage, side panels and dialogs.

mod add_dialog;
mod beat_counter;
mod blur;
mod cheers;
mod cover;
mod fade;
mod history_panel;
mod idle;
mod karaoke;
mod lyric_controls;
mod lyrics_dialog;
mod player_bar;
mod qr_panel;
mod queue_panel;
mod radio_panel;
mod recommend_panel;
mod score;
mod settings_panel;
mod singing;
mod sound_controls;
mod stage;
mod stage_window;
mod theme;
mod up_next;
mod widgets;
mod window;
mod yuv;

use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{self, Frame, Key, Margin, Ui, ViewportCommand, ViewportId};
use egui_phosphor::regular as icons;

use crate::audio::{AudioHost, EngineSnapshot};
use crate::config;
use crate::media_session;
use crate::model::Song;
use crate::score::ScoreCard;
use crate::state::{GuiQueueItem, QueueSnapshot, ServerDto, Shared};
use add_dialog::AddDialog;
use fade::Fade;
use history_panel::HistoryPanel;
use karaoke::Timeline;
use lyrics_dialog::{LyricsDialog, LyricsTarget};
use qr_panel::QrPanel;
use radio_panel::{RadioPanel, RadioSeed};
use recommend_panel::RecommendPanel;
use settings_panel::SettingsPanel;
use stage::VideoPicture;
use stage_window::StageWindow;
use theme::*;
use widgets::*;
pub use window::run;

/// Repaint intervals. Input, finished background work and new video frames
/// repaint immediately; these only cover clocks and changes made by others.
/// Time from the start of one frame to the next while lyrics are wiping or
/// gliding. A little less than a 60 Hz screen takes, so that no refresh is missed;
/// the screen itself holds the frames back.
const ANIMATION_REPAINT: Duration = Duration::from_millis(14);
/// A request without any pause would draw every frame twice.
const MIN_REPAINT: Duration = Duration::from_millis(1);
const VIDEO_REPAINT: Duration = Duration::from_millis(1);
const PLAYING_REPAINT: Duration = Duration::from_millis(100);
const IDLE_REPAINT: Duration = Duration::from_millis(200);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Queue,
    Qr,
    Settings,
    History,
}

/// Application state as seen by one frame.
struct View<'a> {
    shared: &'a Arc<Shared>,
    audio: &'a AudioHost,
    engine: EngineSnapshot,
    server: ServerDto,
    songs: QueueSnapshot,
}

/// What the stage shows.
enum Page<'a> {
    /// The last song has ended. The next one, if any, waits.
    Score(&'a ScoreCard),
    Song(&'a Song),
    /// Songs are queued, but none is ready yet.
    Next(&'a GuiQueueItem),
    Idle,
}

impl View<'_> {
    fn page(&self) -> Page<'_> {
        if let Some(card) = &self.songs.score {
            return Page::Score(card);
        }
        match (&self.songs.current, self.songs.queue.first()) {
            (Some(song), _) => Page::Song(song),
            (None, Some(next)) => Page::Next(next),
            (None, None) => Page::Idle,
        }
    }
}

/// What widgets asked for during a frame.
#[derive(Default)]
struct Requests {
    open_add: bool,
    open_lyrics: Option<LyricsTarget>,
    /// Make a radio from this song. The queue panel tells how it goes.
    radio: Option<RadioSeed>,
}

struct RustokeApp {
    shared: Arc<Shared>,
    audio: Arc<AudioHost>,
    fullscreen: bool,
    /// The separate karaoke window, while it is open.
    stage_window: Option<StageWindow>,
    tab: Option<Tab>,
    qr: QrPanel,
    history: HistoryPanel,
    radio: RadioPanel,
    recommend: RecommendPanel,
    settings: SettingsPanel,
    add: AddDialog,
    lyrics: Option<LyricsDialog>,
    picture: VideoPicture,
    fade: Fade,
}

impl RustokeApp {
    fn new(cc: &eframe::CreationContext, shared: Arc<Shared>, audio: AudioHost) -> Self {
        let ctx = &cc.egui_ctx;
        theme::setup(ctx);
        cover::install(ctx, &shared);
        let waker = ctx.clone();
        // An immediate request would draw every video frame twice.
        shared.video.set_frame_waker(move || {
            waker.request_repaint_after_for(VIDEO_REPAINT, ViewportId::ROOT);
        });
        let picture = VideoPicture::new(cc.wgpu_render_state.clone());
        shared.video.set_yuv(picture.accepts_yuv());
        media_session::start(shared.clone(), cc);
        Self {
            audio: Arc::new(audio),
            fullscreen: false,
            stage_window: None,
            tab: None,
            qr: QrPanel::new(),
            history: HistoryPanel::default(),
            radio: RadioPanel::default(),
            recommend: RecommendPanel::default(),
            settings: SettingsPanel::default(),
            add: AddDialog::new(),
            lyrics: None,
            picture,
            fade: Fade::default(),
            shared,
        }
    }

    /// F11 fullscreen, Space play/pause (not while typing or in a dialog).
    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.key_pressed(Key::F11)) {
            self.fullscreen = !self.fullscreen;
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(self.fullscreen));
        }
        let dialog_open = self.add.is_open() || self.lyrics.is_some();
        if !dialog_open
            && !ctx.egui_wants_keyboard_input()
            && ctx.input(|i| i.key_pressed(Key::Space))
        {
            self.shared.engine.toggle_play();
        }
    }

    fn top_bar(
        &mut self,
        ui: &mut Ui,
        frame: &eframe::Frame,
        queue_len: usize,
        requests: &mut Requests,
    ) {
        ui.horizontal(|ui| {
            ui.set_min_height(34.0);
            ui.label(text(icons::MICROPHONE_STAGE, 20.0, pal().accent));
            ui.label(heading("RUSTOKE", 17.0));
            ui.label(text(format!("v{}", config::VERSION), 12.0, pal().dim));
            right_aligned(ui, |ui| {
                let label = format!("{} เพิ่มเพลง", icons::PLUS);
                if ui
                    .add(primary_btn(label, 13.5, [120.0, 34.0]))
                    .on_hover_text("ค้นหาเพลงจาก YouTube หรือคลัง MIDI หรือวางลิงก์ เพื่อเพิ่มเข้าคิว")
                    .clicked()
                {
                    requests.open_add = true;
                }
                ui.add_space(6.0);
                ui.spacing_mut().item_spacing.x = 4.0;
                for (icon, label, tab) in [
                    (icons::GEAR_SIX, "ตั้งค่า".to_string(), Tab::Settings),
                    (icons::QR_CODE, "มือถือ".to_string(), Tab::Qr),
                    (
                        icons::CLOCK_COUNTER_CLOCKWISE,
                        "ประวัติ".to_string(),
                        Tab::History,
                    ),
                    (icons::QUEUE, format!("คิว {queue_len}"), Tab::Queue),
                ] {
                    let active = self.tab == Some(tab);
                    let button = tab_btn(format!("{icon}  {label}"), active);
                    if ui.add(button).clicked() {
                        self.tab = (!active).then_some(tab);
                    }
                }
                let label = format!("{}  จอแยก", icons::MONITOR);
                if ui
                    .add(tab_btn(label, self.stage_window.is_some()))
                    .on_hover_text(
                        "เปิด/ปิดหน้าจอคาราโอเกะ เต็มจอที่สองถ้าต่อไว้ (ดับเบิลคลิกหรือ F11 เพื่อสลับเต็มจอ)",
                    )
                    .clicked()
                {
                    self.stage_window = match self.stage_window {
                        Some(_) => None,
                        None => Some(StageWindow::open(frame)),
                    };
                }
            });
        });
    }

    fn side_panel(&mut self, ui: &mut Ui, tab: Tab, view: &View, requests: &mut Requests) {
        let title = match tab {
            Tab::Queue => "คิวถัดไป",
            Tab::Qr => "เพิ่มเพลงจากมือถือ",
            Tab::Settings => "ตั้งค่า",
            Tab::History => "ร้องแล้ว",
        };
        if title_row(ui, heading(title, 16.0), "ปิดแผง") {
            self.tab = None;
        }
        divider(ui, 2.0);
        match tab {
            Tab::Queue => queue_panel::show(ui, view, &mut self.radio, requests),
            Tab::Qr => self.qr.show(ui, view),
            Tab::Settings => self.settings.show(ui, view),
            Tab::History => self.history.show(ui, view, requests),
        }
    }
}

impl eframe::App for RustokeApp {
    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        let started = Instant::now();
        let ctx = ui.ctx().clone();
        theme::begin_frame(ui, self.shared.theme());
        self.add.poll();
        self.settings.poll(&self.shared);
        self.handle_shortcuts(&ctx);

        let shared = self.shared.clone();
        let audio = self.audio.clone();
        let songs = shared.queue_snapshot();
        let view = View {
            shared: &shared,
            audio: &audio,
            engine: songs.engine.clone(),
            server: shared.server_dto(),
            songs,
        };
        let current = view.songs.current.as_ref();
        let reactions = shared.live_reactions();
        self.picture.update(&ctx, &shared, current);
        let opacity = self.fade.opacity(&view.page(), ctx.input(|i| i.time));
        let mut requests = Requests::default();

        egui::Panel::top("top_bar")
            .frame(
                Frame::new()
                    .fill(pal().bg)
                    .inner_margin(Margin::symmetric(24, 12)),
            )
            .resizable(false)
            .show(ui, |ui| {
                self.top_bar(ui, frame, view.songs.queue.len(), &mut requests);
            });
        // Added before the side panel so that it spans the whole window and the
        // transport buttons stay in place when a panel opens.
        egui::Panel::bottom("player_bar")
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(pal().panel)
                    .inner_margin(Margin::symmetric(24, 12)),
            )
            .show(ui, |ui| player_bar::show(ui, &view));
        if let Some(tab) = self.tab {
            egui::Panel::right("side_panel")
                .resizable(false)
                .exact_size(360.0)
                .frame(
                    Frame::new()
                        .fill(pal().panel)
                        .inner_margin(Margin::same(20)),
                )
                .show(ui, |ui| self.side_panel(ui, tab, &view, &mut requests));
        }
        let stage = egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(pal().bg)
                    .inner_margin(Margin::symmetric(24, 20)),
            )
            .show(ui, |ui| {
                ui.set_opacity(opacity);
                match view.page() {
                    Page::Score(card) => score::show(ui, &view, card, true),
                    Page::Song(song) => {
                        stage::show(ui, &view, song, &self.picture, &mut self.qr, &mut requests);
                    }
                    Page::Next(song) => idle::show_next(ui, &view, song),
                    Page::Idle => {
                        // The side panel already shows the QR code when it is open.
                        let qr = (self.tab != Some(Tab::Qr)).then_some(&mut self.qr);
                        idle::show(ui, &view, qr, &mut self.recommend, &mut requests);
                    }
                }
            })
            .response
            .rect;

        self.stage_window.take_if(|window| {
            !window.show(
                &ctx,
                &view,
                &self.picture,
                &mut self.qr,
                &reactions,
                opacity,
            )
        });
        cheers::paint(&ctx, stage, &reactions);

        if requests.open_add {
            self.add.open();
        }
        if let Some(seed) = requests.radio {
            self.tab = Some(Tab::Queue);
            self.radio.start(&ctx, &shared, seed);
        }
        if let Some(target) = requests.open_lyrics {
            self.lyrics = Some(LyricsDialog::open(&ctx, &shared, target));
        }
        self.add.show(&ctx, &shared);
        self.lyrics.take_if(|dialog| !dialog.show(&ctx, &shared));

        let delay = if opacity < 1.0 {
            ANIMATION_REPAINT
        } else {
            repaint_delay(&view, current)
        };
        // Drawing takes longer with the separate window open, which is painted above.
        // Added to the pause, that time would make the lyrics miss refreshes.
        ctx.request_repaint_after(delay.saturating_sub(started.elapsed()).max(MIN_REPAINT));
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        pal().bg.to_normalized_gamma_f32()
    }
}

/// Time until the picture changes by itself: the playback clock, or exactly
/// when the lyrics start to move if that is sooner.
fn repaint_delay(view: &View, current: Option<&Song>) -> Duration {
    // First, because nothing plays while a score is shown.
    if view.songs.score.as_ref().is_some_and(score::is_animating) {
        return ANIMATION_REPAINT;
    }
    let engine = &view.engine;
    if !engine.playing {
        return IDLE_REPAINT;
    }
    let beat = current.and_then(|song| beat_counter::until_next(view, song));
    if up_next::is_fading(view) {
        return ANIMATION_REPAINT;
    }
    let still = beat.map_or(PLAYING_REPAINT, |delay| delay.min(PLAYING_REPAINT));
    let Some(song) = current.filter(|song| !song.mode.is_video()) else {
        return still;
    };
    let timeline = Timeline::new(&song.lyrics, song.duration_secs);
    let position = engine.position_secs - song.lyrics_offset_secs();
    if timeline.is_animating(position) {
        return ANIMATION_REPAINT;
    }
    timeline
        .secs_until_change(position)
        .map(|secs| Duration::from_secs_f64(secs / engine.speed.max(0.1) as f64))
        .map_or(still, |delay| delay.min(still))
}
