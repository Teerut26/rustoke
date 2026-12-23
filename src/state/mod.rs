//! Application hub: everything the web server, desktop UI and background tasks
//! share, plus the queue, preparation pipeline and playback scheduler.

mod control;
mod deps;
mod director;
mod dto;
mod history;
mod limiter;
mod lyrics;
mod pipeline;
mod queue;
mod reactions;
mod youtube;

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use innertube_rs::Innertube;
use tokio::sync::{Mutex as AsyncMutex, Notify, Semaphore, mpsc};
use tokio_util::sync::CancellationToken;

use crate::audio::EngineHandle;
use crate::config::{self, Config};
use crate::installer::{self, InstallState};
use crate::media::Deps;
use crate::video::{VideoPlayer, VideoQuality};
use crate::youtube_auth;
use crate::ytm::Ytm;

pub use control::Control;
pub use deps::{dependency_check_task, refresh_dependencies};
pub use director::director_loop;
pub use dto::{GuiQueueItem, QueueSnapshot, ServerDto, StateDto};
use history::History;
pub use history::HistoryEntry;
use limiter::Limiter;
use queue::Inner;
use reactions::Reactions;
pub use reactions::{REACTION_LIFE, Reaction};
use youtube::SearchCacheEntry;

const TUNNEL_DISABLED_STATUS: &str = "ปิด Cloudflare Tunnel — ใช้ผ่าน Wi-Fi/localhost";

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
}

impl Default for TunnelState {
    fn default() -> Self {
        Self {
            url: None,
            status: "กำลังเริ่ม Cloudflare Tunnel...".to_string(),
            error: None,
        }
    }
}

pub struct Shared {
    pub config: Config,
    /// Currently active separation model (changeable from the desktop GUI at runtime).
    demucs_model: Mutex<String>,
    inner: Mutex<Inner>,
    history: Mutex<History>,
    reactions: Mutex<Reactions>,
    pub engine: EngineHandle,
    pub http: reqwest::Client,
    /// Wakes the director when the queue changes.
    pub notify: Notify,
    pub deps: Mutex<Deps>,
    pub install: Mutex<InstallState>,
    /// Serializes background auto-install and on-demand Sherpa-ONNX downloads.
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
    /// Wakes the tunnel supervisor after tools were (re)installed.
    pub tools_changed: Notify,
    runtime: OnceLock<tokio::runtime::Handle>,
    search_cache: Mutex<HashMap<String, SearchCacheEntry>>,
    download_sem: Semaphore,
    demucs_limit: Limiter,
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
        let demucs_model = config.demucs_model.clone();
        let queue_limit = AtomicUsize::new(config.queue_limit);
        Arc::new(Self {
            config,
            queue_limit,
            demucs_model: Mutex::new(demucs_model),
            inner: Mutex::new(Inner::default()),
            history: Mutex::new(History::load(
                installer::app_data_dir().join("history.json"),
            )),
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
            tools_changed: Notify::new(),
            runtime: OnceLock::new(),
            search_cache: Mutex::new(HashMap::new()),
            // Separation is the CPU-heavy stage; the host picks how many run at once.
            download_sem: Semaphore::new(2),
            demucs_limit: Limiter::new(config::load_saved_parallel_separations()),
            shutdown: CancellationToken::new(),
            cmd_tx,
            local_url,
        })
    }

    pub fn tunnel_target(&self) -> String {
        format!("http://127.0.0.1:{}", self.config.port)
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

    pub fn demucs_program(&self) -> String {
        installer::resolve_demucs(&self.config.demucs)
    }

    /// Demucs model currently used for songs that have not started separating yet.
    pub fn demucs_model(&self) -> String {
        self.demucs_model.lock().unwrap().clone()
    }

    /// Persist a new separation model and activate it for the next song immediately.
    /// Starts the background installer if the selected model's runtime/model is missing.
    pub fn set_demucs_model(self: &Arc<Self>, name: &str) -> Result<String, String> {
        let saved = config::save_demucs_model(name)?;
        *self.demucs_model.lock().unwrap() = saved.clone();
        let needs_install = self.separation_needs_install(self.deps.lock().unwrap().demucs);
        if needs_install {
            let _ = installer::start(self.clone());
        }
        Ok(saved)
    }

    /// How many songs may have their vocals separated at the same time.
    pub fn parallel_separations(&self) -> usize {
        self.demucs_limit.limit()
    }

    /// Persist and apply the separation limit, including to songs already waiting.
    pub fn set_parallel_separations(&self, count: usize) -> Result<(), String> {
        let saved = config::save_parallel_separations(count)?;
        self.demucs_limit.set_limit(saved);
        Ok(())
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

    /// True when the selected model's runtime or files are missing.
    fn separation_needs_install(&self, demucs_available: bool) -> bool {
        match config::sherpa_model(&self.demucs_model()) {
            Some(model) => !installer::sherpa_ready_for(model),
            None => !demucs_available,
        }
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
