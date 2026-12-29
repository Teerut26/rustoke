//! Shapes of the app's `/api` answers (see `src/state/dto.rs` in the app).

use serde::{Deserialize, Serialize};

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct State {
    pub now_playing: Option<NowPlaying>,
    pub queue: Vec<QueueItem>,
    pub my_failed: Vec<FailedItem>,
    pub me: Me,
    pub server: Server,
    pub history: Vec<HistoryEntry>,
    pub reactions_enabled: bool,
    /// Changes with the recommended songs; 0 while there are none.
    pub recommend_rev: u64,
    pub radio: Option<Radio>,
}

/// The radio that is on: songs like this one keep the queue filled.
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Radio {
    pub id: u64,
    pub video_id: String,
    pub title: String,
    pub artist: String,
    pub owner_name: String,
    pub is_mine: bool,
    pub failed: bool,
    pub styles: Vec<RadioStyle>,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct RadioStyle {
    pub title: String,
    pub selected: bool,
    pub loading: bool,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct NowPlaying {
    pub id: String,
    pub video_id: String,
    pub title: String,
    pub artist: String,
    pub owner_name: String,
    pub is_mine: bool,
    pub mode: String,
    pub duration_secs: f64,
    pub paused: bool,
    pub ready: bool,
    pub key: i32,
    pub speed: f64,
    pub vocal_percent: u8,
    pub cuts_vocals: bool,
    pub vocal_pending: bool,
    pub synced_lyrics: bool,
    pub lyrics_offset_ms: i64,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct QueueItem {
    pub id: String,
    pub video_id: String,
    pub title: String,
    pub artist: String,
    pub owner_name: String,
    pub is_mine: bool,
    pub mode: String,
    pub status: String,
    pub duration_secs: Option<f64>,
    pub progress_pct: Option<u8>,
    pub elapsed_secs: Option<u64>,
    pub key: i32,
    pub play_next: bool,
    pub can_up: bool,
    pub can_down: bool,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct FailedItem {
    pub id: String,
    pub title: String,
    pub error: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Me {
    pub pending_count: usize,
    pub limit: usize,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Server {
    pub tunnel_status: String,
    pub deps: Deps,
    pub install: Install,
    /// Songs in the host's MIDI library.
    pub midi_songs: usize,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Deps {
    pub checked: bool,
    pub separation: Option<bool>,
    pub cloudflared: Option<bool>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Install {
    pub status: String,
    pub message: Option<String>,
    pub progress: Option<f64>,
    pub error: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct HistoryEntry {
    pub video_id: String,
    pub title: String,
    pub artist: String,
    pub duration_secs: Option<f64>,
    pub owner_name: String,
    pub mode: String,
    pub key: i32,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct SearchResult {
    pub video_id: String,
    pub title: String,
    #[serde(default)]
    pub artist: String,
    #[serde(default)]
    pub duration_secs: Option<f64>,
    /// Already the song, not a video of it.
    #[serde(default)]
    pub song: bool,
}

/// Songs to pick from without searching, best first.
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Recommend {
    pub rev: u64,
    /// Like the songs sung before.
    pub similar: Vec<SearchResult>,
    pub hits: Vec<SearchResult>,
}

/// An album, an artist or a playlist.
#[derive(Deserialize, Clone, Default)]
#[serde(default)]
pub struct Collection {
    pub kind: String,
    pub id: String,
    pub title: String,
    pub subtitle: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Spelling {
    pub query: String,
    /// The results are for `query` already.
    pub applied: bool,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct SearchPage {
    pub results: Vec<SearchResult>,
    pub collections: Vec<Collection>,
    pub more: Option<String>,
    pub spelling: Option<Spelling>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Playlist {
    pub title: String,
    pub songs: Vec<SearchResult>,
    pub truncated: bool,
}
