//! Audio playback: decoding (Symphonia), realtime pitch/tempo (Rubber Band) and
//! device output (rodio).
//!
//! Data flow: `engine` renders chunks on its own thread → `consumer` copies them
//! inside the device callback → `snapshot` publishes position/state lock-free.

mod consumer;
mod decode;
mod engine;
mod equalizer;
mod leveler;
mod loudness;
mod mic;
mod output;
mod resample;
mod snapshot;
mod tape;

pub use decode::{decode_stream, parse_pcm_f32le_stereo};
pub use engine::EngineHandle;
pub use equalizer::{EQ_BANDS_HZ, EQ_RANGE_DB, EqPreset, EqSetting};
pub use loudness::{Loudness, Meter, Normalize, YOUTUBE_LUFS};
pub use mic::{Mic, MicDevice, MicList};
#[cfg(test)]
pub(crate) use output::init_null_audio;
pub use output::{AudioHost, OutputDevice, OutputStatus, init_audio};
pub use snapshot::EngineSnapshot;
pub use tape::{Tape, TapeReader, TapeSample};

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
