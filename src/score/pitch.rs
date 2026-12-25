//! Finds the note sung in a frame, from the power of its spectrum.

use std::sync::Arc;

use realfft::num_complex::Complex;
use realfft::{ComplexToReal, RealFftPlanner};

use super::{BINS, FRAME, RATE};

const LOWEST_HZ: f32 = 75.0;
const HIGHEST_HZ: f32 = 900.0;
/// The autocorrelation is made this much finer than the sound's own samples.
const FINER: usize = 4;
/// Of several peaks the shortest period wins if it is about as good as the best.
const AS_GOOD: f32 = 0.85;

/// A note and how clearly it stands out, from 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct Note {
    /// In semitones above A4 (440 Hz).
    pub semitones: f32,
    pub clarity: f32,
}

pub struct PitchFinder {
    back: Arc<dyn ComplexToReal<f32>>,
}

impl PitchFinder {
    pub fn new() -> Self {
        Self {
            back: RealFftPlanner::new().plan_fft_inverse(FRAME * FINER),
        }
    }

    pub fn find(&self, power: &[f32]) -> Option<Note> {
        let mut spectrum = self.back.make_input_vec();
        let lowest = LOWEST_HZ as usize * FRAME / RATE;
        for k in lowest..BINS {
            // Compressed, so that one strong overtone does not decide alone.
            spectrum[k] = Complex::new(power[k].max(0.0).powf(0.35), 0.0);
        }
        let mut wave = self.back.make_output_vec();
        self.back.process(&mut spectrum, &mut wave).ok()?;
        let whole = wave[0];
        if whole <= 0.0 {
            return None;
        }
        let rate = (RATE * FINER) as f32;
        let range = (rate / HIGHEST_HZ) as usize..(rate / LOWEST_HZ) as usize;
        let peaks = || {
            range
                .clone()
                .filter(|&i| wave[i] >= wave[i - 1] && wave[i] > wave[i + 1])
        };
        let best = peaks().map(|i| wave[i]).fold(0.0, f32::max);
        if best <= 0.0 {
            return None;
        }
        let at = peaks().find(|&i| wave[i] >= AS_GOOD * best)?;
        // The top of the parabola through the peak and its neighbours.
        let (a, b, c) = (wave[at - 1], wave[at], wave[at + 1]);
        let bend = a - 2.0 * b + c;
        let shift = if bend < 0.0 {
            0.5 * (a - c) / bend
        } else {
            0.0
        };
        let hz = rate / (at as f32 + shift);
        Some(Note {
            semitones: 12.0 * (hz / 440.0).log2(),
            clarity: (b / whole).clamp(0.0, 1.0),
        })
    }
}

/// Distance between two notes in semitones, whatever their octaves.
pub fn distance(a: f32, b: f32) -> f32 {
    let d = (a - b).rem_euclid(12.0);
    d.min(12.0 - d)
}

#[cfg(test)]
mod tests {
    use super::super::echo::Frames;
    use super::*;
    use std::f32::consts::PI;

    #[test]
    fn finds_notes_of_low_and_high_voices() {
        let frames = Frames::new();
        let finder = PitchFinder::new();
        for semitones in [-28.0f32, -20.5, -12.0, -7.0, 0.0, 5.3, 10.0] {
            let hz = 440.0 * 2f32.powf(semitones / 12.0);
            let sound: Vec<f32> = (0..FRAME)
                .map(|i| {
                    let t = i as f32 / RATE as f32;
                    (1..12)
                        .filter(|h| hz * *h as f32 * 2.0 < RATE as f32)
                        .map(|h| (2.0 * PI * hz * h as f32 * t + h as f32).sin() / h as f32)
                        .sum()
                })
                .collect();
            let spectrum = &frames.of(&sound, 1)[0];
            let power: Vec<f32> = spectrum.iter().map(|c| c.norm_sqr()).collect();
            let note = finder.find(&power).unwrap();
            let off = distance(note.semitones, semitones);
            assert!(off < 0.25, "{semitones}: {note:?}");
            assert!(note.clarity > 0.5, "{semitones}: {note:?}");
        }
    }

    #[test]
    fn octaves_do_not_count() {
        assert_eq!(distance(1.0, 13.0), 0.0);
        assert_eq!(distance(-11.0, 0.0), 1.0);
        assert_eq!(distance(3.0, 9.0), 6.0);
    }
}
