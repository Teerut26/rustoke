//! Streaming conversion of mono sound to a lower rate: the one the score works at, or that
//! of speech recognition.

use std::f32::consts::PI;

use super::RATE;

/// Steps between two input samples for which the filter is prepared.
const PHASES: usize = 128;
/// Zero crossings of the filter on each side.
const CROSSINGS: f64 = 10.0;

pub struct Resampler {
    /// Input samples per output sample.
    step: f64,
    /// One filter per phase, `2 * half` long.
    filters: Vec<Vec<f32>>,
    half: usize,
    input: Vec<f32>,
    /// Where the next output sample lies in `input`.
    at: f64,
}

impl Resampler {
    pub fn new(rate: u32) -> Self {
        Self::between(rate, RATE as u32)
    }

    pub fn between(from: u32, to: u32) -> Self {
        let step = f64::from(from) / f64::from(to);
        // Cycles per input sample that still pass.
        let cutoff = 0.45 / step.max(1.0);
        let half = (CROSSINGS / (2.0 * cutoff)).ceil() as usize;
        let filters = (0..PHASES)
            .map(|phase| {
                let shift = phase as f32 / PHASES as f32;
                let mut filter: Vec<f32> = (0..2 * half)
                    .map(|i| {
                        let x = i as f32 - (half as f32 - 1.0) - shift;
                        let turn = 2.0 * PI * cutoff as f32 * x;
                        let sinc = if x.abs() < 1e-6 {
                            1.0
                        } else {
                            turn.sin() / turn
                        };
                        sinc * (0.5 + 0.5 * (PI * x / half as f32).cos())
                    })
                    .collect();
                let sum: f32 = filter.iter().sum();
                filter.iter_mut().for_each(|v| *v /= sum);
                filter
            })
            .collect();
        Self {
            step,
            filters,
            half,
            // Silence before the start, so that the output is not late.
            input: vec![0.0; half],
            at: half as f64,
        }
    }

    pub fn push(&mut self, sound: impl Iterator<Item = f32>, out: &mut Vec<f32>) {
        self.input.extend(sound);
        loop {
            let whole = self.at as usize;
            if whole + self.half >= self.input.len() {
                break;
            }
            let phase = ((self.at - whole as f64) * PHASES as f64) as usize;
            let from = whole + 1 - self.half;
            let part = &self.input[from..from + 2 * self.half];
            let filter = &self.filters[phase];
            out.push(part.iter().zip(filter).map(|(a, b)| a * b).sum());
            self.at += self.step;
        }
        let used = (self.at as usize + 1).saturating_sub(self.half);
        let used = used.min(self.input.len());
        self.input.drain(..used);
        self.at -= used as f64;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_time_and_pitch_and_drops_what_is_too_high() {
        for rate in [16_000, 44_100, 48_000] {
            let tone = |hz: f32, rate: f32| move |i: usize| (2.0 * PI * hz * i as f32 / rate).sin();
            let mut out = Vec::new();
            let mut resampler = Resampler::new(rate);
            let sound: Vec<f32> = (0..rate as usize).map(tone(440.0, rate as f32)).collect();
            for part in sound.chunks(777) {
                resampler.push(part.iter().copied(), &mut out);
            }
            assert!(out.len().abs_diff(RATE) < 30, "{}", out.len());
            for (i, v) in out.iter().enumerate().skip(50) {
                let expected = tone(440.0, RATE as f32)(i);
                assert!((v - expected).abs() < 0.05, "{rate} {i}: {v} {expected}");
            }

            let mut out = Vec::new();
            let high = (0..rate as usize).map(tone(7500.0, rate as f32));
            Resampler::new(rate).push(high, &mut out);
            assert!(out[50..].iter().all(|v| v.abs() < 0.05));
        }
    }
}
