//! Times the lyrics of songs by their separated vocal, on a thread of its own: what is sung
//! next first, then the songs waiting in the queue. Lines that were already shown stay.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use super::Shared;
use super::pipeline::song_log;
use super::queue::{Inner, rr_order};
use crate::installer;
use crate::lyric_sync::{Ear, Letter, PAD_SECS, PART_SECS, Tongue, files, line_times};
use crate::model::{Lyrics, Song};
use crate::sing::Stems;

const POLL: Duration = Duration::from_millis(100);
const RETRY: Duration = Duration::from_secs(20);
/// The recognizer is unloaded after this long without work.
const IDLE: Duration = Duration::from_secs(120);
/// A line this close to being sung does not move any more: the view already glides to it.
const SETTLED_MS: i64 = 700;
/// Smaller moves are not worth it.
const SMALLEST_MS: i64 = 50;

/// What is known about the lyrics of one song.
struct Track {
    /// As the song had them.
    found: Arc<Lyrics>,
    /// As the song has them now, unless somebody picked others.
    shown: Arc<Lyrics>,
    /// `None`: they cannot be listened to.
    tongue: Option<Tongue>,
    /// By part of the song.
    heard: BTreeMap<usize, Vec<Letter>>,
    /// When each line should start.
    times: Option<Vec<i64>>,
    logged: bool,
    failed: bool,
}

impl Track {
    fn new(lyrics: &Arc<Lyrics>) -> Self {
        Self {
            found: lyrics.clone(),
            shown: lyrics.clone(),
            tongue: Tongue::of(lyrics),
            heard: BTreeMap::new(),
            times: None,
            logged: false,
            failed: false,
        }
    }

    /// Work out the times again with what was heard in `part`.
    fn add(&mut self, part: usize, letters: Vec<Letter>) {
        self.heard.insert(part, letters);
        let letters: Vec<Letter> = self.heard.values().flatten().copied().collect();
        let listened = |at: f64| {
            self.heard
                .contains_key(&((at.max(0.0) / PART_SECS) as usize))
        };
        self.times = line_times(&self.found.synced, &letters, listened);
    }
}

/// `shown` with its lines at `times`, or `None` if that changes nothing. `now_ms`: the time
/// in the lyrics while the song plays. Lines shown by then stay, and none moves into the past.
fn retimed(shown: &Lyrics, times: &[i64], now_ms: Option<i64>) -> Option<Lyrics> {
    let settled = now_ms.map_or(i64::MIN, |now| now + SETTLED_MS);
    let mut lyrics = shown.clone();
    let (mut before, mut moved) = (i64::MIN, false);
    for (line, time) in lyrics.synced.iter_mut().zip(times) {
        if line.t_ms > settled {
            let time = (*time).max(settled).max(before);
            if (time - line.t_ms).abs() >= SMALLEST_MS {
                line.t_ms = time;
                moved = true;
            }
            line.t_ms = line.t_ms.max(before);
        }
        before = line.t_ms;
    }
    moved.then_some(lyrics)
}

/// How far the line that moved most is from where it was.
fn largest_move(found: &Lyrics, shown: &Lyrics) -> Option<i64> {
    let lines = found.synced.iter().zip(&shown.synced);
    let moves = lines.map(|(a, b)| b.t_ms - a.t_ms);
    moves.max_by_key(|ms| ms.abs()).filter(|ms| *ms != 0)
}

/// Put the lyrics of `song` at the times found. Returns whether any line moved.
fn apply(song: &mut Song, track: &mut Track, position_secs: Option<f64>) -> bool {
    let Some(times) = &track.times else {
        return false;
    };
    if !Arc::ptr_eq(&song.lyrics, &track.shown) {
        return false;
    }
    let position = position_secs.map(|secs| (secs * 1000.0) as i64);
    let now = position.map(|now| now - song.lyrics_offset_ms);
    let Some(mut lyrics) = retimed(&track.shown, times, now) else {
        return false;
    };
    // Moved by hand before: that was for the old times. What is on screen stays there.
    let first_time = Arc::ptr_eq(&track.shown, &track.found);
    if first_time && song.lyrics_offset_ms != 0 {
        let mut by_hand = Lyrics::clone(&track.shown);
        for line in &mut by_hand.synced {
            line.t_ms += song.lyrics_offset_ms;
        }
        song.lyrics_offset_ms = 0;
        lyrics = retimed(&by_hand, times, position).unwrap_or(by_hand);
    }
    track.shown = Arc::new(lyrics);
    song.lyrics = track.shown.clone();
    song.lyrics_synced_ms = largest_move(&track.found, &track.shown);
    true
}

/// Lyrics that can be timed: those of a song whose vocal is separated.
fn is_timed(song: &Song) -> bool {
    !song.mode.is_video()
        && !song.lyrics.synced.is_empty()
        && song.stems.as_ref().is_some_and(|s| s.guide().is_none())
}

/// Forget songs that are gone and start over where the lyrics were replaced.
fn follow(inner: &Inner, tracks: &mut HashMap<String, Track>) {
    let songs = || inner.current.iter().chain(&inner.pending);
    tracks.retain(|id, _| songs().any(|song| song.id == *id));
    for song in songs().filter(|song| is_timed(song)) {
        let known = tracks.get(&song.id);
        if known.is_none_or(|track| !Arc::ptr_eq(&track.shown, &song.lyrics)) {
            tracks.insert(song.id.clone(), Track::new(&song.lyrics));
        }
    }
}

struct Job {
    song_id: String,
    part: usize,
    stems: Arc<Stems>,
    vocal: Result<Vec<f32>, String>,
    tongue: Tongue,
    lyrics: Arc<Lyrics>,
}

/// The songs to listen to in order, each with the part to start from.
fn order(inner: &Inner, position_secs: f64) -> Vec<(&Song, usize)> {
    let at = (position_secs.max(0.0) / PART_SECS) as usize;
    let current = inner.current.as_ref();
    let waiting = rr_order(inner);
    current
        .map(|song| (song, at))
        .into_iter()
        .chain(waiting.into_iter().map(|song| (song, 0)))
        // For when somebody goes back.
        .chain(current.map(|song| (song, 0)))
        .collect()
}

/// The part to listen to next, if its vocal is there.
fn next_job(songs: &[(Song, usize)], tracks: &HashMap<String, Track>) -> Option<Job> {
    songs.iter().find_map(|(song, from)| {
        let track = tracks.get(&song.id).filter(|track| !track.failed)?;
        let (tongue, stems) = (track.tongue?, song.stems.as_ref()?);
        let parts = (stems.duration_secs() / PART_SECS).ceil() as usize;
        (*from..parts)
            .filter(|part| !track.heard.contains_key(part))
            .find_map(|part| {
                let start = part as f64 * PART_SECS;
                let vocal = stems.vocal(start - PAD_SECS, start + PART_SECS + PAD_SECS)?;
                Some(Job {
                    song_id: song.id.clone(),
                    part,
                    stems: stems.clone(),
                    vocal,
                    tongue,
                    lyrics: track.found.clone(),
                })
            })
    })
}

impl Shared {
    /// Move the lines of every song to the times found so far.
    fn apply_lyric_times(&self, tracks: &mut HashMap<String, Track>) {
        let now = self.engine.snapshot();
        let mut guard = self.inner.lock().unwrap();
        let inner = &mut *guard;
        let position = now.has_track.then_some(now.position_secs);
        let current = inner.current.iter_mut().map(|song| (song, position));
        let waiting = inner.pending.iter_mut().map(|song| (song, None));
        for (song, position) in current.chain(waiting) {
            let Some(track) = tracks.get_mut(&song.id) else {
                continue;
            };
            if apply(song, track, position) && !track.logged {
                track.logged = true;
                let most = song.lyrics_synced_ms.unwrap_or(0) as f64 / 1000.0;
                song_log(
                    &song.id,
                    format!("✓ ปรับเวลาเนื้อเพลงตามเสียงร้อง (มากสุด {most:+.1} วิ)"),
                );
            }
        }
    }

    /// Give songs the lyrics back as they were found.
    fn undo_lyric_times(&self, tracks: &mut HashMap<String, Track>) {
        for (id, track) in tracks.drain() {
            self.change_song(&id, |song| {
                if Arc::ptr_eq(&song.lyrics, &track.shown) {
                    song.lyrics = track.found;
                    song.lyrics_synced_ms = None;
                }
            });
        }
    }
}

/// Runs until the program closes. Blocking: needs its own thread.
pub fn lyric_sync_loop(shared: &Arc<Shared>, runtime: &tokio::runtime::Handle) {
    let mut ear: Option<Ear> = None;
    let mut tracks: HashMap<String, Track> = HashMap::new();
    let mut last_used = Instant::now();
    while !shared.shutdown.is_cancelled() {
        if !shared.lyric_sync() {
            shared.undo_lyric_times(&mut tracks);
            ear = None;
            thread::sleep(POLL);
            continue;
        }
        let songs: Vec<(Song, usize)> = {
            let position = shared.engine.snapshot().position_secs;
            let inner = shared.inner.lock().unwrap();
            follow(&inner, &mut tracks);
            let songs = order(&inner, position).into_iter();
            songs.map(|(song, from)| (song.clone(), from)).collect()
        };
        // Also without news: somebody may have gone back to lines that had settled.
        shared.apply_lyric_times(&mut tracks);
        let Some(job) = next_job(&songs, &tracks) else {
            if last_used.elapsed() > IDLE {
                ear = None;
            }
            thread::sleep(POLL);
            continue;
        };
        last_used = Instant::now();
        if !files::installed(job.tongue) {
            let ready = installer::ensure_lyric_sync_ready(shared, job.tongue, &shared.shutdown);
            if let Err(e) = runtime.block_on(ready) {
                eprintln!("[lyric-sync] เตรียมตัวฟังเสียงร้องไม่สำเร็จ: {e}");
                wait_after_failure(shared);
            }
            continue;
        }
        let ready = match ear.take().filter(|ear| ear.tongue == job.tongue) {
            Some(ear) => ear,
            None => match Ear::load(job.tongue) {
                Ok(ear) => ear,
                Err(e) => {
                    eprintln!("[lyric-sync] เปิดตัวฟังเสียงร้องไม่สำเร็จ: {e}");
                    files::remove(job.tongue);
                    wait_after_failure(shared);
                    continue;
                }
            },
        };
        let heard = job
            .vocal
            .and_then(|vocal| ready.hear(job.part, job.stems.rate, &vocal, &job.lyrics.synced));
        ear = Some(ready);
        let Some(track) = tracks.get_mut(&job.song_id) else {
            continue;
        };
        match heard {
            Ok(letters) => track.add(job.part, letters),
            Err(e) => {
                track.failed = true;
                // Files of a song that was removed are gone.
                if shared.has_song(&job.song_id) {
                    song_log(&job.song_id, format!("✗ ฟังเสียงร้องไม่สำเร็จ: {e}"));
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
    use crate::model::{LyricLine, SongStatus};
    use crate::sing::stems::test_song;

    fn lyrics(times: &[i64]) -> Arc<Lyrics> {
        let line = |t: &i64| LyricLine::new(*t, "look at the stars for you");
        Arc::new(Lyrics {
            synced: times.iter().map(line).collect(),
            plain: None,
        })
    }

    fn times(lyrics: &Lyrics) -> Vec<i64> {
        lyrics.synced.iter().map(|line| line.t_ms).collect()
    }

    #[test]
    fn lines_already_shown_stay_and_the_rest_moves() {
        let shown = lyrics(&[1000, 5000, 9000, 13_000]);
        let moved = |wanted: &[i64], now| retimed(&shown, wanted, now).map(|l| times(&l));
        let later = [3000, 7000, 11_000, 15_000];
        assert_eq!(moved(&later, None).unwrap(), later);
        assert_eq!(
            moved(&later, Some(5100)).unwrap(),
            [1000, 5000, 11_000, 15_000]
        );
        // Sung already: shown next, not in the past.
        assert_eq!(
            moved(&[0, 1000, 5000, 9000], Some(5100)).unwrap(),
            [1000, 5000, 5800, 9000]
        );
        assert_eq!(moved(&[1000, 5000, 9000, 13_020], None), None);
        assert_eq!(moved(&later, Some(14_000)), None);
    }

    #[test]
    fn a_shift_by_hand_from_before_is_replaced_without_a_jump() {
        let mut song = song(1, "a", SongStatus::Ready);
        song.lyrics = lyrics(&[1000, 5000, 9000]);
        song.lyrics_offset_ms = 1500;
        let mut track = Track::new(&song.lyrics);
        assert!(!apply(&mut song, &mut track, Some(3.0)));
        assert_eq!(song.lyrics_synced_ms, None);
        track.times = Some(vec![3000, 7000, 11_000]);
        // The first line is on screen at 2.5 s.
        assert!(apply(&mut song, &mut track, Some(3.0)));
        assert_eq!(song.lyrics_offset_ms, 0);
        assert_eq!(times(&song.lyrics), [2500, 7000, 11_000]);
        assert_eq!(song.lyrics_synced_ms, Some(2000));
        // A later one is kept on top.
        song.lyrics_offset_ms = -500;
        assert!(!apply(&mut song, &mut track, Some(3.0)));
        assert_eq!(song.lyrics_offset_ms, -500);
        // Going back frees the lines that had settled.
        assert!(apply(&mut song, &mut track, Some(0.0)));
        assert_eq!(times(&song.lyrics), [3000, 7000, 11_000]);
        // Lyrics picked by hand are not touched until they were listened to.
        song.lyrics = lyrics(&[1000, 5000, 9000]);
        assert!(!apply(&mut song, &mut track, None));
    }

    #[test]
    fn what_is_sung_next_is_listened_to_first() {
        let (mut inner, mut dirs) = (Inner::default(), Vec::new());
        let mut ready = |seq| {
            let (stems, dir) = test_song(36.0);
            dirs.push(dir);
            let mut song = song(seq, "a", SongStatus::Ready);
            song.stems = Some(Arc::new(stems));
            song.lyrics = lyrics(&[1000, 5000]);
            song
        };
        inner.current = Some(ready(1));
        inner.pending = vec![ready(2)];
        let mut tracks = HashMap::new();
        follow(&inner, &mut tracks);
        let mut next = |inner: &Inner| {
            let songs = order(inner, 13.0).into_iter();
            let songs: Vec<_> = songs.map(|(song, from)| (song.clone(), from)).collect();
            let job = next_job(&songs, &tracks)?;
            tracks.get_mut(&job.song_id)?.add(job.part, Vec::new());
            Some((job.song_id, job.part))
        };
        // Nothing is separated yet.
        assert_eq!(next(&inner), None);
        for song in inner.current.iter().chain(&inner.pending) {
            let stems = song.stems.as_ref().unwrap();
            let regions = stems.length().frames.div_ceil(stems.step());
            stems.fake(0..regions, 0.1);
        }
        let order: Vec<_> = std::iter::from_fn(|| next(&inner)).collect();
        let wanted = [("id-1", 1), ("id-1", 2), ("id-2", 0), ("id-2", 1)];
        let wanted = wanted.iter().chain(&[("id-2", 2), ("id-1", 0)]);
        let wanted: Vec<_> = wanted.map(|(id, part)| (id.to_string(), *part)).collect();
        assert_eq!(order, wanted);

        // Other lyrics are listened to anew; songs that are gone are forgotten.
        inner.current.as_mut().unwrap().lyrics = lyrics(&[2000]);
        inner.pending.clear();
        follow(&inner, &mut tracks);
        assert_eq!(tracks.len(), 1);
        assert!(tracks["id-1"].heard.is_empty());
        for dir in dirs {
            std::fs::remove_dir_all(dir).unwrap();
        }
    }
}
