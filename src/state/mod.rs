//! Application hub: everything the web server, desktop UI and background tasks
//! share, plus the queue, preparation pipeline and playback scheduler.

mod auto_queue;
mod beats;
mod control;
mod deps;
mod director;
mod dto;
mod history;
mod lyric_sync;
mod lyrics;
mod microphone;
mod midi;
mod pipeline;
mod queue;
mod radio;
mod reactions;
mod recommend;
mod scoring;
mod separation;
mod translation;
mod youtube;

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use innertube_rs::Innertube;
use tokio::sync::{Mutex as AsyncMutex, Notify, Semaphore, mpsc};
use tokio_util::sync::CancellationToken;

use crate::audio::{EngineHandle, EqSetting, Normalize};
use crate::config::{self, Config};
use crate::installer::{self, InstallState};
use crate::lyric_style::{LyricLook, LyricStyle};
use crate::lyric_sync::Writer;
use crate::media::Deps;
use crate::model::{LyricFont, ThemeChoice};
use crate::video::{VideoPlayer, VideoQuality};
use crate::youtube_auth;
use crate::ytm::Ytm;

pub use auto_queue::{AUTO_QUEUE_SIZE, auto_queue_loop};
pub use beats::beat_loop;
pub use control::Control;
pub use deps::{dependency_check_task, refresh_dependencies};
pub use director::director_loop;
pub use dto::{GuiQueueItem, QueueSnapshot, ServerDto, StateDto};
use history::History;
pub use history::HistoryEntry;
pub use lyric_sync::lyric_sync_loop;
pub use microphone::{Hearing, MicTest};
pub use midi::MidiStatus;
use queue::Inner;
pub use radio::RadioDto;
#[cfg(test)]
pub use radio::StyleDto;
use reactions::Reactions;
pub use reactions::{REACTION_LIFE, Reaction};
pub use recommend::{Recommendations, recommend_loop};
pub use scoring::score_loop;
pub use separation::separation_loop;
pub use translation::{TranslationSetting, translation_loop};
use youtube::SearchCacheEntry;

const TUNNEL_DISABLED_STATUS: &str = "ปิด Cloudflare Tunnel — ใช้ผ่าน Wi-Fi/localhost";

/// Pause before YouTube Music is asked for songs again after a failure.
const RETRY: Duration = Duration::from_secs(120);

pub const DESKTOP_CLIENT_ID: &str = "desktop";
pub const DESKTOP_OWNER_NAME: &str = "เครื่องหลัก";

#[derive(Debug, Clone)]
pub enum Cmd {
    /// Skip the current song. With an id, only if that song is still playing.
    Skip(Option<String>),
}

#[derive(Clone, Debug)]
pub struct TunnelState {
    pub url: Option<String>,
    pub status: String,
    pub error: Option<String>,
    /// The host asked for a check that has not finished.
    pub checking: bool,
    /// When `url` was last seen to work.
    pub checked_at: Option<Instant>,
}

impl Default for TunnelState {
    fn default() -> Self {
        Self {
            url: None,
            status: "กำลังเริ่ม Cloudflare Tunnel...".to_string(),
            error: None,
            checking: false,
            checked_at: None,
        }
    }
}

pub struct Shared {
    pub config: Config,
    /// The separation model in use, by its place in `sing::MODELS`.
    separation_model: AtomicUsize,
    separation_error: Mutex<Option<String>>,
    inner: Mutex<Inner>,
    history: Mutex<History>,
    recommend: recommend::Recommend,
    auto_queue: auto_queue::AutoQueue,
    radio: radio::Radio,
    reactions: Mutex<Reactions>,
    pub engine: EngineHandle,
    pub http: reqwest::Client,
    /// Wakes the director when the queue changes.
    pub notify: Notify,
    pub deps: Mutex<Deps>,
    pub install: Mutex<InstallState>,
    /// Serializes background auto-install and on-demand downloads.
    pub install_lock: AsyncMutex<()>,
    /// YouTube Smart TV login state (desktop only).
    pub youtube_auth: Mutex<youtube_auth::State>,
    /// Serializes token refresh.
    pub youtube_refresh_lock: AsyncMutex<()>,
    /// Cached anonymous innertube-rs client (default client, used first).
    pub yt_client: AsyncMutex<Option<Arc<Innertube>>>,
    /// Cached signed-in `TVHTML5` innertube-rs client (account fallback).
    pub yt_account_client: AsyncMutex<Option<Arc<Innertube>>>,
    /// YouTube Music, for karaoke mode.
    ytm: Ytm,
    pub tunnel: Mutex<TunnelState>,
    pub video: VideoPlayer,
    video_quality: Mutex<VideoQuality>,
    lyric_font: Mutex<LyricFont>,
    lyric_style: Mutex<LyricStyle>,
    theme: Mutex<ThemeChoice>,
    beat_counter: AtomicBool,
    lyric_sync: AtomicBool,
    lyric_writing: AtomicBool,
    lyric_writer: Mutex<Writer>,
    stage_qr: AtomicBool,
    scoring: scoring::Scoring,
    microphone: microphone::Microphone,
    midi: midi::Midi,
    equalizer: Mutex<EqSetting>,
    normalize: Mutex<Normalize>,
    translation: Mutex<TranslationSetting>,
    /// In percent.
    translation_size: Mutex<u16>,
    translation_error: Mutex<Option<String>>,
    /// Wakes the translation task when the setting changes.
    translation_changed: Notify,
    /// Wakes the tunnel supervisor after tools were (re)installed.
    pub tools_changed: Notify,
    /// Makes the tunnel supervisor check its link, or ask for one, right away.
    pub tunnel_check: Notify,
    /// Tells this run of the app from anything else that answers on its link.
    pub instance_id: String,
    runtime: OnceLock<tokio::runtime::Handle>,
    search_cache: Mutex<HashMap<String, SearchCacheEntry>>,
    download_sem: Semaphore,
    queue_limit: AtomicUsize,
    pub shutdown: CancellationToken,
    cmd_tx: mpsc::UnboundedSender<Cmd>,
    pub local_url: String,
}

impl Shared {
    pub fn new(
        config: Config,
        engine: EngineHandle,
        cmd_tx: mpsc::UnboundedSender<Cmd>,
    ) -> Arc<Self> {
        let host = detect_local_ip().unwrap_or_else(|| "127.0.0.1".to_string());
        let local_url = format!("http://{host}:{}", config.port);
        let tunnel = if config.no_tunnel {
            TunnelState {
                status: TUNNEL_DISABLED_STATUS.to_string(),
                ..TunnelState::default()
            }
        } else {
            TunnelState::default()
        };
        let http = reqwest::Client::builder()
            .user_agent("Rustoke/0.1 (karaoke desktop app)")
            .connect_timeout(Duration::from_secs(8))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        let model = config.separation_model;
        let queue_limit = AtomicUsize::new(config.queue_limit);
        let auto_queue = config::load_saved_auto_queue();
        let shared = Arc::new(Self {
            config,
            queue_limit,
            separation_model: AtomicUsize::new(0),
            separation_error: Mutex::new(None),
            inner: Mutex::new(Inner {
                first_come: auto_queue,
                ..Inner::default()
            }),
            history: Mutex::new(History::load(
                installer::app_data_dir().join("history.json"),
            )),
            recommend: recommend::Recommend::default(),
            auto_queue: auto_queue::AutoQueue::new(auto_queue),
            radio: radio::Radio::default(),
            reactions: Mutex::new(Reactions::new(!config::load_saved_reactions_off())),
            engine,
            http,
            notify: Notify::new(),
            deps: Mutex::new(Deps::default()),
            install: Mutex::new(InstallState::default()),
            install_lock: AsyncMutex::new(()),
            youtube_auth: Mutex::new(youtube_auth::load_initial_state()),
            youtube_refresh_lock: AsyncMutex::new(()),
            yt_client: AsyncMutex::new(None),
            yt_account_client: AsyncMutex::new(None),
            ytm: Ytm::new(),
            tunnel: Mutex::new(tunnel),
            video: VideoPlayer::default(),
            video_quality: Mutex::new(config::load_saved_video_quality()),
            lyric_font: Mutex::new(config::load_saved_lyric_font()),
            lyric_style: Mutex::new(config::load_saved_lyric_style()),
            theme: Mutex::new(config::load_saved_theme()),
            beat_counter: AtomicBool::new(!config::load_saved_beat_counter_off()),
            lyric_sync: AtomicBool::new(!config::load_saved_lyric_sync_off()),
            lyric_writing: AtomicBool::new(!config::load_saved_lyric_writing_off()),
            lyric_writer: Mutex::new(config::load_saved_lyric_writer()),
            stage_qr: AtomicBool::new(config::load_saved_stage_qr()),
            equalizer: Mutex::new(EqSetting::default()),
            normalize: Mutex::default(),
            scoring: scoring::Scoring::new(
                !config::load_saved_scoring_off(),
                config::load_saved_score_secs(),
            ),
            microphone: microphone::Microphone::new(config::load_saved_microphone()),
            midi: midi::Midi::new(
                config::load_saved_midi_folder(),
                config::load_saved_soundfont(),
            ),
            translation: Mutex::new(config::load_saved_translation()),
            translation_size: Mutex::new(config::load_saved_translation_size()),
            translation_error: Mutex::new(None),
            translation_changed: Notify::new(),
            tools_changed: Notify::new(),
            tunnel_check: Notify::new(),
            instance_id: uuid::Uuid::new_v4().to_string(),
            runtime: OnceLock::new(),
            search_cache: Mutex::new(HashMap::new()),
            download_sem: Semaphore::new(2),
            shutdown: CancellationToken::new(),
            cmd_tx,
            local_url,
        });
        shared.use_separation_model(model);
        shared.set_equalizer(config::load_saved_equalizer());
        shared.apply_normalize(config::load_saved_normalize());
        shared
    }

    pub fn tunnel_target(&self) -> String {
        format!("http://127.0.0.1:{}", self.config.port)
    }

    /// Check the Cloudflare link now instead of at the next regular check.
    pub fn check_tunnel(&self) {
        self.tunnel.lock().unwrap().checking = true;
        self.tunnel_check.notify_one();
    }

    pub fn set_runtime_handle(&self, handle: tokio::runtime::Handle) {
        let _ = self.runtime.set(handle);
    }

    /// Spawn a background task even when called from the desktop UI thread.
    pub fn spawn_bg(&self, fut: impl Future<Output = ()> + Send + 'static) {
        if let Some(handle) = self.runtime.get() {
            handle.spawn(fut);
        } else {
            tokio::spawn(fut);
        }
    }

    /// Songs one phone may have waiting; 0 is unlimited.
    pub fn queue_limit(&self) -> usize {
        self.queue_limit.load(Ordering::Relaxed)
    }

    /// Persist and apply the per-phone limit. Songs already queued stay.
    pub fn set_queue_limit(&self, limit: usize) -> Result<(), String> {
        config::save_queue_limit(limit)?;
        self.queue_limit.store(limit, Ordering::Relaxed);
        Ok(())
    }

    pub fn video_quality(&self) -> VideoQuality {
        *self.video_quality.lock().unwrap()
    }

    /// Persist the picture size. Applies from the next video.
    pub fn set_video_quality(&self, quality: VideoQuality) -> Result<(), String> {
        config::save_video_quality(quality)?;
        *self.video_quality.lock().unwrap() = quality;
        Ok(())
    }

    pub fn lyric_font(&self) -> LyricFont {
        *self.lyric_font.lock().unwrap()
    }

    /// Persist and apply the look of Thai lyrics.
    pub fn set_lyric_font(&self, font: LyricFont) -> Result<(), String> {
        config::save_lyric_font(font)?;
        *self.lyric_font.lock().unwrap() = font;
        Ok(())
    }

    pub fn lyric_style(&self) -> LyricStyle {
        *self.lyric_style.lock().unwrap()
    }

    /// Apply another look of the lyrics. Kept only once `save_lyric_style` is called.
    pub fn set_lyric_style(&self, style: LyricStyle) {
        *self.lyric_style.lock().unwrap() = style;
    }

    pub fn save_lyric_style(&self) -> Result<(), String> {
        config::save_lyric_style(self.lyric_style())
    }

    pub fn lyric_look(&self) -> LyricLook {
        LyricLook {
            font: self.lyric_font(),
            style: self.lyric_style(),
            translation_size: self.translation_size(),
        }
    }

    pub fn theme(&self) -> ThemeChoice {
        *self.theme.lock().unwrap()
    }

    /// Persist and apply the colours of the desktop window.
    pub fn set_theme(&self, theme: ThemeChoice) -> Result<(), String> {
        config::save_theme(theme)?;
        *self.theme.lock().unwrap() = theme;
        Ok(())
    }

    /// Whether the beats are counted on screen.
    pub fn beat_counter(&self) -> bool {
        self.beat_counter.load(Ordering::Relaxed)
    }

    pub fn set_beat_counter(&self, on: bool) -> Result<(), String> {
        config::save_beat_counter_off(!on)?;
        self.beat_counter.store(on, Ordering::Relaxed);
        Ok(())
    }

    /// Whether lyrics are timed by the vocal of their song.
    pub fn lyric_sync(&self) -> bool {
        self.lyric_sync.load(Ordering::Relaxed)
    }

    pub fn set_lyric_sync(&self, on: bool) -> Result<(), String> {
        config::save_lyric_sync_off(!on)?;
        self.lyric_sync.store(on, Ordering::Relaxed);
        Ok(())
    }

    /// Whether songs without lyrics, or without their times, get them from the vocal.
    pub fn lyric_writing(&self) -> bool {
        self.lyric_writing.load(Ordering::Relaxed)
    }

    pub fn set_lyric_writing(&self, on: bool) -> Result<(), String> {
        config::save_lyric_writing_off(!on)?;
        self.lyric_writing.store(on, Ordering::Relaxed);
        Ok(())
    }

    /// What writes the lyrics of Thai songs that have none.
    pub fn lyric_writer(&self) -> Writer {
        *self.lyric_writer.lock().unwrap()
    }

    /// Persist another one. Lyrics written for the song playing and those waiting are
    /// written again.
    pub fn set_lyric_writer(&self, writer: Writer) -> Result<(), String> {
        config::save_lyric_writer(writer)?;
        *self.lyric_writer.lock().unwrap() = writer;
        Ok(())
    }

    /// Whether the QR code stays on the stage while a song plays.
    pub fn stage_qr(&self) -> bool {
        self.stage_qr.load(Ordering::Relaxed)
    }

    pub fn set_stage_qr(&self, on: bool) -> Result<(), String> {
        config::save_stage_qr(on)?;
        self.stage_qr.store(on, Ordering::Relaxed);
        Ok(())
    }

    pub fn equalizer(&self) -> EqSetting {
        *self.equalizer.lock().unwrap()
    }

    /// Apply the tone of the music. Kept apart from saving it, because a slider
    /// changes it many times a second.
    pub fn set_equalizer(&self, setting: EqSetting) {
        *self.equalizer.lock().unwrap() = setting;
        self.engine.set_equalizer(setting);
    }

    pub fn save_equalizer(&self) -> Result<(), String> {
        config::save_equalizer(self.equalizer())
    }

    pub fn normalize(&self) -> Normalize {
        *self.normalize.lock().unwrap()
    }

    /// Change the level every song is brought to.
    pub fn set_normalize(&self, level: Normalize) -> Result<(), String> {
        self.apply_normalize(level);
        config::save_normalize(level)
    }

    fn apply_normalize(&self, level: Normalize) {
        *self.normalize.lock().unwrap() = level;
        self.engine.set_normalize(level);
    }

    /// Skip the current song (desktop control).
    pub fn skip_current(&self) {
        let _ = self.cmd_tx.send(Cmd::Skip(None));
    }

    /// Sung songs, newest first, without the one still playing.
    pub fn history(&self, limit: usize) -> Vec<HistoryEntry> {
        let current = self
            .inner
            .lock()
            .unwrap()
            .current
            .as_ref()
            .map(|s| s.id.clone());
        let mut entries = self.history.lock().unwrap().newest(limit + 1);
        entries.retain(|e| current.as_ref() != Some(&e.id));
        entries.truncate(limit);
        entries
    }

    pub fn clear_history(&self) {
        self.history.lock().unwrap().clear();
        self.recommend.history_changed.notify_one();
    }

    pub fn ffmpeg_program(&self) -> String {
        installer::resolve_ffmpeg(&self.config.ffmpeg)
    }

    pub fn cloudflared_program(&self) -> String {
        installer::resolve_cloudflared(&self.config.cloudflared)
    }

    pub fn start_install(self: &Arc<Self>) -> Result<(), String> {
        installer::start(self.clone())
    }

    pub fn cancel_install(&self) {
        installer::cancel(self);
    }

    /// Cancel everything and stop playback. Safe to call multiple times.
    pub fn request_shutdown(&self) {
        self.shutdown.cancel();
        {
            let mut inner = self.inner.lock().unwrap();
            for (_, token) in inner.jobs.drain() {
                token.cancel();
            }
        }
        self.engine.stop();
        self.video.stop();
    }

    /// Remove the ephemeral cache root (all downloaded/separated files).
    pub fn cleanup_cache_root(&self) {
        let _ = std::fs::remove_dir_all(&self.config.cache_root);
    }
}

fn detect_local_ip() -> Option<String> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    match socket.local_addr().ok()?.ip() {
        ip if ip.is_loopback() => None,
        IpAddr::V6(v6) => Some(format!("[{v6}]")),
        ip => Some(ip.to_string()),
    }
}
