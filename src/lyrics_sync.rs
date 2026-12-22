//! Fit synced lyrics to the separated vocal track: find the one time shift that
//! best puts the line starts where the singer actually comes in.

use std::path::Path;

use crate::model::Lyrics;

/// Length of one loudness frame.
const FRAME_MS: i64 = 50;
/// Largest shift searched either way. Music videos often have long intros.
const MAX_SHIFT_MS: i64 = 60_000;
/// Fewer sung lines than this say too little about the timing.
const MIN_LINES: usize = 6;
/// Shifts smaller than this are not worth applying.
const MIN_SHIFT_MS: i64 = 250;
/// Frames this far below the loud parts count as silence.
const SILENCE_DB: f32 = 25.0;
/// A shift is used only if it fits this well, and this much better than none.
const MIN_SCORE: f32 = 0.25;
const MIN_GAIN: f32 = 0.10;
/// Cost per second of shift, so that of two equal verses the nearer one wins.
const SHIFT_COST: f32 = 0.002;

/// Milliseconds to add to the lyric times (positive: show later), or `None`
/// when the vocals do not point clearly enough to a shift.
pub fn estimate_offset_ms(vocals: &Path, lyrics: &Lyrics) -> Option<i64> {
    best_shift(&voice_activity(vocals)?, lyrics)
}

/// Which frames of the vocal track have singing in them.
fn voice_activity(path: &Path) -> Option<Vec<bool>> {
    let mut reader = hound::WavReader::open(path).ok()?;
    let spec = reader.spec();
    let per_frame =
        (i64::from(spec.sample_rate) * i64::from(spec.channels) * FRAME_MS / 1000) as usize;
    if per_frame == 0 {
        return None;
    }
    let loudness = match spec.sample_format {
        hound::SampleFormat::Float => frame_db(reader.samples::<f32>(), 1.0, per_frame),
        hound::SampleFormat::Int => {
            let full_scale = (1u64 << (spec.bits_per_sample.max(1) - 1)) as f32;
            frame_db(reader.samples::<i32>(), full_scale, per_frame)
        }
    }?;
    let mut sorted = loudness.clone();
    sorted.sort_by(f32::total_cmp);
    let loud = *sorted.get(sorted.len() * 95 / 100)?;
    let threshold = (loud - SILENCE_DB).max(-50.0);
    Some(loudness.iter().map(|&db| db > threshold).collect())
}

fn frame_db<S: Into<f64>>(
    samples: impl Iterator<Item = Result<S, hound::Error>>,
    full_scale: f32,
    per_frame: usize,
) -> Option<Vec<f32>> {
    let mut frames = Vec::new();
    let (mut sum, mut count) = (0.0f64, 0usize);
    for sample in samples {
        let value = sample.ok()?.into() / f64::from(full_scale);
        sum += value * value;
        count += 1;
        if count == per_frame {
            frames.push(10.0 * (sum / count as f64).max(1e-12).log10() as f32);
            (sum, count) = (0.0, 0);
        }
    }
    Some(frames)
}

fn best_shift(active: &[bool], lyrics: &Lyrics) -> Option<i64> {
    let starts: Vec<i64> = lyrics
        .synced
        .iter()
        .filter(|line| !line.text.trim().is_empty())
        .map(|line| line.t_ms / FRAME_MS)
        .collect();
    if starts.len() < MIN_LINES {
        return None;
    }
    // Running total, so that any window is counted in one step.
    let mut total = vec![0u32];
    for &on in active {
        total.push(total[total.len() - 1] + u32::from(on));
    }
    // Share of active frames in a window; outside the track is silence.
    let share = |from: i64, to: i64| {
        let clamp = |i: i64| i.clamp(0, active.len() as i64) as usize;
        (total[clamp(to)] - total[clamp(from)]) as f32 / (to - from) as f32
    };
    let (before, after) = (600 / FRAME_MS, 1_200 / FRAME_MS);
    // A line fits when it goes from quiet to singing, or at least is sung.
    let score = |shift: i64| {
        let sum: f32 = starts
            .iter()
            .map(|&start| {
                let at = start + shift;
                let sung = share(at, at + after);
                0.7 * (sung - share(at - before, at)) + 0.3 * sung
            })
            .sum();
        sum / starts.len() as f32
    };
    let cost = |shift: i64| SHIFT_COST * (shift * FRAME_MS).abs() as f32 / 1000.0;
    let range = MAX_SHIFT_MS / FRAME_MS;
    let (shift, best) = (-range..=range)
        .map(|shift| (shift, score(shift) - cost(shift)))
        .max_by(|a, b| a.1.total_cmp(&b.1))?;
    let clear = best >= MIN_SCORE && best - score(0) >= MIN_GAIN;
    let offset = shift * FRAME_MS;
    (clear && offset.abs() >= MIN_SHIFT_MS).then_some(offset)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::LyricLine;

    const STARTS: [i64; 8] = [5_000, 9_500, 13_000, 19_000, 22_500, 31_000, 36_000, 44_000];

    fn lyrics() -> Lyrics {
        Lyrics {
            synced: STARTS
                .iter()
                .map(|&t_ms| LyricLine {
                    t_ms,
                    text: "la".into(),
                })
                .collect(),
            plain: None,
        }
    }

    /// Two seconds of singing at every line start, `late_ms` after the lyrics.
    fn sung(late_ms: i64) -> Vec<bool> {
        let mut active = vec![false; (70_000 / FRAME_MS) as usize];
        for start in STARTS {
            let from = ((start + late_ms) / FRAME_MS) as usize;
            active[from..from + (2_000 / FRAME_MS) as usize].fill(true);
        }
        active
    }

    #[test]
    fn finds_a_late_or_early_vocal() {
        for late in [7_300, -3_000, 1_000] {
            let found = best_shift(&sung(late), &lyrics()).unwrap();
            assert!((found - late).abs() <= 100, "{late} -> {found}");
        }
    }

    #[test]
    fn leaves_good_or_unclear_timing_alone() {
        assert_eq!(best_shift(&sung(0), &lyrics()), None);
        assert_eq!(best_shift(&vec![false; 1_400], &lyrics()), None);
        assert_eq!(best_shift(&vec![true; 1_400], &lyrics()), None);
    }

    #[test]
    fn reads_a_wav_file() {
        let path = std::env::temp_dir().join(format!("rustoke-{}.wav", uuid::Uuid::new_v4()));
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 8_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(&path, spec).unwrap();
        for i in 0..1_600 {
            writer
                .write_sample(if i < 800 { 0i16 } else { 8_000 })
                .unwrap();
        }
        writer.finalize().unwrap();
        assert_eq!(voice_activity(&path).unwrap(), [false, false, true, true]);
        std::fs::remove_file(path).unwrap();
    }
}
