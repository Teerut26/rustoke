//! Karaoke score: how well the singer followed the song's own vocal.
//!
//! The microphone also hears the song from the speakers. `echo` takes that out,
//! `pitch` finds the notes in what is left and in the original vocal, and
//! `judge` compares the two. Works in memory on a few seconds at a time; nothing
//! that was heard is kept.

mod echo;
mod judge;
mod pitch;
mod resample;

use std::time::Instant;

pub use judge::Judge;
pub use resample::Resampler;

/// Everything is compared at this rate, in Hz: enough for the notes of a voice.
const RATE: usize = 12_000;
/// Length of an analysed frame and the distance between two, in samples.
const FRAME: usize = 1024;
const HOP: usize = 256;
/// Frequency bins used, up to 4 kHz.
const BINS: usize = 4000 * FRAME / RATE;

/// How long the finished score can stay on the stage before the next song, in
/// seconds; 0 waits for someone to go on.
pub const SHOW_CHOICES: [u32; 5] = [7, 10, 15, 30, 0];

/// What came of listening to one song.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// 0 to 100.
    Points(u8),
    /// The microphone worked, but hardly any singing was heard.
    NotHeard,
    /// Hardly any singing was heard, and the song itself reached the microphone so
    /// loud that a voice could not have been told from it.
    Drowned,
    /// Too little of the original singing was listened to, for example because the
    /// song was moved close to its end.
    TooLittle,
}

/// What the microphone made of the last seconds of a song.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Singing {
    Heard,
    /// The song is so loud that a voice cannot be told from it.
    Drowned,
    /// It could be heard, but there is none.
    Missing,
}

/// The page shown on the stage once a song has ended.
#[derive(Clone, Debug)]
pub struct ScoreCard {
    pub song_id: String,
    pub title: String,
    pub artist: String,
    /// None for a song nobody picked.
    pub singer: Option<String>,
    /// None while the points are still being counted, which takes a moment.
    pub outcome: Option<Outcome>,
    /// When the card came up, and again when its outcome did.
    pub since: Instant,
}
