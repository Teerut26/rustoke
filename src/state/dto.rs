//! Read-only views of the shared state for the web API and the desktop UI.

use std::time::Duration;

use serde::Serialize;

use super::queue::{Inner, owner_order};
use super::{DESKTOP_CLIENT_ID, HistoryEntry, RadioDto, Shared};
use crate::audio::EngineSnapshot;
use crate::installer::InstallDto;
use crate::media::Deps;
use crate::model::{PlayMode, Song, SongStatus};
use crate::score::ScoreCard;

/// Sung songs listed on the phone.
const WEB_HISTORY: usize = 30;

#[derive(Serialize, Clone, Debug)]
pub struct StateDto {
    now_playing: Option<NowPlayingDto>,
    queue: Vec<QueueItemDto>,
    my_failed: Vec<FailedItemDto>,
    me: MeDto,
    server: ServerDto,
    history: Vec<HistoryEntry>,
    /// Tells the phone when to get `/api/recommend` again.
    recommend_rev: u64,
    radio: Option<RadioDto>,
    reactions_enabled: bool,
}

#[derive(Serialize, Clone, Debug)]
struct NowPlayingDto {
    id: String,
    video_id: String,
    title: String,
    artist: String,
    owner_name: String,
    is_mine: bool,
    mode: &'static str,
    duration_secs: f64,
    paused: bool,
    /// The audio is loaded and can be controlled.
    ready: bool,
    key: i32,
    speed: f32,
    vocal_percent: u8,
    cuts_vocals: bool,
    /// The singer is still heard: this part is not separated yet.
    vocal_pending: bool,
    synced_lyrics: bool,
    lyrics_offset_ms: i64,
}

#[derive(Serialize, Clone, Debug)]
struct QueueItemDto {
    id: String,
    video_id: String,
    title: String,
    artist: String,
    owner_name: String,
    is_mine: bool,
    mode: &'static str,
    status: &'static str,
    duration_secs: Option<f64>,
    progress_pct: Option<u8>,
    elapsed_secs: Option<u64>,
    key: i32,
    play_next: bool,
    /// The owner can swap it with their previous / next song.
    can_up: bool,
    can_down: bool,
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
    #[serde(skip)]
    pub tunnel_checking: bool,
    /// Time since the tunnel link was last seen to work.
    #[serde(skip)]
    pub tunnel_checked: Option<Duration>,
    pub local_url: String,
    pub queue_limit: usize,
    pub separation_error: Option<String>,
    pub deps: Deps,
    pub install: InstallDto,
    /// Songs in the MIDI library; phones offer that mode only when there are some.
    pub midi_songs: usize,
}

/// One queue row in the desktop UI.
#[derive(Clone, Debug)]
pub struct GuiQueueItem {
    pub id: String,
    pub video_id: String,
    pub title: String,
    pub artist: String,
    pub owner_name: String,
    pub mode: PlayMode,
    pub status: SongStatus,
    pub duration_secs: Option<f64>,
    pub progress_pct: Option<u8>,
    pub elapsed_secs: Option<u64>,
    pub key: i32,
    pub play_next: bool,
    /// Added on this machine, so its order can be changed here.
    pub is_desktop: bool,
    /// Added by the auto queue or the radio.
    pub is_auto: bool,
    pub can_up: bool,
    pub can_down: bool,
}

impl GuiQueueItem {
    /// The person who picked the song; none for one that was added by itself.
    pub fn singer(&self) -> Option<&str> {
        (!self.is_auto).then_some(&self.owner_name)
    }
}

/// Queue contents for the desktop UI.
pub struct QueueSnapshot {
    /// Waiting songs in round-robin display order.
    pub queue: Vec<GuiQueueItem>,
    pub failed: Vec<GuiQueueItem>,
    /// The song playing or just about to.
    pub current: Option<Song>,
    /// The song that follows the one playing.
    pub next: Option<GuiQueueItem>,
    pub engine: EngineSnapshot,
    /// The score of the song that just ended. The next song waits for it.
    pub score: Option<ScoreCard>,
}

/// Progress + elapsed time shown while a song is downloaded, then while its
/// vocal is separated.
fn progress_view(song: &Song) -> (Option<u8>, Option<u64>) {
    match song.status {
        SongStatus::Downloading => (
            song.progress_pct,
            song.prep_started.map(|t| t.elapsed().as_secs()),
        ),
        SongStatus::Ready => {
            let made = song.stems.as_ref().map(|stems| stems.percent());
            (made.filter(|pct| *pct < 100), None)
        }
        _ => (None, None),
    }
}

impl From<&Song> for GuiQueueItem {
    fn from(s: &Song) -> Self {
        let (progress_pct, elapsed_secs) = progress_view(s);
        Self {
            id: s.id.clone(),
            video_id: s.video_id.clone(),
            title: s.title.clone(),
            artist: s.artist.clone(),
            owner_name: s.owner_name.clone(),
            mode: s.mode,
            status: s.status.clone(),
            duration_secs: s.duration_secs,
            progress_pct,
            elapsed_secs,
            key: s.key,
            play_next: s.boost.is_some(),
            is_desktop: s.owner_id == DESKTOP_CLIENT_ID,
            is_auto: s.is_auto(),
            can_up: false,
            can_down: false,
        }
    }
}

/// Whether a song can swap with its owner's previous / next one.
fn movable(inner: &Inner, song: &Song) -> (bool, bool) {
    let mine = owner_order(inner, &song.owner_id);
    match mine.iter().position(|&i| inner.pending[i].id == song.id) {
        Some(at) => (at > 0, at + 1 < mine.len()),
        None => (false, false),
    }
}

impl QueueItemDto {
    fn new(s: &Song, is_mine: bool, (can_up, can_down): (bool, bool)) -> Self {
        let (progress_pct, elapsed_secs) = progress_view(s);
        Self {
            id: s.id.clone(),
            video_id: s.video_id.clone(),
            title: s.title.clone(),
            artist: s.artist.clone(),
            owner_name: s.owner_name.clone(),
            is_mine,
            mode: s.mode.key(),
            status: s.status.key(),
            duration_secs: s.duration_secs,
            progress_pct,
            elapsed_secs,
            key: s.key,
            play_next: s.boost.is_some(),
            can_up: is_mine && can_up,
            can_down: is_mine && can_down,
        }
    }
}

impl Shared {
    /// Everything the web remote shows, from the point of view of `client_id`.
    pub fn state_dto(&self, client_id: &str) -> StateDto {
        let is_mine = |s: &Song| !client_id.is_empty() && s.owner_id == client_id;
        let inner = self.inner.lock().unwrap();
        let snap = self.engine.snapshot();
        let now_playing = inner.on_stage().map(|s| NowPlayingDto {
            id: s.id.clone(),
            video_id: s.video_id.clone(),
            title: s.title.clone(),
            artist: s.artist.clone(),
            owner_name: s.owner_name.clone(),
            is_mine: is_mine(s),
            mode: s.mode.key(),
            duration_secs: snap.duration_secs.max(0.0),
            paused: snap.paused || !snap.has_track,
            ready: snap.has_track,
            key: snap.pitch_semitones.round() as i32,
            speed: (snap.speed * 100.0).round() / 100.0,
            vocal_percent: (snap.vocal_gain * 100.0).clamp(0.0, 100.0).round() as u8,
            cuts_vocals: s.has_vocal_level(),
            vocal_pending: snap.vocal_pending,
            synced_lyrics: !s.lyrics.synced.is_empty(),
            lyrics_offset_ms: s.lyrics_offset_ms,
        });
        let queue = inner
            .waiting()
            .into_iter()
            .map(|s| QueueItemDto::new(s, is_mine(s), movable(&inner, s)))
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
            limit: self.queue_limit(),
        };
        drop(inner);
        StateDto {
            now_playing,
            queue,
            my_failed,
            me,
            server: self.server_dto(),
            history: self.history(WEB_HISTORY),
            recommend_rev: self.recommendations().rev,
            radio: self.radio(client_id),
            reactions_enabled: self.reactions_enabled(),
        }
    }

    /// Tunnel, dependency and installer status.
    pub fn server_dto(&self) -> ServerDto {
        let tunnel = self.tunnel.lock().unwrap().clone();
        ServerDto {
            tunnel_url: tunnel.url,
            tunnel_status: tunnel.status,
            tunnel_error: tunnel.error,
            tunnel_checking: tunnel.checking,
            tunnel_checked: tunnel.checked_at.map(|at| at.elapsed()),
            local_url: self.local_url.clone(),
            queue_limit: self.queue_limit(),
            separation_error: self.separation_error(),
            deps: self.deps.lock().unwrap().clone(),
            install: self.install.lock().unwrap().to_dto(),
            midi_songs: self.midi_status().songs,
        }
    }

    /// The song on stage and its playback, for the system's media controls.
    pub fn on_stage(&self) -> Option<(Song, EngineSnapshot)> {
        let inner = self.inner.lock().unwrap();
        let song = inner.on_stage()?.clone();
        // Read under the lock, as in `queue_snapshot`.
        Some((song, self.engine.snapshot()))
    }

    pub fn queue_snapshot(&self) -> QueueSnapshot {
        let inner = self.inner.lock().unwrap();
        QueueSnapshot {
            queue: inner
                .waiting()
                .into_iter()
                .map(|song| {
                    let (can_up, can_down) = movable(&inner, song);
                    GuiQueueItem {
                        can_up,
                        can_down,
                        ..song.into()
                    }
                })
                .collect(),
            failed: inner
                .pending
                .iter()
                .filter(|s| s.status.is_failed())
                .map(Into::into)
                .collect(),
            current: inner.on_stage().cloned(),
            next: inner.up_next().map(Into::into),
            // Read under the lock, so that a new song never gets the old position.
            engine: self.engine.snapshot(),
            score: self.score_card(),
        }
    }
}
