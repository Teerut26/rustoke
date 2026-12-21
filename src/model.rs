use std::path::PathBuf;
use std::time::Instant;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SongStatus {
    Queued,
    Downloading,
    Separating,
    FetchingLyrics,
    Ready,
    Failed(String),
}

impl SongStatus {
    /// Stable machine-readable status used by the web client.
    pub fn key(&self) -> &'static str {
        match self {
            SongStatus::Queued => "queued",
            SongStatus::Downloading => "downloading",
            SongStatus::Separating => "separating",
            SongStatus::FetchingLyrics => "fetching",
            SongStatus::Ready => "ready",
            SongStatus::Failed(_) => "failed",
        }
    }

    pub fn is_failed(&self) -> bool {
        matches!(self, SongStatus::Failed(_))
    }

    pub fn error(&self) -> Option<&str> {
        match self {
            SongStatus::Failed(msg) => Some(msg),
            _ => None,
        }
    }

    pub fn is_ready(&self) -> bool {
        matches!(self, SongStatus::Ready)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Lyrics {
    /// Time-synced lines sorted by timestamp (milliseconds from song start).
    pub synced: Vec<LyricLine>,
    /// Plain unsynced lyrics fallback.
    pub plain: Option<String>,
}

impl Lyrics {
    pub fn is_empty(&self) -> bool {
        self.synced.is_empty() && self.plain.as_deref().map(str::trim).unwrap_or("").is_empty()
    }
}

#[derive(Clone, Debug)]
pub struct LyricLine {
    pub t_ms: i64,
    pub text: String,
}

#[derive(Clone, Debug)]
pub struct Song {
    pub id: String,
    pub video_id: String,
    pub url: String,
    pub title: String,
    pub artist: String,
    pub duration_secs: Option<f64>,
    pub owner_id: String,
    pub owner_name: String,
    pub added_seq: u64,
    pub status: SongStatus,
    pub workdir: PathBuf,
    pub instrumental_path: Option<PathBuf>,
    pub vocal_path: Option<PathBuf>,
    pub lyrics: Lyrics,
    /// Download progress (0-100) while `SongStatus::Downloading` is active.
    pub progress_pct: Option<u8>,
    /// When preparation started (used to show elapsed time in the UI/logs).
    pub prep_started: Option<Instant>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SearchResult {
    pub video_id: String,
    pub title: String,
    pub artist: String,
    pub duration_secs: Option<f64>,
}
