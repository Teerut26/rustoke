use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SongStatus {
    Queued,
    Downloading,
    /// Downloaded, waiting for a free separation slot.
    WaitingSeparation,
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
            SongStatus::WaitingSeparation => "waiting_separation",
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

/// Largest key change, in semitones either way.
pub const MAX_KEY: i32 = 6;
/// One press of the lyric timing buttons.
pub const LYRICS_STEP_MS: i64 = 500;
pub const MAX_LYRICS_OFFSET_MS: i64 = 10_000;

/// The countdown covers this much before a line.
const COUNTDOWN_MS: i64 = 3_000;
/// Silence worth counting in: the intro or a marked instrumental break.
const BREAK_MS: i64 = 5_000;
/// Without a break marker, only a very long gap counts.
const LONG_GAP_MS: i64 = 12_000;
/// Estimated singing time of one letter, used to pace the colour wipe since
/// lyrics only say when a line starts. Latin letters are much quicker than
/// Thai or CJK ones.
const MS_PER_LATIN_CHAR: i64 = 100;
const MS_PER_CHAR: i64 = 250;
const MIN_LINE_MS: i64 = 500;
/// How long the lines take to glide up when the next one starts.
const LINE_SCROLL_SECS: f64 = 0.35;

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

    /// How many characters of the active line have been sung, when the lyrics
    /// time each of its words.
    pub fn sung_chars(&self, position_secs: f64) -> Option<f32> {
        let index = self.lines_started(position_secs).checked_sub(1)?;
        let line = &self.synced[index];
        if line.words.is_empty() {
            return None;
        }
        let at = (position_secs * 1000.0) as i64 - line.t_ms;
        let mut done = 0.0;
        for word in &line.words {
            let chars = word.text.chars().count() as f32;
            if at < word.end_ms {
                let span = (word.end_ms - word.start_ms).max(1) as f32;
                return Some(done + chars * ((at - word.start_ms) as f32 / span).clamp(0.0, 1.0));
            }
            done += chars;
        }
        Some(done)
    }

    /// Share (0 to 1) of the active line that has been sung. Without word times
    /// it is estimated from the length, and never later than the next line.
    pub fn line_progress(&self, position_secs: f64) -> f32 {
        let Some(index) = self.lines_started(position_secs).checked_sub(1) else {
            return 0.0;
        };
        let line = &self.synced[index];
        if let Some(sung) = self.sung_chars(position_secs) {
            return sung / line.text.chars().count().max(1) as f32;
        }
        let mut duration = sing_ms(&line.text);
        if let Some(next) = self.synced.get(index + 1) {
            // Finish a little early so the full line is seen.
            duration = duration.min((next.t_ms - line.t_ms) * 95 / 100);
        }
        let sung = position_secs * 1000.0 - line.t_ms as f64;
        (sung / duration.max(1) as f64).clamp(0.0, 1.0) as f32
    }

    /// How far (0 to 1) the lines have glided to their places since the active
    /// line started. The first line does not move.
    pub fn line_scroll(&self, position_secs: f64) -> f32 {
        let started = self.lines_started(position_secs);
        if started < 2 {
            return 1.0;
        }
        let from = (self.synced[started - 1].t_ms - LINE_LEAD_MS) as f64 / 1000.0;
        ((position_secs - from) / LINE_SCROLL_SECS).clamp(0.0, 1.0) as f32
    }

    /// Whether the synced lyrics are moving and need a redraw every frame.
    pub fn is_animating(&self, position_secs: f64) -> bool {
        let Some(index) = self.lines_started(position_secs).checked_sub(1) else {
            return false;
        };
        let singing = !self.synced[index].text.trim().is_empty();
        self.line_scroll(position_secs) < 1.0
            || (singing && self.line_progress(position_secs) < 1.0)
    }

    /// 3, 2 or 1 just before singing resumes after the intro or a long break.
    pub fn countdown(&self, position_secs: f64) -> Option<u8> {
        let next = self.lines_started(position_secs);
        let line = self.synced.get(next)?;
        if line.text.trim().is_empty() {
            return None;
        }
        let previous = next.checked_sub(1).map(|i| &self.synced[i]);
        let (quiet_from, needed) = match previous {
            None => (0, BREAK_MS),
            Some(p) if p.text.trim().is_empty() => (p.t_ms, BREAK_MS),
            Some(p) => (p.t_ms, LONG_GAP_MS),
        };
        let left = line.t_ms - LINE_LEAD_MS - (position_secs * 1000.0) as i64;
        let counting = line.t_ms - quiet_from >= needed && (1..=COUNTDOWN_MS).contains(&left);
        counting.then(|| ((left + 999) / 1000) as u8)
    }

    /// The singer starts a line now: move the nearest sung line to
    /// `position_secs`, and every line after it by the same amount.
    pub fn sync_from(&mut self, position_secs: f64) -> bool {
        let now_ms = (position_secs * 1000.0) as i64;
        let nearest = self
            .synced
            .iter()
            .enumerate()
            .filter(|(_, line)| !line.text.trim().is_empty())
            .min_by_key(|(_, line)| (line.t_ms - now_ms).abs());
        let Some((index, line)) = nearest else {
            return false;
        };
        let delta = now_ms - line.t_ms;
        // Lines already sung keep their times and their order.
        let floor = index.checked_sub(1).map_or(0, |i| self.synced[i].t_ms);
        for line in &mut self.synced[index..] {
            line.t_ms = (line.t_ms + delta).max(floor);
        }
        true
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

fn sing_ms(text: &str) -> i64 {
    let ms: i64 = text
        .chars()
        .map(|c| match c {
            // Thai vowels and tone marks above or below add no time.
            '\u{0E31}' | '\u{0E34}'..='\u{0E3A}' | '\u{0E47}'..='\u{0E4E}' => 0,
            c if !c.is_alphanumeric() => 0,
            c if c.is_ascii() => MS_PER_LATIN_CHAR,
            _ => MS_PER_CHAR,
        })
        .sum();
    ms.max(MIN_LINE_MS)
}

#[derive(Clone, Debug)]
pub struct LyricLine {
    pub t_ms: i64,
    pub text: String,
    /// The words of the line in order, empty when only the line is timed.
    /// Together their texts make up `text`.
    pub words: Vec<LyricWord>,
}

impl LyricLine {
    pub fn new(t_ms: i64, text: impl Into<String>) -> Self {
        Self {
            t_ms,
            text: text.into(),
            words: Vec::new(),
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
    /// Key chosen when the song was added, in semitones.
    pub key: i32,
    /// Lyric timing correction; positive shows lines later.
    pub lyrics_offset_ms: i64,
    /// The part of the offset found from the vocal track.
    pub auto_offset_ms: i64,
    /// The lyrics as loaded, kept once lines have been re-timed by hand.
    pub unfixed_lyrics: Option<Arc<Lyrics>>,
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
    pub fn lyrics_offset_secs(&self) -> f64 {
        self.lyrics_offset_ms as f64 / 1000.0
    }

    /// Replace the lyrics, shifted by what the vocal track says.
    pub fn set_lyrics(&mut self, lyrics: Arc<Lyrics>, auto_offset_ms: i64) {
        self.lyrics = lyrics;
        self.unfixed_lyrics = None;
        self.auto_offset_ms = auto_offset_ms;
        self.lyrics_offset_ms = auto_offset_ms;
    }

    /// Undo hand timing and return to the automatic offset. Pressed again,
    /// drop the automatic offset too and show the times as published.
    pub fn reset_lyrics_timing(&mut self) {
        let fixed = self.unfixed_lyrics.take();
        let changed = fixed.is_some() || self.lyrics_offset_ms != self.auto_offset_ms;
        if let Some(lyrics) = fixed {
            self.lyrics = lyrics;
        }
        self.lyrics_offset_ms = if changed { self.auto_offset_ms } else { 0 };
    }

    /// Re-time from the line the singer is starting at `position_secs`.
    pub fn sync_lyrics_at(&mut self, position_secs: f64) {
        /// People press a little after they hear the first word.
        const REACTION_SECS: f64 = 0.2;
        let at = position_secs - REACTION_SECS - self.lyrics_offset_secs();
        let mut lyrics = Lyrics::clone(&self.lyrics);
        if lyrics.sync_from(at) {
            let previous = std::mem::replace(&mut self.lyrics, Arc::new(lyrics));
            self.unfixed_lyrics.get_or_insert(previous);
        }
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
    fn synced_line_timing() {
        let line = |t_ms| LyricLine::new(t_ms, "la");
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
    fn line_wipe_follows_length_and_the_next_line() {
        let line = |t_ms, text: &str| LyricLine::new(t_ms, text);
        let lyrics = Lyrics {
            // 10 letters: 1 s of singing. The second line has only 1 s of room.
            synced: vec![
                line(1_000, "abcde fghij"),
                line(9_000, "กขคงจฉชซฌญ"),
                line(10_000, ""),
            ],
            plain: None,
        };
        assert_eq!(lyrics.line_progress(0.0), 0.0);
        assert!((lyrics.line_progress(1.5) - 0.5).abs() < 1e-6);
        assert_eq!(lyrics.line_progress(5.0), 1.0);
        assert!((lyrics.line_progress(9.475) - 0.5).abs() < 1e-6);
        assert!(lyrics.is_animating(1.5));
        assert!(!lyrics.is_animating(5.0));
        assert_eq!(lyrics.line_scroll(1.0), 1.0);
        assert!(lyrics.line_scroll(9.0) < 1.0);
        assert_eq!(lyrics.line_scroll(9.5), 1.0);
    }

    #[test]
    fn hand_timing_moves_the_line_and_those_after_it() {
        let line = |t_ms| LyricLine::new(t_ms, "la");
        let mut lyrics = Lyrics {
            synced: vec![line(1_000), line(5_000), line(9_000)],
            plain: None,
        };
        assert!(lyrics.sync_from(6.0));
        let times: Vec<i64> = lyrics.synced.iter().map(|l| l.t_ms).collect();
        assert_eq!(times, [1_000, 6_000, 10_000]);
    }

    #[test]
    fn word_timed_wipe_follows_the_words() {
        let mut line = LyricLine::new(1_000, "go now");
        line.words = [(0, 1_000, "go "), (2_000, 3_000, "now")]
            .map(|(start_ms, end_ms, text)| LyricWord {
                start_ms,
                end_ms,
                text: text.into(),
            })
            .to_vec();
        let lyrics = Lyrics {
            synced: vec![line],
            plain: None,
        };
        assert_eq!(lyrics.sung_chars(1.5), Some(1.5));
        // Waits at the end of a word until the next one starts.
        assert_eq!(lyrics.sung_chars(2.5), Some(3.0));
        assert_eq!(lyrics.sung_chars(3.5), Some(4.5));
        assert_eq!(lyrics.line_progress(9.0), 1.0);
        assert!(lyrics.is_animating(2.5));
    }

    #[test]
    fn countdown_before_intro_and_breaks_only() {
        let line = |t_ms, text: &str| LyricLine::new(t_ms, text);
        let lyrics = Lyrics {
            synced: vec![
                line(8_000, "one"),
                line(11_000, "two"),
                line(14_000, ""),
                line(22_000, "three"),
                line(40_000, "four"),
            ],
            plain: None,
        };
        assert_eq!(lyrics.countdown(4.0), None);
        assert_eq!(lyrics.countdown(5.1), Some(3));
        assert_eq!(lyrics.countdown(7.5), Some(1));
        assert_eq!(lyrics.countdown(8.0), None);
        // Lines that follow each other closely are not counted in.
        assert_eq!(lyrics.countdown(10.0), None);
        assert_eq!(lyrics.countdown(20.5), Some(2));
        assert_eq!(lyrics.countdown(38.5), Some(2));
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
