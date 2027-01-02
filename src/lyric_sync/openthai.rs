//! OpenThai2.1 ASR Edge (<https://huggingface.co/iapp/OpenThai2.1-ASR-Edge-20261205>, OpenThai
//! Community License 1.1) writes down Thai songs: better than TinyASR, but larger, for Thai
//! only, and with rough times. It runs in `rustoke --openthai-worker <runtime dir> <encoder>
//! <decoder> <threads>`, a process like the separation worker and with the same protocol.
//! Each request is one phrase at `SAMPLE_RATE`, the same on both channels; the answer has the
//! number of each token and the second it is heard at.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use icu_segmenter::{LineSegmenter, LineSegmenterBorrowed};
use ort::session::Session;
use ort::value::Tensor;
use realfft::{RealFftPlanner, RealToComplex};
use tinyasr::SAMPLE_RATE;

use super::{Phrase, Word, files, phrases, threads};
use crate::beat::worker::{Band, mel_bands};
use crate::model::char_ms;
use crate::sing::client::{ChildConn, Ep, Planar};
use crate::sing::files::runtime_dir;
use crate::sing::worker::{Result, cpu_session, open_runtime, serve};

pub const FLAG: &str = "--openthai-worker";

const N_FFT: usize = 512;
const HOP: usize = 160;
const WINDOW: usize = 400;
const BANDS: usize = 80;
const PRE_EMPHASIS: f32 = 0.97;
/// Added before the logarithm: 2^-24.
const GUARD: f32 = 5.960_464_5e-8;

/// Steps of the encoder are this far apart.
const STEP_SECS: f32 = 0.08;
/// Values the encoder gives for each step, and what the decoder remembers.
const ENCODED: usize = 256;
const MEMORY: usize = 640;
/// The token for nothing, after all others. Then come the scores of going on by 0 to 4 steps.
const BLANK: usize = 2048;
/// Tokens heard in one step at most.
const MAX_TOKENS: usize = 10;

/// A running worker, stopped when dropped.
pub struct Worker {
    conn: ChildConn,
    /// What each token stands for.
    tokens: Vec<String>,
    words: LineSegmenterBorrowed<'static>,
}

fn spawn() -> std::result::Result<ChildConn, String> {
    let args = [
        runtime_dir().into_os_string(),
        files::OPENTHAI_ENCODER.path().into_os_string(),
        files::OPENTHAI_DECODER.path().into_os_string(),
        threads().to_string().into(),
    ];
    ChildConn::spawn(FLAG, &args, Ep::Cpu, "openthai-worker.log")
}

impl Worker {
    pub fn start() -> std::result::Result<Self, String> {
        let tokens = std::fs::read(files::OPENTHAI_TOKENS.path()).map_err(|e| e.to_string())?;
        let tokens = read_tokens(&tokens).filter(|tokens| tokens.len() == BLANK);
        Ok(Self {
            tokens: tokens.ok_or("อ่านคลังคำของโมเดลไม่ได้")?,
            conn: spawn()?,
            words: LineSegmenter::new_dictionary(Default::default()),
        })
    }

    /// Like `Ear::phrases`, without hints.
    pub fn phrases(
        &mut self,
        span: (f64, f64),
        last: bool,
        rate: u32,
        vocal: &[f32],
    ) -> std::result::Result<(Vec<Phrase>, f64), String> {
        phrases::listen(span, last, rate, vocal, |sound| self.hear(sound))
    }

    fn hear(&mut self, sound: &[f32]) -> std::result::Result<Vec<Word>, String> {
        let (ids, starts) = match self.conn.ask(SAMPLE_RATE, sound, sound) {
            Ok(answer) => answer,
            Err(e) => {
                eprintln!("[lyric-sync] เริ่ม OpenThai ใหม่: {e}");
                self.conn = spawn()?;
                self.conn.ask(SAMPLE_RATE, sound, sound)?
            }
        };
        let text = |id: f32| self.tokens.get(id as usize).map_or("", String::as_str);
        let end = sound.len() as f64 / f64::from(SAMPLE_RATE);
        let ends = starts.iter().skip(1).map(|at| f64::from(*at)).chain([end]);
        let tokens: Vec<(&str, f64, f64)> = ids
            .iter()
            .zip(&starts)
            .zip(ends)
            .map(|((id, start), end)| (text(*id), f64::from(*start), end))
            .collect();
        Ok(words(&self.words, &tokens))
    }
}

/// The words that `tokens` make up, each with its start and end. Tokens end anywhere, also
/// between a letter and its vowel.
fn words(segmenter: &LineSegmenterBorrowed, tokens: &[(&str, f64, f64)]) -> Vec<Word> {
    let mut text = String::new();
    // When each byte of `text` is sung.
    let mut times = Vec::new();
    for (token, start, end) in tokens {
        let whole = token.chars().map(char_ms).sum::<i64>().max(1) as f64;
        let mut done = 0;
        for c in token.chars() {
            let at = start + (end - start) * done as f64 / whole;
            done += char_ms(c);
            times.extend(std::iter::repeat_n(at, c.len_utf8()));
            text.push(c);
        }
    }
    times.extend(tokens.last().map(|token| token.2));
    let ends: Vec<usize> = segmenter.segment_str(&text).collect();
    let mut words = Vec::new();
    let mut join = false;
    for range in ends.windows(2) {
        let part = &text[range[0]..range[1]];
        let word = part.trim();
        if !word.is_empty() {
            let from = range[0] + (part.len() - part.trim_start().len());
            words.push(Word {
                text: word.to_string(),
                start: times[from],
                end: times[from + word.len()],
                join: join && !part.starts_with(' '),
            });
        }
        join = !part.ends_with(' ');
    }
    words
}

/// The tokens of a SentencePiece model: a protobuf message whose fields 1 are messages that
/// have the token as their field 1.
fn read_tokens(model: &[u8]) -> Option<Vec<String>> {
    let mut tokens = Vec::new();
    for (field, piece) in fields(model)? {
        if field != 1 {
            continue;
        }
        let (_, token) = fields(piece)?.into_iter().find(|(field, _)| *field == 1)?;
        let token = std::str::from_utf8(token).ok()?;
        // What was not understood.
        let token = if token == "<unk>" { "" } else { token };
        tokens.push(token.replace('▁', " "));
    }
    Some(tokens)
}

/// The fields of a protobuf message that are strings or messages.
fn fields(mut message: &[u8]) -> Option<Vec<(u64, &[u8])>> {
    fn number(bytes: &mut &[u8]) -> Option<u64> {
        let mut value = 0;
        for shift in (0..64).step_by(7) {
            let (byte, rest) = bytes.split_first()?;
            *bytes = rest;
            value |= u64::from(byte & 0x7F) << shift;
            if byte & 0x80 == 0 {
                return Some(value);
            }
        }
        None
    }
    let mut found = Vec::new();
    while !message.is_empty() {
        let tag = number(&mut message)?;
        let length = match tag & 7 {
            0 => {
                number(&mut message)?;
                continue;
            }
            1 => 8,
            2 => usize::try_from(number(&mut message)?).ok()?,
            5 => 4,
            _ => return None,
        };
        let (value, rest) = message.split_at_checked(length)?;
        message = rest;
        if tag & 7 == 2 {
            found.push((tag >> 3, value));
        }
    }
    Some(found)
}

pub fn main(args: &[OsString]) -> Result<()> {
    let [runtime, encoder, decoder, threads] = args else {
        return Err(format!("usage: {FLAG} <runtime> <encoder> <decoder> <threads>").into());
    };
    let threads: usize = threads.to_string_lossy().parse().unwrap_or(1);
    let [encoder, decoder] = [Path::new(encoder), Path::new(decoder)];
    let mut model = Model::load(&PathBuf::from(runtime), encoder, decoder, threads)?;
    // The first run is slow: have it over with before a song needs it.
    model.run(&vec![0.0; SAMPLE_RATE as usize])?;
    serve(Ep::Cpu, |rate, sound, _| {
        if rate != SAMPLE_RATE {
            return Err(format!("sound at {rate} Hz").into());
        }
        model.run(sound)
    })
}

struct Model {
    encoder: Session,
    decoder: Session,
    mel: LogMel,
}

/// The place of the highest value.
fn top(values: &[f32]) -> usize {
    let values = values.iter().enumerate();
    values
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map_or(0, |(i, _)| i)
}

impl Model {
    fn load(runtime: &Path, encoder: &Path, decoder: &Path, threads: usize) -> Result<Self> {
        let env = open_runtime(runtime)?;
        let load = |file: &Path, threads| -> Result<Session> {
            let session = cpu_session(&env, threads)?.commit_from_file(file);
            Ok(session.map_err(|e| e.to_string())?)
        };
        Ok(Self {
            encoder: load(encoder, threads)?,
            // Tiny, and run for each token.
            decoder: load(decoder, 1)?,
            mel: LogMel::new(),
        })
    }

    /// The tokens heard in `sound`, and when.
    fn run(&mut self, sound: &[f32]) -> Result<Planar> {
        let (mut ids, mut starts) = (Vec::new(), Vec::new());
        if sound.is_empty() {
            return Ok((ids, starts));
        }
        let mel = self.mel.of(sound);
        let frames = mel.len() / BANDS;
        let encoded = self.encoder.run(ort::inputs![
            "audio_signal" => Tensor::from_array(([1, BANDS, frames], mel))?,
            "length" => Tensor::from_array(([1], vec![frames as i64]))?,
        ])?;
        let (_, steps) = encoded["encoded_lengths"].try_extract_tensor::<i64>()?;
        let steps = *steps.first().ok_or("no length")? as usize;
        let (_, encoded) = encoded["outputs"].try_extract_tensor::<f32>()?;
        // All steps of the first value come first.
        let width = encoded.len() / ENCODED;
        if steps > width {
            return Err(format!("{width} steps, not {steps}").into());
        }

        // Greedy, as NeMo does it: the likeliest token, then on by the likeliest distance.
        let mut memory = [vec![0.0f32; MEMORY], vec![0.0f32; MEMORY]];
        let (mut before, mut step, mut here) = (BLANK, 0, 0);
        while step < steps {
            let now: Vec<f32> = (0..ENCODED).map(|i| encoded[i * width + step]).collect();
            let [a, b] = memory.clone();
            let outs = self.decoder.run(ort::inputs![
                "encoder_outputs" => Tensor::from_array(([1, ENCODED, 1], now))?,
                "targets" => Tensor::from_array(([1, 1], vec![before as i32]))?,
                "target_length" => Tensor::from_array(([1], vec![1i32]))?,
                "input_states_1" => Tensor::from_array(([1, 1, MEMORY], a))?,
                "input_states_2" => Tensor::from_array(([1, 1, MEMORY], b))?,
            ])?;
            let (_, scores) = outs["outputs"].try_extract_tensor::<f32>()?;
            let (tokens, distances) = scores
                .split_at_checked(BLANK + 1)
                .ok_or("too few scores from the decoder")?;
            let (token, mut distance) = (top(tokens), top(distances));
            here += 1;
            if token == BLANK {
                // Nothing would change by staying.
                distance = distance.max(1);
            } else {
                ids.push(token as f32);
                starts.push(step as f32 * STEP_SECS);
                before = token;
                for (memory, name) in memory
                    .iter_mut()
                    .zip(["output_states_1", "output_states_2"])
                {
                    *memory = outs[name].try_extract_tensor::<f32>()?.1.to_vec();
                }
            }
            if distance == 0 && here == MAX_TOKENS {
                distance = 1;
            }
            if distance > 0 {
                here = 0;
            }
            step += distance;
        }
        Ok((ids, starts))
    }
}

/// The spectrogram the model was trained on, NeMo's: each band has a mean of 0 and a
/// deviation of 1 over the whole sound.
struct LogMel {
    fft: Arc<dyn RealToComplex<f32>>,
    window: Vec<f32>,
    bands: Vec<Band>,
}

impl LogMel {
    fn new() -> Self {
        let turn = 2.0 * std::f32::consts::PI / (WINDOW - 1) as f32;
        let mut bands = mel_bands(SAMPLE_RATE, N_FFT, BANDS, (0.0, 8000.0));
        for band in &mut bands {
            let scale = (2.0 / band.width_hz) as f32;
            band.weights.iter_mut().for_each(|weight| *weight *= scale);
        }
        Self {
            fft: RealFftPlanner::new().plan_fft_forward(N_FFT),
            window: (0..WINDOW)
                .map(|i| 0.5 - 0.5 * (turn * i as f32).cos())
                .collect(),
            bands,
        }
    }

    /// All frames of the first band, then those of the next. `sound` is not empty.
    fn of(&self, sound: &[f32]) -> Vec<f32> {
        let sharper = sound.windows(2).map(|w| w[1] - PRE_EMPHASIS * w[0]);
        let sound: Vec<f32> = sound.first().copied().into_iter().chain(sharper).collect();
        let last = sound.len() as i64 - 1;
        let frames = sound.len() / HOP + 1;
        let mut frame = self.fft.make_input_vec();
        let mut bins = self.fft.make_output_vec();
        let mut out = vec![0.0; BANDS * frames];
        for at in 0..frames {
            frame.fill(0.0);
            for (i, weight) in self.window.iter().enumerate() {
                // Mirrored at both ends.
                let from = ((at * HOP + i) as i64 - WINDOW as i64 / 2).abs();
                let from = if from > last { 2 * last - from } else { from };
                frame[(N_FFT - WINDOW) / 2 + i] = sound[from.clamp(0, last) as usize] * weight;
            }
            let _ = self.fft.process(&mut frame, &mut bins);
            for (i, band) in self.bands.iter().enumerate() {
                let bins = bins[band.first..].iter().zip(&band.weights);
                let sum: f32 = bins.map(|(bin, weight)| bin.norm_sqr() * weight).sum();
                out[i * frames + at] = (sum + GUARD).ln();
            }
        }
        for band in out.chunks_mut(frames) {
            let mean = band.iter().sum::<f32>() / frames as f32;
            let off: f32 = band.iter().map(|x| (x - mean).powi(2)).sum();
            let deviation = (off / (frames - 1).max(1) as f32).sqrt() + 1e-5;
            band.iter_mut().for_each(|x| *x = (*x - mean) / deviation);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_read_from_a_sentencepiece_model() {
        let piece = |text: &str| {
            let mut piece = vec![0x0A, text.len() as u8];
            piece.extend(text.as_bytes());
            // Its score and kind.
            piece.extend([0x15, 0, 0, 0, 0, 0x18, 2]);
            [vec![0x0A, piece.len() as u8], piece].concat()
        };
        // And settings, which are skipped.
        let model = [piece("<unk>"), piece("▁ขอ"), vec![0x12, 2, 0x08, 1]].concat();
        assert_eq!(read_tokens(&model).unwrap(), ["", " ขอ"]);
        assert_eq!(read_tokens(&model[..model.len() - 1]), None);
    }

    #[test]
    fn tokens_make_words() {
        let segmenter = LineSegmenter::new_dictionary(Default::default());
        let tokens = [
            (" ความ", 0.0, 1.0),
            ("ร", 1.0, 1.5),
            ("ัก", 1.5, 2.0),
            ("ของ", 2.0, 2.5),
            ("เรา", 2.5, 3.0),
            (" l", 3.0, 3.5),
            ("ove", 3.5, 4.0),
        ];
        let words = words(&segmenter, &tokens);
        let text = |word: &Word| format!("{}{}", if word.join { "" } else { " " }, word.text);
        let all: String = words.iter().map(text).collect();
        assert_eq!(all, " ความรักของเรา love");
        let love = words.last().unwrap();
        assert_eq!((love.start, love.end), (3.0, 4.0));
        let ours = &words[words.len() - 2];
        assert_eq!(
            (ours.text.as_str(), ours.start, ours.end),
            ("เรา", 2.5, 3.0)
        );
        assert!(words.windows(2).all(|w| w[0].end <= w[1].start));
        // No vowel is torn from its letter.
        assert!(words.iter().all(|w| !w.text.starts_with('ั')), "{words:?}");
        assert!(super::words(&segmenter, &[]).is_empty());
    }

    #[test]
    fn every_band_is_centred() {
        let turn = 2.0 * std::f32::consts::PI * 440.0 / SAMPLE_RATE as f32;
        let sound: Vec<f32> = (0..16_000)
            .map(|i| (turn * i as f32).sin() * i as f32 / 16_000.0)
            .collect();
        let mel = LogMel::new().of(&sound);
        assert_eq!(mel.len(), 101 * BANDS);
        for band in mel.chunks(101) {
            let mean = band.iter().sum::<f32>() / 101.0;
            assert!(mean.abs() < 1e-3, "{mean}");
        }
    }

    /// Prints what is heard in a file, and how long that took.
    #[test]
    #[ignore = "needs the model (RUSTOKE_OPENTHAI: a folder with its files), the runtime and RUSTOKE_SPEECH: raw 16 kHz f32 files, separated by commas"]
    fn real_speech_is_understood() {
        let dir = PathBuf::from(std::env::var("RUSTOKE_OPENTHAI").unwrap());
        let tokens = read_tokens(&std::fs::read(dir.join("tokenizer.model")).unwrap()).unwrap();
        assert_eq!(tokens.len(), BLANK);
        let (encoder, decoder) = (dir.join("encoder.onnx"), dir.join("decoder_joint.onnx"));
        let mut model = Model::load(&runtime_dir(), &encoder, &decoder, 2).unwrap();
        let segmenter = LineSegmenter::new_dictionary(Default::default());
        for file in std::env::var("RUSTOKE_SPEECH").unwrap().split(',') {
            let bytes = std::fs::read(file).unwrap();
            let sound: Vec<f32> = { bytes.as_chunks::<4>().0.iter() }
                .map(|b| f32::from_le_bytes(*b))
                .collect();
            let started = std::time::Instant::now();
            let heard = phrases::listen(
                (0.0, sound.len() as f64 / f64::from(SAMPLE_RATE)),
                true,
                SAMPLE_RATE,
                &sound,
                |sound| {
                    let (ids, starts) = model.run(sound).unwrap();
                    let end = sound.len() as f64 / f64::from(SAMPLE_RATE);
                    let ends = starts.iter().skip(1).map(|at| f64::from(*at)).chain([end]);
                    let tokens: Vec<_> = { ids.iter().zip(&starts).zip(ends) }
                        .map(|((id, at), end)| (&*tokens[*id as usize], f64::from(*at), end))
                        .collect();
                    Ok(words(&segmenter, &tokens))
                },
            );
            println!("{file} in {:?}", started.elapsed());
            for line in super::super::lines(&heard.unwrap().0) {
                let words = line.words.iter();
                let words = words.map(|w| format!("{}@{}", w.text, line.t_ms + w.start_ms));
                println!("{} {}", line.t_ms, words.collect::<Vec<_>>().join("|"));
            }
        }
    }
}
