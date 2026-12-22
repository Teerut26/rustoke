//! Offline decoding of WAV files / raw PCM into stereo frames.

use std::path::Path;

use super::StereoFrame;

/// Upper bound for pre-allocation, so a bogus WAV header cannot reserve
/// gigabytes (~23 minutes at 48 kHz; longer files still decode fine).
const MAX_PREALLOC_FRAMES: usize = 1 << 26;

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

/// Decode a WAV file to stereo f32 frames, resampled to `target_rate`.
pub(super) fn decode_wav_stereo(path: &Path, target_rate: u32) -> Result<Vec<StereoFrame>, String> {
    let reader = hound::WavReader::open(path)
        .map_err(|e| format!("เปิดไฟล์เสียง {} ไม่สำเร็จ: {e}", path.display()))?;
    let spec = reader.spec();
    if spec.channels == 0 || spec.sample_rate == 0 {
        return Err("ไฟล์เสียงมีข้อมูลไม่ถูกต้อง".to_string());
    }
    if spec.channels > 8 {
        return Err(format!("ไม่รองรับไฟล์เสียงที่มี {} ช่องสัญญาณ", spec.channels));
    }
    let frames = match spec.sample_format {
        hound::SampleFormat::Int => {
            let bits = spec.bits_per_sample.clamp(1, 32);
            let scale = 1.0f32 / ((1u64 << (bits - 1)) as f32);
            read_frames(reader, |v: i32| v as f32 * scale)
        }
        hound::SampleFormat::Float => read_frames(reader, |v: f32| v),
    }
    .map_err(|e| format!("อ่านไฟล์เสียงไม่สำเร็จ: {e}"))?;
    if frames.is_empty() {
        return Err("ไฟล์เสียงไม่มีข้อมูล".to_string());
    }
    if spec.sample_rate == target_rate {
        Ok(frames)
    } else {
        Ok(resample_stereo(&frames, spec.sample_rate, target_rate))
    }
}

/// Read interleaved samples as stereo: mono is duplicated, extra channels and a
/// trailing partial frame are dropped.
fn read_frames<R: std::io::Read, S: hound::Sample>(
    reader: hound::WavReader<R>,
    to_f32: impl Fn(S) -> f32,
) -> Result<Vec<StereoFrame>, hound::Error> {
    let channels = reader.spec().channels as usize;
    let mut frames = Vec::with_capacity((reader.duration() as usize).min(MAX_PREALLOC_FRAMES));
    let mut samples = reader.into_samples::<S>();
    loop {
        let mut frame = [0.0f32; 2];
        for channel in 0..channels {
            let Some(sample) = samples.next() else {
                return Ok(frames);
            };
            let sample = to_f32(sample?);
            if let Some(slot) = frame.get_mut(channel) {
                *slot = sample;
            }
        }
        if channels == 1 {
            frame[1] = frame[0];
        }
        frames.push(frame);
    }
}

/// Catmull-Rom interpolation resampler (offline, at load time).
fn resample_stereo(input: &[StereoFrame], src_rate: u32, dst_rate: u32) -> Vec<StereoFrame> {
    if input.is_empty() || src_rate == 0 || dst_rate == 0 {
        return Vec::new();
    }
    if src_rate == dst_rate {
        return input.to_vec();
    }
    let ratio = src_rate as f64 / dst_rate as f64;
    let out_len = (input.len() as f64 / ratio).round().max(1.0) as usize;
    let frame_at = |idx: isize| -> StereoFrame {
        usize::try_from(idx)
            .ok()
            .and_then(|i| input.get(i))
            .copied()
            .unwrap_or_default()
    };
    (0..out_len)
        .map(|i| {
            let pos = i as f64 * ratio;
            let base = pos.floor() as isize;
            let t = (pos - base as f64) as f32;
            let [p0, p1, p2, p3] = [-1, 0, 1, 2].map(|offset| frame_at(base + offset));
            std::array::from_fn(|c| {
                let a0 = -0.5 * p0[c] + 1.5 * p1[c] - 1.5 * p2[c] + 0.5 * p3[c];
                let a1 = p0[c] - 2.5 * p1[c] + 2.0 * p2[c] - 0.5 * p3[c];
                let a2 = -0.5 * p0[c] + 0.5 * p2[c];
                (((a0 * t + a1) * t + a2) * t + p1[c]).clamp(-1.0, 1.0)
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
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
    fn wav_decoding_handles_mono_int_and_multichannel_float() {
        let dir = std::env::temp_dir().join(format!("rustoke-wav-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let spec = |channels, bits_per_sample, sample_format| hound::WavSpec {
            channels,
            sample_rate: 44100,
            bits_per_sample,
            sample_format,
        };

        let mono = dir.join("mono.wav");
        let mut writer =
            hound::WavWriter::create(&mono, spec(1, 16, hound::SampleFormat::Int)).unwrap();
        for v in [16384i16, -16384] {
            writer.write_sample(v).unwrap();
        }
        writer.finalize().unwrap();
        assert_eq!(
            decode_wav_stereo(&mono, 44100).unwrap(),
            vec![[0.5, 0.5], [-0.5, -0.5]]
        );

        let multi = dir.join("multi.wav");
        let mut writer =
            hound::WavWriter::create(&multi, spec(3, 32, hound::SampleFormat::Float)).unwrap();
        for v in [0.1f32, 0.2, 0.9, 0.3, 0.4, 0.9] {
            writer.write_sample(v).unwrap();
        }
        writer.finalize().unwrap();
        assert_eq!(
            decode_wav_stereo(&multi, 44100).unwrap(),
            vec![[0.1, 0.2], [0.3, 0.4]]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn resampler_preserves_length_and_silence() {
        let input = vec![[0.0f32, 0.0f32]; 44100];
        let out = resample_stereo(&input, 44100, 48000);
        assert_eq!(out.len(), 48000);
        assert!(out.iter().all(|f| f[0] == 0.0 && f[1] == 0.0));
    }

    #[test]
    fn resampler_handles_constant_signal() {
        let input = vec![[0.5f32, -0.25f32]; 1000];
        let out = resample_stereo(&input, 22050, 44100);
        assert_eq!(out.len(), 2000);
        // Interior samples should stay near the constant value.
        let mid = out[1000];
        assert!((mid[0] - 0.5).abs() < 0.01);
        assert!((mid[1] + 0.25).abs() < 0.01);
    }
}
