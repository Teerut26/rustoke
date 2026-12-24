//! Finds the beats of songs while they play, on a thread of its own: at the playing
//! position first, then the songs waiting in the queue.

use std::collections::HashMap;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use super::Shared;
use super::pipeline::song_log;
use super::queue::Inner;
use crate::beat::worker::Worker;
use crate::beat::{Analysis, Arrived, FPS, Mono, Track, Window};
use crate::installer;
use crate::model::Song;
use crate::sing::client::Planar;
use crate::sing::{Stems, files};

const POLL: Duration = Duration::from_millis(50);
const RETRY: Duration = Duration::from_secs(20);
/// The worker is stopped after this long without songs.
const IDLE: Duration = Duration::from_secs(120);
/// How far ahead of playback beats are found before the next song gets its start.
const AHEAD_SECS: usize = 40;

/// Where the sound of a song comes from.
enum Source {
    Stems(Arc<Stems>),
    Mono(Arc<Mono>),
}

impl Source {
    fn of(song: &Song) -> Option<Self> {
        match &song.stems {
            Some(stems) => Some(Self::Stems(stems.clone())),
            None => song.beats.sound().map(Self::Mono),
        }
    }

    fn arrived(&self) -> Arrived {
        let (frames, rate, complete) = match self {
            Self::Stems(stems) => {
                let length = stems.length();
                (length.arrived, stems.rate, length.complete)
            }
            Self::Mono(mono) => (mono.samples.len(), mono.rate, true),
        };
        Arrived {
            frames: (frames as f64 / f64::from(rate) * FPS) as usize,
            complete,
        }
    }

    fn analyse(&self, worker: &mut Worker, window: Window) -> Result<Planar, String> {
        match self {
            Self::Stems(stems) => {
                let (start, frames) = window.samples(stems.rate);
                let (l, r) = stems.part(start, frames)?;
                worker.analyse(stems.rate, (&l, &r))
            }
            Self::Mono(mono) => {
                let (start, frames) = window.samples(mono.rate);
                let end = (start + frames).min(mono.samples.len());
                let part = &mono.samples[start.min(end)..end];
                worker.analyse(mono.rate, (part, part))
            }
        }
    }
}

struct Job {
    song_id: String,
    track: Arc<Track>,
    source: Source,
    window: Window,
}

/// The window to analyse next. `position` is the frame being played.
fn next_job(inner: &Inner, done: &HashMap<String, Analysis>, position: usize) -> Option<Job> {
    let fresh = Analysis::default();
    let job = |song: &Song, choose: &dyn Fn(&Analysis, Arrived) -> Option<Window>| {
        if song.beats.failed() {
            return None;
        }
        let source = Source::of(song)?;
        let analysis = done.get(&song.id).unwrap_or(&fresh);
        Some(Job {
            window: choose(analysis, source.arrived())?,
            song_id: song.id.clone(),
            track: song.beats.clone(),
            source,
        })
    };
    let current = inner.current.as_ref();
    let waiting = inner.waiting();
    let ahead = AHEAD_SECS * FPS as usize;
    current
        .and_then(|song| {
            job(song, &|a, there| {
                a.quick(there, position)
                    .or_else(|| a.whole(there, position, ahead))
            })
        })
        .or_else(|| {
            let next = waiting.first()?;
            job(next, &|a, there| a.whole(there, 0, 1))
        })
        .or_else(|| job(current?, &|a, there| a.any(there, position)))
        .or_else(|| {
            let mut waiting = waiting.iter();
            waiting.find_map(|song| job(song, &|a, there| a.any(there, 0)))
        })
}

/// Runs until the program closes. Blocking: needs its own thread.
pub fn beat_loop(shared: &Arc<Shared>, runtime: &tokio::runtime::Handle) {
    if !files::supported() {
        return;
    }
    let mut worker: Option<Worker> = None;
    let mut done: HashMap<String, Analysis> = HashMap::new();
    let mut last_used = Instant::now();
    while !shared.shutdown.is_cancelled() {
        if !shared.beat_counter() {
            worker = None;
            thread::sleep(POLL);
            continue;
        }
        if !files::beat_installed() {
            let ready = installer::ensure_beat_ready(shared, &shared.shutdown);
            if let Err(e) = runtime.block_on(ready) {
                eprintln!("[beat] เตรียมตัวนับจังหวะไม่สำเร็จ: {e}");
                wait_after_failure(shared);
            }
            continue;
        }
        let (job, songs) = {
            let inner = shared.inner.lock().unwrap();
            let songs = || inner.pending.iter().chain(&inner.current);
            done.retain(|id, _| songs().any(|song| song.id == *id));
            let position = (shared.engine.snapshot().position_secs.max(0.0) * FPS) as usize;
            let any = songs().any(|song| !song.status.is_failed());
            (next_job(&inner, &done, position), any)
        };
        if songs {
            last_used = Instant::now();
        } else if last_used.elapsed() > IDLE {
            worker = None;
        }
        // Loads the model while the first song still downloads.
        if songs && worker.is_none() {
            match Worker::start() {
                Ok(started) => worker = Some(started),
                Err(e) => {
                    eprintln!("[beat] เริ่มตัวนับจังหวะไม่สำเร็จ: {e}");
                    installer::remove_damaged(files::beat_plan());
                    wait_after_failure(shared);
                }
            }
            continue;
        }
        let (Some(job), Some(running)) = (job, &mut worker) else {
            thread::sleep(POLL);
            continue;
        };
        match job.source.analyse(running, job.window) {
            Ok((beat, down)) => {
                let analysis = done.entry(job.song_id.clone()).or_default();
                analysis.add(job.window, &beat, &down);
                let beats = analysis.beats();
                let finished = analysis.finished(job.source.arrived());
                if finished {
                    song_log(
                        &job.song_id,
                        format!("✓ นับจังหวะครบทั้งเพลง ({:.0} BPM)", beats.bpm),
                    );
                    job.track.set_sound(None);
                }
                job.track.set(beats);
            }
            Err(e) => {
                worker = None;
                // Files of a song that was removed are gone.
                if shared.has_song(&job.song_id) {
                    song_log(&job.song_id, format!("✗ นับจังหวะไม่สำเร็จ: {e}"));
                    job.track.set_failed();
                }
            }
        }
    }
}

fn wait_after_failure(shared: &Shared) {
    let started = Instant::now();
    while started.elapsed() < RETRY && !shared.shutdown.is_cancelled() {
        thread::sleep(POLL);
    }
}

#[cfg(test)]
mod tests {
    use super::super::queue::tests::song;
    use super::*;
    use crate::model::SongStatus;
    use crate::sing::stems::test_song;

    #[test]
    fn beats_that_are_heard_soon_are_found_first() {
        let (mut inner, mut dirs) = (Inner::default(), Vec::new());
        let mut ready = |seq| {
            let (stems, dir) = test_song(100.0);
            dirs.push(dir);
            let mut song = song(seq, "a", SongStatus::Ready);
            song.stems = Some(Arc::new(stems));
            song
        };
        inner.current = Some(ready(1));
        inner.pending = vec![ready(2), ready(3)];
        // A video with its own sound has no stems.
        let mut video = song(4, "a", SongStatus::Ready);
        video.beats = Arc::default();
        inner.pending.push(video.clone());

        let mut done: HashMap<String, Analysis> = HashMap::new();
        let mut order = Vec::new();
        while let Some(job) = next_job(&inner, &done, 1300) {
            let frames = vec![0.0; job.window.frames];
            let analysis = done.entry(job.song_id.clone()).or_default();
            analysis.add(job.window, &frames, &frames);
            order.push((job.song_id, job.window.start));
        }
        let wanted = [
            // At once where it plays, then properly from there on.
            ("id-1", 1288),
            ("id-1", 0),
            ("id-1", 1250),
            ("id-2", 0),
            ("id-1", 2500),
            ("id-1", 3750),
            ("id-2", 1250),
            ("id-2", 2500),
            ("id-2", 3750),
            ("id-3", 0),
            ("id-3", 1250),
            ("id-3", 2500),
            ("id-3", 3750),
        ];
        assert_eq!(order, wanted.map(|(id, start)| (id.to_string(), start)));

        video.beats.set_sound(Some(Mono {
            rate: 100,
            samples: vec![0.0; 1000],
        }));
        assert_eq!(next_job(&inner, &done, 0).unwrap().song_id, "id-4");
        video.beats.set_failed();
        assert!(next_job(&inner, &done, 0).is_none());
        for dir in dirs {
            std::fs::remove_dir_all(dir).unwrap();
        }
    }
}
