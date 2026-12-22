use std::path::PathBuf;
use std::sync::Arc;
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

/// Lines light up this much early so they never look late.
const LINE_LEAD_MS: i64 = 20;

#[derive(Clone, Debug, Default)]
pub struct Lyrics {
    /// Time-synced lines sorted by timestamp (milliseconds from song start).
    pub synced: Vec<LyricLine>,
    /// Plain unsynced lyrics fallback.
    pub plain: Option<String>,
}

impl Lyrics {
    /// How many synced lines have started at `position_secs`; the last of them
    /// is the line being sung.
    pub fn lines_started(&self, position_secs: f64) -> usize {
        let now_ms = (position_secs.max(0.0) * 1000.0) as i64;
        self.synced
            .partition_point(|line| line.t_ms <= now_ms + LINE_LEAD_MS)
    }

    /// Seconds from `position_secs` until the next synced line starts.
    pub fn secs_until_next_line(&self, position_secs: f64) -> Option<f64> {
        let next = self.synced.get(self.lines_started(position_secs))?;
        Some(((next.t_ms - LINE_LEAD_MS) as f64 / 1000.0 - position_secs).max(0.0))
    }

    pub fn is_empty(&self) -> bool {
        self.synced.is_empty()
            && self
                .plain
                .as_deref()
                .map(str::trim)
                .unwrap_or("")
                .is_empty()
    }
}

#[derive(Clone, Debug)]
pub struct LyricLine {
    pub t_ms: i64,
    pub text: String,
}

/// Playback mode chosen per song when it is added to the queue.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlayMode {
    /// Mode 1: download audio, remove vocals, show synced lyrics (original app).
    #[default]
    Karaoke,
    /// Mode 2: search with "karaoke" appended, stream the YouTube video with
    /// original audio (no vocal removal), no lyrics.
    Video,
    /// Mode 3: like mode 2 but audio is separated and vocals are removed while
    /// the video picture keeps playing.
    VideoKaraoke,
}

impl PlayMode {
    pub fn parse(raw: Option<&str>) -> Result<Self, String> {
        let key = raw
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase()
            .replace('-', "_");
        match key.as_str() {
            "" | "karaoke" | "1" | "mode1" => Ok(PlayMode::Karaoke),
            "video" | "2" | "video_original" | "mode2" => Ok(PlayMode::Video),
            "video_karaoke" | "3" | "videokaraoke" | "mode3" => Ok(PlayMode::VideoKaraoke),
            other => Err(format!("ไม่รู้จักโหมดการเล่น: {other}")),
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            PlayMode::Karaoke => "karaoke",
            PlayMode::Video => "video",
            PlayMode::VideoKaraoke => "video_karaoke",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PlayMode::Karaoke => "คาราโอเกะ (ตัดเสียง + เนื้อเพลง)",
            PlayMode::Video => "วิดีโอ (ไม่ตัดเสียง)",
            PlayMode::VideoKaraoke => "วิดีโอ (ตัดเสียงร้อง)",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            PlayMode::Karaoke => "คาราโอเกะ",
            PlayMode::Video => "วิดีโอ",
            PlayMode::VideoKaraoke => "วิดีโอ · ตัดเสียง",
        }
    }

    pub fn is_video(self) -> bool {
        matches!(self, PlayMode::Video | PlayMode::VideoKaraoke)
    }

    pub fn cuts_vocals(self) -> bool {
        matches!(self, PlayMode::Karaoke | PlayMode::VideoKaraoke)
    }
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
    pub mode: PlayMode,
    pub status: SongStatus,
    pub workdir: PathBuf,
    pub instrumental_path: Option<PathBuf>,
    pub vocal_path: Option<PathBuf>,
    /// Shared so UI snapshots do not copy the whole text.
    pub lyrics: Arc<Lyrics>,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn play_mode_parse_aliases() {
        assert_eq!(PlayMode::parse(None).unwrap(), PlayMode::Karaoke);
        assert_eq!(PlayMode::parse(Some("")).unwrap(), PlayMode::Karaoke);
        assert_eq!(PlayMode::parse(Some("karaoke")).unwrap(), PlayMode::Karaoke);
        assert_eq!(PlayMode::parse(Some("1")).unwrap(), PlayMode::Karaoke);
        assert_eq!(PlayMode::parse(Some("video")).unwrap(), PlayMode::Video);
        assert_eq!(PlayMode::parse(Some("2")).unwrap(), PlayMode::Video);
        assert_eq!(
            PlayMode::parse(Some("video_karaoke")).unwrap(),
            PlayMode::VideoKaraoke
        );
        assert_eq!(
            PlayMode::parse(Some("video-karaoke")).unwrap(),
            PlayMode::VideoKaraoke
        );
        assert_eq!(PlayMode::parse(Some("3")).unwrap(), PlayMode::VideoKaraoke);
        assert!(PlayMode::parse(Some("unknown")).is_err());
    }

    #[test]
    fn synced_line_timing() {
        let line = |t_ms| LyricLine {
            t_ms,
            text: "la".into(),
        };
        let lyrics = Lyrics {
            synced: vec![line(1000), line(3000)],
            plain: None,
        };
        assert_eq!(lyrics.lines_started(0.5), 0);
        assert_eq!(lyrics.lines_started(0.98), 1);
        assert_eq!(lyrics.lines_started(5.0), 2);
        let wait = lyrics.secs_until_next_line(2.0).unwrap();
        assert!((wait - 0.98).abs() < 1e-9);
        assert_eq!(lyrics.secs_until_next_line(3.0), None);
    }

    #[test]
    fn play_mode_properties() {
        assert!(!PlayMode::Karaoke.is_video());
        assert!(PlayMode::Video.is_video());
        assert!(PlayMode::VideoKaraoke.is_video());
        assert!(PlayMode::Karaoke.cuts_vocals());
        assert!(!PlayMode::Video.cuts_vocals());
        assert!(PlayMode::VideoKaraoke.cuts_vocals());
        assert_eq!(PlayMode::VideoKaraoke.key(), "video_karaoke");
    }
}
