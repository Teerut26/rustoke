//! Takes the song out of what the microphone hears.
//!
//! What was sent to the speakers is known. For every frequency the path from the
//! speakers through the room to the microphone is estimated as a few complex
//! factors, one per frame of delay, and the song that arrives that way is
//! subtracted. Moments in which somebody sings count less for the estimate.

use realfft::num_complex::Complex;
use realfft::{RealFftPlanner, RealToComplex};
use std::f32::consts::PI;
use std::sync::Arc;

use super::{BINS, FRAME, HOP, RATE};

type C = Complex<f32>;

/// Frames of delay per frequency: the reverberation of a room for about 0.15 s.
const TAPS: usize = 7;
/// Taps ahead of the found delay, in case that was a little late.
const EARLY: usize = 1;
const ROUNDS: usize = 4;
/// The peak of the delay must stand out this much from the rest.
const SURE: f32 = 9.0;

/// Spectra of overlapping frames.
pub struct Frames {
    fft: Arc<dyn RealToComplex<f32>>,
    window: Vec<f32>,
}

pub type Spectrum = Vec<C>;

impl Frames {
    pub fn new() -> Self {
        let window = (0..FRAME)
            .map(|i| 0.5 - 0.5 * (2.0 * PI * i as f32 / FRAME as f32).cos())
            .collect();
        Self {
            fft: RealFftPlanner::new().plan_fft_forward(FRAME),
            window,
        }
    }

    /// Spectra of `count` frames of `sound`, which is silent past its end.
    pub fn of(&self, sound: &[f32], count: usize) -> Vec<Spectrum> {
        let mut out = self.fft.make_output_vec();
        (0..count)
            .map(|t| {
                let part = sound.get(t * HOP..).unwrap_or_default();
                let mut frame: Vec<f32> =
                    part.iter().zip(&self.window).map(|(a, b)| a * b).collect();
                frame.resize(FRAME, 0.0);
                self.fft
                    .process(&mut frame, &mut out)
                    .expect("lengths match the plan");
                out[..BINS].to_vec()
            })
            .collect()
    }
}

/// How many samples after `played` the same sound is in `heard`, looking no
/// further than `most`. None when it is not there, as with headphones.
pub fn find_delay(played: &[f32], heard: &[f32], most: usize) -> Option<usize> {
    let size = (played.len().max(heard.len()) + most).next_power_of_two();
    let mut planner = RealFftPlanner::<f32>::new();
    let forward = planner.plan_fft_forward(size);
    let spectrum = |sound: &[f32]| {
        let mut input = sound.to_vec();
        input.resize(size, 0.0);
        let mut out = forward.make_output_vec();
        forward
            .process(&mut input, &mut out)
            .expect("lengths match the plan");
        out
    };
    let (played, heard) = (spectrum(played), spectrum(heard));
    // Only the phase counts, so that a loud bass does not blur the peak.
    let bin = |hz: usize| hz * size / RATE;
    let mut cross: Vec<C> = played
        .iter()
        .zip(&heard)
        .enumerate()
        .map(|(k, (p, h))| {
            let c = h * p.conj();
            let size = c.norm();
            if size > 1e-12 && (bin(150)..bin(4000)).contains(&k) {
                c / size
            } else {
                C::default()
            }
        })
        .collect();
    let back = planner.plan_fft_inverse(size);
    let mut correlation = back.make_output_vec();
    back.process(&mut cross, &mut correlation).ok()?;
    let range = &correlation[..most];
    let (at, peak) = range
        .iter()
        .map(|v| v.abs())
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(&b.1))?;
    let usual = (range.iter().map(|v| v * v).sum::<f32>() / most as f32).sqrt();
    (peak > SURE * usual).then_some(at)
}

/// What is left of `heard` without `played`, and the power that was taken out.
/// Both are frames of the same moments.
pub fn cancel(played: &[Spectrum], heard: &[Spectrum]) -> (Vec<Spectrum>, Vec<Vec<f32>>) {
    let count = heard.len();
    let mut left = heard.to_vec();
    let mut echo = vec![vec![0.0; BINS]; count];
    let none = [C::default(); TAPS];
    for k in 0..BINS {
        let taps: Vec<[C; TAPS]> = (0..count)
            .map(|t| {
                std::array::from_fn(|l| {
                    let from = (t + EARLY).checked_sub(l);
                    from.and_then(|t| played.get(t)).map_or(none[0], |s| s[k])
                })
            })
            .collect();
        let power: f32 = taps.iter().map(|x| x[EARLY].norm_sqr()).sum::<f32>() / count as f32;
        if power < 1e-9 {
            continue;
        }
        let loudness: f32 = heard.iter().map(|s| s[k].norm_sqr()).sum::<f32>() / count as f32;
        let floor = loudness * 1e-3 + 1e-12;
        let mut path = none;
        for round in 0..ROUNDS {
            // Normal equations of the weighted least squares fit.
            let mut a = [[C::default(); TAPS]; TAPS];
            let mut b = none;
            let mut total = 0.0;
            for (x, s) in taps.iter().zip(heard) {
                let weight = if round == 0 {
                    1.0
                } else {
                    1.0 / ((s[k] - through(&path, x)).norm_sqr() + floor)
                };
                total += weight;
                for i in 0..TAPS {
                    let wx = x[i].conj() * weight;
                    b[i] += wx * s[k];
                    for j in 0..TAPS {
                        a[i][j] += wx * x[j];
                    }
                }
            }
            for (i, row) in a.iter_mut().enumerate() {
                row[i] += power * total * 1e-4;
            }
            path = solve(a, b);
        }
        for (t, x) in taps.iter().enumerate() {
            let y = through(&path, x);
            left[t][k] -= y;
            echo[t][k] = y.norm_sqr();
        }
    }
    (left, echo)
}

fn through(path: &[C; TAPS], x: &[C; TAPS]) -> C {
    path.iter().zip(x).map(|(h, x)| h * x).sum()
}

/// Gaussian elimination. `a` is positive definite, so it needs no pivoting.
fn solve(mut a: [[C; TAPS]; TAPS], mut b: [C; TAPS]) -> [C; TAPS] {
    for i in 0..TAPS {
        let pivot = a[i];
        for r in i + 1..TAPS {
            let f = a[r][i] / pivot[i];
            for (v, p) in a[r].iter_mut().zip(&pivot).skip(i) {
                *v -= f * p;
            }
            let known = b[i];
            b[r] -= f * known;
        }
    }
    for i in (0..TAPS).rev() {
        let known: C = (i + 1..TAPS).map(|j| a[i][j] * b[j]).sum();
        b[i] = (b[i] - known) / a[i][i];
    }
    b
}
