//! Volume normalization: the levels to choose from, and how loud a song is
//! (ITU-R BS.1770 integrated loudness) where YouTube does not say.

use std::f64::consts::PI;

use super::StereoFrame;

/// What YouTube measures its `loudnessDb` from.
pub const YOUTUBE_LUFS: f32 = -14.0;
/// The most a quiet song is turned up. With more, the limiter would hold it down
/// all the time, which flattens it.
const MAX_BOOST_DB: f32 = 6.0;

/// The level every song is brought to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Normalize {
    Off,
    Loud,
    #[default]
    Normal,
    Quiet,
}

impl Normalize {
    pub const ALL: [Self; 4] = [Self::Off, Self::Loud, Self::Normal, Self::Quiet];

    /// Stable name in the settings file.
    pub fn key(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Loud => "loud",
            Self::Normal => "normal",
            Self::Quiet => "quiet",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|level| level.key() == key)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "ปิด",
            Self::Loud => "ดัง",
            Self::Normal => "ปกติ",
            Self::Quiet => "เบา",
        }
    }

    pub(super) fn target_lufs(self) -> Option<f32> {
        match self {
            Self::Off => None,
            Self::Loud => Some(-11.0),
            Self::Normal => Some(YOUTUBE_LUFS),
            Self::Quiet => Some(-19.0),
        }
    }
}

/// How loud a song is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loudness {
    pub lufs: f32,
    /// False while it is measured from the part downloaded so far.
    pub settled: bool,
}

impl Loudness {
    /// How far the song is turned up or down to play at `target_lufs`. A quiet start says
    /// little about the rest, so nothing is turned up before all of the song is measured.
    pub(super) fn gain_db(self, target_lufs: f32) -> f32 {
        let most = if self.settled { MAX_BOOST_DB } else { 0.0 };
        (target_lufs - self.lufs).min(most)
    }
}

/// Blocks are 400 ms long and start every 100 ms.
const BLOCK_STEPS: usize = 4;
/// Blocks quieter than this are silence, and left out.
const SILENCE_LUFS: f64 = -70.0;
/// So are those this much quieter than the rest.
const QUIET_LU: f64 = 10.0;

fn lufs(power: f64) -> f64 {
    -0.691 + 10.0 * power.log10()
}

fn power(lufs: f64) -> f64 {
    10f64.powf((lufs + 0.691) / 10.0)
}

#[derive(Clone, Copy)]
struct Biquad {
    b: [f64; 3],
    a: [f64; 2],
}

impl Biquad {
    fn process(&self, state: &mut [f64; 2], x: f64) -> f64 {
        let y = self.b[0] * x + state[0];
        state[0] = self.b[1] * x - self.a[0] * y + state[1];
        state[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}

/// The two filters of BS.1770's K-weighting, for any sample rate.
fn k_weighting(rate: f64) -> [Biquad; 2] {
    // Low rates, which cannot carry the shelf, only need to stay stable.
    let k = |hz: f64| (PI * hz.min(rate * 0.45) / rate).tan();
    let poles = |k: f64, q: f64| {
        let a0 = 1.0 + k / q + k * k;
        (a0, [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0])
    };

    // High shelf: the head makes treble louder.
    let (shelf, q) = (k(1_681.974_450_955_533), 0.707_175_236_955_419_6);
    let high = 10f64.powf(3.999_843_853_973_347 / 20.0);
    let band = high.powf(0.499_666_774_154_541_6);
    let (a0, a) = poles(shelf, q);
    let b = [
        (high + band * shelf / q + shelf * shelf) / a0,
        2.0 * (shelf * shelf - high) / a0,
        (high - band * shelf / q + shelf * shelf) / a0,
    ];
    let shelf = Biquad { b, a };

    // High pass: deep bass is hardly heard.
    let (_, a) = poles(k(38.135_470_876_024_44), 0.500_327_037_323_877_3);
    let b = [1.0, -2.0, 1.0];
    [shelf, Biquad { b, a }]
}

/// Measures a song that is added piece by piece.
pub struct Meter {
    filters: [Biquad; 2],
    /// Of each channel, for each filter.
    state: [[[f64; 2]; 2]; 2],
    step_frames: usize,
    /// Power summed over the step that is not full yet, and its frames so far.
    sum: f64,
    filled: usize,
    /// Mean power of each 100 ms.
    steps: Vec<f64>,
}

impl Meter {
    pub fn new(rate: u32) -> Self {
        Self {
            filters: k_weighting(f64::from(rate.max(1))),
            state: Default::default(),
            step_frames: (rate as usize / 10).max(1),
            sum: 0.0,
            filled: 0,
            steps: Vec::new(),
        }
    }

    pub fn push(&mut self, sound: &[StereoFrame]) {
        for frame in sound {
            for (sample, state) in frame.iter().zip(&mut self.state) {
                let mut value = f64::from(*sample);
                for (filter, state) in self.filters.iter().zip(state) {
                    value = filter.process(state, value);
                }
                self.sum += value * value;
            }
            self.filled += 1;
            if self.filled == self.step_frames {
                self.steps.push(self.sum / self.step_frames as f64);
                self.sum = 0.0;
                self.filled = 0;
            }
        }
    }

    /// Loudness of everything so far, or `None` for silence and less than 400 ms.
    pub fn lufs(&self) -> Option<f32> {
        let blocks = self.steps.windows(BLOCK_STEPS);
        let blocks = blocks.map(|steps| steps.iter().sum::<f64>() / BLOCK_STEPS as f64);
        let mean_above = |floor: f64| {
            let loud = blocks.clone().filter(|block| *block > floor);
            let (sum, count) = loud.fold((0.0, 0), |(sum, n), block| (sum + block, n + 1));
            (count > 0).then(|| sum / f64::from(count))
        };
        let silence = power(SILENCE_LUFS);
        let quiet = power(lufs(mean_above(silence)?) - QUIET_LU);
        Some(lufs(mean_above(quiet.max(silence))?) as f32)
    }
}

/// Loudness of a whole song.
pub(super) fn measure(sound: &[StereoFrame], rate: u32) -> Option<Loudness> {
    let mut meter = Meter::new(rate);
    meter.push(sound);
    let settled = true;
    meter.lufs().map(|lufs| Loudness { lufs, settled })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(rate: u32, secs: f32, hz: f32, level: f32) -> Vec<StereoFrame> {
        (0..(rate as f32 * secs) as usize)
            .map(|i| {
                let turns = (i as f64 * f64::from(hz) / f64::from(rate)).fract();
                [(turns * 2.0 * PI).sin() as f32 * level; 2]
            })
            .collect()
    }

    fn lufs_of(sound: &[StereoFrame], rate: u32) -> f32 {
        measure(sound, rate).unwrap().lufs
    }

    #[test]
    fn a_reference_tone_measures_what_the_standard_says() {
        // EBU Tech 3341: a 1 kHz stereo sine peaking at -23 dBFS is -23 LUFS.
        for rate in [44_100, 48_000, 96_000] {
            for db in [-23.0f32, -33.0] {
                let found = lufs_of(&tone(rate, 5.0, 1000.0, 10f32.powf(db / 20.0)), rate);
                assert!((found - db).abs() < 0.1, "{rate} Hz, {db} dB: {found}");
            }
        }
        // Deep bass counts for less, treble for more.
        let at = |hz| lufs_of(&tone(48_000, 3.0, hz, 0.1), 48_000);
        assert!(at(30.0) < at(1000.0) - 3.0 && at(5000.0) > at(1000.0) + 2.0);
    }

    #[test]
    fn silence_and_quiet_parts_do_not_count() {
        let rate = 48_000;
        let loud = tone(rate, 10.0, 1000.0, 0.1);
        let mut song = tone(rate, 10.0, 1000.0, 0.01);
        song.extend(&loud);
        song.extend(vec![[0.0; 2]; rate as usize * 10]);
        assert!((lufs_of(&song, rate) - lufs_of(&loud, rate)).abs() < 0.2);
        assert_eq!(measure(&vec![[0.0; 2]; 48_000], rate), None);
        assert_eq!(measure(&loud[..1000], rate), None);
    }

    #[test]
    fn pieces_measure_the_same_as_the_whole() {
        let song = tone(44_100, 3.0, 440.0, 0.3);
        let mut meter = Meter::new(44_100);
        song.chunks(1234).for_each(|part| meter.push(part));
        assert_eq!(meter.lufs(), Some(lufs_of(&song, 44_100)));
    }

    #[test]
    fn songs_are_brought_to_the_level_within_reason() {
        let gain = |lufs, settled, level: Normalize| {
            Loudness { lufs, settled }.gain_db(level.target_lufs().unwrap())
        };
        assert_eq!(gain(-8.0, true, Normalize::Normal), -6.0);
        assert_eq!(gain(-8.0, true, Normalize::Loud), -3.0);
        assert_eq!(gain(-8.0, true, Normalize::Quiet), -11.0);
        assert_eq!(gain(-17.0, true, Normalize::Normal), 3.0);
        assert_eq!(gain(-30.0, true, Normalize::Normal), MAX_BOOST_DB);
        // Only turned down before all of it is there.
        assert_eq!(gain(-30.0, false, Normalize::Normal), 0.0);
        assert_eq!(gain(-8.0, false, Normalize::Normal), -6.0);
        assert_eq!(Normalize::Off.target_lufs(), None);
        for level in Normalize::ALL {
            assert_eq!(Normalize::from_key(level.key()), Some(level));
        }
    }
}
