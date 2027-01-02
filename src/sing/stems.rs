//! One song's sound and as much of its vocal as has been separated so far.
//!
//! The song gets longer while it is downloaded (`push`), and can play meanwhile.
//! It is cut into regions, one per model segment. A segment reaches a
//! little into the next region, where the two are cross-faded. Separated regions
//! go to a file, and also to memory while the song is playing.

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock, RwLock};

use super::client::Planar;
use super::{MODEL_RATE, Model, SEGMENT};
use crate::audio::{Loudness, Meter, StereoFrame};

/// The part of a segment that reaches into the next region.
const OVERLAP: f64 = 0.25;
/// Sound is stored as 16 bits a sample; a vocal may be louder than full scale.
const MIX_SCALE: f32 = i16::MAX as f32;
const VOCAL_SCALE: f32 = MIX_SCALE / 2.0;
const FRAME_BYTES: usize = 4;
/// Stands for the model where the vocal came with the song.
const GUIDE_MODEL: &str = "guide";
/// Playback can start once this much of the song is there.
const START_SECS: f64 = 3.0;

pub struct Stems {
    pub rate: u32,
    mix: PathBuf,
    vocals: PathBuf,
    segment: usize,
    step: usize,
    state: RwLock<State>,
    /// Held while the files are written, or read to fill `State::live`.
    file: Mutex<()>,
    /// The frame being played.
    position: AtomicUsize,
    /// Separation gave up on this song.
    failed: AtomicBool,
    /// The vocal came with the song, so nothing is to be separated.
    guide: OnceLock<Guide>,
    /// How loud YouTube says the song is, in LUFS.
    known_lufs: OnceLock<f32>,
    /// Measures the song as it arrives, when YouTube does not say.
    meter: Mutex<Meter>,
}

/// The guide melody of a MIDI song, kept as its vocal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Guide {
    Melody,
    /// The song has none: its vocal is silent.
    Missing,
}

#[derive(Default)]
struct State {
    /// Length of the song; about right until it is `complete`.
    frames: usize,
    /// How much of the song is there.
    arrived: usize,
    complete: bool,
    /// Loudness measured so far.
    lufs: Option<f32>,
    /// The model each region was made with.
    made: Vec<Option<&'static str>>,
    /// Song and vocal, while they are loaded for playing.
    live: Option<Live>,
}

struct Live {
    mix: Vec<StereoFrame>,
    vocal: Vec<StereoFrame>,
}

impl State {
    fn resize(&mut self, frames: usize, step: usize) {
        self.frames = frames;
        self.made.resize(frames.div_ceil(step), None);
        if let Some(live) = &mut self.live {
            live.mix.resize(frames, StereoFrame::default());
            live.vocal.resize(frames, StereoFrame::default());
        }
    }
}

/// What there is of a song.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Length {
    pub frames: usize,
    pub arrived: usize,
    pub complete: bool,
}

impl Stems {
    /// An empty song in the folder `dir`, to be played at `rate`.
    pub fn new(dir: &Path, rate: u32) -> Self {
        let segment = (SEGMENT as f64 * f64::from(rate) / f64::from(MODEL_RATE)) as usize;
        Self {
            rate,
            mix: dir.join("mix.pcm"),
            vocals: dir.join("vocals.pcm"),
            segment,
            step: segment - (segment as f64 * OVERLAP) as usize,
            state: RwLock::default(),
            file: Mutex::new(()),
            position: AtomicUsize::new(0),
            failed: AtomicBool::new(false),
            guide: OnceLock::new(),
            known_lufs: OnceLock::new(),
            meter: Mutex::new(Meter::new(rate)),
        }
    }

    /// Say how long the song will be, before all of it is there.
    pub fn expect_secs(&self, secs: f64) {
        let mut state = self.state.write().unwrap();
        if !state.complete {
            let frames = (secs.max(0.0) * f64::from(self.rate)) as usize;
            let frames = frames.max(state.arrived);
            state.resize(frames, self.step);
        }
    }

    /// Take the loudness YouTube gives for the song instead of measuring it.
    pub fn set_lufs(&self, lufs: f32) {
        let _ = self.known_lufs.set(lufs);
    }

    /// How loud the song is, as far as that can be told yet.
    pub fn loudness(&self) -> Option<Loudness> {
        if let Some(&lufs) = self.known_lufs.get() {
            return Some(Loudness {
                lufs,
                settled: true,
            });
        }
        let state = self.state.read().unwrap();
        state.lufs.map(|lufs| Loudness {
            lufs,
            settled: state.complete,
        })
    }

    /// Measure `sound`, which follows what is already there. Returns the loudness
    /// once there is enough to tell.
    fn measure(&self, sound: &[StereoFrame]) -> Option<f32> {
        if self.known_lufs.get().is_some() {
            return None;
        }
        let mut meter = self.meter.lock().unwrap();
        meter.push(sound);
        meter.lufs()
    }

    /// Add the song's sound from frame `at` on. What is already there stays, so
    /// a download may start over.
    pub fn push(&self, at: usize, sound: &[StereoFrame]) -> Result<(), String> {
        let _file = self.file.lock().unwrap();
        let arrived = self.state.read().unwrap().arrived;
        let sound = arrived.checked_sub(at).and_then(|n| sound.get(n..));
        let Some(sound) = sound.filter(|sound| !sound.is_empty()) else {
            return Ok(());
        };
        write_frames(&self.mix, arrived, sound, MIX_SCALE)
            .map_err(|e| format!("บันทึกเสียงเพลงไม่สำเร็จ: {e}"))?;
        let end = arrived + sound.len();
        let lufs = self.measure(sound);
        let mut state = self.state.write().unwrap();
        if end > state.frames {
            state.resize(end, self.step);
        }
        if let Some(live) = &mut state.live {
            live.mix[arrived..end].copy_from_slice(sound);
        }
        state.arrived = end;
        state.lufs = lufs;
        Ok(())
    }

    /// All of the song is there.
    pub fn finish(&self) -> Result<(), String> {
        let mut state = self.state.write().unwrap();
        if state.arrived == 0 {
            return Err("ไฟล์เสียงไม่มีข้อมูล".to_string());
        }
        let frames = state.arrived;
        state.resize(frames, self.step);
        state.complete = true;
        Ok(())
    }

    /// Take `melody`, which is part of the finished song, as its vocal. There is nothing to
    /// separate then.
    pub fn set_guide(&self, melody: Option<&[StereoFrame]>) -> Result<(), String> {
        let _file = self.file.lock().unwrap();
        let mut state = self.state.write().unwrap();
        let mut vocal = melody.unwrap_or_default().to_vec();
        vocal.resize(state.frames, StereoFrame::default());
        write_frames(&self.vocals, 0, &vocal, VOCAL_SCALE)
            .map_err(|e| format!("บันทึกเสียงทำนองไม่สำเร็จ: {e}"))?;
        state.made.fill(Some(GUIDE_MODEL));
        let guide = if melody.is_some() {
            Guide::Melody
        } else {
            Guide::Missing
        };
        let _ = self.guide.set(guide);
        Ok(())
    }

    /// Set for MIDI songs only.
    pub fn guide(&self) -> Option<Guide> {
        self.guide.get().copied()
    }

    pub fn length(&self) -> Length {
        let state = self.state.read().unwrap();
        Length {
            frames: state.frames,
            arrived: state.arrived,
            complete: state.complete,
        }
    }

    /// Whether playback can start.
    pub fn can_start(&self) -> bool {
        let Length {
            arrived, complete, ..
        } = self.length();
        complete || arrived as f64 >= START_SECS * f64::from(self.rate)
    }

    pub fn duration_secs(&self) -> f64 {
        self.length().frames as f64 / f64::from(self.rate)
    }

    pub fn failed(&self) -> bool {
        self.failed.load(Ordering::Relaxed)
    }

    pub fn set_failed(&self, failed: bool) {
        self.failed.store(failed, Ordering::Relaxed);
    }

    pub fn set_position(&self, frame: usize) {
        self.position.store(frame, Ordering::Relaxed);
    }

    /// The region playing `lead_secs` from now.
    fn region_in(&self, lead_secs: f64) -> usize {
        let lead = (lead_secs * f64::from(self.rate)) as usize;
        (self.position.load(Ordering::Relaxed) + lead) / self.step
    }

    /// The first region `model` still has to make from `lead_secs` after the
    /// playing position on, looking `within_secs` ahead of that.
    pub fn next_ahead(&self, model: &Model, lead_secs: f64, within_secs: f64) -> Option<usize> {
        let ahead = (within_secs * f64::from(self.rate) / self.step as f64).ceil();
        let first = self.region_in(lead_secs);
        self.first_missing(model, first..first.saturating_add(ahead as usize))
    }

    /// The next region to make: from `lead_secs` after the playing position on,
    /// then before it.
    pub fn next(&self, model: &Model, lead_secs: f64) -> Option<usize> {
        let first = self.region_in(lead_secs);
        self.first_missing(model, first..usize::MAX)
            .or_else(|| self.first_missing(model, 0..first))
    }

    /// Only regions whose whole segment has been downloaded count.
    fn first_missing(&self, model: &Model, regions: Range<usize>) -> Option<usize> {
        if self.failed() || self.guide().is_some() {
            return None;
        }
        let state = self.state.read().unwrap();
        let there = if state.complete {
            state.made.len()
        } else {
            let segments = state.arrived.checked_sub(self.segment);
            segments.map_or(0, |rest| rest / self.step + 1)
        };
        let end = regions.end.min(there).min(state.made.len());
        (regions.start..end).find(|&i| state.made[i] != Some(model.id))
    }

    /// The whole song has been separated by `model`.
    pub fn is_whole(&self, model: &Model) -> bool {
        let state = self.state.read().unwrap();
        state.complete && state.made.iter().all(|m| *m == Some(model.id))
    }

    /// How much of the song has its vocal, 0 to 100.
    pub fn percent(&self) -> u8 {
        let made = &self.state.read().unwrap().made;
        (made.iter().flatten().count() * 100 / made.len().max(1)) as u8
    }

    /// The song's own sound for region `index`, as long as the model wants it
    /// (shorter at the end of the song).
    pub fn segment(&self, index: usize) -> Result<Planar, String> {
        self.part(index * self.step, self.segment)
    }

    /// The song's own sound from frame `start` on, at most `frames` of it.
    pub fn part(&self, start: usize, frames: usize) -> Result<Planar, String> {
        let there = self.length().arrived.saturating_sub(start);
        let sound = read_frames(&self.mix, start, frames.min(there), MIX_SCALE)
            .map_err(|e| format!("อ่านไฟล์เสียงไม่สำเร็จ: {e}"))?;
        Ok(sound.into_iter().map(|[l, r]| (l, r)).unzip())
    }

    /// Keep the vocal `model` made for region `index`.
    pub fn store(
        &self,
        index: usize,
        model: &'static Model,
        (left, right): &Planar,
    ) -> Result<(), String> {
        let _file = self.file.lock().unwrap();
        let mut vocal: Vec<StereoFrame> = left.iter().zip(right).map(|(l, r)| [*l, *r]).collect();
        let start = index * self.step;
        let (before, after) = {
            let made = &self.state.read().unwrap().made;
            let before = index.checked_sub(1).is_some_and(|i| made[i].is_some());
            (before, made.get(index + 1) == Some(&Some(model.id)))
        };
        let write = |vocal: &mut Vec<StereoFrame>| -> io::Result<()> {
            let overlap = self.segment - self.step;
            // Already there: the end of the segment before, the start of the one after.
            if before {
                let old = self.read_vocal(start, overlap.min(vocal.len()))?;
                cross_fade(&old, &mut vocal[..], false);
            }
            if after && vocal.len() > self.step {
                let old = self.read_vocal(start + self.step, vocal.len() - self.step)?;
                cross_fade(&old, &mut vocal[self.step..], true);
            }
            write_frames(&self.vocals, start, vocal, VOCAL_SCALE)
        };
        write(&mut vocal).map_err(|e| format!("บันทึกเสียงร้องที่แยกไม่สำเร็จ: {e}"))?;

        let mut state = self.state.write().unwrap();
        if let Some(live) = &mut state.live {
            live.vocal[start..start + vocal.len()].copy_from_slice(&vocal);
        }
        state.made[index] = Some(model.id);
        Ok(())
    }

    /// The separated vocal from `start_secs` to `end_secs` in mono, or `None` while some of
    /// it is still to be made.
    pub fn vocal(&self, start_secs: f64, end_secs: f64) -> Option<Result<Vec<f32>, String>> {
        let _file = self.file.lock().unwrap();
        let frame = |secs: f64| (secs.max(0.0) * f64::from(self.rate)) as usize;
        let (start, end) = {
            let state = self.state.read().unwrap();
            let (start, end) = (frame(start_secs), frame(end_secs).min(state.frames));
            if start < end {
                let made = state.made.get(start / self.step..=(end - 1) / self.step)?;
                made.iter().all(Option::is_some).then_some(())?;
            }
            (start, end.max(start))
        };
        if start == end {
            return Some(Ok(Vec::new()));
        }
        let sound = self.read_vocal(start, end - start);
        Some(
            sound
                .map(|sound| sound.iter().map(|[l, r]| (l + r) / 2.0).collect())
                .map_err(|e| format!("อ่านเสียงร้องที่แยกไว้ไม่สำเร็จ: {e}")),
        )
    }

    fn read_vocal(&self, start: usize, frames: usize) -> io::Result<Vec<StereoFrame>> {
        read_frames(&self.vocals, start, frames, VOCAL_SCALE)
    }

    /// Get ready to play: keeps the song and its vocal in memory, along with
    /// what is downloaded and separated from now on.
    pub fn load(&self) -> Result<(), String> {
        let _file = self.file.lock().unwrap();
        let (frames, arrived, made) = {
            let state = self.state.read().unwrap();
            (state.frames, state.arrived, state.made.clone())
        };
        let mut mix = read_frames(&self.mix, 0, arrived, MIX_SCALE)
            .map_err(|e| format!("อ่านไฟล์เสียงไม่สำเร็จ: {e}"))?;
        mix.resize(frames, StereoFrame::default());
        let mut vocal = vec![StereoFrame::default(); frames];
        for (index, _) in made.iter().enumerate().filter(|(_, m)| m.is_some()) {
            let start = index * self.step;
            let end = (start + self.step).min(frames);
            let part = self
                .read_vocal(start, end - start)
                .map_err(|e| format!("อ่านเสียงร้องที่แยกไว้ไม่สำเร็จ: {e}"))?;
            vocal[start..end].copy_from_slice(&part);
        }
        let mut state = self.state.write().unwrap();
        state.live = Some(Live { mix, vocal });
        // The length may have been corrected meanwhile.
        let frames = state.frames;
        state.resize(frames, self.step);
        Ok(())
    }

    /// Free the memory `load` took.
    pub fn unload(&self) {
        self.state.write().unwrap().live = None;
        self.set_position(0);
    }

    /// Call `mix` with the song and its vocal from frame `start` on, for at most
    /// `frames`, and how many frames of the vocal follow without a gap
    /// (`usize::MAX` when it is there to the end of the song).
    pub fn with_sound<T>(
        &self,
        start: usize,
        frames: usize,
        mix: impl FnOnce(&[StereoFrame], &[StereoFrame], usize) -> T,
    ) -> T {
        let state = self.state.read().unwrap();
        let first = start / self.step;
        let rest = state.made.get(first..).unwrap_or_default();
        let ahead = match rest.iter().position(Option::is_none) {
            Some(gap) => ((first + gap) * self.step).saturating_sub(start),
            None => usize::MAX,
        };
        let Some(live) = &state.live else {
            return mix(&[], &[], ahead);
        };
        let end = (start + frames).min(live.mix.len());
        let part = start.min(end)..end;
        mix(&live.mix[part.clone()], &live.vocal[part], ahead)
    }

    /// Pretend the regions were made, with a constant vocal.
    #[cfg(test)]
    pub fn fake(&self, regions: Range<usize>, vocal: f32) {
        for index in regions {
            let frames = self.segment(index).unwrap().0.len();
            let side = vec![vocal; frames];
            self.store(index, &super::MODELS[0], &(side.clone(), side))
                .unwrap();
        }
    }

    #[cfg(test)]
    pub fn step(&self) -> usize {
        self.step
    }
}

fn write_frames(path: &Path, start: usize, sound: &[StereoFrame], scale: f32) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(path)?;
    file.seek(SeekFrom::Start((start * FRAME_BYTES) as u64))?;
    let bytes: Vec<u8> = sound
        .iter()
        .flatten()
        .flat_map(|v| ((v * scale).round() as i16).to_le_bytes())
        .collect();
    file.write_all(&bytes)
}

fn read_frames(
    path: &Path,
    start: usize,
    frames: usize,
    scale: f32,
) -> io::Result<Vec<StereoFrame>> {
    let mut file = File::open(path)?;
    file.seek(SeekFrom::Start((start * FRAME_BYTES) as u64))?;
    let mut bytes = vec![0; frames * FRAME_BYTES];
    file.read_exact(&mut bytes)?;
    let sample = |b: [u8; 2]| f32::from(i16::from_le_bytes(b)) / scale;
    let (frames, _) = bytes.as_chunks::<FRAME_BYTES>();
    Ok(frames
        .iter()
        .map(|b| [sample([b[0], b[1]]), sample([b[2], b[3]])])
        .collect())
}

/// Fade between `old` and the start of `new`, over the length of `old`. `new`
/// comes in, or goes out when `leaving`.
fn cross_fade(old: &[StereoFrame], new: &mut [StereoFrame], leaving: bool) {
    let length = old.len() as f32;
    for (i, (old, new)) in old.iter().zip(new).enumerate() {
        let x = (i as f32 + 0.5) / length;
        let fade = 0.5 - 0.5 * (std::f32::consts::PI * x).cos();
        let share = if leaving { 1.0 - fade } else { fade };
        for (new, old) in new.iter_mut().zip(old) {
            *new = *new * share + old * (1.0 - share);
        }
    }
}

/// A quiet constant song of `secs` in a fresh folder.
#[cfg(test)]
pub fn test_song(secs: f32) -> (Stems, PathBuf) {
    let dir = std::env::temp_dir().join(format!("rustoke-stems-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let stems = Stems::new(&dir, MODEL_RATE);
    let sound = vec![[0.5; 2]; (secs * MODEL_RATE as f32) as usize];
    stems.push(0, &sound).unwrap();
    stems.finish().unwrap();
    (stems, dir)
}

#[cfg(test)]
mod tests {
    use super::super::MODELS;
    use super::*;

    #[test]
    fn a_guide_melody_is_the_vocal_and_leaves_nothing_to_separate() {
        let (stems, dir) = test_song(20.0);
        // Shorter than the song: silent from there on.
        stems.set_guide(Some(&vec![[0.25; 2]; 1000])).unwrap();
        assert_eq!(stems.guide(), Some(Guide::Melody));
        assert_eq!(stems.percent(), 100);
        assert!(MODELS.iter().all(|m| stems.next(m, 0.0).is_none()));
        stems.load().unwrap();
        stems.with_sound(990, 20, |mix, vocal, ahead| {
            assert_eq!(ahead, usize::MAX);
            assert!((mix[0][0] - 0.5).abs() < 0.001);
            assert!((vocal[0][0] - 0.25).abs() < 0.001 && vocal[15] == [0.0; 2]);
        });
        std::fs::remove_dir_all(dir).unwrap();

        let (stems, dir) = test_song(1.0);
        stems.set_guide(None).unwrap();
        assert_eq!(stems.guide(), Some(Guide::Missing));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_loudness_is_measured_unless_youtube_gives_it() {
        let (_, dir) = test_song(0.1);
        let tone = |level: f32| -> Vec<StereoFrame> {
            (0..MODEL_RATE)
                .map(|i| [(i as f32 * 0.14).sin() * level; 2])
                .collect()
        };
        let second = MODEL_RATE as usize;
        let stems = Stems::new(&dir, MODEL_RATE);
        assert_eq!(stems.loudness(), None);
        stems.push(0, &tone(0.1)).unwrap();
        let early = stems.loudness().unwrap();
        assert!(
            (early.lufs + 20.0).abs() < 0.5 && !early.settled,
            "{early:?}"
        );
        // A download that starts over is not measured twice.
        stems.push(0, &tone(1.0)).unwrap();
        assert_eq!(stems.loudness(), Some(early));
        stems.push(second, &tone(1.0)).unwrap();
        stems.finish().unwrap();
        let whole = stems.loudness().unwrap();
        assert!(whole.lufs > early.lufs + 10.0 && whole.settled, "{whole:?}");

        stems.set_lufs(-8.5);
        let (lufs, settled) = (-8.5, true);
        assert_eq!(stems.loudness(), Some(Loudness { lufs, settled }));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn regions_are_made_from_the_playing_position_on() {
        let (stems, dir) = test_song(20.0);
        let [kim, kara] = &MODELS;
        assert_eq!(stems.next(kim, 0.0), Some(0));
        stems.set_position(stems.step() * 2 + 5);
        assert_eq!(stems.next(kim, 0.0), Some(2));
        // Too late for the region playing now when it takes that long to make.
        assert_eq!(stems.next_ahead(kim, 4.5, 8.0), Some(3));
        stems.fake(2..5, 0.1);
        assert_eq!(stems.next_ahead(kim, 0.0, 8.0), None);
        assert_eq!(stems.next(kim, 4.5), Some(0));
        stems.fake(0..2, 0.1);
        assert_eq!((stems.next(kim, 0.0), stems.percent()), (None, 100));
        assert!(stems.is_whole(kim) && !stems.is_whole(kara));
        // Another model starts over without giving up what is there.
        assert_eq!((stems.next(kara, 0.0), stems.percent()), (Some(2), 100));
        stems.set_failed(true);
        assert_eq!(stems.next(kara, 0.0), None);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_song_can_be_used_while_it_arrives() {
        let (_, dir) = test_song(0.1);
        let stems = Stems::new(&dir, 1000);
        let kim = &MODELS[0];
        let sound = |from: usize, to: usize| -> Vec<StereoFrame> {
            (from..to).map(|i| [i as f32 / 40_000.0; 2]).collect()
        };
        stems.expect_secs(20.0);
        stems.push(0, &sound(0, 2000)).unwrap();
        assert!(!stems.can_start());
        assert_eq!(stems.next(kim, 0.0), None);
        stems.load().unwrap();
        // Another try starts over: what is there is not added again.
        stems.push(0, &sound(0, 1500)).unwrap();
        stems.push(1500, &sound(1500, 7000)).unwrap();
        assert!(stems.can_start());
        assert_eq!(
            (stems.next(kim, 0.0), stems.next(kim, 4.5)),
            (Some(0), Some(0))
        );
        stems.fake(0..1, 0.1);
        assert_eq!(stems.next(kim, 0.0), None);
        let length = |frames, arrived, complete| Length {
            frames,
            arrived,
            complete,
        };
        assert_eq!(stems.length(), length(20_000, 7000, false));
        // A little longer than expected.
        stems.push(7000, &sound(7000, 20_500)).unwrap();
        assert_eq!(stems.length(), length(20_500, 20_500, false));
        stems.finish().unwrap();
        assert_eq!(stems.length(), length(20_500, 20_500, true));
        let same = |mix: &[StereoFrame], vocal: &[StereoFrame], _| {
            let wanted = sound(0, 20_500);
            assert_eq!((mix.len(), vocal.len()), (20_500, 20_500));
            mix.iter()
                .zip(&wanted)
                .all(|(a, b)| (a[0] - b[0]).abs() < 1e-4)
        };
        assert!(stems.with_sound(0, usize::MAX, same));
        stems.unload();
        stems.load().unwrap();
        assert!(stems.with_sound(0, usize::MAX, same));

        // Shorter than expected: the regions past its end are gone.
        let short = Stems::new(&dir, 1000);
        assert!(short.finish().is_err());
        short.expect_secs(60.0);
        short.push(0, &sound(0, 9000)).unwrap();
        short.load().unwrap();
        short.finish().unwrap();
        short.fake(0..3, 0.0);
        assert!(short.is_whole(kim));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_vocal_is_whole_in_any_order_loaded_or_not() {
        let (stems, dir) = test_song(20.0);
        let frames = stems.length().frames;
        stems.fake(3..4, 0.25);
        stems.load().unwrap();
        stems.fake(1..2, 0.25);
        let step = stems.step();
        let ahead = |at| stems.with_sound(at, 10, |_, vocal, ahead| (vocal.len(), ahead));
        assert_eq!(ahead(step + 7), (10, step - 7));
        assert_eq!(ahead(0), (10, 0));
        for index in [4, 0, 2] {
            stems.fake(index..index + 1, 0.25);
        }
        assert_eq!(ahead(7), (10, usize::MAX));
        let same = |vocal: &[StereoFrame]| {
            vocal.len() == frames && vocal.iter().flatten().all(|v| (v - 0.25).abs() < 1e-3)
        };
        assert!(stems.with_sound(0, usize::MAX, |_, vocal, _| same(vocal)));
        assert!(same(&stems.read_vocal(0, frames).unwrap()));
        stems.unload();
        assert_eq!(ahead(7), (0, usize::MAX));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_part_of_the_vocal_is_there_once_all_of_it_is_made() {
        let (stems, dir) = test_song(20.0);
        let step = stems.step() as f64 / f64::from(stems.rate);
        stems.fake(1..3, 0.25);
        assert!(stems.vocal(0.0, step).is_none());
        assert!(stems.vocal(step * 2.5, step * 3.5).is_none());
        let part = stems.vocal(step * 1.5, step * 2.5).unwrap().unwrap();
        assert!(part.len().abs_diff(stems.step()) <= 1);
        assert!(part.iter().all(|v| (v - 0.25).abs() < 1e-3));
        // Nothing comes after the end.
        stems.fake(4..5, 0.25);
        let end = stems.vocal(19.0, 30.0).unwrap().unwrap();
        assert_eq!(end.len(), stems.rate as usize);
        assert!(stems.vocal(25.0, 30.0).unwrap().unwrap().is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn segments_fade_into_each_other() {
        let (stems, dir) = test_song(12.0);
        stems.fake(0..1, 0.0);
        stems.fake(1..2, 0.4);
        let vocal = |at: usize| {
            let read = stems.read_vocal(at, 1).unwrap();
            read[0][0]
        };
        let (step, overlap) = (stems.step(), stems.segment - stems.step());
        assert!(vocal(step).abs() < 0.01);
        assert!((vocal(step + overlap / 2) - 0.2).abs() < 0.01);
        assert!((vocal(step + overlap) - 0.4).abs() < 0.01);
        // The one before, made again, fades into the one that is there.
        stems.fake(0..1, 0.0);
        assert!((vocal(step + overlap - 1) - 0.4).abs() < 0.01);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
