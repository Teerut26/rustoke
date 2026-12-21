use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use tokio::sync::{mpsc, Notify, Semaphore};
use tokio_util::sync::CancellationToken;

use crate::audio::EngineHandle;
use crate::config::{self, Config, MAX_SONG_DURATION_SECS};
use crate::installer::{self, InstallDto, InstallState};
use crate::lyrics;
use crate::media::{self, Deps};
use crate::model::{Lyrics, PlayMode, SearchResult, Song, SongStatus};
use crate::video::VideoPlayer;

const CANCELLED_MSG: &str = "__cancelled__";

pub const DESKTOP_CLIENT_ID: &str = "desktop";
pub const DESKTOP_OWNER_NAME: &str = "เครื่องหลัก";

#[derive(Debug, Clone)]
pub enum Cmd {
    /// Skip the current song (desktop control).
    Skip,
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

pub struct Inner {
    pub pending: Vec<Song>,
    pub current: Option<Song>,
    /// owner_id -> sequence number of the last time that owner got a song started.
    pub last_played: HashMap<String, u64>,
    pub play_seq: u64,
    pub add_seq: u64,
    pub jobs: HashMap<String, CancellationToken>,
}

impl Inner {
    fn new() -> Self {
        Self {
            pending: Vec::new(),
            current: None,
            last_played: HashMap::new(),
            play_seq: 0,
            add_seq: 0,
            jobs: HashMap::new(),
        }
    }
}

struct SearchCacheEntry {
    at: Instant,
    results: Vec<SearchResult>,
}

pub struct Shared {
    pub config: Config,
    /// Currently active Demucs model (changeable from the desktop GUI at runtime).
    pub demucs_model: Mutex<String>,
    pub inner: Mutex<Inner>,
    pub engine: EngineHandle,
    pub http: reqwest::Client,
    pub notify: Notify,
    pub deps: Mutex<Deps>,
    pub install: Mutex<InstallState>,
    /// Serializes background auto-install and on-demand Sherpa-ONNX downloads.
    pub install_lock: tokio::sync::Mutex<()>,
    /// YouTube Smart TV login state (desktop only).
    pub youtube_auth: Mutex<crate::youtube_auth::State>,
    /// Serializes token refresh.
    pub youtube_refresh_lock: tokio::sync::Mutex<()>,
    /// Cached anonymous innertube-rs client (default client, used first).
    pub yt_client: tokio::sync::Mutex<Option<Arc<innertube_rs::Innertube>>>,
    /// Cached signed-in `TVHTML5` innertube-rs client (account fallback).
    pub yt_account_client: tokio::sync::Mutex<Option<Arc<innertube_rs::Innertube>>>,
    pub tunnel: Mutex<TunnelState>,
    pub video: VideoPlayer,
    pub tools_changed: Notify,
    pub runtime: std::sync::OnceLock<tokio::runtime::Handle>,
    search_cache: Mutex<HashMap<String, SearchCacheEntry>>,
    pub download_sem: Semaphore,
    pub demucs_sem: Semaphore,
    pub shutdown: CancellationToken,
    pub cmd_tx: mpsc::UnboundedSender<Cmd>,
    pub local_url: String,
}

impl Shared {
    pub fn new(config: Config, engine: EngineHandle, cmd_tx: mpsc::UnboundedSender<Cmd>) -> Arc<Self> {
        let ip = detect_local_ip();
        let local_url = match &ip {
            Some(ip) => format!("http://{ip}:{}", config.port),
            None => format!("http://127.0.0.1:{}", config.port),
        };
        let tunnel = if config.no_tunnel {
            TunnelState {
                url: None,
                status: "ปิด Cloudflare Tunnel — ใช้ผ่าน Wi-Fi/localhost".to_string(),
                error: None,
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
        Arc::new(Self {
            config,
            demucs_model: Mutex::new(demucs_model),
            inner: Mutex::new(Inner::new()),
            engine,
            http,
            notify: Notify::new(),
            deps: Mutex::new(Deps::default()),
            install: Mutex::new(InstallState::default()),
            install_lock: tokio::sync::Mutex::new(()),
            youtube_auth: Mutex::new(crate::youtube_auth::load_initial_state()),
            youtube_refresh_lock: tokio::sync::Mutex::new(()),
            yt_client: tokio::sync::Mutex::new(None),
            yt_account_client: tokio::sync::Mutex::new(None),
            tunnel: Mutex::new(tunnel),
            video: VideoPlayer::new(),
            tools_changed: Notify::new(),
            runtime: std::sync::OnceLock::new(),
            search_cache: Mutex::new(HashMap::new()),
            // Demucs is the CPU-heavy stage; one at a time. Downloads can overlap.
            download_sem: Semaphore::new(2),
            demucs_sem: Semaphore::new(1),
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
    pub fn spawn_bg<F>(&self, fut: F)
    where
        F: std::future::Future<Output = ()> + Send + 'static,
    {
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
        let saved = crate::config::save_demucs_model(name)?;
        *self.demucs_model.lock().unwrap() = saved.clone();
        let needs_install = match config::sherpa_model(&saved) {
            Some(model) => !installer::sherpa_ready_for(model),
            None => !self.deps.lock().unwrap().demucs,
        };
        if needs_install {
            let _ = installer::start(self.clone());
        }
        Ok(saved)
    }

    pub fn cloudflared_program(&self) -> String {
        installer::resolve_cloudflared(&self.config.cloudflared)
    }

    // ---------------------------------------------------------------------
    // Lyrics (LRCLIB): reload + manual selection for existing songs
    // ---------------------------------------------------------------------

    fn with_song_mut<R>(&self, song_id: &str, f: impl FnOnce(&mut Song) -> R) -> Option<R> {
        let mut inner = self.inner.lock().unwrap();
        if let Some(song) = inner.pending.iter_mut().find(|s| s.id == song_id) {
            return Some(f(song));
        }
        if let Some(song) = inner.current.as_mut().filter(|s| s.id == song_id) {
            return Some(f(song));
        }
        None
    }

    /// Title/artist/duration for an existing pending or currently playing song.
    pub fn song_lyrics_source(&self, song_id: &str) -> Option<(String, String, Option<f64>)> {
        let inner = self.inner.lock().unwrap();
        let song = inner
            .pending
            .iter()
            .find(|s| s.id == song_id)
            .or_else(|| inner.current.as_ref().filter(|s| s.id == song_id))?;
        Some((song.title.clone(), song.artist.clone(), song.duration_secs))
    }

    /// Replace the lyrics shown for a pending or currently playing song.
    pub fn set_song_lyrics(&self, song_id: &str, lyrics: Lyrics) -> Result<(), String> {
        if self
            .with_song_mut(song_id, |song| {
                song.lyrics = lyrics;
            })
            .is_none()
        {
            return Err("ไม่พบเพลงนี้ในคิวแล้ว".to_string());
        }
        self.notify.notify_one();
        Ok(())
    }

    /// Re-run automatic LRCLIB lookup and apply the best match.
    pub async fn reload_song_lyrics(self: &Arc<Self>, song_id: &str) -> Result<Lyrics, String> {
        let Some((title, artist, duration)) = self.song_lyrics_source(song_id) else {
            return Err("ไม่พบเพลงนี้ในคิวแล้ว".to_string());
        };
        let lyrics = lyrics::fetch_lyrics(&self.http, &title, &artist, duration).await;
        if lyrics.is_empty() {
            return Err("ไม่พบเนื้อเพลงจาก LRCLIB".to_string());
        }
        self.set_song_lyrics(song_id, lyrics.clone())?;
        Ok(lyrics)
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

    // ---------------------------------------------------------------------
    // Search + enqueue
    // ---------------------------------------------------------------------

    /// Search YouTube via innertube-rs, using a short-lived in-memory cache.
    pub async fn search(self: &Arc<Self>, raw_query: &str) -> Result<Vec<SearchResult>, String> {
        let q = raw_query.trim();
        if q.is_empty() {
            return Err("กรุณาพิมพ์ชื่อเพลงที่ต้องการค้นหา".to_string());
        }
        if media::is_youtube_url(q) {
            return Err("นี่เป็นลิงก์ YouTube — วางในช่องแล้วกด “เพิ่มจากลิงก์” ได้เลย".to_string());
        }
        let key = q.to_lowercase();
        if let Some(cached) = self.cached_search(&key) {
            return Ok(cached);
        }
        // Search uses the signed-in TV client when available (it accepts the
        // OAuth token); otherwise — or if the account request fails — the
        // anonymous InnerTube client.
        let mut results: Option<Vec<SearchResult>> = None;
        if self.youtube_is_logged_in() {
            if let Ok(acct) = self.youtube_account_client().await {
                if let Ok(found) =
                    crate::youtube::search(&acct, q, self.config.search_limit).await
                {
                    results = Some(found);
                }
            }
        }
        let results = match results {
            Some(found) => found,
            None => {
                let client = self
                    .youtube_client()
                    .await
                    .map_err(|e| self.decorate_youtube_error(e))?;
                crate::youtube::search(&client, q, self.config.search_limit)
                    .await
                    .map_err(|e| self.decorate_youtube_error(e))?
            }
        };
        let mut cache = self.search_cache.lock().unwrap();
        cache.insert(
            key,
            SearchCacheEntry {
                at: Instant::now(),
                results: results.clone(),
            },
        );
        if cache.len() > 200 {
            // Keep the cache bounded.
            let cutoff = Instant::now() - Duration::from_secs(600);
            cache.retain(|_, v| v.at > cutoff);
        }
        Ok(results)
    }

    fn cached_search(&self, key: &str) -> Option<Vec<SearchResult>> {
        let cache = self.search_cache.lock().unwrap();
        let entry = cache.get(key)?;
        if entry.at.elapsed() < Duration::from_secs(300) {
            Some(entry.results.clone())
        } else {
            None
        }
    }

    /// Build the YouTube search query used by the video modes ("<base> karaoke").
    pub fn karaoke_query(base: &str) -> String {
        let b = base.trim();
        if b.is_empty() {
            "karaoke".to_string()
        } else if b.to_ascii_lowercase().contains("karaoke") {
            b.to_string()
        } else {
            format!("{b} karaoke")
        }
    }

    /// For video modes, resolve the video that will actually be played by
    /// searching YouTube for the selected song's own title/artist with
    /// "karaoke" appended and taking the first result.
    pub async fn resolve_karaoke_meta(
        self: &Arc<Self>,
        meta: &SearchResult,
    ) -> Result<SearchResult, String> {
        let base = format!("{} {}", meta.title.trim(), meta.artist.trim());
        let q = Self::karaoke_query(&base);
        let results = self.search(&q).await?;
        results
            .into_iter()
            .next()
            .ok_or_else(|| "ไม่พบวิดีโอคาราโอเกะจากผลการค้นหา".to_string())
    }

    /// Resolve a pasted YouTube link into metadata.
    pub async fn resolve_link(self: &Arc<Self>, url: &str) -> Result<SearchResult, String> {
        if !media::is_youtube_url(url) {
            return Err("รองรับเฉพาะลิงก์ YouTube (youtube.com / youtu.be) เท่านั้น".to_string());
        }
        let client = self
            .youtube_client()
            .await
            .map_err(|e| self.decorate_youtube_error(e))?;
        match crate::youtube::resolve_url(&client, url).await {
            Ok(meta) => Ok(meta),
            Err(primary_err) => {
                if self.youtube_is_logged_in() && crate::youtube::is_login_error(&primary_err) {
                    // TVHTML5 player responses omit title/author, so look the
                    // video up through the signed-in TV search instead.
                    if let Some(video_id) = crate::youtube::video_id_from_url(url) {
                        if let Ok(acct) = self.youtube_account_client().await {
                            if let Ok(mut found) =
                                crate::youtube::search(&acct, &video_id, 5).await
                            {
                                if let Some(pos) =
                                    found.iter().position(|r| r.video_id == video_id)
                                {
                                    return Ok(found.remove(pos));
                                }
                            }
                        }
                    }
                }
                Err(self.decorate_youtube_error(primary_err))
            }
        }
    }

    /// When not logged in, login-related YouTube failures point the user to
    /// the TV login in Settings.
    pub(crate) fn decorate_youtube_error(&self, message: String) -> String {
        let logged_in = self.youtube_is_logged_in();
        if !logged_in && crate::youtube::is_login_error(&message) {
            format!(
                "{message} · ต้องล็อกอิน YouTube: เปิด ตั้งค่า → ล็อกอิน YouTube (แบบ Smart TV)"
            )
        } else if !logged_in && crate::youtube::is_download_blocked_error(&message) {
            format!(
                "{message} · อาจต้องล็อกอิน YouTube: เปิด ตั้งค่า → ล็อกอิน YouTube (แบบ Smart TV)"
            )
        } else if logged_in && crate::youtube::is_download_blocked_error(&message) {
            format!(
                "{message} · ถ้ายังใช้ไม่ได้ ให้ล็อกอิน YouTube ใหม่ที่ ตั้งค่า → ล็อกอิน YouTube (แบบ Smart TV)"
            )
        } else {
            message
        }
    }

    /// Download best audio for a YouTube URL into `workdir` (returns `input.wav`).
    /// The anonymous InnerTube client is used first (it works for public videos);
    /// when YouTube rejects the video as login-required, the signed-in TV client
    /// is tried as a fallback.
    pub(crate) async fn youtube_download_audio(
        self: &Arc<Self>,
        song_id: &str,
        url: &str,
        workdir: &std::path::Path,
        cancel: &CancellationToken,
    ) -> Result<PathBuf, String> {
        let on_stage = |stage: crate::youtube::DownloadStage| match stage {
            crate::youtube::DownloadStage::Downloading(p) => {
                let pct = p.total_bytes.and_then(|t| {
                    if t == 0 {
                        Some(100u8)
                    } else {
                        Some((p.bytes.saturating_mul(100) / t).min(100) as u8)
                    }
                });
                update_song(self, song_id, |s| s.progress_pct = pct);
                let total = p
                    .total_bytes
                    .map(fmt_size)
                    .unwrap_or_else(|| "?".to_string());
                song_log(
                    song_id,
                    format!(
                        "↓ ดาวน์โหลด {} ({}/{}) · {}/s",
                        pct.map(|v| format!("{v}%")).unwrap_or_else(|| "?".into()),
                        fmt_size(p.bytes),
                        total,
                        fmt_size(p.bytes_per_sec as u64)
                    ),
                );
            }
            crate::youtube::DownloadStage::ConvertingWav => {
                update_song(self, song_id, |s| s.progress_pct = None);
                song_log(song_id, "↻ แปลงเสียงเป็น WAV (ffmpeg)…");
            }
            crate::youtube::DownloadStage::Converted => {
                song_log(song_id, "✓ แปลงเสียงเป็น WAV เสร็จ");
            }
        };
        let client = self
            .youtube_client()
            .await
            .map_err(|e| self.decorate_youtube_error(e))?;
        song_log(song_id, format!("ดึงข้อมูลวิดีโอและลิงก์ stream: {url}"));
        match crate::youtube::download_audio(
            &self.config,
            &client,
            url,
            workdir,
            cancel,
            Some(&on_stage),
        )
        .await
        {
            Ok(path) => Ok(path),
            Err(primary_err) => {
                if self.youtube_is_logged_in()
                    && !cancel.is_cancelled()
                    && (crate::youtube::is_login_error(&primary_err)
                        || crate::youtube::is_download_blocked_error(&primary_err))
                {
                    song_log(
                        song_id,
                        format!(
                            "ดาวน์โหลดแบบไม่ล็อกอินไม่สำเร็จ ({primary_err}) — ลองใหม่ด้วยบัญชี YouTube ที่ล็อกอินไว้"
                        ),
                    );
                    let _ = std::fs::remove_dir_all(workdir);
                    let _ = std::fs::create_dir_all(workdir);
                    update_song(self, song_id, |s| s.progress_pct = None);
                    if let Ok(acct) = self.youtube_account_client().await {
                        match crate::youtube::download_audio(
                            &self.config,
                            &acct,
                            url,
                            workdir,
                            cancel,
                            Some(&on_stage),
                        )
                        .await
                        {
                            Ok(path) => return Ok(path),
                            Err(e) => {
                                song_log(song_id, format!("ดาวน์โหลดด้วยบัญชีที่ล็อกอินล้มเหลว: {e}"));
                                return Err(self.decorate_youtube_error(e));
                            }
                        }
                    }
                    let _ = std::fs::remove_dir_all(workdir);
                    let _ = std::fs::create_dir_all(workdir);
                }
                Err(self.decorate_youtube_error(primary_err))
            }
        }
    }

    /// Validate user + metadata, enforce per-user limit & duplicates, and schedule preparation.
    pub fn enqueue(
        self: &Arc<Self>,
        client_id: &str,
        raw_name: &str,
        meta: SearchResult,
        mode: PlayMode,
    ) -> Result<Song, String> {
        self.enqueue_with_limit(client_id, raw_name, meta, mode, true)
    }

    /// Add a song directly from the desktop app. The host machine is not bound by
    /// the per-person queue limit (other fairness rules still apply).
    pub fn enqueue_desktop(
        self: &Arc<Self>,
        meta: SearchResult,
        mode: PlayMode,
    ) -> Result<Song, String> {
        self.enqueue_with_limit(DESKTOP_CLIENT_ID, DESKTOP_OWNER_NAME, meta, mode, false)
    }

    fn enqueue_with_limit(
        self: &Arc<Self>,
        client_id: &str,
        raw_name: &str,
        meta: SearchResult,
        mode: PlayMode,
        enforce_limit: bool,
    ) -> Result<Song, String> {
        let client_id = client_id.trim();
        if client_id.is_empty() || client_id.len() > 128 {
            return Err("ไม่พบรหัสอุปกรณ์ผู้ใช้ กรุณารีเฟรชหน้าเว็บ".to_string());
        }
        let name: String = raw_name
            .trim()
            .chars()
            .filter(|c| !c.is_control())
            .take(20)
            .collect();
        let name = name.trim().to_string();
        if name.is_empty() {
            return Err("กรุณาตั้งชื่อเล่นก่อนเพิ่มเพลง".to_string());
        }
        let video_id = meta.video_id.trim().to_string();
        if video_id.len() < 5
            || video_id.len() > 32
            || !video_id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err("รหัสวิดีโอ YouTube ไม่ถูกต้อง".to_string());
        }
        if let Some(d) = meta.duration_secs {
            if d.is_finite() && d > MAX_SONG_DURATION_SECS + 1.0 {
                return Err(format!(
                    "เพลงนี้ยาวเกินไป ({:.1} นาที) — รองรับสูงสุด {} นาที",
                    d / 60.0,
                    (MAX_SONG_DURATION_SECS / 60.0) as u32
                ));
            }
        }
        let title: String = {
            let t = meta.title.trim();
            if t.is_empty() { "ไม่ทราบชื่อเพลง".to_string() } else { t.chars().take(180).collect() }
        };
        let artist: String = {
            let a = meta.artist.trim();
            if a.is_empty() { "YouTube".to_string() } else { a.chars().take(100).collect() }
        };
        let duration_secs = meta
            .duration_secs
            .filter(|d| d.is_finite() && *d > 0.0);

        let id = uuid::Uuid::new_v4().to_string();
        let workdir = self.config.cache_root.join(&id);
        let url = format!("https://www.youtube.com/watch?v={video_id}");
        let token = CancellationToken::new();

        let cleanup_old_failed: Vec<PathBuf>;
        let song = {
            let mut inner = self.inner.lock().unwrap();
            // Allow the owner to retry a failed song with the same video by dropping their failed entry.
            let mut removed_paths = Vec::new();
            inner.pending.retain(|s| {
                if s.owner_id == client_id && s.video_id == video_id && s.status.is_failed() {
                    removed_paths.push(s.workdir.clone());
                    false
                } else {
                    true
                }
            });
            cleanup_old_failed = removed_paths;

            let owner_pending = inner
                .pending
                .iter()
                .filter(|s| s.owner_id == client_id && !s.status.is_failed())
                .count();
            if enforce_limit && owner_pending >= self.config.queue_limit {
                return Err(format!(
                    "คุณเพิ่มเพลงครบ {} เพลงแล้ว — รอเพลงในคิวเล่นก่อนนะ",
                    self.config.queue_limit
                ));
            }
            if inner
                .pending
                .iter()
                .any(|s| s.video_id == video_id && !s.status.is_failed())
                || inner
                    .current
                    .as_ref()
                    .is_some_and(|c| c.video_id == video_id)
            {
                return Err("เพลงนี้อยู่ในคิวแล้ว รอฟังก่อนนะ".to_string());
            }

            inner.add_seq += 1;
            let added_seq = inner.add_seq;
            let song = Song {
                id: id.clone(),
                video_id,
                url,
                title,
                artist,
                duration_secs,
                owner_id: client_id.to_string(),
                owner_name: name,
                added_seq,
                mode,
                status: SongStatus::Queued,
                workdir,
                instrumental_path: None,
                vocal_path: None,
                lyrics: Lyrics::default(),
                progress_pct: None,
                prep_started: None,
            };
            inner.pending.push(song.clone());
            inner.jobs.insert(id.clone(), token.clone());
            song
        };
        for p in cleanup_old_failed {
            let _ = std::fs::remove_dir_all(p);
        }

        tokio::spawn(prepare_song(self.clone(), song.id.clone(), token));
        self.notify.notify_one();
        Ok(song)
    }

    /// Remove a pending/failed song. Only the owner may remove it unless `admin`.
    pub fn remove_song(&self, requester_id: &str, song_id: &str, admin: bool) -> Result<(), String> {
        let (removed, token) = {
            let mut inner = self.inner.lock().unwrap();
            let pos = inner
                .pending
                .iter()
                .position(|s| s.id == song_id)
                .ok_or_else(|| "ไม่พบเพลงนี้ในคิว (อาจกำลังเล่นหรือถูกลบไปแล้ว)".to_string())?;
            if !admin && inner.pending[pos].owner_id != requester_id {
                return Err("ลบได้เฉพาะเพลงของคุณเอง".to_string());
            }
            let song = inner.pending.remove(pos);
            let token = inner.jobs.remove(&song.id);
            (song, token)
        };
        if let Some(t) = token {
            t.cancel();
        }
        let _ = std::fs::remove_dir_all(&removed.workdir);
        self.notify.notify_one();
        Ok(())
    }

    // ---------------------------------------------------------------------
    // Director: playback scheduling and ephemeral file cleanup
    // ---------------------------------------------------------------------

    /// Called when the current song ended naturally or was skipped.
    pub fn finish_current(&self) {
        let current = {
            let mut inner = self.inner.lock().unwrap();
            let current = inner.current.take();
            if current.is_some() {
                self.engine.stop();
                self.video.stop();
            }
            current
        };
        if let Some(song) = current {
            let _ = std::fs::remove_dir_all(&song.workdir);
            self.notify.notify_one();
        }
    }

    fn load_failed(&self, song: Song, message: String) {
        let workdir = song.workdir.clone();
        {
            let mut inner = self.inner.lock().unwrap();
            if inner.current.as_ref().is_some_and(|c| c.id == song.id) {
                inner.current = None;
            }
            self.engine.stop();
            self.video.stop();
            let mut failed = song;
            failed.status = SongStatus::Failed(message);
            failed.instrumental_path = None;
            failed.vocal_path = None;
            inner.pending.push(failed);
        }
        let _ = std::fs::remove_dir_all(workdir);
        self.notify.notify_one();
    }

    async fn resolve_video_streams_for_song(
        self: &Arc<Self>,
        video_id: &str,
        skip_urls: &[String],
    ) -> Result<crate::youtube::VideoStreams, String> {
        let client = self
            .youtube_client()
            .await
            .map_err(|e| self.decorate_youtube_error(e))?;
        match crate::youtube::resolve_video_streams_skipping(&client, video_id, skip_urls).await {
            Ok(streams) => Ok(streams),
            Err(primary) => {
                if self.youtube_is_logged_in() && crate::youtube::is_login_error(&primary) {
                    if let Ok(acct) = self.youtube_account_client().await {
                        if let Ok(streams) = crate::youtube::resolve_video_streams_skipping(
                            &acct, video_id, skip_urls,
                        )
                        .await
                        {
                            return Ok(streams);
                        }
                    }
                }
                Err(self.decorate_youtube_error(primary))
            }
        }
    }

    /// Decode the remote audio stream directly to stereo PCM in memory (no file
    /// is written to disk). Used by the video mode that keeps original vocals.
    async fn decode_stream_audio(
        &self,
        url: &str,
        user_agent: &str,
    ) -> Result<Vec<[f32; 2]>, String> {
        let rate = self.engine.output_rate().max(8000);
        let args: Vec<String> = vec![
            "-hide_banner".into(),
            "-loglevel".into(),
            "error".into(),
            "-user_agent".into(),
            user_agent.to_string(),
            "-i".into(),
            url.to_string(),
            "-vn".into(),
            "-f".into(),
            "f32le".into(),
            "-ac".into(),
            "2".into(),
            "-ar".into(),
            rate.to_string(),
            "pipe:1".into(),
        ];
        let cancel = CancellationToken::new();
        let out = crate::media::run_command(
            &self.config.ffmpeg,
            &args,
            Duration::from_secs(1800),
            &cancel,
        )
        .await
        .map_err(|e| e.message("ffmpeg (สตรีมเสียงวิดีโอ)"))?;
        let pcm = crate::audio::parse_pcm_f32le_stereo(&out.stdout);
        if pcm.is_empty() {
            return Err("ไม่ได้รับข้อมูลเสียงจากวิดีโอ".to_string());
        }
        Ok(pcm)
    }

    /// One scheduler pass: finish current if ended; start the next ready song in
    /// round-robin fairness order when idle.
    pub async fn director_tick(self: &Arc<Self>) {
        let snap = self.engine.snapshot();
        if snap.ended {
            let has_current = self.inner.lock().unwrap().current.is_some();
            if has_current {
                self.finish_current();
            }
        }

        let next = {
            let mut inner = self.inner.lock().unwrap();
            if inner.current.is_some() {
                return;
            }
            let Some(idx) = pick_candidate(&inner) else {
                return;
            };
            let song = inner.pending.remove(idx);
            inner.current = Some(song.clone());
            song
        };

        // Video modes need fresh direct stream URLs (they expire over time) and
        // may hit client-specific range gates/403s; retry with another client.
        let mut video_streams: Option<crate::youtube::VideoStreams> = None;
        let mut video_audio_pcm: Option<Vec<[f32; 2]>> = None;
        if next.mode.is_video() {
            let mut skip_urls: Vec<String> = Vec::new();
            let mut last_err = String::new();
            for attempt in 0..3 {
                let streams = match self
                    .resolve_video_streams_for_song(&next.video_id, &skip_urls)
                    .await
                {
                    Ok(streams) => streams,
                    Err(e) => {
                        self.load_failed(next, format!("ดึงลิงก์สตรีมวิดีโอไม่สำเร็จ: {e}"));
                        return;
                    }
                };
                match self
                    .decode_stream_audio(&streams.audio_url, &streams.user_agent)
                    .await
                {
                    Ok(pcm) => {
                        video_streams = Some(streams);
                        video_audio_pcm = Some(pcm);
                        break;
                    }
                    Err(e) => {
                        eprintln!(
                            "[youtube] ถอดเสียงจากสตรีมวิดีโอไม่สำเร็จ (attempt {attempt}): {e}"
                        );
                        last_err = e;
                        skip_urls.push(streams.audio_url.clone());
                        skip_urls.push(streams.video_url.clone());
                        if attempt < 2 {
                            tokio::time::sleep(Duration::from_millis(800)).await;
                        }
                    }
                }
            }
            if video_streams.is_none() {
                self.load_failed(
                    next,
                    format!("โหลดเสียงจากสตรีมวิดีโอไม่สำเร็จ: {last_err}"),
                );
                return;
            }
        }

        let load_result: Result<f64, String> = if next.mode == PlayMode::Video {
            let pcm = video_audio_pcm.take().unwrap();
            let engine = self.engine.clone();
            match tokio::task::spawn_blocking(move || engine.load_pcm(pcm, Vec::new(), 1.0)).await {
                Ok(result) => result,
                Err(join_err) => {
                    Err(format!("งานโหลดเสียงหยุดผิดปกติ: {join_err}"))
                }
            }
        } else {
            let (Some(instrumental), Some(vocals)) = (
                next.instrumental_path.clone(),
                next.vocal_path.clone(),
            ) else {
                self.load_failed(next, "ไม่พบไฟล์เสียงที่แยกไว้".to_string());
                return;
            };

            let engine = self.engine.clone();
            match tokio::task::spawn_blocking(move || {
                engine.load_wavs(&instrumental, &vocals)
            })
            .await
            {
                Ok(result) => result,
                Err(join_err) => Err(format!("งานโหลดเสียงหยุดผิดปกติ: {join_err}")),
            }
        };

        match load_result {
            Ok(_duration) => {
                if let Some(streams) = video_streams {
                    self.video.start(
                        self.config.ffmpeg.clone(),
                        streams.video_url,
                        streams.user_agent.clone(),
                        self.engine.clone(),
                    );
                } else {
                    self.video.stop();
                }
                {
                    let mut inner = self.inner.lock().unwrap();
                    inner.play_seq += 1;
                    let seq = inner.play_seq;
                    inner
                        .last_played
                        .insert(next.owner_id.clone(), seq);
                }
                eprintln!(
                    "[play] ▶ เริ่มเล่น \"{}\" — {} (เพิ่มโดย {} · โหมด {})",
                    next.title,
                    next.artist,
                    next.owner_name,
                    next.mode.short_label()
                );
                self.engine.play();
                self.notify.notify_one();
            }
            Err(e) => {
                let msg = if next.mode == PlayMode::Video {
                    format!("โหลดเสียงจากสตรีมวิดีโอไม่สำเร็จ: {e}")
                } else {
                    format!("โหลดไฟล์เสียงไม่สำเร็จ: {e}")
                };
                self.load_failed(next, msg);
            }
        }
    }

    // ---------------------------------------------------------------------
    // DTOs for the web remote and desktop GUI
    // ---------------------------------------------------------------------

    pub fn state_dto(&self, client_id: &str) -> StateDto {
        let (current, queue, owner_pending, my_failed) = {
            let inner = self.inner.lock().unwrap();
            let ordered: Vec<Song> = rr_order(&inner).into_iter().cloned().collect();
            let owner_pending = inner
                .pending
                .iter()
                .filter(|s| s.owner_id == client_id && !s.status.is_failed())
                .count();
            let my_failed = inner
                .pending
                .iter()
                .filter(|s| {
                    s.owner_id == client_id && s.status.is_failed() && !client_id.is_empty()
                })
                .map(|s| FailedItemDto {
                    id: s.id.clone(),
                    title: s.title.clone(),
                    artist: s.artist.clone(),
                    error: s.status.error().unwrap_or("เพิ่มเพลงไม่สำเร็จ").to_string(),
                })
                .collect();
            (inner.current.clone(), ordered, owner_pending, my_failed)
        };
        let snap = self.engine.snapshot();
        let now_playing = current.map(|c| NowPlayingDto {
            id: c.id.clone(),
            title: c.title.clone(),
            artist: c.artist.clone(),
            owner_name: c.owner_name.clone(),
            is_mine: !client_id.is_empty() && c.owner_id == client_id,
            mode: c.mode.key().to_string(),
            duration_secs: snap.duration_secs.max(0.0),
            paused: snap.paused || !snap.has_track,
        });
        let queue = queue
            .into_iter()
            .map(|s| {
                let (progress_pct, elapsed_secs) = progress_view(&s);
                QueueItemDto {
                    id: s.id.clone(),
                    title: s.title.clone(),
                    artist: s.artist.clone(),
                    owner_name: s.owner_name.clone(),
                    is_mine: !client_id.is_empty() && s.owner_id == client_id,
                    mode: s.mode.key().to_string(),
                    status: s.status.key().to_string(),
                    duration_secs: s.duration_secs,
                    progress_pct,
                    elapsed_secs,
                }
            })
            .collect();
        let deps = self.deps.lock().unwrap().clone();
        let install = self.install.lock().unwrap().to_dto();
        let tunnel = self.tunnel.lock().unwrap().clone();
        StateDto {
            now_playing,
            queue,
            my_failed,
            me: MeDto {
                pending_count: owner_pending,
                limit: self.config.queue_limit,
            },
            server: ServerDto {
                tunnel_url: tunnel.url,
                tunnel_status: tunnel.status,
                tunnel_error: tunnel.error,
                local_url: self.local_url.clone(),
                queue_limit: self.config.queue_limit,
                separation_model: self.demucs_model(),
                deps: DepsDto {
                    checked: deps.checked,
                    ffmpeg: deps.ffmpeg,
                    demucs: deps.demucs,
                    sherpa: deps.sherpa,
                    cloudflared: deps.cloudflared,
                },
                install,
            },
        }
    }
}

#[derive(Clone, Debug)]
pub struct GuiQueueItem {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub owner_name: String,
    pub mode: PlayMode,
    pub status: SongStatus,
    pub duration_secs: Option<f64>,
    pub progress_pct: Option<u8>,
    pub elapsed_secs: Option<u64>,
}

fn gui_item(s: &Song) -> GuiQueueItem {
    let (progress_pct, elapsed_secs) = progress_view(s);
    GuiQueueItem {
        id: s.id.clone(),
        title: s.title.clone(),
        artist: s.artist.clone(),
        owner_name: s.owner_name.clone(),
        mode: s.mode,
        status: s.status.clone(),
        duration_secs: s.duration_secs,
        progress_pct,
        elapsed_secs,
    }
}

/// Snapshot for the desktop egui app (queue in round-robin display order + failed entries).
pub fn gui_queue_snapshot(shared: &Shared) -> (Vec<GuiQueueItem>, Vec<GuiQueueItem>, Option<Song>) {
    let inner = shared.inner.lock().unwrap();
    let queue = rr_order(&inner).into_iter().map(gui_item).collect();
    let failed = inner
        .pending
        .iter()
        .filter(|s| s.status.is_failed())
        .map(gui_item)
        .collect();
    (queue, failed, inner.current.clone())
}

/// Non-failed pending songs in fair round-robin order (owners take turns; FIFO within owner).
pub fn rr_order(inner: &Inner) -> Vec<&Song> {
    let mut remaining: Vec<&Song> = inner
        .pending
        .iter()
        .filter(|s| !s.status.is_failed())
        .collect();
    let mut last = inner.last_played.clone();
    let mut seq = inner.play_seq;
    let mut out = Vec::with_capacity(remaining.len());
    while !remaining.is_empty() {
        let mut best_idx = 0usize;
        let mut best_key = (u64::MAX, u64::MAX);
        for (i, s) in remaining.iter().enumerate() {
            let key = (*last.get(&s.owner_id).unwrap_or(&0), s.added_seq);
            if key < best_key {
                best_key = key;
                best_idx = i;
            }
        }
        let song = remaining.remove(best_idx);
        seq += 1;
        last.insert(song.owner_id.clone(), seq);
        out.push(song);
    }
    out
}

fn pick_candidate(inner: &Inner) -> Option<usize> {
    inner
        .pending
        .iter()
        .enumerate()
        .filter(|(_, s)| s.status.is_ready())
        .min_by_key(|(_, s)| (*inner.last_played.get(&s.owner_id).unwrap_or(&0), s.added_seq))
        .map(|(i, _)| i)
}

// ---------------------------------------------------------------------
// Background pipeline (innertube-rs -> Demucs -> lyrics)
// ---------------------------------------------------------------------

struct SongInfo {
    url: String,
    workdir: PathBuf,
    title: String,
    artist: String,
    owner_name: String,
    duration_secs: Option<f64>,
    mode: PlayMode,
}

struct Prepared {
    instrumental: PathBuf,
    vocals: PathBuf,
    lyrics: Lyrics,
    duration_secs: Option<f64>,
}

fn song_info(shared: &Shared, song_id: &str) -> Option<SongInfo> {
    let inner = shared.inner.lock().unwrap();
    inner.pending.iter().find(|s| s.id == song_id).map(|s| SongInfo {
        url: s.url.clone(),
        workdir: s.workdir.clone(),
        title: s.title.clone(),
        artist: s.artist.clone(),
        owner_name: s.owner_name.clone(),
        duration_secs: s.duration_secs,
        mode: s.mode,
    })
}

fn short_id(id: &str) -> String {
    id.chars().take(8).collect()
}

fn fmt_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    let b = bytes as f64;
    if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

fn fmt_dur(d: Duration) -> String {
    let s = d.as_secs_f64();
    if s >= 60.0 {
        format!("{}m {:04.1}s", (s / 60.0) as u64, s % 60.0)
    } else {
        format!("{s:.1}s")
    }
}

/// Terminal log line for a song's preparation pipeline.
fn song_log(song_id: &str, msg: impl AsRef<str>) {
    eprintln!("[song] [{}] {}", short_id(song_id), msg.as_ref());
}

/// Progress + elapsed time shown while a song is being prepared.
fn progress_view(song: &Song) -> (Option<u8>, Option<u64>) {
    let active = matches!(
        song.status,
        SongStatus::Downloading | SongStatus::Separating | SongStatus::FetchingLyrics
    );
    if active {
        (
            song.progress_pct,
            song.prep_started.map(|t| t.elapsed().as_secs()),
        )
    } else {
        (None, None)
    }
}

fn update_song(shared: &Shared, song_id: &str, f: impl FnOnce(&mut Song)) {
    let mut inner = shared.inner.lock().unwrap();
    if let Some(song) = inner.pending.iter_mut().find(|s| s.id == song_id) {
        f(song);
    }
}

async fn prepare_song(shared: Arc<Shared>, song_id: String, cancel: CancellationToken) {
    let Some(info) = song_info(&shared, &song_id) else {
        return;
    };
    let started = Instant::now();
    update_song(&shared, &song_id, |s| {
        s.prep_started = Some(started);
        s.progress_pct = None;
    });
    song_log(
        &song_id,
        format!(
            "เริ่มเตรียมเพลง \"{}\" — {} (เพิ่มโดย {}) [{} · โหมด {}]",
            info.title,
            info.artist,
            info.owner_name,
            info.url,
            info.mode.short_label()
        ),
    );
    if info.mode == PlayMode::Video {
        // Video mode without vocal removal streams directly from YouTube:
        // nothing to download or separate before it can play.
        update_song(&shared, &song_id, |s| {
            s.status = SongStatus::Ready;
            s.progress_pct = None;
            s.prep_started = None;
        });
        let mut inner = shared.inner.lock().unwrap();
        inner.jobs.remove(&song_id);
        drop(inner);
        song_log(
            &song_id,
            "โหมดวิดีโอ (ไม่ตัดเสียง): ไม่ต้องดาวน์โหลด/แยกเสียง — พร้อมเล่นทันที",
        );
        shared.notify.notify_one();
        return;
    }
    let cfg = shared.config.clone();
    let result = run_pipeline(&shared, &cfg, &song_id, &info, &cancel).await;

    let cancelled = cancel.is_cancelled() || shared.shutdown.is_cancelled();
    if cancelled || result.as_ref().is_err_and(|e| e == CANCELLED_MSG) {
        song_log(
            &song_id,
            format!(
                "ยกเลิกการเตรียม \"{}\" (ใช้เวลา {})",
                info.title,
                fmt_dur(started.elapsed())
            ),
        );
        let _ = std::fs::remove_dir_all(&info.workdir);
        let mut inner = shared.inner.lock().unwrap();
        inner.jobs.remove(&song_id);
        return;
    }

    match result {
        Ok(prep) => {
            let synced_lines = prep.lyrics.synced.len();
            let has_plain = prep.lyrics.plain.is_some();
            let duration_secs = prep.duration_secs;
            let mut inner = shared.inner.lock().unwrap();
            inner.jobs.remove(&song_id);
            let mut ready = false;
            if let Some(song) = inner.pending.iter_mut().find(|s| s.id == song_id) {
                song.instrumental_path = Some(prep.instrumental);
                song.vocal_path = Some(prep.vocals);
                song.lyrics = prep.lyrics;
                if prep.duration_secs.is_some() {
                    song.duration_secs = prep.duration_secs;
                }
                song.progress_pct = None;
                song.status = SongStatus::Ready;
                ready = true;
            }
            drop(inner);
            if ready {
                song_log(
                    &song_id,
                    format!(
                        "✓ พร้อมเล่น \"{}\" (ใช้เวลารวม {} · เนื้อเพลง synced={} lines, plain={} · ความยาว {})",
                        info.title,
                        fmt_dur(started.elapsed()),
                        synced_lines,
                        has_plain,
                        duration_secs
                            .map(|d| format!("{d:.1}s"))
                            .unwrap_or_else(|| "ไม่ทราบ".to_string())
                    ),
                );
                shared.notify.notify_one();
            } else {
                let _ = std::fs::remove_dir_all(&info.workdir);
            }
        }
        Err(message) => {
            song_log(
                &song_id,
                format!(
                    "✗ เตรียมเพลงล้มเหลว \"{}\" หลัง {}: {message}",
                    info.title,
                    fmt_dur(started.elapsed())
                ),
            );
            let _ = std::fs::remove_dir_all(&info.workdir);
            let mut inner = shared.inner.lock().unwrap();
            inner.jobs.remove(&song_id);
            if let Some(song) = inner.pending.iter_mut().find(|s| s.id == song_id) {
                song.status = SongStatus::Failed(message);
                song.instrumental_path = None;
                song.vocal_path = None;
                song.progress_pct = None;
            }
            drop(inner);
            shared.notify.notify_one();
        }
    }
}

async fn run_pipeline(
    shared: &Arc<Shared>,
    cfg: &Config,
    song_id: &str,
    info: &SongInfo,
    cancel: &CancellationToken,
) -> Result<Prepared, String> {
    if let Err(e) = std::fs::create_dir_all(&info.workdir) {
        return Err(format!("สร้างโฟลเดอร์ชั่วคราวไม่สำเร็จ: {e}"));
    }
    song_log(
        song_id,
        format!("โฟลเดอร์ชั่วคราว: {}", info.workdir.display()),
    );

    // 1) Download with innertube-rs (YouTube InnerTube).
    update_song(shared, song_id, |s| {
        s.status = SongStatus::Downloading;
        s.progress_pct = None;
    });
    song_log(song_id, "ขั้นที่ 1/3 ดาวน์โหลดเสียงจาก YouTube…");
    let download_started = Instant::now();
    let wav = {
        let permit = tokio::select! {
            _ = cancel.cancelled() => return Err(CANCELLED_MSG.to_string()),
            p = shared.download_sem.acquire() => p.map_err(|_| "ระบบดาวน์โหลดหยุดทำงาน".to_string())?,
        };
        let res = shared
            .youtube_download_audio(song_id, &info.url, &info.workdir, cancel)
            .await;
        drop(permit);
        res?
    };
    song_log(
        song_id,
        format!(
            "✓ ดาวน์โหลด + แปลง WAV เสร็จ ({})",
            fmt_dur(download_started.elapsed())
        ),
    );
    if cancel.is_cancelled() {
        return Err(CANCELLED_MSG.to_string());
    }

    // 2) Separate vocals / instrumental with the selected model (Demucs or Sherpa-ONNX).
    // Read the model at separation time so a GUI change applies to queued songs
    // that have not begun separating yet (a song already separating keeps its model).
    let selected_model = shared.demucs_model();
    update_song(shared, song_id, |s| {
        s.status = SongStatus::Separating;
        s.progress_pct = None;
    });
    let demucs_started = Instant::now();
    let (instrumental, vocals) = {
        let permit = tokio::select! {
            _ = cancel.cancelled() => return Err(CANCELLED_MSG.to_string()),
            p = shared.demucs_sem.acquire() => p.map_err(|_| "ระบบแยกเสียงหยุดทำงาน".to_string())?,
        };
        let res = if let Some(model) = config::sherpa_model(&selected_model) {
            song_log(
                song_id,
                format!(
                    "ขั้นที่ 2/3 แยกเสียงร้องด้วย Sherpa-ONNX (โมเดล: {})…",
                    model.label()
                ),
            );
            installer::ensure_sherpa_ready(shared, model, cancel).await?;
            let program = installer::managed_sherpa_program();
            media::separate_vocals_sherpa(
                model,
                &program.to_string_lossy(),
                &wav,
                &info.workdir,
                cancel,
            )
            .await
            .map_err(|e| e.message("Sherpa-ONNX"))
        } else {
            let mut demucs_cfg = cfg.clone();
            demucs_cfg.demucs_model = selected_model.clone();
            song_log(
                song_id,
                format!("ขั้นที่ 2/3 แยกเสียงร้องด้วย Demucs (โมเดล: {selected_model})…"),
            );
            if installer::model_needs_diffq(&selected_model) {
                installer::ensure_demucs_diffq(cancel).await?;
            }
            media::separate_vocals(&demucs_cfg, &shared.demucs_program(), &wav, &info.workdir, cancel)
                .await
                .map_err(|e| e.message("Demucs"))
        };
        drop(permit);
        res?
    };
    song_log(
        song_id,
        format!(
            "✓ แยกเสียงร้องเสร็จ ({}) → ดนตรี: {} · ร้อง: {}",
            fmt_dur(demucs_started.elapsed()),
            instrumental.display(),
            vocals.display()
        ),
    );
    if cancel.is_cancelled() {
        return Err(CANCELLED_MSG.to_string());
    }

    // 3) Synced lyrics from LRCLIB (non-fatal). Video modes never show lyrics.
    let lyrics = if info.mode == PlayMode::VideoKaraoke {
        song_log(song_id, "โหมดวิดีโอ (ตัดเสียงร้อง): ข้ามการโหลดเนื้อเพลง");
        Lyrics::default()
    } else {
        update_song(shared, song_id, |s| {
            s.status = SongStatus::FetchingLyrics;
            s.progress_pct = None;
        });
        song_log(song_id, "ขั้นที่ 3/3 โหลดเนื้อเพลง (LRCLIB)…");
        let lyrics_started = Instant::now();
        let duration_secs = media::wav_duration_secs(&instrumental).or(info.duration_secs);
        let lyrics =
            lyrics::fetch_lyrics(&shared.http, &info.title, &info.artist, duration_secs).await;
        song_log(
            song_id,
            format!(
                "✓ เนื้อเพลง synced={} lines, plain={} ({})",
                lyrics.synced.len(),
                lyrics.plain.is_some(),
                fmt_dur(lyrics_started.elapsed())
            ),
        );
        if cancel.is_cancelled() {
            return Err(CANCELLED_MSG.to_string());
        }
        lyrics
    };
    let duration_secs = media::wav_duration_secs(&instrumental).or(info.duration_secs);

    Ok(Prepared {
        instrumental,
        vocals,
        lyrics,
        duration_secs,
    })
}

pub async fn refresh_dependencies(shared: &Arc<Shared>) {
    let deps = media::check_dependencies(
        &shared.config,
        &shared.demucs_program(),
        &shared.cloudflared_program(),
    )
    .await;
    if shared.shutdown.is_cancelled() {
        return;
    }
    *shared.deps.lock().unwrap() = deps;
    shared.tools_changed.notify_one();
}

pub async fn dependency_check_task(shared: Arc<Shared>) {
    let deps = media::check_dependencies(
        &shared.config,
        &shared.demucs_program(),
        &shared.cloudflared_program(),
    )
    .await;
    if shared.shutdown.is_cancelled() {
        return;
    }
    *shared.deps.lock().unwrap() = deps.clone();
    if shared.config.no_tunnel {
        shared.tunnel.lock().unwrap().status =
            "ปิด Cloudflare Tunnel — ใช้ผ่าน Wi-Fi/localhost".to_string();
    } else if !deps.cloudflared {
        let mut t = shared.tunnel.lock().unwrap();
        t.status = "ไม่พบ cloudflared — ใช้ LAN/localhost แทน".to_string();
        t.error = Some("ไม่พบโปรแกรม cloudflared ใน PATH (ติดตั้งจาก cloudflare.com/docs/cloudflared หรือกำหนด RUSTOKE_CLOUDFLARED)".to_string());
    }

    // Auto-install what the selected model needs (Demucs or Sherpa-ONNX runtime + model),
    // plus cloudflared only when the tunnel is enabled.
    let selected_model = shared.demucs_model();
    let need_model = match config::sherpa_model(&selected_model) {
        Some(model) => !installer::sherpa_ready_for(model),
        None => !deps.demucs,
    };
    let need_cloudflared = !deps.cloudflared && !shared.config.no_tunnel;
    if need_model || need_cloudflared {
        if let Err(e) = installer::start(shared.clone()) {
            eprintln!("[install] เริ่มติดตั้งอัตโนมัติไม่ได้: {e}");
        }
    }
}

pub async fn director_loop(shared: Arc<Shared>, mut rx: mpsc::UnboundedReceiver<Cmd>) {
    loop {
        if shared.shutdown.is_cancelled() {
            break;
        }
        tokio::select! {
            _ = shared.shutdown.cancelled() => break,
            cmd = rx.recv() => {
                match cmd {
                    Some(Cmd::Skip) => shared.finish_current(),
                    None => {}
                }
            }
            _ = shared.notify.notified() => {}
            _ = tokio::time::sleep(Duration::from_millis(120)) => {}
        }
        shared.director_tick().await;
    }
    shared.finish_current();
}

fn detect_local_ip() -> Option<String> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    match socket.local_addr().ok()?.ip() {
        std::net::IpAddr::V4(v4) if !v4.is_loopback() => Some(v4.to_string()),
        std::net::IpAddr::V6(v6) if !v6.is_loopback() => Some(v6.to_string()),
        _ => None,
    }
}

// ---------------------------------------------------------------------
// DTO definitions (JSON API)
// ---------------------------------------------------------------------

#[derive(Serialize, Clone, Debug)]
pub struct StateDto {
    pub now_playing: Option<NowPlayingDto>,
    pub queue: Vec<QueueItemDto>,
    pub my_failed: Vec<FailedItemDto>,
    pub me: MeDto,
    pub server: ServerDto,
}

#[derive(Serialize, Clone, Debug)]
pub struct NowPlayingDto {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub owner_name: String,
    pub is_mine: bool,
    pub mode: String,
    pub duration_secs: f64,
    pub paused: bool,
}

#[derive(Serialize, Clone, Debug)]
pub struct QueueItemDto {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub owner_name: String,
    pub is_mine: bool,
    pub mode: String,
    pub status: String,
    pub duration_secs: Option<f64>,
    pub progress_pct: Option<u8>,
    pub elapsed_secs: Option<u64>,
}

#[derive(Serialize, Clone, Debug)]
pub struct FailedItemDto {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub error: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct MeDto {
    pub pending_count: usize,
    pub limit: usize,
}

#[derive(Serialize, Clone, Debug)]
pub struct ServerDto {
    pub tunnel_url: Option<String>,
    pub tunnel_status: String,
    pub tunnel_error: Option<String>,
    pub local_url: String,
    pub queue_limit: usize,
    pub separation_model: String,
    pub deps: DepsDto,
    pub install: InstallDto,
}

#[derive(Serialize, Clone, Debug)]
pub struct DepsDto {
    pub checked: bool,
    pub ffmpeg: bool,
    pub demucs: bool,
    pub sherpa: bool,
    pub cloudflared: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Lyrics;

    fn song(seq: u64, owner: &str, status: SongStatus) -> Song {
        Song {
            id: format!("id-{seq}"),
            video_id: format!("vid{seq:06}"),
            url: "https://www.youtube.com/watch?v=vid".into(),
            title: format!("Song {seq}"),
            artist: "Artist".into(),
            duration_secs: Some(180.0),
            owner_id: owner.into(),
            owner_name: owner.into(),
            added_seq: seq,
            mode: PlayMode::Karaoke,
            status,
            workdir: std::env::temp_dir().join(format!("rustoke-test-{seq}")),
            instrumental_path: None,
            vocal_path: None,
            lyrics: Lyrics::default(),
            progress_pct: None,
            prep_started: None,
        }
    }

    fn inner_with(songs: Vec<Song>) -> Inner {
        let mut inner = Inner::new();
        inner.pending = songs;
        inner
    }

    #[test]
    fn round_robin_by_owner_fifo_within_owner() {
        let mut inner = inner_with(vec![
            song(1, "A", SongStatus::Ready),
            song(2, "A", SongStatus::Ready),
            song(3, "A", SongStatus::Ready),
            song(4, "B", SongStatus::Ready),
            song(5, "C", SongStatus::Ready),
            song(6, "B", SongStatus::Ready),
        ]);
        // First pass: A1, B4, C5 (first come), then A2, B6, then A3.
        let order: Vec<&str> = rr_order(&inner).iter().map(|s| s.owner_id.as_str()).collect();
        assert_eq!(order, vec!["A", "B", "C", "A", "B", "A"]);

        // Simulate A1 playing (removed from pending, A's last_played becomes 1):
        // order continues B, C, A, B, A.
        inner.pending.retain(|s| s.id != "id-1");
        inner.last_played.insert("A".into(), 1);
        inner.play_seq = 1;
        let order: Vec<String> = rr_order(&inner).iter().map(|s| s.id.clone()).collect();
        assert_eq!(order, vec!["id-4", "id-5", "id-2", "id-6", "id-3"]);
    }

    #[test]
    fn failed_songs_are_not_in_round_robin_or_picked() {
        let inner = inner_with(vec![
            song(1, "A", SongStatus::Failed("boom".into())),
            song(2, "A", SongStatus::Queued),
            song(3, "B", SongStatus::Failed("nope".into())),
            song(4, "B", SongStatus::Ready),
        ]);
        let order: Vec<&str> = rr_order(&inner).iter().map(|s| s.id.as_str()).collect();
        assert_eq!(order, vec!["id-2", "id-4"]);
        let idx = pick_candidate(&inner).unwrap();
        assert_eq!(inner.pending[idx].id, "id-4");
    }

    #[test]
    fn pick_prefers_owner_who_played_longest_ago() {
        let mut inner = inner_with(vec![
            song(1, "A", SongStatus::Ready),
            song(2, "B", SongStatus::Ready),
            song(3, "C", SongStatus::Ready),
        ]);
        inner.last_played.insert("A".into(), 5);
        inner.last_played.insert("B".into(), 3);
        inner.last_played.insert("C".into(), 4);
        inner.play_seq = 5;
        let idx = pick_candidate(&inner).unwrap();
        assert_eq!(inner.pending[idx].id, "id-2"); // B played least recently
    }

    #[test]
    fn wait_for_ready_before_starting_queued_song() {
        let inner = inner_with(vec![
            song(1, "A", SongStatus::Queued),
            song(2, "B", SongStatus::Downloading),
        ]);
        assert!(pick_candidate(&inner).is_none());
    }

    #[test]
    fn karaoke_query_appends_suffix_once() {
        assert_eq!(Shared::karaoke_query("เพลงรัก"), "เพลงรัก karaoke");
        assert_eq!(Shared::karaoke_query("  รัก  "), "รัก karaoke");
        assert_eq!(Shared::karaoke_query("karaoke รัก"), "karaoke รัก");
        assert_eq!(Shared::karaoke_query("KARAOKE"), "KARAOKE");
        assert_eq!(Shared::karaoke_query(""), "karaoke");
    }
}
