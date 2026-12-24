//! The beat counter: where the beats of a song are and which one starts a bar.
//!
//! "Beat This!" (<https://github.com/CPJKU/beat_this>, MIT), a small neural
//! network, runs in a worker process (`worker`) on one window of the song at a
//! time. `Analysis` decides which window comes next and collects the answers,
//! `grid` turns them into a steady count, and `Track` is what the screen reads.
//! `state::beats` drives it all while songs play.

mod grid;
pub mod worker;

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};

/// Frames the model gives a second.
pub const FPS: f64 = 50.0;
/// Sample rate and frame distance the model works with.
const MODEL_RATE: u32 = 22_050;
const HOP: usize = 441;
/// Longest window the model takes, in frames (30 s).
const WINDOW: usize = 1500;
/// Distance between windows: they overlap, as the model sees little context at the edges.
const STEP: usize = 1250;
const MARGIN: usize = (WINDOW - STEP) / 2;
/// Frames at the edge of a window that the model was not trained on.
const BORDER: usize = 6;
/// A short window gives the part being sung its beats at once. It is made again
/// as part of a whole one.
const QUICK: usize = 500;
/// Least sound worth a quick window.
const QUICK_MIN: usize = 300;
/// Beats have to be known this far ahead of playback.
const QUICK_LEAD: usize = 150;
/// The count stops when no beat came for this long.
const LOST_SECS: f64 = 2.0;

/// A part of the song to analyse, in frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    pub start: usize,
    pub frames: usize,
    /// The number of a whole window; `None` for a quick one.
    whole: Option<usize>,
}

impl Window {
    /// The first sample at `rate`, and how many the window has.
    pub fn samples(&self, rate: u32) -> (usize, usize) {
        let at = |frames: usize| (frames as f64 / FPS * f64::from(rate)).round() as usize;
        (at(self.start), at(self.frames - 1))
    }
}

/// How much of a song has been downloaded.
#[derive(Clone, Copy)]
pub struct Arrived {
    pub frames: usize,
    pub complete: bool,
}

/// What the model said about a song so far.
#[derive(Default)]
pub struct Analysis {
    /// How likely each frame is a beat, and the first of a bar (log-odds).
    beat: Vec<f32>,
    down: Vec<f32>,
    /// 0: unknown, 1: from a quick window or the edge of a whole one, 2: final.
    known: Vec<u8>,
    done: BTreeSet<usize>,
}

impl Analysis {
    /// A quick window at the playing position, when its beats are not known yet.
    pub fn quick(&self, arrived: Arrived, position: usize) -> Option<Window> {
        let start = position.saturating_sub(BORDER * 2);
        let frames = arrived.frames.checked_sub(start)?.min(QUICK);
        let known = self.known.get(position + QUICK_LEAD);
        let enough = frames >= QUICK_MIN;
        (enough && known.is_none_or(|k| *k == 0)).then_some(Window {
            start,
            frames,
            whole: None,
        })
    }

    /// The first whole window still to do that begins less than `within` frames
    /// after the one with `position`.
    pub fn whole(&self, arrived: Arrived, position: usize, within: usize) -> Option<Window> {
        let first = position.saturating_sub(MARGIN) / STEP;
        let last = first.saturating_add(within.div_ceil(STEP));
        self.missing(arrived, first..last)
    }

    /// Any whole window still to do, from `position` on, then before it.
    pub fn any(&self, arrived: Arrived, position: usize) -> Option<Window> {
        self.whole(arrived, position, usize::MAX)
            .or_else(|| self.whole(arrived, 0, position))
    }

    fn missing(&self, arrived: Arrived, windows: std::ops::Range<usize>) -> Option<Window> {
        let count = if arrived.complete {
            // The last one is there for what the one before left open.
            arrived.frames.saturating_sub(STEP + MARGIN).div_ceil(STEP) + 1
        } else {
            (arrived.frames + STEP).saturating_sub(WINDOW) / STEP
        };
        let number = (windows.start..windows.end.min(count)).find(|n| !self.done.contains(n))?;
        let start = number * STEP;
        Some(Window {
            start,
            frames: arrived.frames.saturating_sub(start).min(WINDOW),
            whole: Some(number),
        })
        .filter(|w| w.frames > 2 * BORDER)
    }

    /// Whether every window of the song is done.
    pub fn finished(&self, arrived: Arrived) -> bool {
        arrived.complete && self.any(arrived, 0).is_none()
    }

    /// Add the model's answer for `window`.
    pub fn add(&mut self, window: Window, beat: &[f32], down: &[f32]) {
        let frames = window.frames.min(beat.len()).min(down.len());
        let end = window.start + frames;
        if self.known.len() < end {
            self.beat.resize(end, 0.0);
            self.down.resize(end, 0.0);
            self.known.resize(end, 0);
        }
        for i in 0..frames {
            let at = window.start + i;
            // The song's own start is no edge.
            let edge = (frames - 1 - i).min(if window.start == 0 { usize::MAX } else { i });
            let grade = match window.whole {
                _ if edge < BORDER => continue,
                Some(_) if edge >= MARGIN => 2,
                _ => 1,
            };
            let old = self.known[at];
            if grade > old || (window.whole.is_some() && grade == old) {
                self.beat[at] = beat[i];
                self.down[at] = down[i];
                self.known[at] = grade;
            }
        }
        self.done.extend(window.whole);
    }

    /// The count, as far as the song is known.
    pub fn beats(&self) -> Beats {
        let mut parts = Vec::new();
        let mut at = 0;
        for part in self.known.chunk_by(|a, b| (*a > 0) == (*b > 0)) {
            let range = at..at + part.len();
            at = range.end;
            if part[0] > 0 {
                let (beat, down) = (&self.beat[range.clone()], &self.down[range.clone()]);
                parts.push((range.start, beat, down));
            }
        }
        grid::count(&parts)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beat {
    pub secs: f64,
    /// Place in the bar, from 0.
    pub place: usize,
}

/// The beats of a song, in order.
#[derive(Debug, Default)]
pub struct Beats {
    pub beats: Vec<Beat>,
    /// Beats in a bar; 0 while nothing is known.
    pub bar: usize,
    /// Usual tempo of the song.
    pub bpm: f64,
}

impl Beats {
    /// Tempo around beat `at`: the song's own, unless it really differs there.
    fn tempo(&self, at: usize) -> f64 {
        const REACH: usize = 8;
        let steady = |a: &Beat, b: &Beat| b.secs - a.secs < LOST_SECS;
        let near = &self.beats[at.saturating_sub(REACH)..(at + REACH + 1).min(self.beats.len())];
        let mine = at - at.saturating_sub(REACH);
        let mut from = 0;
        for run in near.chunk_by(steady) {
            if mine < from + run.len() {
                let secs = run[run.len() - 1].secs - run[0].secs;
                let local = 60.0 * (run.len() - 1) as f64 / secs;
                let differs = (local / self.bpm - 1.0).abs() > 0.03;
                return if run.len() > 4 && differs {
                    local
                } else {
                    self.bpm
                };
            }
            from += run.len();
        }
        self.bpm
    }
}

/// What the counter shows at one moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Now {
    /// The beat being played, from 0; none before the first beat, or while the
    /// beats are not known.
    pub place: Option<usize>,
    /// Beats in a bar; 0 while nothing is known.
    pub bar: usize,
    pub bpm: Option<f64>,
    /// When the next beat comes.
    pub next_secs: Option<f64>,
}

/// Sound of a song that has no `Stems`, mixed to one channel.
pub struct Mono {
    pub rate: u32,
    pub samples: Vec<f32>,
}

/// The beats of one song, shared by the queue, the analysis and the screen.
#[derive(Default)]
pub struct Track {
    beats: RwLock<Arc<Beats>>,
    /// A moment the host said is the first beat of a bar.
    first: Mutex<Option<f64>>,
    sound: Mutex<Option<Arc<Mono>>>,
    failed: AtomicBool,
}

impl Track {
    pub fn set(&self, beats: Beats) {
        *self.beats.write().unwrap() = Arc::new(beats);
    }

    /// Give or drop the sound of a song without `Stems`.
    pub fn set_sound(&self, sound: Option<Mono>) {
        *self.sound.lock().unwrap() = sound.map(Arc::new);
    }

    pub fn sound(&self) -> Option<Arc<Mono>> {
        self.sound.lock().unwrap().clone()
    }

    /// The beats of this song cannot be found.
    pub fn failed(&self) -> bool {
        self.failed.load(Ordering::Relaxed)
    }

    pub fn set_failed(&self) {
        self.failed.store(true, Ordering::Relaxed);
    }

    pub fn now(&self, secs: f64) -> Now {
        let beats = self.beats.read().unwrap().clone();
        let next = beats.beats.partition_point(|b| b.secs <= secs);
        let next_secs = beats.beats.get(next).map(|b| b.secs);
        let current = next
            .checked_sub(1)
            .filter(|&at| secs - beats.beats[at].secs < LOST_SECS);
        let near = current.or((next_secs.is_some_and(|s| s - secs < LOST_SECS)).then_some(next));
        Now {
            place: current.map(|at| self.place(&beats, at)),
            bar: beats.bar,
            bpm: near.map(|at| beats.tempo(at)),
            next_secs,
        }
    }

    /// Place of beat `at`, counted from the one the host chose.
    fn place(&self, beats: &Beats, at: usize) -> usize {
        let place = beats.beats[at].place;
        let Some(first) = *self.first.lock().unwrap() else {
            return place;
        };
        let after = beats.beats.partition_point(|b| b.secs < first);
        let near = [after.checked_sub(1), Some(after)];
        let nearest = near
            .into_iter()
            .flatten()
            .filter_map(|i| beats.beats.get(i))
            .min_by(|a, b| (a.secs - first).abs().total_cmp(&(b.secs - first).abs()));
        let shift = nearest.map_or(0, |b| b.place);
        (place + beats.bar - shift) % beats.bar
    }

    /// The host says that the beat shown at `place` is the first of the bar.
    pub fn set_first(&self, secs: f64, place: usize) {
        let beats = self.beats.read().unwrap().clone();
        let upto = beats.beats.partition_point(|b| b.secs <= secs);
        let last = (0..upto).rev().take(beats.bar * 2);
        let chosen = last.into_iter().find(|&i| self.place(&beats, i) == place);
        if let Some(i) = chosen {
            *self.first.lock().unwrap() = Some(beats.beats[i].secs);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arrived(secs: f64, complete: bool) -> Arrived {
        Arrived {
            frames: (secs * FPS) as usize,
            complete,
        }
    }

    /// Four in a bar at 120 beats a minute, for a minute.
    fn track() -> Track {
        let beats = (0..120).map(|i| Beat {
            secs: 1.0 + f64::from(i) * 0.5,
            place: i as usize % 4,
        });
        let track = Track::default();
        track.set(Beats {
            beats: beats.collect(),
            bar: 4,
            bpm: 120.0,
        });
        track
    }

    #[test]
    fn the_part_being_sung_is_analysed_as_soon_as_it_is_there() {
        let mut analysis = Analysis::default();
        assert_eq!(analysis.quick(arrived(5.0, false), 0), None);
        let quick = analysis.quick(arrived(7.0, false), 0).unwrap();
        assert_eq!((quick.start, quick.frames), (0, 350));
        assert_eq!(analysis.whole(arrived(7.0, false), 0, usize::MAX), None);
        analysis.add(quick, &[1.0; 350], &[0.0; 350]);
        assert_eq!(analysis.quick(arrived(20.0, false), 50), None);
        // Playback comes close to where it ends.
        let quick = analysis.quick(arrived(20.0, false), 250).unwrap();
        assert_eq!(quick.start, 238);
        // Enough for a whole window, which replaces the quick one.
        let whole = analysis.whole(arrived(31.0, false), 250, 1).unwrap();
        assert_eq!((whole.start, whole.frames), (0, WINDOW));
        analysis.add(whole, &[2.0; WINDOW], &[0.0; WINDOW]);
        assert!(analysis.beat[..WINDOW - BORDER].iter().all(|b| *b == 2.0));
        assert_eq!(analysis.quick(arrived(31.0, false), 250), None);
        assert_eq!(analysis.any(arrived(31.0, false), 250), None);
    }

    #[test]
    fn windows_cover_songs_of_any_length() {
        for frames in [20, 400, 1249, 1375, 1376, 1500, 1501, 2625, 2700, 12_345] {
            let song = Arrived {
                frames,
                complete: true,
            };
            let mut analysis = Analysis::default();
            let mut count = 0;
            while let Some(window) = analysis.any(song, frames / 2) {
                assert!(window.start + window.frames <= frames);
                let answer = vec![1.0; window.frames];
                analysis.add(window, &answer, &answer);
                count += 1;
                assert!(count < 20);
            }
            assert!(analysis.finished(song));
            assert!(analysis.known.len() == frames, "{frames}");
            assert!(analysis.known[..frames - BORDER].iter().all(|k| *k > 0));
        }
    }

    #[test]
    fn the_counter_follows_the_song() {
        let track = track();
        assert_eq!(Track::default().now(1.0), Now::default());
        let before = track.now(0.5);
        assert_eq!((before.place, before.next_secs), (None, Some(1.0)));
        assert_eq!(before.bpm, Some(120.0));
        let now = track.now(2.6);
        assert_eq!((now.place, now.next_secs), (Some(3), Some(3.0)));
        // After the last beat it stops.
        assert_eq!(track.now(70.0).place, None);
    }

    #[test]
    fn the_host_can_choose_the_first_beat() {
        let track = track();
        assert_eq!(track.now(10.1).place, Some(2));
        track.set_first(10.1, 2);
        assert_eq!(track.now(10.1).place, Some(0));
        assert_eq!(track.now(50.6).place, Some(1));
        // Again, by a box that was lit a moment ago.
        track.set_first(10.1, 3);
        assert_eq!(track.now(10.1).place, Some(1));
        // It holds when the song's beats are found again, counted differently.
        track.set(Beats {
            beats: (0..120)
                .map(|i| Beat {
                    secs: 1.01 + f64::from(i) * 0.5,
                    place: (i as usize + 1) % 4,
                })
                .collect(),
            bar: 4,
            bpm: 120.0,
        });
        assert_eq!(track.now(10.1).place, Some(1));
    }
}
