//! The song queue: adding/removing songs, and their order: fair round-robin, or
//! first come, first served while the auto queue is on.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use tokio_util::sync::CancellationToken;

use super::auto_queue::{AUTO_OWNER_ID, AUTO_OWNER_NAME};
use super::pipeline::{prepare_song, song_log};
use super::{DESKTOP_CLIENT_ID, DESKTOP_OWNER_NAME, Shared};
use crate::model::{MAX_KEY, PlayMode, SearchResult, Song, SongStatus};
use crate::youtube;

const MAX_CLIENT_ID_LEN: usize = 128;
const MAX_NAME_CHARS: usize = 20;
const MAX_TITLE_CHARS: usize = 180;
const MAX_ARTIST_CHARS: usize = 100;
/// Times a song refused by YouTube goes to the back of the queue before it fails.
const MAX_DEFERRALS: u32 = 3;
/// Pause before a refused song is tried again, for when nothing else is waiting.
const DEFER_COOLDOWN: Duration = Duration::from_secs(20);

#[derive(Default)]
pub struct Inner {
    pub pending: Vec<Song>,
    pub current: Option<Song>,
    /// owner_id -> sequence number of the last time that owner got a song started.
    pub last_played: HashMap<String, u64>,
    pub play_seq: u64,
    pub add_seq: u64,
    pub boost_seq: u64,
    pub defer_seq: u64,
    /// Songs people picked play in the order they were added instead of their
    /// owners taking turns. On together with the auto queue.
    pub first_come: bool,
    /// Cancellation tokens of songs being prepared, by song id.
    pub jobs: HashMap<String, CancellationToken>,
}

impl Inner {
    /// The song to show: the one playing, or the ready one the director is about
    /// to start. Without the latter, the idle screen flashes between two songs.
    pub fn on_stage(&self) -> Option<&Song> {
        self.current
            .as_ref()
            .or_else(|| pick_candidate(self).map(|i| &self.pending[i]))
    }

    /// Waiting songs in playing order, without the one on stage.
    pub fn waiting(&self) -> Vec<&Song> {
        let on_stage = self.on_stage().map(|s| s.id.as_str());
        let mut songs = rr_order(self);
        songs.retain(|s| Some(s.id.as_str()) != on_stage);
        songs
    }

    /// The song that would follow the one playing if that ended now: the ready
    /// one the director would pick, otherwise the first one waiting.
    pub fn up_next(&self) -> Option<&Song> {
        self.current.as_ref()?;
        match pick_candidate(self) {
            Some(i) => Some(&self.pending[i]),
            None => rr_order(self).into_iter().next(),
        }
    }

    /// Number of songs an owner has waiting (failed ones do not count).
    pub fn owner_pending(&self, owner_id: &str) -> usize {
        self.pending
            .iter()
            .filter(|s| s.owner_id == owner_id && !s.status.is_failed())
            .count()
    }

    /// Record that an owner's song started, moving them to the back of the round.
    pub fn mark_played(&mut self, owner_id: &str) {
        self.play_seq += 1;
        self.last_played.insert(owner_id.to_string(), self.play_seq);
    }

    /// Move a pending song YouTube refused behind all others, to be prepared
    /// again by the returned job. `None` when it is gone or out of retries.
    pub fn defer(&mut self, song_id: &str) -> Option<CancellationToken> {
        let song = self
            .pending
            .iter_mut()
            .find(|s| s.id == song_id && s.deferrals < MAX_DEFERRALS)?;
        self.defer_seq += 1;
        song.deferred = Some(self.defer_seq);
        song.deferrals += 1;
        song.boost = None;
        song.status = SongStatus::Queued;
        song.progress_pct = None;
        song.prep_started = None;
        let token = CancellationToken::new();
        self.jobs.insert(song_id.to_string(), token.clone());
        Some(token)
    }

    fn last_played_seq(&self, owner_id: &str) -> u64 {
        self.last_played.get(owner_id).copied().unwrap_or(0)
    }
}

impl Song {
    /// Added by the auto queue or the radio, not by a person.
    pub fn is_auto(&self) -> bool {
        self.owner_id == AUTO_OWNER_ID
    }

    /// Plays only when nobody's song is waiting. The host moving it to the front
    /// makes it a choice like any other.
    pub(super) fn is_filler(&self) -> bool {
        self.is_auto() && self.boost.is_none()
    }
}

/// Trimmed text limited to `max` characters, or `fallback` when blank.
fn clip_or(raw: &str, max: usize, fallback: &str) -> String {
    match raw.trim() {
        "" => fallback.to_string(),
        text => text.chars().take(max).collect(),
    }
}

pub(super) fn clean_name(raw: &str) -> String {
    let name: String = raw
        .trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_NAME_CHARS)
        .collect();
    name.trim().to_string()
}

/// The id and name of somebody who asks for songs.
pub(super) fn check_owner(client_id: &str, raw_name: &str) -> Result<(String, String), String> {
    let client_id = client_id.trim();
    if client_id.is_empty() || client_id.len() > MAX_CLIENT_ID_LEN {
        return Err("ไม่พบรหัสอุปกรณ์ผู้ใช้ กรุณารีเฟรชหน้าเว็บ".to_string());
    }
    let owner_name = clean_name(raw_name);
    if owner_name.is_empty() {
        return Err("กรุณาตั้งชื่อเล่นก่อนเพิ่มเพลง".to_string());
    }
    Ok((client_id.to_string(), owner_name))
}

impl Shared {
    /// Prepare a song again after `Inner::defer` moved it to the back.
    pub(super) fn retry_deferred(self: &Arc<Self>, song_id: &str, token: CancellationToken) {
        song_log(song_id, "YouTube ยังปฏิเสธ — ย้ายไปท้ายคิวแล้วจะลองใหม่เอง");
        let (shared, song_id) = (self.clone(), song_id.to_string());
        self.spawn_bg(async move {
            tokio::select! {
                _ = token.cancelled() => {}
                _ = tokio::time::sleep(DEFER_COOLDOWN) => {}
            }
            prepare_song(shared, song_id, token).await;
        });
    }

    /// Validate user + metadata, enforce the per-user limit, and schedule
    /// preparation. The same video may be queued more than once. Returns the new
    /// song's id.
    pub fn enqueue(
        self: &Arc<Self>,
        client_id: &str,
        raw_name: &str,
        meta: SearchResult,
        mode: PlayMode,
        key: i32,
    ) -> Result<String, String> {
        self.enqueue_with_limit(
            client_id,
            raw_name,
            meta,
            (mode, key),
            Some(self.queue_limit()).filter(|limit| *limit > 0),
        )
    }

    /// Add a song directly from the desktop app. The host machine is not bound by
    /// the per-person queue limit (other fairness rules still apply).
    pub fn enqueue_desktop(
        self: &Arc<Self>,
        meta: SearchResult,
        mode: PlayMode,
        key: i32,
    ) -> Result<String, String> {
        self.enqueue_with_limit(
            DESKTOP_CLIENT_ID,
            DESKTOP_OWNER_NAME,
            meta,
            (mode, key),
            None,
        )
    }

    /// Add a song the auto queue found.
    pub(super) fn enqueue_auto(self: &Arc<Self>, meta: SearchResult) -> Result<String, String> {
        let how = (PlayMode::Karaoke, 0);
        self.enqueue_with_limit(AUTO_OWNER_ID, AUTO_OWNER_NAME, meta, how, None)
    }

    pub(super) fn enqueue_with_limit(
        self: &Arc<Self>,
        client_id: &str,
        raw_name: &str,
        meta: SearchResult,
        (mode, key): (PlayMode, i32),
        limit: Option<usize>,
    ) -> Result<String, String> {
        let (client_id, owner_name) = check_owner(client_id, raw_name)?;
        let meta = if mode == PlayMode::Midi {
            self.midi_song(meta.video_id.trim())?
        } else {
            meta
        };
        let video_id = meta.video_id.trim().to_string();
        if mode != PlayMode::Midi && !youtube::is_valid_video_id(&video_id) {
            return Err("รหัสวิดีโอ YouTube ไม่ถูกต้อง".to_string());
        }
        if let Some(error) = youtube::too_long_error(meta.duration_secs) {
            return Err(error);
        }

        let id = uuid::Uuid::new_v4().to_string();
        let mut song = Song {
            workdir: self.config.cache_root.join(&id),
            id: id.clone(),
            url: match mode {
                PlayMode::Midi => video_id.clone(),
                _ => format!("https://www.youtube.com/watch?v={video_id}"),
            },
            video_id,
            title: clip_or(&meta.title, MAX_TITLE_CHARS, "ไม่ทราบชื่อเพลง"),
            artist: clip_or(
                &meta.artist,
                MAX_ARTIST_CHARS,
                if mode == PlayMode::Midi {
                    ""
                } else {
                    "YouTube"
                },
            ),
            duration_secs: meta.duration_secs.filter(|d| d.is_finite() && *d > 0.0),
            owner_id: client_id.clone(),
            owner_name,
            added_seq: 0,
            mode,
            status: SongStatus::Queued,
            stems: None,
            beats: Arc::default(),
            lyrics: Arc::default(),
            translation: None,
            lyrics_loading: false,
            key: key.clamp(-MAX_KEY, MAX_KEY),
            lyrics_offset_ms: 0,
            lyrics_heard: None,
            boost: None,
            deferred: None,
            deferrals: 0,
            progress_pct: None,
            prep_started: None,
        };
        let token = CancellationToken::new();
        {
            let mut inner = self.inner.lock().unwrap();
            // Let the owner retry a failed song: drop their failed entry for the
            // same video (its files were deleted when it failed).
            inner.pending.retain(|s| {
                !(s.status.is_failed()
                    && s.owner_id == song.owner_id
                    && s.video_id == song.video_id)
            });
            if let Some(limit) = limit
                && inner.owner_pending(&client_id) >= limit
            {
                return Err(format!("คุณเพิ่มเพลงครบ {limit} เพลงแล้ว — รอเพลงในคิวเล่นก่อนนะ"));
            }
            inner.add_seq += 1;
            song.added_seq = inner.add_seq;
            inner.pending.push(song);
            inner.jobs.insert(id.clone(), token.clone());
        }
        self.spawn_bg(prepare_song(self.clone(), id.clone(), token));
        self.notify.notify_one();
        Ok(id)
    }

    /// Remove a pending/failed song. Only the owner may remove it unless `admin`.
    pub fn remove_song(
        &self,
        requester_id: &str,
        song_id: &str,
        admin: bool,
    ) -> Result<(), String> {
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
}

/// Indexes of an owner's waiting songs in the order they will be sung. Songs the
/// host moved to the front are not part of it.
pub fn owner_order(inner: &Inner, owner_id: &str) -> Vec<usize> {
    let mut mine: Vec<usize> = (0..inner.pending.len())
        .filter(|&i| {
            let song = &inner.pending[i];
            song.owner_id == owner_id && !song.status.is_failed() && song.boost.is_none()
        })
        .collect();
    mine.sort_by_key(|&i| (inner.pending[i].deferred, inner.pending[i].added_seq));
    mine
}

/// Non-failed pending songs in playing order: the host's "play next" songs, then
/// fair round-robin (owners take turns; FIFO within owner) or, with
/// `Inner::first_come`, as they were added, then the songs YouTube refused, and
/// last those of the auto queue.
pub fn rr_order(inner: &Inner) -> Vec<&Song> {
    let (mut out, mut remaining): (Vec<&Song>, Vec<&Song>) = inner
        .pending
        .iter()
        .filter(|s| !s.status.is_failed())
        .partition(|s| s.boost.is_some());
    out.sort_by_key(|s| std::cmp::Reverse(s.boost));
    let mut last: HashMap<&str, u64> = inner
        .last_played
        .iter()
        .map(|(owner, seq)| (owner.as_str(), *seq))
        .collect();
    let mut seq = inner.play_seq;
    while let Some(next) = (0..remaining.len()).min_by_key(|&i| {
        let song = remaining[i];
        (
            song.is_filler(),
            song.deferred,
            if inner.first_come {
                0
            } else {
                last.get(song.owner_id.as_str()).copied().unwrap_or(0)
            },
            song.added_seq,
        )
    }) {
        let song = remaining.remove(next);
        seq += 1;
        last.insert(&song.owner_id, seq);
        out.push(song);
    }
    out
}

/// Songs kept prepared ahead of the one playing, counted from the front of the
/// queue. Those already prepared count too, so a long playlist is downloaded as
/// it is sung and not all at once.
const PREP_WINDOW: usize = 4;

/// Whether a song is close enough to its turn to be downloaded. Preparing in
/// playing order keeps one person's long playlist from delaying everyone else.
pub fn is_prep_turn(inner: &Inner, song_id: &str) -> bool {
    rr_order(inner)
        .into_iter()
        .take(PREP_WINDOW)
        .any(|s| s.id == song_id)
}

/// Index of the ready song to start: a "play next" song if there is one,
/// otherwise the one whose owner has waited longest. A song of the auto queue
/// does not overtake one somebody picked that is still being prepared, unless
/// YouTube refused that one. With `Inner::first_come`, neither does a later song
/// of somebody else.
pub fn pick_candidate(inner: &Inner) -> Option<usize> {
    let is_coming = |s: &Song| !s.is_filler() && !s.status.is_failed() && s.deferred.is_none();
    let someone_waits = inner.pending.iter().any(is_coming);
    // The first song still being prepared that later ones have to wait for.
    let awaited = inner
        .pending
        .iter()
        .filter(|s| inner.first_come && is_coming(s) && s.boost.is_none() && !s.status.is_ready())
        .map(|s| s.added_seq)
        .min();
    let must_wait = |s: &Song| {
        s.boost.is_none()
            && awaited.is_some_and(|first| s.deferred.is_some() || s.added_seq > first)
    };
    inner
        .pending
        .iter()
        .enumerate()
        .filter(|(_, s)| s.status.is_ready() && !(s.is_filler() && someone_waits) && !must_wait(s))
        .min_by_key(|(_, s)| {
            (
                std::cmp::Reverse(s.boost),
                s.is_filler(),
                s.deferred,
                if inner.first_come {
                    0
                } else {
                    inner.last_played_seq(&s.owner_id)
                },
                s.added_seq,
            )
        })
        .map(|(i, _)| i)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    pub(in crate::state) fn song(seq: u64, owner: &str, status: SongStatus) -> Song {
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
            stems: None,
            beats: Arc::default(),
            lyrics: Arc::default(),
            translation: None,
            lyrics_loading: false,
            key: 0,
            lyrics_offset_ms: 0,
            lyrics_heard: None,
            boost: None,
            deferred: None,
            deferrals: 0,
            progress_pct: None,
            prep_started: None,
        }
    }

    fn inner_with(songs: Vec<Song>) -> Inner {
        Inner {
            pending: songs,
            ..Inner::default()
        }
    }

    #[test]
    fn songs_of_the_auto_queue_wait_for_everyone() {
        let mut inner = inner_with(vec![
            song(1, AUTO_OWNER_ID, SongStatus::Ready),
            song(2, AUTO_OWNER_ID, SongStatus::Ready),
            song(3, "a", SongStatus::Downloading),
            song(4, "a", SongStatus::Queued),
        ]);
        let order =
            |inner: &Inner| -> Vec<u64> { rr_order(inner).iter().map(|s| s.added_seq).collect() };
        assert_eq!(order(&inner), [3, 4, 1, 2]);
        assert_eq!(pick_candidate(&inner), None);
        inner.pending[2].status = SongStatus::Ready;
        assert_eq!(pick_candidate(&inner), Some(2));
        // Refused or failed songs do not hold up the music.
        inner.pending[2].status = SongStatus::Failed("x".into());
        inner.pending[3].deferred = Some(1);
        assert_eq!(pick_candidate(&inner), Some(0));
        inner.pending[3].status = SongStatus::Ready;
        assert_eq!(pick_candidate(&inner), Some(3));
        // The host asked for this one.
        inner.pending[1].boost = Some(1);
        assert_eq!(pick_candidate(&inner), Some(1));
        assert_eq!(order(&inner), [2, 4, 1]);
    }

    #[test]
    fn first_come_is_first_served_with_the_auto_queue() {
        let mut inner = inner_with(vec![
            song(1, AUTO_OWNER_ID, SongStatus::Ready),
            song(2, "a", SongStatus::Downloading),
            song(3, "a", SongStatus::Ready),
            song(4, "b", SongStatus::Ready),
        ]);
        // a has sung already and b has not, so taking turns puts b first.
        inner.last_played.insert("a".into(), 1);
        inner.play_seq = 1;
        let order =
            |inner: &Inner| -> Vec<u64> { rr_order(inner).iter().map(|s| s.added_seq).collect() };
        assert_eq!(order(&inner), [4, 2, 3, 1]);
        assert_eq!(pick_candidate(&inner), Some(3));

        inner.first_come = true;
        assert_eq!(order(&inner), [2, 3, 4, 1]);
        assert_eq!(pick_candidate(&inner), None, "a's song is waited for");
        inner.pending[1].status = SongStatus::Ready;
        assert_eq!(pick_candidate(&inner), Some(1));
        // A failed or refused song holds nobody up.
        inner.pending[1].status = SongStatus::Failed("x".into());
        assert_eq!(pick_candidate(&inner), Some(2));
        inner.pending[1].status = SongStatus::Queued;
        inner.pending[1].deferred = Some(1);
        assert_eq!(pick_candidate(&inner), Some(2));
        // The host's choice does not wait for anyone.
        inner.pending[1].deferred = None;
        inner.pending[3].boost = Some(1);
        assert_eq!(pick_candidate(&inner), Some(3));
    }

    #[test]
    fn preparation_follows_playing_order() {
        let mut inner = Inner::default();
        for seq in 1..=8 {
            inner.pending.push(song(seq, "a", SongStatus::Queued));
        }
        inner.pending.push(song(9, "b", SongStatus::Queued));
        // b's only song plays second, so it is prepared ahead of a's playlist.
        assert!(is_prep_turn(&inner, "id-9"));
        assert!(is_prep_turn(&inner, "id-3"));
        assert!(!is_prep_turn(&inner, "id-4"));
        // Downloading the first ones does not start the next...
        for ready in &mut inner.pending {
            if ["id-1", "id-2", "id-3", "id-9"].contains(&ready.id.as_str()) {
                ready.status = SongStatus::Ready;
            }
        }
        assert!(!is_prep_turn(&inner, "id-4"));
        // ...but singing one does, and so does one that failed.
        inner.pending.remove(0);
        inner.mark_played("a");
        assert!(is_prep_turn(&inner, "id-4"));
        assert!(!is_prep_turn(&inner, "id-5"));
        inner.pending[0].status = SongStatus::Failed("x".into());
        assert!(is_prep_turn(&inner, "id-5"));
        // A song moved to the front is prepared right away.
        assert!(!is_prep_turn(&inner, "id-8"));
        inner.pending[6].boost = Some(1);
        assert!(is_prep_turn(&inner, "id-8"));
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
        let order: Vec<&str> = rr_order(&inner)
            .iter()
            .map(|s| s.owner_id.as_str())
            .collect();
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
    fn play_next_jumps_the_round_without_changing_it() {
        let mut inner = inner_with(vec![
            song(1, "A", SongStatus::Ready),
            song(2, "B", SongStatus::Ready),
            song(3, "A", SongStatus::Ready),
        ]);
        inner.pending[2].boost = Some(1);
        let order: Vec<&str> = rr_order(&inner).iter().map(|s| s.id.as_str()).collect();
        assert_eq!(order, vec!["id-3", "id-1", "id-2"]);
        assert_eq!(inner.pending[pick_candidate(&inner).unwrap()].id, "id-3");
        // Still preparing: do not leave the room in silence.
        inner.pending[2].status = SongStatus::Downloading;
        assert_eq!(inner.pending[pick_candidate(&inner).unwrap()].id, "id-1");
    }

    #[test]
    fn refused_song_waits_behind_everyone_then_fails() {
        let mut inner = inner_with(vec![
            song(1, "A", SongStatus::Ready),
            song(2, "B", SongStatus::Ready),
            song(3, "B", SongStatus::Ready),
        ]);
        inner.pending[0].boost = Some(1);
        // B already sang, so A would normally be next.
        inner.last_played.insert("B".into(), 1);
        inner.play_seq = 1;
        assert!(inner.defer("id-1").is_some());
        assert!(inner.jobs.contains_key("id-1"));
        let order: Vec<&str> = rr_order(&inner).iter().map(|s| s.id.as_str()).collect();
        assert_eq!(order, vec!["id-2", "id-3", "id-1"]);
        inner.pending[0].status = SongStatus::Ready;
        assert_eq!(inner.pending[pick_candidate(&inner).unwrap()].id, "id-2");
        // It still plays once the others are gone.
        inner.pending.truncate(1);
        assert_eq!(pick_candidate(&inner), Some(0));

        for _ in 1..MAX_DEFERRALS {
            assert!(inner.defer("id-1").is_some());
        }
        assert!(inner.defer("id-1").is_none());
        assert!(inner.defer("missing").is_none());
    }

    #[test]
    fn next_ready_song_is_on_stage_as_soon_as_the_last_one_ends() {
        let mut inner = inner_with(vec![
            song(2, "A", SongStatus::Downloading),
            song(3, "B", SongStatus::Ready),
        ]);
        let ids = |inner: &Inner| {
            let waiting: Vec<String> = inner.waiting().iter().map(|s| s.id.clone()).collect();
            (inner.on_stage().map(|s| s.id.clone()), waiting)
        };
        let both = vec!["id-2".to_string(), "id-3".to_string()];
        inner.current = Some(song(1, "A", SongStatus::Ready));
        assert_eq!(ids(&inner), (Some("id-1".into()), both.clone()));
        inner.current = None;
        assert_eq!(ids(&inner), (Some("id-3".into()), vec!["id-2".into()]));
        // Nothing is ready: the stage is empty and both still wait.
        inner.pending[1].status = SongStatus::Queued;
        assert_eq!(ids(&inner), (None, both));
    }

    #[test]
    fn announces_the_song_that_will_really_play() {
        let mut inner = inner_with(vec![
            song(2, "A", SongStatus::Downloading),
            song(3, "B", SongStatus::Ready),
        ]);
        let next = |inner: &Inner| inner.up_next().map(|s| s.id.clone());
        // Nothing is playing, so there is nothing to follow.
        assert_eq!(next(&inner), None);
        inner.current = Some(song(1, "C", SongStatus::Ready));
        assert_eq!(next(&inner), Some("id-3".into()));
        inner.pending[0].status = SongStatus::Ready;
        assert_eq!(next(&inner), Some("id-2".into()));
        for waiting in &mut inner.pending {
            waiting.status = SongStatus::Queued;
        }
        assert_eq!(next(&inner), Some("id-2".into()));
        for waiting in &mut inner.pending {
            waiting.status = SongStatus::Failed("x".into());
        }
        assert_eq!(next(&inner), None);
    }

    #[test]
    fn wait_for_ready_before_starting_queued_song() {
        let inner = inner_with(vec![
            song(1, "A", SongStatus::Queued),
            song(2, "B", SongStatus::Downloading),
        ]);
        assert!(pick_candidate(&inner).is_none());
    }
}
