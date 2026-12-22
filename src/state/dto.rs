//! Read-only views of the shared state for the web API and the desktop UI.

use serde::Serialize;

use super::Shared;
use super::queue::rr_order;
use crate::installer::InstallDto;
use crate::media::Deps;
use crate::model::{PlayMode, Song, SongStatus};

#[derive(Serialize, Clone, Debug)]
pub struct StateDto {
    now_playing: Option<NowPlayingDto>,
    queue: Vec<QueueItemDto>,
    my_failed: Vec<FailedItemDto>,
    me: MeDto,
    server: ServerDto,
}

#[derive(Serialize, Clone, Debug)]
struct NowPlayingDto {
    id: String,
    title: String,
    artist: String,
    owner_name: String,
    is_mine: bool,
    mode: &'static str,
    duration_secs: f64,
    paused: bool,
}

#[derive(Serialize, Clone, Debug)]
struct QueueItemDto {
    id: String,
    title: String,
    artist: String,
    owner_name: String,
    is_mine: bool,
    mode: &'static str,
    status: &'static str,
    duration_secs: Option<f64>,
    progress_pct: Option<u8>,
    elapsed_secs: Option<u64>,
}

#[derive(Serialize, Clone, Debug)]
struct FailedItemDto {
    id: String,
    title: String,
    artist: String,
    error: String,
}

#[derive(Serialize, Clone, Debug)]
struct MeDto {
    pending_count: usize,
    limit: usize,
}

#[derive(Serialize, Clone, Debug)]
pub struct ServerDto {
    pub tunnel_url: Option<String>,
    pub tunnel_status: String,
    pub tunnel_error: Option<String>,
    pub local_url: String,
    pub queue_limit: usize,
    pub separation_model: String,
    pub deps: Deps,
    pub install: InstallDto,
}

/// One queue row in the desktop UI.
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

/// Queue contents for the desktop UI.
pub struct QueueSnapshot {
    /// Waiting songs in round-robin display order.
    pub queue: Vec<GuiQueueItem>,
    pub failed: Vec<GuiQueueItem>,
    pub current: Option<Song>,
}

/// Progress + elapsed time shown while a song is being prepared.
fn progress_view(song: &Song) -> (Option<u8>, Option<u64>) {
    match song.status {
        SongStatus::Downloading | SongStatus::Separating | SongStatus::FetchingLyrics => (
            song.progress_pct,
            song.prep_started.map(|t| t.elapsed().as_secs()),
        ),
        _ => (None, None),
    }
}

impl From<&Song> for GuiQueueItem {
    fn from(s: &Song) -> Self {
        let (progress_pct, elapsed_secs) = progress_view(s);
        Self {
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
}

impl QueueItemDto {
    fn new(s: &Song, is_mine: bool) -> Self {
        let (progress_pct, elapsed_secs) = progress_view(s);
        Self {
            id: s.id.clone(),
            title: s.title.clone(),
            artist: s.artist.clone(),
            owner_name: s.owner_name.clone(),
            is_mine,
            mode: s.mode.key(),
            status: s.status.key(),
            duration_secs: s.duration_secs,
            progress_pct,
            elapsed_secs,
        }
    }
}

impl Shared {
    /// Everything the web remote shows, from the point of view of `client_id`.
    pub fn state_dto(&self, client_id: &str) -> StateDto {
        let is_mine = |s: &Song| !client_id.is_empty() && s.owner_id == client_id;
        let snap = self.engine.snapshot();
        let inner = self.inner.lock().unwrap();
        let now_playing = inner.current.as_ref().map(|s| NowPlayingDto {
            id: s.id.clone(),
            title: s.title.clone(),
            artist: s.artist.clone(),
            owner_name: s.owner_name.clone(),
            is_mine: is_mine(s),
            mode: s.mode.key(),
            duration_secs: snap.duration_secs.max(0.0),
            paused: snap.paused || !snap.has_track,
        });
        let queue = rr_order(&inner)
            .into_iter()
            .map(|s| QueueItemDto::new(s, is_mine(s)))
            .collect();
        let my_failed = inner
            .pending
            .iter()
            .filter(|s| is_mine(s))
            .filter_map(|s| {
                Some(FailedItemDto {
                    id: s.id.clone(),
                    title: s.title.clone(),
                    artist: s.artist.clone(),
                    error: s.status.error()?.to_string(),
                })
            })
            .collect();
        let me = MeDto {
            pending_count: inner.owner_pending(client_id),
            limit: self.config.queue_limit,
        };
        drop(inner);
        StateDto {
            now_playing,
            queue,
            my_failed,
            me,
            server: self.server_dto(),
        }
    }

    /// Tunnel, dependency and installer status.
    pub fn server_dto(&self) -> ServerDto {
        let tunnel = self.tunnel.lock().unwrap().clone();
        ServerDto {
            tunnel_url: tunnel.url,
            tunnel_status: tunnel.status,
            tunnel_error: tunnel.error,
            local_url: self.local_url.clone(),
            queue_limit: self.config.queue_limit,
            separation_model: self.demucs_model(),
            deps: self.deps.lock().unwrap().clone(),
            install: self.install.lock().unwrap().to_dto(),
        }
    }

    pub fn queue_snapshot(&self) -> QueueSnapshot {
        let inner = self.inner.lock().unwrap();
        QueueSnapshot {
            queue: rr_order(&inner).into_iter().map(Into::into).collect(),
            failed: inner
                .pending
                .iter()
                .filter(|s| s.status.is_failed())
                .map(Into::into)
                .collect(),
            current: inner.current.clone(),
        }
    }
}
