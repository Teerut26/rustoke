//! Auto queue: while it is on, songs in the style of those people picked keep
//! the queue filled, or songs like one that somebody chose for it (`radio.rs`).
//! People's own songs always go first, in the order they were added
//! (`queue::rr_order`).

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use tokio::sync::Notify;

use super::queue::Inner;
use super::radio::Station;
use super::recommend::{Known, blend, name_key};
use super::{RETRY, Shared};
use crate::config;
use crate::model::{PlayMode, SearchResult, Song};
use crate::ytm::RadioPage;

/// Songs kept waiting, those of people included.
pub const AUTO_QUEUE_SIZE: usize = 10;
pub(super) const AUTO_OWNER_ID: &str = "auto";
pub(super) const AUTO_OWNER_NAME: &str = "คิวอัตโนมัติ";
/// Pages of a radio asked for at once when they bring nothing new.
const RADIO_PAGES: usize = 4;
/// How often to look at the queue.
const POLL: Duration = Duration::from_secs(1);

pub(super) struct AutoQueue {
    on: AtomicBool,
    /// No songs could be found, or some could not be downloaded.
    failed: AtomicBool,
    /// Wakes the task when it is turned on or off.
    changed: Notify,
}

impl AutoQueue {
    pub(super) fn new(on: bool) -> Self {
        Self {
            on: AtomicBool::new(on),
            failed: AtomicBool::new(false),
            changed: Notify::new(),
        }
    }
}

/// A song somebody picked, to find others like it.
#[derive(Clone)]
struct Seed {
    mode: PlayMode,
    meta: SearchResult,
}

impl From<&Song> for Seed {
    fn from(song: &Song) -> Self {
        Self {
            mode: song.mode,
            meta: SearchResult {
                video_id: song.video_id.clone(),
                title: song.title.clone(),
                artist: song.artist.clone(),
                duration_secs: song.duration_secs,
                song: false,
            },
        }
    }
}

/// What the task remembers between looks at the queue.
#[derive(Default)]
pub(super) struct Filler {
    /// The songs people have in the queue, or the last ones they had.
    seeds: Vec<Seed>,
    /// Added last by this task; followed when the seeds have nothing new left.
    last_added: Option<Seed>,
    /// Every song that was in the queue, so that none comes back by itself.
    known: Known,
    /// Songs like each seed, by its video.
    radios: HashMap<String, Vec<SearchResult>>,
    /// `Station::rev` of the radio followed; 0 for none.
    station: u64,
    /// Songs of that radio still to be added.
    page: RadioPage,
    /// Do not add songs before this time.
    hold: Option<Instant>,
}

impl Filler {
    /// Take note of the queue. Returns the automatic songs to take out of it:
    /// failed ones, and those somebody has picked as well.
    fn observe(&mut self, inner: &Inner) -> Vec<String> {
        let songs = || inner.current.iter().chain(&inner.pending);
        let picked: Vec<&Song> = songs()
            .filter(|s| !s.is_auto() && !s.status.is_failed())
            .collect();
        if !picked.is_empty() {
            let had = |id: &str| self.seeds.iter().any(|seed| seed.meta.video_id == id);
            if picked.iter().any(|s| !had(&s.video_id)) {
                self.hold = None;
            }
            self.seeds = picked.iter().map(|s| Seed::from(*s)).collect();
        }
        for song in songs() {
            self.known.add(&song.video_id, &song.title, &song.artist);
        }
        let names: Vec<String> = picked
            .iter()
            .map(|s| name_key(&s.title, &s.artist))
            .collect();
        let mut unwanted = Vec::new();
        for song in inner.pending.iter().filter(|s| s.is_auto()) {
            if song.status.is_failed() {
                self.hold = Some(Instant::now() + RETRY);
            } else if !(song.is_filler() && names.contains(&name_key(&song.title, &song.artist))) {
                continue;
            }
            unwanted.push(song.id.clone());
        }
        unwanted
    }

    /// Follow `station` from now on, instead of another radio or the picked songs.
    fn follow(&mut self, station: Option<&Station>) {
        self.station = station.map_or(0, |s| s.rev);
        self.page = station.map(|s| s.start.clone()).unwrap_or_default();
    }

    /// Up to `count` new songs of the radio. It goes on with further pages, and
    /// after the last one with the radio of the song added last.
    async fn find_radio(
        &mut self,
        shared: &Arc<Shared>,
        station: &Station,
        count: usize,
    ) -> Result<Vec<SearchResult>, String> {
        for _ in 0..=RADIO_PAGES {
            let next = blend(&[&self.page.songs], self.known.clone(), count);
            if !next.is_empty() {
                let songs = shared.songs_of(&next).await?;
                // Not again: some have no song, and others are known by another name.
                let tried = |id: &str| next.iter().any(|s| s.video_id == id);
                self.page.songs.retain(|s| !tried(&s.video_id));
                let found = blend(&[&songs], self.known.clone(), count);
                if !found.is_empty() {
                    return Ok(found);
                }
                continue;
            }
            if let Some(page) = shared.ytm.radio_more(&self.page).await? {
                self.page = page;
                continue;
            }
            let last = self.last_added.as_ref().map(|s| s.meta.video_id.clone());
            let last = last.unwrap_or_else(|| station.song_id.clone());
            // The mix of a style ends with the id of its song.
            let style = station
                .mix()
                .and_then(|mix| mix.strip_suffix(&station.song_id));
            let mix = style.map(|style| format!("{style}{last}"));
            self.page = shared.ytm.radio(&last, mix.as_deref()).await?;
            if self.page.songs.is_empty() {
                self.page = shared.ytm.radio(&last, None).await?;
            }
        }
        Err("ไม่พบเพลงแนวเดียวกันเพิ่ม".to_string())
    }

    /// Forget what was found when the auto queue is turned off, or a radio starts
    /// or ends, so that it starts over the next time.
    fn turned_off(&mut self, removed: &[Song]) {
        for song in removed {
            self.known.forget(&song.video_id, &song.title, &song.artist);
        }
        self.last_added = None;
        self.hold = None;
        self.radios.clear();
    }

    fn fresh(&self, seeds: &[Seed], count: usize) -> Vec<SearchResult> {
        let lists: Vec<&[SearchResult]> = seeds
            .iter()
            .filter_map(|seed| self.radios.get(&seed.meta.video_id).map(Vec::as_slice))
            .collect();
        blend(&lists, self.known.clone(), count)
    }

    /// Up to `count` new songs like the seeds, taking turns between them.
    async fn find(
        &mut self,
        shared: &Arc<Shared>,
        count: usize,
    ) -> Result<Vec<SearchResult>, String> {
        let seeds = self.seeds.clone();
        self.radios
            .retain(|id, _| seeds.iter().any(|seed| seed.meta.video_id == *id));
        let mut error = self.look_up(shared, &seeds).await.err();
        let mut found = self.fresh(&seeds, count);
        if found.is_empty()
            && let Some(last) = self.last_added.clone()
        {
            let last = [last];
            error = self.look_up(shared, &last).await.err().or(error);
            found = self.fresh(&last, count);
        }
        match error {
            _ if !found.is_empty() => Ok(found),
            Some(error) => Err(error),
            None => Err("ไม่พบเพลงแนวเดียวกันเพิ่ม".to_string()),
        }
    }

    async fn look_up(&mut self, shared: &Arc<Shared>, seeds: &[Seed]) -> Result<(), String> {
        let mut result = Ok(());
        for seed in seeds {
            let id = &seed.meta.video_id;
            if self.radios.contains_key(id) {
                continue;
            }
            match shared.songs_like(seed.mode, &seed.meta).await {
                Ok(songs) => {
                    self.radios.insert(id.clone(), songs);
                }
                Err(e) => result = Err(e),
            }
        }
        result
    }

    /// Fill the queue up if songs are missing.
    async fn fill(&mut self, shared: &Arc<Shared>, station: Option<&Station>) {
        let waiting = shared.inner.lock().unwrap().waiting().len();
        let missing = AUTO_QUEUE_SIZE.saturating_sub(waiting);
        if missing == 0
            || (station.is_none() && self.seeds.is_empty())
            || self.hold.is_some_and(|until| Instant::now() < until)
        {
            return;
        }
        let found = match station {
            Some(station) => self.find_radio(shared, station, missing).await,
            None => self.find(shared, missing).await,
        };
        let songs = match found {
            Ok(songs) => songs,
            Err(e) => {
                eprintln!("[auto] หาเพลงมาเติมคิวไม่สำเร็จ: {e}");
                shared.auto_queue.failed.store(true, Ordering::Relaxed);
                self.hold = Some(Instant::now() + RETRY);
                return;
            }
        };
        shared.auto_queue.failed.store(false, Ordering::Relaxed);
        for song in songs {
            self.known.add(&song.video_id, &song.title, &song.artist);
            self.last_added = Some(Seed {
                mode: PlayMode::Karaoke,
                meta: song.clone(),
            });
            if let Err(e) = shared.enqueue_auto(song) {
                eprintln!("[auto] เติมเพลงไม่สำเร็จ: {e}");
            }
        }
    }
}

impl Shared {
    pub fn auto_queue(&self) -> bool {
        self.auto_queue.on.load(Ordering::Relaxed)
    }

    /// The last try to fill the queue did not work out; it is tried again.
    pub fn auto_queue_failed(&self) -> bool {
        self.auto_queue.failed.load(Ordering::Relaxed)
    }

    /// Persist and apply. Turning it off takes out the songs it added, except
    /// one that is playing or that the host moved to the front.
    pub fn set_auto_queue(&self, on: bool) -> Result<(), String> {
        config::save_auto_queue(on)?;
        self.switch_auto_queue(on);
        Ok(())
    }

    /// Until the app is closed. Turning it off also forgets the song it follows.
    pub(super) fn switch_auto_queue(&self, on: bool) {
        self.auto_queue.on.store(on, Ordering::Relaxed);
        self.inner.lock().unwrap().first_come = on;
        if !on {
            self.forget_station();
        }
        self.wake_auto_queue();
    }

    /// Have the task look at its settings and the radio again, at once.
    pub(super) fn wake_auto_queue(&self) {
        self.auto_queue.failed.store(false, Ordering::Relaxed);
        self.auto_queue.changed.notify_one();
    }

    pub(super) async fn auto_queue_round(self: &Arc<Self>, filler: &mut Filler) {
        let station = self.station();
        let station = station.as_ref();
        let unwanted = filler.observe(&self.inner.lock().unwrap());
        let on = self.auto_queue();
        let other_radio = station.map_or(0, |s| s.rev) != filler.station;
        if !on || other_radio {
            let added: Vec<Song> = {
                let inner = self.inner.lock().unwrap();
                let is_seed = |s: &Song| station.is_some_and(|st| st.is_seed(&s.video_id));
                let added = inner
                    .pending
                    .iter()
                    .filter(|s| s.is_filler() && !is_seed(s));
                added.cloned().collect()
            };
            for song in &added {
                let _ = self.remove_song("", &song.id, true);
            }
            filler.turned_off(&added);
            filler.follow(station);
            if !on {
                return;
            }
        }
        for id in unwanted {
            let _ = self.remove_song("", &id, true);
        }
        filler.fill(self, station).await;
    }
}

pub async fn auto_queue_loop(shared: Arc<Shared>) {
    let mut filler = Filler::default();
    loop {
        // Turning it off also stops a search under way.
        tokio::select! {
            _ = shared.shutdown.cancelled() => return,
            _ = shared.auto_queue.changed.notified() => continue,
            _ = shared.auto_queue_round(&mut filler) => {}
        }
        tokio::select! {
            _ = shared.shutdown.cancelled() => return,
            _ = shared.auto_queue.changed.notified() => {}
            _ = tokio::time::sleep(POLL) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::SongStatus;
    use crate::state::queue::tests::song;
    use crate::state::radio::tests::station;

    fn found(id: &str) -> SearchResult {
        SearchResult {
            video_id: id.to_string(),
            title: format!("เพลง {id}"),
            artist: "Palmy".to_string(),
            duration_secs: Some(200.0),
            song: true,
        }
    }

    fn shared(on: bool) -> Arc<Shared> {
        let (engine, _host) = crate::audio::init_null_audio(None);
        let commands = tokio::sync::mpsc::unbounded_channel().0;
        let shared = Shared::new(Default::default(), engine, commands);
        shared.auto_queue.on.store(on, Ordering::Relaxed);
        shared
    }

    /// Songs already looked up for the seeds, so that no network is needed.
    fn filler(radios: &[(&str, &[&str])]) -> Filler {
        Filler {
            radios: radios
                .iter()
                .map(|(seed, ids)| (seed.to_string(), ids.iter().map(|id| found(id)).collect()))
                .collect(),
            ..Filler::default()
        }
    }

    #[tokio::test]
    async fn new_songs_take_turns_between_all_picked_ones() {
        let shared = shared(true);
        let mut filler = filler(&[
            ("vid000001", &["a", "b", "c", "d"]),
            ("vid000002", &["x", "a", "y"]),
        ]);
        let inner = Inner {
            current: Some(song(1, "p", SongStatus::Ready)),
            pending: vec![song(2, "q", SongStatus::Queued)],
            ..Inner::default()
        };
        assert!(filler.observe(&inner).is_empty());
        let ids = |songs: Vec<SearchResult>| -> Vec<String> {
            songs.into_iter().map(|s| s.video_id).collect()
        };
        assert_eq!(ids(filler.find(&shared, 3).await.unwrap()), ["a", "x", "b"]);
        for id in ["a", "x", "b"] {
            let song = found(id);
            filler.known.add(&song.video_id, &song.title, &song.artist);
        }
        // With the picked songs gone, the last ones are still followed.
        assert!(filler.observe(&Inner::default()).is_empty());
        assert_eq!(ids(filler.find(&shared, 9).await.unwrap()), ["c", "y", "d"]);
    }

    #[test]
    fn songs_play_as_they_were_added_while_it_is_on() {
        let shared = shared(false);
        for on in [true, false] {
            shared.switch_auto_queue(on);
            assert_eq!(shared.inner.lock().unwrap().first_come, on);
        }
    }

    #[test]
    fn failed_and_doubled_songs_are_taken_out() {
        let mut filler = Filler::default();
        let mut double = song(2, AUTO_OWNER_ID, SongStatus::Ready);
        double.title = "Song 1".into();
        let mut inner = Inner {
            pending: vec![
                song(1, "p", SongStatus::Ready),
                double,
                song(3, AUTO_OWNER_ID, SongStatus::Ready),
            ],
            ..Inner::default()
        };
        assert_eq!(filler.observe(&inner), ["id-2"]);
        assert!(filler.hold.is_none());
        inner.pending[2].status = SongStatus::Failed("x".into());
        assert_eq!(filler.observe(&inner), ["id-2", "id-3"]);
        // Not again at once, in case there is no internet.
        assert!(filler.hold.is_some());
        inner.pending.push(song(4, "p", SongStatus::Queued));
        inner.pending.remove(2);
        filler.observe(&inner);
        assert!(filler.hold.is_none());
    }

    #[tokio::test]
    async fn turning_it_off_leaves_only_what_people_chose() {
        let shared = shared(false);
        let mut chosen = song(3, AUTO_OWNER_ID, SongStatus::Ready);
        chosen.boost = Some(1);
        shared.inner.lock().unwrap().pending = vec![
            song(1, "p", SongStatus::Ready),
            song(2, AUTO_OWNER_ID, SongStatus::Ready),
            chosen,
        ];
        shared.auto_queue_round(&mut Filler::default()).await;
        let inner = shared.inner.lock().unwrap();
        let ids: Vec<_> = inner.pending.iter().map(|s| &s.id[..]).collect();
        assert_eq!(ids, ["id-1", "id-3"]);
    }

    #[tokio::test]
    async fn it_follows_a_chosen_song_until_it_is_turned_off() {
        let shared = shared(true);
        // Nothing is downloaded.
        let _all = shared.download_sem.acquire_many(2).await.unwrap();
        let ids = |shared: &Shared| -> Vec<String> {
            let inner = shared.inner.lock().unwrap();
            let songs = inner.waiting().into_iter();
            songs.map(|s| s.video_id.clone()).collect()
        };
        let page = |prefix: char| RadioPage {
            songs: (0..30)
                .map(|i| found(&format!("{prefix}{i:010}")))
                .collect(),
            ..RadioPage::default()
        };
        shared.inner.lock().unwrap().pending = vec![
            song(1, "p", SongStatus::Queued),
            song(2, AUTO_OWNER_ID, SongStatus::Queued),
        ];
        let mut filler = Filler::default();
        *shared.radio.station.lock().unwrap() = Some(station(1, page('a')));
        shared.auto_queue_round(&mut filler).await;
        let first = ids(&shared);
        assert_eq!(first.len(), AUTO_QUEUE_SIZE);
        assert_eq!(first[0], "vid000001", "the picked song stays, and first");
        assert!(first[1..].iter().all(|id| id.starts_with('a')));

        // Nothing changes until a song has gone.
        shared.auto_queue_round(&mut filler).await;
        assert_eq!(ids(&shared), first);
        let gone = shared.inner.lock().unwrap().waiting()[1].id.clone();
        shared.remove_song("", &gone, true).unwrap();
        shared.auto_queue_round(&mut filler).await;
        assert_eq!(ids(&shared).len(), AUTO_QUEUE_SIZE);
        assert!(!ids(&shared).contains(&first[1]), "never by itself again");

        // Another style.
        *shared.radio.station.lock().unwrap() = Some(station(2, page('b')));
        shared.auto_queue_round(&mut filler).await;
        let other = ids(&shared);
        assert_eq!((other.len(), &other[0][..]), (AUTO_QUEUE_SIZE, "vid000001"));
        assert!(other[1..].iter().all(|id| id.starts_with('b')));

        shared.switch_auto_queue(false);
        assert!(shared.radio("").is_none());
        shared.auto_queue_round(&mut filler).await;
        assert_eq!(ids(&shared), ["vid000001"]);
        shared.request_shutdown();
    }

    #[tokio::test]
    #[ignore = "hits live YouTube network"]
    async fn live_queue_is_filled_and_topped_up() {
        let shared = shared(true);
        // Only the queue is looked at: nothing is downloaded.
        let _all = shared.download_sem.acquire_many(2).await.unwrap();
        let mut picked = song(1, "p", SongStatus::Ready);
        (picked.video_id, picked.title, picked.artist) =
            ("".into(), "ใจนักเลง".into(), "พงษ์สิทธิ์ คำภีร์".into());
        let songs = shared.song_for(&Seed::from(&picked).meta).await.unwrap();
        picked.video_id = songs.video_id;
        shared.inner.lock().unwrap().current = Some(picked);
        let mut filler = Filler::default();
        for _ in 0..2 {
            shared.auto_queue_round(&mut filler).await;
            let first = {
                let inner = shared.inner.lock().unwrap();
                let waiting = inner.waiting();
                for song in &waiting {
                    println!("{} — {}", song.title, song.artist);
                }
                println!();
                assert_eq!(waiting.len(), AUTO_QUEUE_SIZE);
                assert!(waiting.iter().all(|s| s.is_auto()));
                waiting[0].id.clone()
            };
            shared.remove_song("", &first, true).unwrap();
        }
        shared.request_shutdown();
    }
}
