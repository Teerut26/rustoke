//! Audio playback: WAV/PCM decoding, realtime pitch/tempo (Rubber Band) and
//! device output.
//!
//! Data flow: `engine` renders chunks on its own thread → `consumer` copies them
//! inside the device callback → `snapshot` publishes position/state lock-free.

mod consumer;
mod decode;
mod engine;
mod output;
mod snapshot;

pub(crate) use decode::decode_wav_stereo;
pub use decode::parse_pcm_f32le_stereo;
pub use engine::EngineHandle;
#[cfg(test)]
pub(crate) use output::init_null_audio;
pub use output::{AudioHost, init_audio};
pub use snapshot::EngineSnapshot;

pub type StereoFrame = [f32; 2];

const MIN_SPEED: f32 = 0.5;
const MAX_SPEED: f32 = 1.5;

#[cfg(test)]
mod test_support {
    use super::StereoFrame;

    /// Quiet 440 Hz stereo tone.
    pub fn sine(rate: u32, secs: f32) -> Vec<StereoFrame> {
        (0..(rate as f32 * secs) as usize)
            .map(|i| {
                let t = i as f32 / rate as f32;
                let v = (t * 440.0 * std::f32::consts::TAU).sin() * 0.4;
                [v, v]
            })
            .collect()
    }
}
