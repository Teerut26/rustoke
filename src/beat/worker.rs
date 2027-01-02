//! The beat worker: `rustoke --beat-worker <runtime dir> <model file> <threads>`, a
//! process like the separation worker and with the same protocol. Each request is a
//! window of the song; the answer has the log-odds of a beat and of the first beat
//! of a bar for each of its frames. Runs on the CPU, where the model is quick
//! enough and out of the way of separation.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;

use ort::session::Session;
use ort::value::Tensor;
use realfft::{RealFftPlanner, RealToComplex};

use super::{HOP, MODEL_RATE};
use crate::sing::client::{ChildConn, Ep, Planar};
use crate::sing::files;
use crate::sing::worker::{Result, cpu_session, open_runtime, resample, serve};

pub const FLAG: &str = "--beat-worker";
const N_FFT: usize = 1024;
const BANDS: usize = 128;
const LOWEST_HZ: f64 = 30.0;
const HIGHEST_HZ: f64 = 11_000.0;

/// A running worker, stopped when dropped.
pub struct Worker(ChildConn);

impl Worker {
    pub fn start() -> std::result::Result<Self, String> {
        // Separation needs cores too where it has no GPU.
        let share = if Ep::preferred() == Ep::Cpu { 4 } else { 2 };
        let threads = thread::available_parallelism().map_or(1, |n| (n.get() / share).clamp(1, 4));
        let args = [
            files::runtime_dir().into_os_string(),
            files::beat_model_path().into_os_string(),
            threads.to_string().into(),
        ];
        ChildConn::spawn(FLAG, &args, Ep::Cpu, "beat-worker.log").map(Self)
    }

    /// The log-odds of a beat, and of the first of a bar, for each frame.
    pub fn analyse(
        &mut self,
        rate: u32,
        (l, r): (&[f32], &[f32]),
    ) -> std::result::Result<Planar, String> {
        self.0.ask(rate, l, r)
    }
}

pub fn main(args: &[OsString]) -> Result<()> {
    let [runtime, model_file, threads] = args else {
        return Err(format!("usage: {FLAG} <runtime> <model> <threads>").into());
    };
    let threads: usize = threads.to_string_lossy().parse().unwrap_or(2);
    let mut model = Model::load(&PathBuf::from(runtime), Path::new(model_file), threads)?;
    // The first run is slow: have it over with before a song needs it.
    model.run(&vec![0.0; HOP * 100])?;
    serve(Ep::Cpu, |rate, l, r| {
        let (l, r) = if rate == MODEL_RATE {
            (l.to_vec(), r.to_vec())
        } else {
            resample(l, r, rate, MODEL_RATE)?
        };
        let mono: Vec<f32> = l.iter().zip(&r).map(|(l, r)| (l + r) / 2.0).collect();
        model.run(&mono)
    })
}

struct Model {
    session: Session,
    input: String,
    mel: LogMel,
}

impl Model {
    fn load(runtime: &Path, file: &Path, threads: usize) -> Result<Self> {
        let env = open_runtime(runtime)?;
        let session = cpu_session(&env, threads)?
            .commit_from_file(file)
            .map_err(|e| e.to_string())?;
        let input = session.inputs().first().ok_or("model without inputs")?;
        Ok(Self {
            input: input.name().to_string(),
            session,
            mel: LogMel::new(),
        })
    }

    fn run(&mut self, mono: &[f32]) -> Result<Planar> {
        let mel = self.mel.of(mono);
        let shape = [1usize, mel.len() / BANDS, BANDS];
        let tensor = Tensor::from_array((shape, mel)).map_err(|e| e.to_string())?;
        let outs = self
            .session
            .run(ort::inputs![self.input.as_str() => tensor])
            .map_err(|e| e.to_string())?;
        let out = |name: &str| -> Result<Vec<f32>> {
            let values = outs.get(name).ok_or("model without that output")?;
            let values = values.try_extract_tensor::<f32>();
            Ok(values.map_err(|e| e.to_string())?.1.to_vec())
        };
        Ok((out("beat")?, out("downbeat")?))
    }
}

/// The spectrogram the model was trained on: torchaudio's `MelSpectrogram` with
/// Slaney's scale, magnitudes divided by the root of the frame length, then
/// `ln(1 + 1000 x)`.
struct LogMel {
    fft: Arc<dyn RealToComplex<f32>>,
    window: Vec<f32>,
    bands: Vec<Band>,
}

impl LogMel {
    fn new() -> Self {
        let turn = 2.0 * std::f32::consts::PI / N_FFT as f32;
        Self {
            fft: RealFftPlanner::new().plan_fft_forward(N_FFT),
            window: (0..N_FFT)
                .map(|i| 0.5 - 0.5 * (turn * i as f32).cos())
                .collect(),
            bands: mel_bands(MODEL_RATE, N_FFT, BANDS, (LOWEST_HZ, HIGHEST_HZ)),
        }
    }

    /// `BANDS` values for each frame.
    fn of(&self, sound: &[f32]) -> Vec<f32> {
        let last = sound.len() as i64 - 1;
        if last < 0 {
            return Vec::new();
        }
        let scale = 1.0 / (N_FFT as f32).sqrt();
        let mut frame = self.fft.make_input_vec();
        let mut bins = self.fft.make_output_vec();
        let mut out = Vec::with_capacity((sound.len() / HOP + 1) * BANDS);
        for at in (0..=sound.len()).step_by(HOP) {
            for (i, value) in frame.iter_mut().enumerate() {
                // Mirrored at both ends.
                let from = ((at + i) as i64 - N_FFT as i64 / 2).abs();
                let from = if from > last { 2 * last - from } else { from };
                *value = sound[from.clamp(0, last) as usize] * self.window[i];
            }
            let _ = self.fft.process(&mut frame, &mut bins);
            out.extend(self.bands.iter().map(|band| {
                let bins = bins[band.first..].iter().zip(&band.weights);
                let sum: f32 = bins.map(|(bin, weight)| bin.norm() * weight).sum();
                (1000.0 * sum * scale).ln_1p()
            }));
        }
        out
    }
}

/// One band of a mel spectrogram.
pub struct Band {
    /// Its first bin, and the weights from there on.
    pub first: usize,
    pub weights: Vec<f32>,
    pub width_hz: f64,
}

/// `count` triangles between two frequencies, evenly spread on Slaney's scale.
pub fn mel_bands(rate: u32, n_fft: usize, count: usize, (low, high): (f64, f64)) -> Vec<Band> {
    let (low, high) = (to_mel(low), to_mel(high));
    let edge = |i: usize| to_hz(low + (high - low) * i as f64 / (count + 1) as f64);
    let hz = |bin: usize| bin as f64 * f64::from(rate) / n_fft as f64;
    let band = |band: usize| {
        let (from, top, to) = (edge(band), edge(band + 1), edge(band + 2));
        let weight =
            |bin: usize| ((hz(bin) - from) / (top - from)).min((to - hz(bin)) / (to - top));
        let mut bins = (0..=n_fft / 2).filter(|&bin| weight(bin) > 0.0);
        let first = bins.next().unwrap_or(0);
        let count = bins.count() + 1;
        let weights = (first..first + count).map(|bin| weight(bin).max(0.0) as f32);
        Band {
            first,
            weights: weights.collect(),
            width_hz: to - from,
        }
    };
    (0..count).map(band).collect()
}

const MEL_HZ: f64 = 200.0 / 3.0;
/// Slaney's scale is even up to here, and logarithmic above.
const BREAK_HZ: f64 = 1000.0;

fn mel_step() -> f64 {
    6.4f64.ln() / 27.0
}

fn to_mel(hz: f64) -> f64 {
    if hz < BREAK_HZ {
        hz / MEL_HZ
    } else {
        BREAK_HZ / MEL_HZ + (hz / BREAK_HZ).ln() / mel_step()
    }
}

fn to_hz(mel: f64) -> f64 {
    let bend = BREAK_HZ / MEL_HZ;
    if mel < bend {
        mel * MEL_HZ
    } else {
        BREAK_HZ * ((mel - bend) * mel_step()).exp()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tone_lands_in_its_band() {
        let mel = LogMel::new();
        for hz in [200.0, 1000.0, 5000.0] {
            let turn = 2.0 * std::f64::consts::PI * hz / f64::from(MODEL_RATE);
            let sound: Vec<f32> = (0..22_050)
                .map(|i| (turn * i as f64).sin() as f32)
                .collect();
            let out = mel.of(&sound);
            assert_eq!(out.len(), 51 * BANDS);
            let frame = &out[25 * BANDS..26 * BANDS];
            let top = (0..BANDS).max_by(|a, b| frame[*a].total_cmp(&frame[*b]));
            let (low, high) = (to_mel(LOWEST_HZ), to_mel(HIGHEST_HZ));
            let band = (to_mel(hz) - low) / (high - low) * (BANDS + 1) as f64 - 1.0;
            assert!(
                (top.unwrap() as f64 - band).abs() < 1.0,
                "{hz}: {top:?} {band}"
            );
        }
    }
}
