//! Separates vocals while songs play, one segment at a time on a thread of its
//! own: the part being sung first, then the songs waiting in the queue.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::{Duration, Instant};

use super::Shared;
use super::pipeline::song_log;
use super::queue::{Inner, rr_order};
use crate::audio::StereoFrame;
use crate::config;
use crate::installer;
use crate::lyrics_sync;
use crate::model::{Song, SongStatus};
use crate::sing::client::Client;
use crate::sing::{MODELS, Model, Stems, files};

/// How long to wait before looking for work again.
const POLL: Duration = Duration::from_millis(100);
/// Pause after a failed download before it is tried again.
const RETRY: Duration = Duration::from_secs(20);
/// The worker is stopped after this long without work.
const IDLE: Duration = Duration::from_secs(120);
/// Vocal kept ready ahead of playback before the next song gets its start.
const AHEAD_SECS: f64 = 30.0;
/// Vocal wanted ahead of playback for a segment to be of use at once.
const LEAD_SECS: f64 = 2.0;
/// Guess of the time a segment takes, before the first one was measured.
const FIRST_COST: f64 = 2.0;
/// How much of the next song is made before the rest of the one playing.
const NEXT_START_SECS: f64 = 10.0;

struct Job {
    song_id: String,
    stems: Arc<Stems>,
    region: usize,
}

/// The segment to separate next. The part being sung always comes first; the
/// start of the next song comes before the rest, in case this one is skipped.
/// Playback will have moved on by `lead` seconds when the segment is ready, and
/// making a part that is over by then would never catch up.
fn next_job(inner: &Inner, model: &Model, lead: f64) -> Option<Job> {
    let job = |song: &Song, region: Option<usize>| {
        Some(Job {
            song_id: song.id.clone(),
            region: region?,
            stems: song.stems.clone()?,
        })
    };
    let ahead = |song: &Song, lead, secs| {
        let stems = song.stems.as_ref()?;
        job(song, stems.next_ahead(model, lead, secs))
    };
    let any = |song: &Song, lead| job(song, song.stems.as_ref()?.next(model, lead));
    let waiting = rr_order(inner);
    let current = inner.current.as_ref();
    current
        .and_then(|song| ahead(song, lead, AHEAD_SECS))
        .or_else(|| {
            let next = waiting.iter().find(|song| song.stems.is_some())?;
            ahead(next, 0.0, NEXT_START_SECS)
        })
        .or_else(|| current.and_then(|song| any(song, lead)))
        .or_else(|| waiting.iter().find_map(|song| any(song, 0.0)))
}

/// A song that will need separating is being downloaded.
fn work_is_coming(inner: &Inner) -> bool {
    inner.pending.iter().any(|song| {
        song.mode.cuts_vocals() && song.stems.is_none() && song.status == SongStatus::Downloading
    })
}

/// Runs until the program closes. Blocking: needs its own thread.
pub fn separation_loop(shared: &Arc<Shared>, runtime: &tokio::runtime::Handle) {
    let mut client = Client::new();
    let mut last_used = Instant::now();
    let mut cost = FIRST_COST;
    while !shared.shutdown.is_cancelled() {
        let model = shared.separation_model();
        let (job, coming) = {
            let inner = shared.inner.lock().unwrap();
            let now = shared.engine.snapshot();
            let speed = if now.playing { now.speed } else { 0.0 };
            let lead = LEAD_SECS + cost * f64::from(speed);
            (next_job(&inner, model, lead), work_is_coming(&inner))
        };
        if job.is_none() && !(coming && !client.running()) {
            if client.running() && last_used.elapsed() > IDLE {
                client.stop();
            }
            thread::sleep(POLL);
            continue;
        }
        last_used = Instant::now();
        if !files::installed(model) {
            let ready = installer::ensure_separation_ready(shared, model, &shared.shutdown);
            if let Err(e) = runtime.block_on(ready) {
                shared.set_separation_error(Some(format!("เตรียมตัวตัดเสียงร้องไม่สำเร็จ: {e}")));
                wait_after_failure(shared, model);
            }
            continue;
        }
        let Some(job) = job else {
            // Load the model while the song downloads.
            if let Err(e) = client.start(model) {
                failed(shared, model, &e);
                wait_after_failure(shared, model);
            }
            continue;
        };
        let warm = client.running();
        let started = Instant::now();
        match separate(&mut client, model, &job) {
            Ok(()) => {
                // The first one includes loading the model.
                if warm {
                    cost = (cost + started.elapsed().as_secs_f64()) / 2.0;
                }
                shared.set_separation_error(None);
                if job.stems.is_whole(model) {
                    song_log(&job.song_id, "✓ แยกเสียงร้องครบทั้งเพลง");
                    shared.fit_lyrics(&job.song_id, &job.stems);
                }
            }
            Err(_) if !shared.has_song(&job.song_id) => {}
            // Not this song's fault when a file was damaged: try it again.
            Err(e) if !failed(shared, model, &e) => {
                song_log(&job.song_id, format!("✗ แยกเสียงร้องไม่สำเร็จ: {e}"));
                job.stems.set_failed(true);
            }
            Err(_) => {}
        }
    }
}

fn separate(client: &mut Client, model: &'static Model, job: &Job) -> Result<(), String> {
    let (left, right) = job.stems.segment(job.region)?;
    let vocal = client.separate(model, job.stems.rate, (&left, &right))?;
    job.stems.store(job.region, model, &vocal)
}

/// Report a failure. Returns whether damaged files were the cause; they are
/// removed, to be downloaded again.
fn failed(shared: &Shared, model: &Model, error: &str) -> bool {
    eprintln!("[sing] {error}");
    shared.set_separation_error(Some(format!("ตัดเสียงร้องไม่สำเร็จ: {error}")));
    installer::remove_damaged(model)
}

/// Wait, but not once another model is chosen.
fn wait_after_failure(shared: &Shared, model: &Model) {
    let started = Instant::now();
    while started.elapsed() < RETRY
        && !shared.shutdown.is_cancelled()
        && shared.separation_model().id == model.id
    {
        thread::sleep(POLL);
    }
}

impl Shared {
    pub fn separation_model(&self) -> &'static Model {
        &MODELS[self.separation_model.load(Ordering::Relaxed)]
    }

    /// Persist another separation model. The song playing and those waiting move
    /// over to it as their segments are made again.
    pub fn set_separation_model(self: &Arc<Self>, model: &'static Model) -> Result<(), String> {
        config::save_separation_model(model)?;
        self.use_separation_model(model);
        {
            let inner = self.inner.lock().unwrap();
            for song in inner.pending.iter().chain(&inner.current) {
                if let Some(stems) = &song.stems {
                    stems.set_failed(false);
                }
            }
        }
        self.set_separation_error(None);
        let installed = files::installed(model);
        self.deps.lock().unwrap().separation = installed;
        if !installed {
            let _ = installer::start(self.clone());
        }
        Ok(())
    }

    pub(super) fn use_separation_model(&self, model: &Model) {
        let index = MODELS.iter().position(|m| m.id == model.id);
        self.separation_model
            .store(index.unwrap_or_default(), Ordering::Relaxed);
    }

    /// Why vocals are not being removed, if something is wrong.
    pub fn separation_error(&self) -> Option<String> {
        self.separation_error.lock().unwrap().clone()
    }

    fn set_separation_error(&self, error: Option<String>) {
        *self.separation_error.lock().unwrap() = error;
    }

    fn has_song(&self, song_id: &str) -> bool {
        let inner = self.inner.lock().unwrap();
        let mut songs = inner.pending.iter().chain(&inner.current);
        songs.any(|s| s.id == song_id)
    }

    /// Shift the lyrics to the finished vocal, unless someone already did by hand.
    fn fit_lyrics(&self, song_id: &str, stems: &Stems) {
        let find = |inner: &mut Inner, change: &mut dyn FnMut(&mut Song)| {
            let mut songs = inner.pending.iter_mut().chain(&mut inner.current);
            if let Some(song) = songs.find(|s| s.id == song_id) {
                change(song);
            }
        };
        let mut lyrics = None;
        find(&mut self.inner.lock().unwrap(), &mut |song| {
            lyrics = Some(song.lyrics.clone());
        });
        let Some(lyrics) = lyrics.filter(|l| !l.synced.is_empty()) else {
            return;
        };
        let offset = lyrics_offset_ms(stems, &lyrics);
        find(&mut self.inner.lock().unwrap(), &mut |song| {
            let untouched =
                Arc::ptr_eq(&song.lyrics, &lyrics) && song.lyrics_offset_ms == song.auto_offset_ms;
            if untouched && song.auto_offset_ms != offset {
                song_log(song_id, format!("✓ เลื่อนเนื้อเพลงตามเสียงร้อง {offset:+} ms"));
                song.auto_offset_ms = offset;
                song.lyrics_offset_ms = offset;
            }
        });
    }
}

/// How far the lyrics are off the vocal; 0 until all of it is separated.
pub(super) fn lyrics_offset_ms(stems: &Stems, lyrics: &crate::model::Lyrics) -> i64 {
    let vocal: Option<Vec<StereoFrame>> = stems.whole_vocal();
    vocal
        .and_then(|vocal| lyrics_sync::estimate_offset_ms(&vocal, stems.rate, lyrics))
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::super::queue::tests::song;
    use super::*;
    use crate::sing::stems::test_song;

    #[test]
    fn what_is_sung_soon_is_separated_first() {
        let (mut inner, mut dirs) = (Inner::default(), Vec::new());
        let mut ready = |seq| {
            let (stems, dir) = test_song(60.0);
            dirs.push(dir);
            let mut song = song(seq, "a", SongStatus::Ready);
            song.stems = Some(Arc::new(stems));
            song
        };
        inner.current = Some(ready(1));
        inner.pending = vec![song(2, "a", SongStatus::Queued), ready(3), ready(4)];

        let stems = inner.current.as_ref().unwrap().stems.clone().unwrap();
        let regions = |secs: f64| (secs * f64::from(stems.rate) / stems.step() as f64).ceil();
        let (ahead, start) = (
            regions(AHEAD_SECS) as usize,
            regions(NEXT_START_SECS) as usize,
        );
        let mut order = Vec::new();
        while let Some(job) = next_job(&inner, &MODELS[0], 0.0) {
            job.stems.fake(job.region..job.region + 1, 0.0);
            order.push((job.song_id, job.region));
        }
        let all = order.iter().filter(|(id, _)| id == "id-1").count();
        let part = |id: &str, regions: std::ops::Range<usize>| {
            regions.map(|r| (id.to_string(), r)).collect::<Vec<_>>()
        };
        let wanted = [
            part("id-1", 0..ahead),
            part("id-3", 0..start),
            part("id-1", ahead..all),
            part("id-3", start..all),
            part("id-4", 0..all),
        ];
        assert_eq!(order, wanted.concat());

        // A song made with one model is made again after switching to the other,
        // from the playing position on.
        stems.set_position(3 * stems.step());
        let job = next_job(&inner, &MODELS[1], 0.0).unwrap();
        assert_eq!((job.song_id.as_str(), job.region), ("id-1", 3));
        // Not the part that is over before it is ready.
        let job = next_job(&inner, &MODELS[1], 5.0).unwrap();
        assert_eq!((job.song_id.as_str(), job.region), ("id-1", 4));
        for dir in dirs {
            std::fs::remove_dir_all(dir).unwrap();
        }
    }
}
