//! Decodes a song while it is downloaded, into stereo frames at the audio
//! device's rate. Symphonia reads the file and decodes AAC; Opus, which it does
//! not know, goes to `rusty-opus` (as in ytm-rs).

use std::io::{Cursor, ErrorKind, Read};

use rubato::audioadapter_buffers::direct::InterleavedSlice;
use rubato::{Fft, FixedSync, Indexing, Resampler};
use rusty_opus::OpusDecoder;
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{CODEC_TYPE_OPUS, CodecParameters, Decoder, DecoderOptions};
use symphonia::core::errors::Error;
use symphonia::core::formats::{FormatOptions, FormatReader, Packet};
use symphonia::core::io::{MediaSourceStream, ReadOnlySource};
use symphonia::default::formats::{AdtsReader, IsoMp4Reader, MkvReader};

use super::StereoFrame;

/// Opus always decodes at 48 kHz.
const OPUS_RATE: u32 = 48_000;
/// The longest Opus packet, 120 ms, per channel.
const OPUS_MAX_FRAME: usize = 5760;
const RESAMPLER_CHUNK: usize = 1024;

/// Convert raw f32le interleaved stereo PCM (ffmpeg `-f f32le -ac 2`) into frames.
pub fn parse_pcm_f32le_stereo(bytes: &[u8]) -> Vec<StereoFrame> {
    let (samples, _) = bytes.as_chunks::<4>();
    let (frames, _) = samples.as_chunks::<2>();
    frames
        .iter()
        .map(|frame| {
            let frame = frame.map(f32::from_le_bytes);
            if frame.iter().all(|s| s.is_finite()) {
                frame
            } else {
                [0.0, 0.0]
            }
        })
        .collect()
}

fn failed(e: impl std::fmt::Display) -> String {
    format!("ถอดรหัสเสียงไม่สำเร็จ: {e}")
}

/// Decode a WebM, MP4 or AAC (ADTS) file, read once from start to end, and hand
/// its sound to `emit` piece by piece at `rate`.
pub fn decode_stream(
    mut input: impl Read + Send + Sync + 'static,
    rate: u32,
    mut emit: impl FnMut(&[StereoFrame]) -> Result<(), String>,
) -> Result<(), String> {
    let mut head = [0u8; 12];
    input.read_exact(&mut head).map_err(failed)?;
    let source = ReadOnlySource::new(Cursor::new(head).chain(input));
    let source = MediaSourceStream::new(Box::new(source), Default::default());
    let options = FormatOptions::default();
    let mut format: Box<dyn FormatReader> = if head.starts_with(&[0x1a, 0x45, 0xdf, 0xa3]) {
        Box::new(MkvReader::try_new(source, &options).map_err(failed)?)
    } else if &head[4..8] == b"ftyp" {
        Box::new(IsoMp4Reader::try_new(source, &options).map_err(failed)?)
    } else {
        Box::new(AdtsReader::try_new(source, &options).map_err(failed)?)
    };
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.sample_rate.is_some() || t.codec_params.codec == CODEC_TYPE_OPUS)
        .ok_or_else(|| failed("ไม่พบเสียงในไฟล์"))?;
    let id = track.id;
    let mut codec = Codec::new(&track.codec_params)?;
    let mut resampler = None;
    let mut frames = Vec::new();
    loop {
        let packet = match format.next_packet() {
            Ok(packet) if packet.track_id() == id => packet,
            Ok(_) => continue,
            Err(Error::IoError(e)) if e.kind() == ErrorKind::UnexpectedEof => break,
            Err(e) => return Err(failed(e)),
        };
        frames.clear();
        let Some(from) = codec.decode(&packet, &mut frames)? else {
            continue;
        };
        if from == rate {
            emit(&frames)?;
            continue;
        }
        let resampler = match &mut resampler {
            Some(resampler) => resampler,
            none => none.insert(StreamResampler::new(from, rate)?),
        };
        emit(&resampler.push(&frames)?)?;
    }
    if let Some(resampler) = &mut resampler {
        emit(&resampler.finish()?)?;
    }
    Ok(())
}

enum Codec {
    Opus {
        decoder: Box<OpusDecoder>,
        channels: usize,
        /// Frames still to drop from the start, as the encoder asks.
        skip: usize,
        buffer: Vec<f32>,
    },
    Other(Box<dyn Decoder>),
}

impl Codec {
    fn new(params: &CodecParameters) -> Result<Self, String> {
        if params.codec != CODEC_TYPE_OPUS {
            let decoder = symphonia::default::get_codecs()
                .make(params, &DecoderOptions::default())
                .map_err(failed)?;
            return Ok(Self::Other(decoder));
        }
        // OpusHead (RFC 7845 §5.1): channel count at byte 9, pre-skip at 10-11.
        let head = params.extra_data.as_deref().unwrap_or_default();
        let channels = head.get(9).map_or(2, |&c| usize::from(c));
        let skip = head
            .get(10..12)
            .map_or(0, |b| usize::from(u16::from_le_bytes([b[0], b[1]])));
        let decoder = OpusDecoder::new(OPUS_RATE as i32, channels)
            .map_err(|e| failed(format!("Opus {e:?}")))?;
        Ok(Self::Opus {
            decoder: Box::new(decoder),
            channels,
            skip,
            buffer: vec![0.0; OPUS_MAX_FRAME * channels],
        })
    }

    /// Append the packet's sound to `frames` and return its rate; `None` for a
    /// damaged packet, which is left out.
    fn decode(
        &mut self,
        packet: &Packet,
        frames: &mut Vec<StereoFrame>,
    ) -> Result<Option<u32>, String> {
        match self {
            Self::Opus {
                decoder,
                channels,
                skip,
                buffer,
            } => {
                let Ok(n) = decoder.decode(&packet.data, OPUS_MAX_FRAME, buffer) else {
                    return Ok(None);
                };
                let dropped = n.min(*skip);
                *skip -= dropped;
                push_stereo(
                    &buffer[dropped * *channels..n * *channels],
                    *channels,
                    frames,
                );
                Ok(Some(OPUS_RATE))
            }
            Self::Other(decoder) => {
                let sound = match decoder.decode(packet) {
                    Ok(sound) => sound,
                    Err(Error::DecodeError(_)) => return Ok(None),
                    Err(e) => return Err(failed(e)),
                };
                let spec = *sound.spec();
                let mut samples = SampleBuffer::<f32>::new(sound.capacity() as u64, spec);
                samples.copy_interleaved_ref(sound);
                push_stereo(samples.samples(), spec.channels.count(), frames);
                Ok(Some(spec.rate))
            }
        }
    }
}

/// Interleaved samples as stereo: mono is doubled, extra channels are dropped.
fn push_stereo(samples: &[f32], channels: usize, frames: &mut Vec<StereoFrame>) {
    let clean = |s: f32| if s.is_finite() { s } else { 0.0 };
    frames.extend(
        samples
            .chunks_exact(channels.max(1))
            .map(|f| [clean(f[0]), clean(*f.get(1).unwrap_or(&f[0]))]),
    );
}

/// Resamples a song that arrives in pieces, without a seam between them.
struct StreamResampler {
    fft: Fft<f32>,
    ratio: f64,
    /// Interleaved input not resampled yet.
    waiting: Vec<f32>,
    /// Frames of the resampler's delay still to drop.
    delay: usize,
    taken: usize,
    given: usize,
}

impl StreamResampler {
    fn new(from: u32, to: u32) -> Result<Self, String> {
        let (from, to) = (from as usize, to as usize);
        let fft = Fft::new(from, to, RESAMPLER_CHUNK, 2, FixedSync::Both).map_err(failed)?;
        Ok(Self {
            ratio: to as f64 / from as f64,
            delay: fft.output_delay(),
            fft,
            waiting: Vec::new(),
            taken: 0,
            given: 0,
        })
    }

    fn push(&mut self, frames: &[StereoFrame]) -> Result<Vec<StereoFrame>, String> {
        self.taken += frames.len();
        self.waiting.extend(frames.iter().flatten());
        let mut out = Vec::new();
        while self.waiting.len() / 2 >= self.fft.input_frames_next() {
            self.step(&mut out)?;
        }
        self.given += out.len();
        Ok(out)
    }

    /// The rest of the song.
    fn finish(&mut self) -> Result<Vec<StereoFrame>, String> {
        let wanted = (self.taken as f64 * self.ratio).round() as usize;
        let mut out = Vec::new();
        while self.given + out.len() < wanted {
            self.step(&mut out)?;
        }
        out.truncate(wanted - self.given);
        self.given = wanted;
        Ok(out)
    }

    fn step(&mut self, out: &mut Vec<StereoFrame>) -> Result<(), String> {
        let wanted = self.fft.input_frames_next();
        let frames = wanted.min(self.waiting.len() / 2);
        let indexing = (frames < wanted).then(|| Indexing::new().partial_len(frames));
        let input = InterleavedSlice::new(&self.waiting, 2, self.waiting.len() / 2);
        let input = input.map_err(failed)?;
        let made = self
            .fft
            .process(&input, indexing.as_ref())
            .map_err(failed)?;
        self.waiting.drain(..frames * 2);
        let made = made.take_data();
        let (made, _) = made.as_chunks::<2>();
        let dropped = self.delay.min(made.len());
        self.delay -= dropped;
        out.extend_from_slice(&made[dropped..]);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_support::sine;
    use super::*;

    #[test]
    fn pcm_f32le_stereo_parsing() {
        let mut bytes = Vec::new();
        for sample in [0.25f32, -0.5, 1.0, 0.0, f32::NAN, 0.5] {
            bytes.extend_from_slice(&sample.to_le_bytes());
        }
        bytes.extend_from_slice(&[0u8; 3]); // trailing partial sample ignored
        let frames = parse_pcm_f32le_stereo(&bytes);
        assert_eq!(frames, vec![[0.25, -0.5], [1.0, 0.0], [0.0, 0.0]]);
    }

    #[test]
    fn any_channel_count_becomes_stereo() {
        let mut frames = Vec::new();
        push_stereo(&[0.5, f32::NAN], 1, &mut frames);
        push_stereo(&[0.1, 0.2, 0.9, 0.3, 0.4, 0.9], 3, &mut frames);
        assert_eq!(frames, [[0.5, 0.5], [0.0, 0.0], [0.1, 0.2], [0.3, 0.4]]);
    }

    #[test]
    fn resampling_in_pieces_keeps_the_pitch_length_and_timing() {
        let input = sine(44_100, 1.5);
        let mut resampler = StreamResampler::new(44_100, 48_000).unwrap();
        let mut out = Vec::new();
        for piece in input.chunks(960) {
            out.extend(resampler.push(piece).unwrap());
        }
        out.extend(resampler.finish().unwrap());
        let wanted = sine(48_000, 1.5);
        assert_eq!(out.len(), wanted.len());
        let inside = 2000..wanted.len() - 2000;
        let pairs = out[inside.clone()].iter().zip(&wanted[inside]);
        let off = pairs.map(|(a, b)| (a[0] - b[0]).abs()).fold(0.0, f32::max);
        // The slope of this sine is 0.03 a frame, so this is under half a frame.
        assert!(off < 0.014, "{off}");
    }

    #[test]
    fn unreadable_files_are_errors() {
        for file in [&b"short"[..], &[7u8; 5000][..]] {
            let result = decode_stream(Cursor::new(file.to_vec()), 48_000, |_| Ok(()));
            assert!(result.is_err());
        }
    }
}
