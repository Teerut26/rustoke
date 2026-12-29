//! Songs to suggest while nobody has picked one: some like those sung lately,
//! and what is popular now. Both come from YouTube Music.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tokio::sync::Notify;

use super::{HistoryEntry, RETRY, Shared};
use crate::lyrics::matching::normalize;
use crate::model::{PlayMode, SearchResult};
use crate::youtube::too_long_error;

/// Songs kept in each list. Screens show a few of them at a time.
const MAX_SONGS: usize = 30;
/// Songs sung last that `similar` follows.
const SEEDS: usize = 5;
/// Songs of music videos looked up at the same time.
const LOOKUPS: usize = 6;
const HITS_TTL: Duration = Duration::from_secs(6 * 3600);

#[derive(Clone, Debug, Default, Serialize)]
pub struct Recommendations {
    /// Changes with the lists, also across restarts. 0 before there are any.
    pub rev: u64,
    /// Songs not sung yet that go with the ones sung last.
    pub similar: Vec<SearchResult>,
    /// Played most now, in the country this machine is in.
    pub hits: Vec<SearchResult>,
}

#[derive(Default)]
pub(super) struct Recommend {
    lists: Mutex<Arc<Recommendations>>,
    failed: AtomicBool,
    /// Wakes the task when the history changes.
    pub(super) history_changed: Notify,
}

impl Recommend {
    fn update(&self, change: impl FnOnce(&mut Recommendations)) {
        let mut slot = self.lists.lock().unwrap();
        let mut lists = Recommendations::clone(&slot);
        change(&mut lists);
        let ids = |songs: &[SearchResult]| -> Vec<String> {
            songs.iter().map(|s| s.video_id.clone()).collect()
        };
        if ids(&lists.similar) == ids(&slot.similar) && ids(&lists.hits) == ids(&slot.hits) {
            return;
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as u64);
        lists.rev = now.max(slot.rev + 1);
        *slot = Arc::new(lists);
    }
}

/// Tells songs apart by name, as one song can have several videos.
pub(super) fn name_key(title: &str, artist: &str) -> String {
    format!("{}\n{}", normalize(title), normalize(artist))
}

fn is_backing_track(title: &str) -> bool {
    let title = title.to_lowercase();
    ["karaoke", "instrumental", "คาราโอเกะ"]
        .iter()
        .any(|word| title.contains(word))
}

/// The songs sung last, newest first, each once.
fn seeds(history: &[HistoryEntry]) -> Vec<&HistoryEntry> {
    let mut seen = HashSet::new();
    history
        .iter()
        .filter(|e| seen.insert(name_key(&e.title, &e.artist)))
        .take(SEEDS)
        .collect()
}

/// Songs not to suggest, by video and by name.
#[derive(Clone, Default)]
pub(super) struct Known {
    ids: HashSet<String>,
    names: HashSet<String>,
}

impl Known {
    /// Returns false when the song was known already.
    pub(super) fn add(&mut self, video_id: &str, title: &str, artist: &str) -> bool {
        let new_id = self.ids.insert(video_id.to_string());
        let new_name = self.names.insert(name_key(title, artist));
        new_id && new_name
    }

    pub(super) fn forget(&mut self, video_id: &str, title: &str, artist: &str) {
        self.ids.remove(video_id);
        self.names.remove(&name_key(title, artist));
    }

    fn sung(history: &[HistoryEntry]) -> Self {
        let mut known = Self::default();
        for e in history {
            known.add(&e.video_id, &e.title, &e.artist);
        }
        known
    }
}

/// One song of each list in turn, up to `max`, leaving out repeats and `known` ones.
pub(super) fn blend(lists: &[&[SearchResult]], mut known: Known, max: usize) -> Vec<SearchResult> {
    let longest = lists.iter().map(|list| list.len()).max().unwrap_or(0);
    (0..longest)
        .flat_map(|i| lists.iter().filter_map(move |list| list.get(i)))
        .filter(|s| too_long_error(s.duration_secs).is_none() && !is_backing_track(&s.title))
        .filter(|s| known.add(&s.video_id, &s.title, &s.artist))
        .take(max)
        .cloned()
        .collect()
}

impl Shared {
    pub fn recommendations(&self) -> Arc<Recommendations> {
        self.recommend.lists.lock().unwrap().clone()
    }

    /// The last try to get recommendations did not fully work out.
    pub fn recommendations_failed(&self) -> bool {
        self.recommend.failed.load(Ordering::Relaxed)
    }

    /// The song a queued or sung one is on YouTube Music. None if it is not there.
    pub(super) async fn song_id(
        self: &Arc<Self>,
        mode: PlayMode,
        meta: &SearchResult,
    ) -> Result<Option<String>, String> {
        if mode == PlayMode::Karaoke {
            return Ok(Some(meta.video_id.clone()));
        }
        // A video or a MIDI file: go by the song it is of.
        match self.song_for(meta).await {
            Ok(song) => Ok(Some(song.video_id)),
            Err(e) if e.starts_with("ไม่พบ") => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// Songs that go with a queued or sung one. None if YouTube Music does not have it.
    pub(super) async fn songs_like(
        self: &Arc<Self>,
        mode: PlayMode,
        meta: &SearchResult,
    ) -> Result<Vec<SearchResult>, String> {
        match self.song_id(mode, meta).await? {
            Some(id) => Ok(self.ytm.radio(&id, None).await?.songs),
            None => Ok(Vec::new()),
        }
    }

    /// The songs music videos are of, without those that have none. An error if
    /// there are none at all.
    pub(super) async fn songs_of(
        self: &Arc<Self>,
        videos: &[SearchResult],
    ) -> Result<Vec<SearchResult>, String> {
        let mut songs = Vec::new();
        let mut error = None;
        for videos in videos.chunks(LOOKUPS) {
            let lookups: Vec<_> = videos
                .iter()
                .map(|video| {
                    let (shared, video) = (self.clone(), video.clone());
                    tokio::spawn(async move { shared.song_for(&video).await })
                })
                .collect();
            for lookup in lookups {
                match lookup.await {
                    Ok(Ok(song)) => songs.push(song),
                    Ok(Err(e)) => error = Some(e),
                    Err(e) => error = Some(e.to_string()),
                }
            }
        }
        match error {
            Some(error) if songs.is_empty() => Err(error),
            _ => Ok(songs),
        }
    }

    /// `radios` keeps the songs like each seed, so that only new seeds are asked for.
    async fn refresh_similar(
        self: &Arc<Self>,
        radios: &mut HashMap<String, Vec<SearchResult>>,
    ) -> Result<(), String> {
        let history = self.history.lock().unwrap().newest(usize::MAX);
        let seeds = seeds(&history);
        radios.retain(|id, _| seeds.iter().any(|seed| seed.video_id == *id));
        let mut result = Ok(());
        for seed in &seeds {
            if radios.contains_key(&seed.video_id) {
                continue;
            }
            match self.songs_like(seed.mode, &seed.meta()).await {
                Ok(songs) => {
                    radios.insert(seed.video_id.clone(), songs);
                }
                Err(e) => result = Err(e),
            }
        }
        let lists: Vec<&[SearchResult]> = seeds
            .iter()
            .filter_map(|seed| radios.get(&seed.video_id).map(Vec::as_slice))
            .collect();
        let similar = blend(&lists, Known::sung(&history), MAX_SONGS);
        // The history may have been cleared meanwhile; the next round, already due, sees that.
        self.recommend.update(|lists| lists.similar = similar);
        result
    }

    /// The charts list music videos. Their songs are looked up here rather than when one is
    /// added, so that what is shown is what will be sung.
    async fn refresh_hits(self: &Arc<Self>) -> Result<(), String> {
        let chart = blend(&[&self.ytm.hits().await?], Known::default(), MAX_SONGS);
        // A few videos have no song; without any, something else is wrong.
        let songs = self.songs_of(&chart).await?;
        if songs.is_empty() {
            return Err("ชาร์ตเพลงฮิตว่างเปล่า".to_string());
        }
        let hits = blend(&[&songs], Known::default(), MAX_SONGS);
        self.recommend.update(|lists| lists.hits = hits);
        Ok(())
    }
}

/// Keeps the recommendations in step with the history and the charts.
pub async fn recommend_loop(shared: Arc<Shared>) {
    let mut radios = HashMap::new();
    let mut hits_due = Instant::now();
    loop {
        let refresh = async {
            tokio::join!(shared.refresh_similar(&mut radios), async {
                if Instant::now() < hits_due {
                    return Ok(());
                }
                shared.refresh_hits().await?;
                hits_due = Instant::now() + HITS_TTL;
                Ok::<(), String>(())
            })
        };
        let (similar, hits) = tokio::select! {
            _ = shared.shutdown.cancelled() => return,
            done = refresh => done,
        };
        let error = similar.and(hits).err();
        if let Some(e) = &error {
            eprintln!("[recommend] โหลดเพลงแนะนำไม่สำเร็จ: {e}");
        }
        shared
            .recommend
            .failed
            .store(error.is_some(), Ordering::Relaxed);
        let wait = match error {
            Some(_) => RETRY,
            None => hits_due.saturating_duration_since(Instant::now()),
        };
        tokio::select! {
            _ = shared.shutdown.cancelled() => return,
            _ = shared.recommend.history_changed.notified() => {}
            _ = tokio::time::sleep(wait) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song(id: &str) -> SearchResult {
        SearchResult {
            video_id: id.to_string(),
            title: format!("เพลง {id}"),
            artist: "Palmy".to_string(),
            duration_secs: Some(200.0),
            song: true,
        }
    }

    fn sung(id: &str) -> HistoryEntry {
        let song = song(id);
        HistoryEntry {
            id: format!("queue-{id}"),
            video_id: song.video_id,
            title: song.title,
            artist: song.artist,
            duration_secs: song.duration_secs,
            owner_name: String::new(),
            mode: PlayMode::Karaoke,
            key: 0,
            played_at: 0,
        }
    }

    fn ids(songs: &[SearchResult]) -> Vec<&str> {
        songs.iter().map(|s| s.video_id.as_str()).collect()
    }

    #[test]
    fn lists_take_turns_without_repeats_or_sung_songs() {
        let one = [song("a"), song("b"), song("c")];
        let two = [song("x"), song("a"), song("y")];
        let mut other_video = song("z");
        other_video.title = "เพลง b".to_string();
        let three = [other_video];
        let found = blend(&[&one, &two, &three], Known::sung(&[sung("x")]), 9);
        assert_eq!(ids(&found), ["a", "z", "c", "y"]);
    }

    #[test]
    fn songs_that_cannot_be_sung_are_left_out() {
        let mut long = song("long");
        long.duration_secs = Some(100_000.0);
        let mut backing = song("backing");
        backing.title = "เพลง (Karaoke Version)".to_string();
        let list = [long, backing, song("a")];
        assert_eq!(ids(&blend(&[&list], Known::default(), 9)), ["a"]);
        let many: Vec<_> = (0..90).map(|i| song(&i.to_string())).collect();
        assert_eq!(
            blend(&[&many], Known::default(), MAX_SONGS).len(),
            MAX_SONGS
        );
    }

    #[test]
    fn seeds_are_the_last_different_songs() {
        let history: Vec<_> = ["a", "a", "b", "c", "a", "d", "e", "f"].map(sung).into();
        let found: Vec<_> = seeds(&history).iter().map(|e| &e.video_id[..]).collect();
        assert_eq!(found, ["a", "b", "c", "d", "e"]);
    }

    #[test]
    fn the_revision_changes_only_with_the_lists() {
        let recommend = Recommend::default();
        let rev = || recommend.lists.lock().unwrap().rev;
        recommend.update(|lists| lists.hits.clear());
        assert_eq!(rev(), 0);
        recommend.update(|lists| lists.hits = vec![song("a")]);
        let first = rev();
        assert!(first > 0);
        recommend.update(|lists| lists.hits = vec![song("a")]);
        assert_eq!(rev(), first);
        recommend.update(|lists| lists.similar = vec![song("b")]);
        assert!(rev() > first);
    }

    #[tokio::test]
    #[ignore = "hits live YouTube network"]
    async fn live_hits_have_songs_to_sing() {
        let (engine, _host) = crate::audio::init_null_audio(None);
        let commands = tokio::sync::mpsc::unbounded_channel().0;
        let shared = Shared::new(Default::default(), engine, commands);
        shared.refresh_hits().await.unwrap();
        let hits = &shared.recommendations().hits;
        for hit in hits {
            println!("{} — {}", hit.title, hit.artist);
        }
        assert!(hits.len() > 15 && hits.iter().all(|hit| hit.song));
    }
}
