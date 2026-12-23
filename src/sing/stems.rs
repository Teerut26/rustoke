//! One song's sound and as much of its vocal as has been separated so far.
//!
//! The song is cut into regions, one per model segment. A segment reaches a
//! little into the next region, where the two are cross-faded. Separated regions
//! go to a file, and also to memory while the song is playing.

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, RwLock};

use super::client::Planar;
use super::{MODEL_RATE, Model, SEGMENT};
use crate::audio::StereoFrame;

/// The part of a segment that reaches into the next region.
const OVERLAP: f64 = 0.25;
/// Vocals are stored as 16 bits a sample and may be louder than full scale.
const FULL_SCALE: f32 = i16::MAX as f32 / 2.0;
const FRAME_BYTES: usize = 4;

pub struct Stems {
    pub rate: u32,
    /// Length of the song.
    pub frames: usize,
    mix: PathBuf,
    vocals: PathBuf,
    segment: usize,
    step: usize,
    state: RwLock<State>,
    /// Held while the vocal file is written, or read to fill `State::live`.
    file: Mutex<()>,
    /// The frame being played.
    position: AtomicUsize,
    /// Separation gave up on this song.
    failed: AtomicBool,
}

struct State {
    /// The model each region was made with.
    made: Vec<Option<&'static str>>,
    /// The whole vocal, while the song is loaded for playing.
    live: Option<Vec<StereoFrame>>,
}

impl Stems {
    /// `mix` is the song as a stereo WAV; the vocal goes to a file next to it.
    pub fn open(mix: &Path) -> Result<Self, String> {
        let failed = |e| format!("เปิดไฟล์เสียงไม่สำเร็จ: {e}");
        let reader = hound::WavReader::open(mix).map_err(failed)?;
        let spec = reader.spec();
        let frames = reader.duration() as usize;
        if spec.channels != 2 || spec.sample_rate == 0 || frames == 0 {
            return Err("ไฟล์เสียงมีข้อมูลไม่ถูกต้อง".to_string());
        }
        let at_rate = f64::from(spec.sample_rate) / f64::from(MODEL_RATE);
        let segment = (SEGMENT as f64 * at_rate) as usize;
        let step = segment - (segment as f64 * OVERLAP) as usize;
        Ok(Self {
            rate: spec.sample_rate,
            frames,
            mix: mix.to_path_buf(),
            vocals: mix.with_file_name("vocals.pcm"),
            segment,
            step,
            state: RwLock::new(State {
                made: vec![None; frames.div_ceil(step)],
                live: None,
            }),
            file: Mutex::new(()),
            position: AtomicUsize::new(0),
            failed: AtomicBool::new(false),
        })
    }

    pub fn duration_secs(&self) -> f64 {
        self.frames as f64 / f64::from(self.rate)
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

    /// The region being played.
    fn here(&self) -> usize {
        self.position.load(Ordering::Relaxed) / self.step
    }

    /// The first region `model` still has to make from where the song is
    /// playing on, looking `within_secs` ahead.
    pub fn next_ahead(&self, model: &Model, within_secs: f64) -> Option<usize> {
        let ahead = (within_secs * f64::from(self.rate) / self.step as f64).ceil();
        let here = self.here();
        self.first_missing(model, here..here.saturating_add(ahead as usize))
    }

    /// The next region to make: from the playing position on, then before it.
    pub fn next(&self, model: &Model) -> Option<usize> {
        let here = self.here();
        self.first_missing(model, here..usize::MAX)
            .or_else(|| self.first_missing(model, 0..here))
    }

    fn first_missing(&self, model: &Model, regions: Range<usize>) -> Option<usize> {
        if self.failed() {
            return None;
        }
        let made = &self.state.read().unwrap().made;
        let end = regions.end.min(made.len());
        (regions.start..end).find(|&i| made[i] != Some(model.id))
    }

    /// How much of the song has its vocal, 0 to 100.
    pub fn percent(&self) -> u8 {
        let made = &self.state.read().unwrap().made;
        (made.iter().flatten().count() * 100 / made.len()) as u8
    }

    /// The song's own sound for region `index`, as long as the model wants it
    /// (shorter at the end of the song).
    pub fn segment(&self, index: usize) -> Result<Planar, String> {
        let read = || -> Result<Planar, hound::Error> {
            let mut reader = hound::WavReader::open(&self.mix)?;
            let start = index * self.step;
            let frames = self.segment.min(self.frames.saturating_sub(start));
            reader.seek(start as u32)?;
            let mut samples = reader.samples::<i16>();
            let (mut left, mut right) = (Vec::with_capacity(frames), Vec::with_capacity(frames));
            for _ in 0..frames {
                for side in [&mut left, &mut right] {
                    let sample = samples.next().ok_or(hound::Error::UnfinishedSample)??;
                    side.push(f32::from(sample) / 32768.0);
                }
            }
            Ok((left, right))
        };
        read().map_err(|e| format!("อ่านไฟล์เสียงไม่สำเร็จ: {e}"))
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
            self.write_vocal(start, vocal)
        };
        write(&mut vocal).map_err(|e| format!("บันทึกเสียงร้องที่แยกไม่สำเร็จ: {e}"))?;

        let mut state = self.state.write().unwrap();
        if let Some(live) = &mut state.live {
            live[start..start + vocal.len()].copy_from_slice(&vocal);
        }
        state.made[index] = Some(model.id);
        Ok(())
    }

    fn write_vocal(&self, start: usize, vocal: &[StereoFrame]) -> io::Result<()> {
        let mut file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(false)
            .open(&self.vocals)?;
        file.seek(SeekFrom::Start((start * FRAME_BYTES) as u64))?;
        let bytes: Vec<u8> = vocal
            .iter()
            .flatten()
            .flat_map(|v| ((v * FULL_SCALE).round() as i16).to_le_bytes())
            .collect();
        file.write_all(&bytes)
    }

    fn read_vocal(&self, start: usize, frames: usize) -> io::Result<Vec<StereoFrame>> {
        let mut file = File::open(&self.vocals)?;
        file.seek(SeekFrom::Start((start * FRAME_BYTES) as u64))?;
        let mut bytes = vec![0; frames * FRAME_BYTES];
        file.read_exact(&mut bytes)?;
        let sample = |b: [u8; 2]| f32::from(i16::from_le_bytes(b)) / FULL_SCALE;
        let (frames, _) = bytes.as_chunks::<FRAME_BYTES>();
        Ok(frames
            .iter()
            .map(|b| [sample([b[0], b[1]]), sample([b[2], b[3]])])
            .collect())
    }

    /// Get ready to play: returns the song and keeps its vocal in memory, along
    /// with what is separated from now on.
    pub fn load(&self) -> Result<Vec<StereoFrame>, String> {
        let mix = crate::audio::decode_wav_stereo(&self.mix, self.rate)?;
        let _file = self.file.lock().unwrap();
        let mut live = vec![StereoFrame::default(); self.frames];
        let made = self.state.read().unwrap().made.clone();
        for (index, _) in made.iter().enumerate().filter(|(_, m)| m.is_some()) {
            let start = index * self.step;
            let end = (start + self.step).min(self.frames);
            let vocal = self
                .read_vocal(start, end - start)
                .map_err(|e| format!("อ่านเสียงร้องที่แยกไว้ไม่สำเร็จ: {e}"))?;
            live[start..end].copy_from_slice(&vocal);
        }
        self.state.write().unwrap().live = Some(live);
        Ok(mix)
    }

    /// Free the memory `load` took.
    pub fn unload(&self) {
        self.state.write().unwrap().live = None;
        self.set_position(0);
    }

    /// Call `mix` with the vocal from frame `start` on, for at most `frames`,
    /// and how many frames of it follow without a gap (`usize::MAX` when it is
    /// there to the end of the song).
    pub fn with_vocal<T>(
        &self,
        start: usize,
        frames: usize,
        mix: impl FnOnce(&[StereoFrame], usize) -> T,
    ) -> T {
        let state = self.state.read().unwrap();
        let first = start / self.step;
        let rest = state.made.get(first..).unwrap_or_default();
        let ahead = match rest.iter().position(Option::is_none) {
            Some(gap) => ((first + gap) * self.step).saturating_sub(start),
            None => usize::MAX,
        };
        let vocal = state.live.as_deref().and_then(|v| v.get(start..));
        let vocal = vocal.unwrap_or_default();
        mix(&vocal[..frames.min(vocal.len())], ahead)
    }

    /// The whole vocal, once every region is made.
    pub fn whole_vocal(&self) -> Option<Vec<StereoFrame>> {
        if self.percent() < 100 {
            return None;
        }
        let _file = self.file.lock().unwrap();
        self.read_vocal(0, self.frames).ok()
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
    let path = dir.join("input.wav");
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: MODEL_RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(&path, spec).unwrap();
    for _ in 0..(secs * MODEL_RATE as f32) as usize * 2 {
        writer.write_sample(16384i16).unwrap();
    }
    writer.finalize().unwrap();
    (Stems::open(&path).unwrap(), dir)
}

#[cfg(test)]
mod tests {
    use super::super::MODELS;
    use super::*;

    #[test]
    fn regions_are_made_from_the_playing_position_on() {
        let (stems, dir) = test_song(20.0);
        let [kim, kara] = &MODELS;
        assert_eq!(stems.next(kim), Some(0));
        stems.set_position(stems.step() * 2 + 5);
        assert_eq!(stems.next(kim), Some(2));
        stems.fake(2..5, 0.1);
        assert_eq!(stems.next_ahead(kim, 8.0), None);
        assert_eq!(stems.next(kim), Some(0));
        stems.fake(0..2, 0.1);
        assert_eq!((stems.next(kim), stems.percent()), (None, 100));
        // Another model starts over without giving up what is there.
        assert_eq!((stems.next(kara), stems.percent()), (Some(2), 100));
        stems.set_failed(true);
        assert_eq!(stems.next(kara), None);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_vocal_is_whole_in_any_order_loaded_or_not() {
        let (stems, dir) = test_song(20.0);
        stems.fake(3..4, 0.25);
        assert_eq!(stems.load().unwrap().len(), stems.frames);
        stems.fake(1..2, 0.25);
        let step = stems.step();
        let ahead = |at| stems.with_vocal(at, 10, |vocal, ahead| (vocal.len(), ahead));
        assert_eq!(ahead(step + 7), (10, step - 7));
        assert_eq!(ahead(0), (10, 0));
        for index in [4, 0, 2] {
            stems.fake(index..index + 1, 0.25);
        }
        assert_eq!(ahead(7), (10, usize::MAX));
        let same = |vocal: &[StereoFrame]| {
            vocal.len() == stems.frames && vocal.iter().flatten().all(|v| (v - 0.25).abs() < 1e-3)
        };
        assert!(stems.with_vocal(0, usize::MAX, |vocal, _| same(vocal)));
        assert!(same(&stems.whole_vocal().unwrap()));
        stems.unload();
        assert_eq!(ahead(7), (0, usize::MAX));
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
