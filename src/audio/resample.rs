//! Conversion of the engine's sound to the rate of the device that plays it.

use rubato::audioadapter_buffers::direct::InterleavedSlice;
use rubato::{
    Async, FixedAsync, Resampler, SincInterpolationParameters, SincInterpolationType,
    WindowFunction,
};

/// Long enough to keep everything up to about 19 kHz.
const FILTER_FRAMES: usize = 128;

/// Makes blocks of a fixed size, each from a single block of input. More than one
/// at a time would make the playback position jump ahead.
/// Runs in the audio callback, so everything is allocated in advance.
pub(super) struct BlockResampler {
    inner: Async<f32>,
    channels: usize,
    input: Vec<f32>,
    output: Vec<f32>,
}

impl BlockResampler {
    pub(super) fn new(from: u32, to: u32, frames: usize, channels: usize) -> Result<Self, String> {
        let parameters =
            SincInterpolationParameters::new(FILTER_FRAMES, WindowFunction::BlackmanHarris2)
                .oversampling_factor(256)
                .interpolation(SincInterpolationType::Quadratic);
        let inner = Async::new_sinc(
            f64::from(to) / f64::from(from),
            1.0,
            &parameters,
            frames,
            channels,
            FixedAsync::Output,
        )
        .map_err(|e| format!("แปลงเสียงจาก {from} เป็น {to} Hz ไม่ได้: {e}"))?;
        Ok(Self {
            channels,
            input: vec![0.0; inner.input_frames_max() * channels],
            output: vec![0.0; frames * channels],
            inner,
        })
    }

    /// The next block, made from what `fill` puts in the buffer it is given.
    pub(super) fn next_block(&mut self, fill: impl FnOnce(&mut [f32])) -> &[f32] {
        let frames = self.inner.input_frames_next();
        let input = &mut self.input[..frames * self.channels];
        fill(input);
        let made = self.output.len() / self.channels;
        let done = InterleavedSlice::new(input, self.channels, frames)
            .ok()
            .zip(InterleavedSlice::new_mut(&mut self.output, self.channels, made).ok())
            .is_some_and(|(input, mut output)| {
                self.inner
                    .process_into_buffer(&input, &mut output, None)
                    .is_ok()
            });
        if !done {
            self.output.fill(0.0);
        }
        &self.output
    }
}

#[cfg(test)]
mod tests {
    use std::f64::consts::TAU;

    use super::*;

    /// Two seconds of a tone converted block by block, without the start.
    fn converted(from: u32, to: u32, hz: f64) -> Vec<[f32; 2]> {
        let mut resampler = BlockResampler::new(from, to, 512, 2).unwrap();
        let mut at = 0u32;
        let mut out = Vec::new();
        while out.len() < 2 * to as usize {
            let block = resampler.next_block(|input| {
                for frame in input.as_chunks_mut().0 {
                    let v = (TAU * hz * f64::from(at) / f64::from(from)).sin() as f32 * 0.5;
                    *frame = [v, -v];
                    at += 1;
                }
            });
            out.extend(block.as_chunks::<2>().0);
        }
        out.split_off(to as usize / 4)
    }

    /// Level of the tone in `sound`, and the most that any sample is off from it.
    fn tone(sound: &[[f32; 2]], rate: u32, hz: f64) -> (f64, f64) {
        let turn = |i: usize| TAU * hz * i as f64 / f64::from(rate);
        // Whole periods only: every tone tested has them in one second.
        let second = &sound[..rate as usize];
        let (mut sin, mut cos) = (0.0, 0.0);
        for (i, frame) in second.iter().enumerate() {
            sin += f64::from(frame[0]) * turn(i).sin() * 2.0 / f64::from(rate);
            cos += f64::from(frame[0]) * turn(i).cos() * 2.0 / f64::from(rate);
        }
        let off = second.iter().enumerate().map(|(i, frame)| {
            let expected = sin * turn(i).sin() + cos * turn(i).cos();
            (f64::from(frame[0]) - expected).abs()
        });
        (sin.hypot(cos), off.fold(0.0, f64::max))
    }

    #[test]
    fn keeps_pitch_and_level_without_clicks_between_blocks() {
        for (from, to) in [
            (44_100, 48_000),
            (48_000, 44_100),
            (48_000, 16_000),
            (44_100, 96_000),
        ] {
            for hz in [440.0, 5_000.0] {
                let sound = converted(from, to, hz);
                let (level, off) = tone(&sound, to, hz);
                assert!((level - 0.5).abs() < 0.002, "{from} {to} {hz}: {level}");
                assert!(off < 0.001, "{from} {to} {hz}: {off}");
                assert!(sound.iter().all(|[l, r]| (l + r).abs() < 1e-5));
            }
        }
    }

    #[test]
    fn drops_what_the_device_cannot_play() {
        let sound = converted(48_000, 16_000, 11_000.0);
        assert!(sound.iter().all(|frame| frame[0].abs() < 0.001));
    }
}
