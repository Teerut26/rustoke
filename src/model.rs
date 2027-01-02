use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::beat;
use crate::lyrics::Translation;
use crate::sing::{Guide, Stems};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SongStatus {
    Queued,
    Downloading,
    /// Can start. Its vocal may still be on its way (`Song::stems`).
    Ready,
    Failed(String),
}

impl SongStatus {
    /// Stable machine-readable status used by the web client.
    pub fn key(&self) -> &'static str {
        match self {
            SongStatus::Queued => "queued",
            SongStatus::Downloading => "downloading",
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

/// Largest key change, in semitones either way.
pub const MAX_KEY: i32 = 6;
/// One press of the lyric timing buttons.
pub const LYRICS_STEP_MS: i64 = 500;
pub const MAX_LYRICS_OFFSET_MS: i64 = 10_000;

/// Estimated singing time of one letter, used to pace the colour wipe since
/// lyrics only say when a line starts. Latin letters are much quicker than
/// Thai or CJK ones.
const MS_PER_LATIN_CHAR: i64 = 100;
const MS_PER_CHAR: i64 = 250;
const MIN_LINE_MS: i64 = 500;

/// What Thai letters in lyrics look like. Other letters stay the same.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LyricFont {
    /// Noto Sans Thai, as in the rest of the app.
    #[default]
    Standard,
    Sarabun,
}

impl LyricFont {
    pub const ALL: [Self; 2] = [Self::Standard, Self::Sarabun];

    /// Stable name in the settings file.
    pub fn key(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Sarabun => "sarabun",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|font| font.key() == key)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Standard => "ค่าเริ่มต้น",
            Self::Sarabun => "Sarabun",
        }
    }
}

/// Colours of the desktop window. The stage is dark in all of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeChoice {
    #[default]
    Dark,
    Light,
    /// Whatever the operating system uses.
    System,
}

impl ThemeChoice {
    pub const ALL: [Self; 3] = [Self::Dark, Self::Light, Self::System];

    /// Stable name in the settings file.
    pub fn key(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::System => "system",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|theme| theme.key() == key)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Dark => "มืด",
            Self::Light => "สว่าง",
            Self::System => "ตามระบบ",
        }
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
        self.synced.is_empty()
            && self
                .plain
                .as_deref()
                .map(str::trim)
                .unwrap_or("")
                .is_empty()
    }

    /// Whether `other` has the same lines, whatever their times.
    pub fn same_words(&self, other: &Lyrics) -> bool {
        let texts = |lyrics: &'_ Lyrics| -> Vec<String> {
            let lines = lyrics.synced.iter();
            lines.map(|line| line.text.clone()).collect()
        };
        self.plain == other.plain && texts(self) == texts(other)
    }
}

/// Estimated time to sing a line, in milliseconds.
pub fn sing_ms(text: &str) -> i64 {
    text.chars().map(char_ms).sum::<i64>().max(MIN_LINE_MS)
}

/// Estimated time to sing one character, in milliseconds.
pub fn char_ms(c: char) -> i64 {
    match c {
        // Thai vowels and tone marks above or below add no time.
        '\u{0E31}' | '\u{0E34}'..='\u{0E3A}' | '\u{0E47}'..='\u{0E4E}' => 0,
        c if !c.is_alphanumeric() => 0,
        c if c.is_ascii() => MS_PER_LATIN_CHAR,
        _ => MS_PER_CHAR,
    }
}

#[derive(Clone, Debug)]
pub struct LyricLine {
    pub t_ms: i64,
    pub text: String,
    /// The words of the line in order, empty when only the line is timed.
    /// Together their texts make up `text`.
    pub words: Vec<LyricWord>,
    /// Translations that came with it, by language code.
    pub translations: Vec<(String, String)>,
}

impl LyricLine {
    pub fn new(t_ms: i64, text: impl Into<String>) -> Self {
        Self {
            t_ms,
            text: text.into(),
            words: Vec::new(),
            translations: Vec::new(),
        }
    }

    /// When the last word is over, if the words are timed.
    pub fn end_ms(&self) -> Option<i64> {
        self.words.last().map(|word| self.t_ms + word.end_ms)
    }
}

/// One timed word or syllable.
#[derive(Clone, Debug)]
pub struct LyricWord {
    /// Times from the start of the line, so that moving the line moves them.
    pub start_ms: i64,
    pub end_ms: i64,
    /// With the space that follows it.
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
    /// A MIDI karaoke file from the host's library, with its own lyrics. Its guide melody
    /// takes the place of the vocal.
    Midi,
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
            "midi" => Ok(PlayMode::Midi),
            other => Err(format!("ไม่รู้จักโหมดการเล่น: {other}")),
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            PlayMode::Karaoke => "karaoke",
            PlayMode::Video => "video",
            PlayMode::VideoKaraoke => "video_karaoke",
            PlayMode::Midi => "midi",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PlayMode::Karaoke => "คาราโอเกะ (ตัดเสียง + เนื้อเพลง)",
            PlayMode::Video => "วิดีโอ (ไม่ตัดเสียง)",
            PlayMode::VideoKaraoke => "วิดีโอ (ตัดเสียงร้อง)",
            PlayMode::Midi => "MIDI คาราโอเกะ (NCN / EMK)",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            PlayMode::Karaoke => "คาราโอเกะ",
            PlayMode::Video => "วิดีโอ",
            PlayMode::VideoKaraoke => "วิดีโอ · ตัดเสียง",
            PlayMode::Midi => "MIDI",
        }
    }

    pub fn is_video(self) -> bool {
        matches!(self, PlayMode::Video | PlayMode::VideoKaraoke)
    }

    /// The vocal, or the guide melody, has a level of its own.
    pub fn cuts_vocals(self) -> bool {
        !matches!(self, PlayMode::Video)
    }
}

/// What listening to the vocal did to the lyrics of a song.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heard {
    /// Lines were moved; the one that moved most by this many milliseconds.
    Moved(i64),
    /// Lyrics without times got them.
    Timed,
    /// There were none. They are being written down.
    Writing,
    /// All that was heard is written down.
    Written,
}

#[derive(Clone)]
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
    /// The downloaded sound and its vocal, in modes that remove it.
    pub stems: Option<Arc<Stems>>,
    /// Its beats, as far as they are known.
    pub beats: Arc<beat::Track>,
    /// Shared so UI snapshots do not copy the whole text.
    pub lyrics: Arc<Lyrics>,
    /// What those lyrics mean, when the host wants it shown.
    pub translation: Option<Arc<Translation>>,
    /// Lyrics are being looked up.
    pub lyrics_loading: bool,
    /// Key chosen when the song was added, in semitones.
    pub key: i32,
    /// Lyric timing correction; positive shows lines later.
    pub lyrics_offset_ms: i64,
    /// What was made of them by listening to the vocal.
    pub lyrics_heard: Option<Heard>,
    /// Set by the host to play this song next; the highest goes first.
    pub boost: Option<u64>,
    /// Set when YouTube refused the song: it waits behind all others, the
    /// lowest first.
    pub deferred: Option<u64>,
    /// How many times it was moved to the back for that reason.
    pub deferrals: u32,
    /// Download progress (0-100) while `SongStatus::Downloading` is active.
    pub progress_pct: Option<u8>,
    /// When preparation started (used to show elapsed time in the UI/logs).
    pub prep_started: Option<Instant>,
}

impl Song {
    /// Its vocal can be turned up and down. Not in a MIDI song without a guide melody.
    pub fn has_vocal_level(&self) -> bool {
        let guide = self.stems.as_ref().and_then(|stems| stems.guide());
        self.mode.cuts_vocals() && guide != Some(Guide::Missing)
    }

    pub fn lyrics_offset_secs(&self) -> f64 {
        self.lyrics_offset_ms as f64 / 1000.0
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SearchResult {
    pub video_id: String,
    pub title: String,
    pub artist: String,
    pub duration_secs: Option<f64>,
    /// A song as YouTube Music lists it, which karaoke mode plays as it is.
    /// Anything else is a video, swapped for its song first.
    #[serde(default)]
    pub song: bool,
}

/// What a karaoke search lists.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchKind {
    #[default]
    Songs,
    Albums,
    Artists,
    Playlists,
}

/// An album, an artist or a playlist, whose songs can be listed.
#[derive(Clone, Debug, Serialize)]
pub struct Collection {
    pub kind: SearchKind,
    pub id: String,
    pub title: String,
    pub subtitle: String,
}

/// The words YouTube Music took a search for when they look misspelled.
#[derive(Clone, Debug, Serialize)]
pub struct Spelling {
    pub query: String,
    /// The results are for `query` already; otherwise it is only a suggestion.
    pub applied: bool,
}

/// One page of search results: songs or videos, or else collections.
#[derive(Clone, Debug, Default, Serialize)]
pub struct SearchPage {
    pub results: Vec<SearchResult>,
    pub collections: Vec<Collection>,
    /// Token of the next page.
    pub more: Option<String>,
    pub spelling: Option<Spelling>,
}

/// Songs listed from a YouTube playlist, an album or an artist.
#[derive(Clone, Debug, Serialize)]
pub struct Playlist {
    pub title: String,
    pub songs: Vec<SearchResult>,
    /// The playlist holds more songs than were listed.
    pub truncated: bool,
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
