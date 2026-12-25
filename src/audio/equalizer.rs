//! Ten-band equalizer: the setting, its presets and the filter that applies it.

use std::f64::consts::PI;

use super::StereoFrame;

/// Centre frequency of each band.
pub const EQ_BANDS_HZ: [f32; 10] = [
    31.0, 62.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
];
/// Furthest a band goes up or down.
pub const EQ_RANGE_DB: f32 = 12.0;

/// Gain of each band in dB.
pub type EqGains = [f32; EQ_BANDS_HZ.len()];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EqPreset {
    #[default]
    Flat,
    Karaoke,
    Bass,
    Bright,
    Warm,
    Party,
    Night,
    /// The bands as set by hand.
    Custom,
}

impl EqPreset {
    pub const ALL: [Self; 8] = [
        Self::Flat,
        Self::Karaoke,
        Self::Bass,
        Self::Bright,
        Self::Warm,
        Self::Party,
        Self::Night,
        Self::Custom,
    ];

    /// Stable name in the settings file.
    pub fn key(self) -> &'static str {
        match self {
            Self::Flat => "flat",
            Self::Karaoke => "karaoke",
            Self::Bass => "bass",
            Self::Bright => "bright",
            Self::Warm => "warm",
            Self::Party => "party",
            Self::Night => "night",
            Self::Custom => "custom",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|preset| preset.key() == key)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Flat => "ปกติ",
            Self::Karaoke => "คาราโอเกะ",
            Self::Bass => "เบสหนัก",
            Self::Bright => "เสียงใส",
            Self::Warm => "นุ่มอุ่น",
            Self::Party => "ปาร์ตี้",
            Self::Night => "กลางคืน",
            Self::Custom => "ปรับเอง",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EqSetting {
    pub on: bool,
    pub preset: EqPreset,
    /// Used by `EqPreset::Custom`, and kept while another preset is chosen.
    pub custom: EqGains,
}

impl EqSetting {
    /// Gains of the chosen preset, whether or not the equalizer is on.
    pub fn gains(&self) -> EqGains {
        match self.preset {
            EqPreset::Flat => [0.0; 10],
            // Room for the singer around 1–4 kHz.
            EqPreset::Karaoke => [2.0, 3.0, 2.0, 0.0, -1.0, -2.0, -2.0, -1.0, 1.0, 2.0],
            EqPreset::Bass => [6.0, 6.0, 4.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            EqPreset::Bright => [0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 4.0, 5.0, 5.0],
            EqPreset::Warm => [1.0, 2.0, 3.0, 2.0, 1.0, 0.0, -1.0, -2.0, -3.0, -4.0],
            EqPreset::Party => [5.0, 4.0, 2.0, 0.0, -2.0, -1.0, 1.0, 3.0, 4.0, 4.0],
            // Little bass, which is what goes through walls.
            EqPreset::Night => [-9.0, -7.0, -4.0, -1.0, 0.0, 1.0, 1.0, 0.0, -1.0, -2.0],
            EqPreset::Custom => self.custom,
        }
    }

    /// Gains that are heard: flat while the equalizer is off.
    pub fn applied_gains(&self) -> EqGains {
        if self.on { self.gains() } else { [0.0; 10] }
    }

    /// Move one band by hand, starting from the preset in use.
    pub fn set_band(&mut self, band: usize, gain_db: f32) {
        self.custom = self.gains();
        self.custom[band] = gain_db.clamp(-EQ_RANGE_DB, EQ_RANGE_DB);
        self.preset = EqPreset::Custom;
        self.on = true;
    }
}

/// Width of a band: about one octave, so that neighbours meet without a gap.
const BAND_Q: f64 = 1.41;
/// Bands closer than this to the top of what the sample rate can carry are left
/// out: their filter would be distorted or unstable.
const HIGHEST_BAND: f64 = 0.45;
/// Frames between two updates of the filters while the gains move.
const BLOCK_FRAMES: usize = 32;
/// How long a change of gains takes: short enough to feel immediate, long
/// enough not to click.
const GLIDE_SECS: f64 = 0.05;
/// Difference between two sounds that is too small to hear (-120 dB).
const INAUDIBLE: f64 = 1e-6;

fn from_db(db: f64) -> f64 {
    10f64.powf(db / 20.0)
}

/// Peaking filter from the RBJ cookbook, where `a1` is the same as `b1`. At 0 dB
/// both halves are equal and the sound passes unchanged.
#[derive(Clone, Copy)]
struct Peaking {
    b0: f64,
    b1: f64,
    b2: f64,
    a2: f64,
}

impl Peaking {
    /// Power gain at a frequency, given as `sin²(w / 2)`.
    fn power(&self, phi: f64) -> f64 {
        let part = |c0: f64, c1: f64, c2: f64| {
            (c0 + c1 + c2).powi(2) - 4.0 * phi * (c0 * c1 + 4.0 * c0 * c2 + c1 * c2)
                + 16.0 * phi * phi * c0 * c2
        };
        part(self.b0, self.b1, self.b2) / part(1.0, self.b1, self.a2)
    }
}

/// The last two samples of each side, newest first.
type Recent = [[f64; 2]; 2];

/// One band: what its frequency fixes, its present filter, and what went in and
/// came out last.
///
/// Remembering the sound itself (direct form I), and not sums made with the
/// filter of the moment, is what lets the filter change without a click.
#[derive(Clone, Copy)]
struct Band {
    cos: f64,
    alpha: f64,
    filter: Peaking,
    before: Recent,
    after: Recent,
}

impl Band {
    fn new(hz: f32, rate: f64) -> Self {
        let w = 2.0 * PI * f64::from(hz) / rate;
        let mut band = Self {
            cos: w.cos(),
            alpha: w.sin() / (2.0 * BAND_Q),
            filter: Peaking {
                b0: 1.0,
                b1: 0.0,
                b2: 0.0,
                a2: 0.0,
            },
            before: Recent::default(),
            after: Recent::default(),
        };
        band.filter = band.filter_at(0.0);
        band
    }

    fn filter_at(&self, gain_db: f64) -> Peaking {
        let a = from_db(gain_db / 2.0);
        let a0 = 1.0 + self.alpha / a;
        Peaking {
            b0: (1.0 + self.alpha * a) / a0,
            b1: -2.0 * self.cos / a0,
            b2: (1.0 - self.alpha * a) / a0,
            a2: (1.0 - self.alpha / a) / a0,
        }
    }

    fn process(&mut self, side: usize, x: f64) -> f64 {
        let Peaking { b0, b1, b2, a2 } = self.filter;
        let [x1, x2] = self.before[side];
        let [y1, y2] = self.after[side];
        let y = b0 * x + b1 * (x1 - y1) + (b2 * x2 - a2 * y2);
        self.before[side] = [x, x1];
        self.after[side] = [y, y1];
        y
    }
}

/// Applies the gains to the song inside the device callback, so it never
/// allocates, locks or panics.
///
/// Every band is a peaking filter, the outer ones too: a shelf would give only
/// half of the set gain at the frequency written under its slider.
pub(super) struct Equalizer {
    rate: f64,
    bands: [Band; EQ_BANDS_HZ.len()],
    /// Bands the sample rate can carry; the rest are not used.
    in_use: usize,
    /// Gains last asked for, to notice a change.
    asked: EqGains,
    target: [f64; EQ_BANDS_HZ.len()],
    gains: [f64; EQ_BANDS_HZ.len()],
    /// Turned down by this much so that boosts do not clip.
    headroom_db: f64,
    target_headroom_db: f64,
    /// Headroom as a factor. It moves on every frame, since steps in the level
    /// are easier to hear than steps in a filter.
    level: f64,
    level_step: f64,
    glide_blocks: usize,
    /// Blocks until the gains reach the target.
    blocks_left: usize,
    /// Frames until the next block.
    frames_left: usize,
    /// Flat and settled: frames pass untouched.
    idle: bool,
    /// What passed while idle, for the filters to start from.
    passed: Recent,
}

impl Equalizer {
    pub(super) fn new(rate: f64) -> Self {
        let flat = [0.0; EQ_BANDS_HZ.len()];
        Self {
            rate,
            bands: EQ_BANDS_HZ.map(|hz| Band::new(hz, rate)),
            in_use: EQ_BANDS_HZ
                .iter()
                .take_while(|hz| f64::from(**hz) < HIGHEST_BAND * rate)
                .count(),
            asked: [0.0; EQ_BANDS_HZ.len()],
            target: flat,
            gains: flat,
            headroom_db: 0.0,
            target_headroom_db: 0.0,
            level: 1.0,
            level_step: 0.0,
            glide_blocks: ((GLIDE_SECS * rate / BLOCK_FRAMES as f64).ceil() as usize).max(1),
            blocks_left: 0,
            frames_left: 0,
            idle: true,
            passed: Recent::default(),
        }
    }

    /// Glide to these gains from wherever the sound is now.
    pub(super) fn set_gains(&mut self, gains: EqGains) {
        // Compared as bits, so that a NaN is not a change every time.
        if gains.map(f32::to_bits) == self.asked.map(f32::to_bits) {
            return;
        }
        self.asked = gains;
        for (target, gain) in self.target[..self.in_use].iter_mut().zip(gains) {
            *target = if gain.is_finite() {
                f64::from(gain.clamp(-EQ_RANGE_DB, EQ_RANGE_DB))
            } else {
                0.0
            };
        }
        self.target_headroom_db = self.peak_db().max(0.0);
        self.blocks_left = self.glide_blocks;
        if self.idle {
            self.remember(self.passed);
            self.idle = false;
        }
    }

    /// Start on other sound: forget the old one and use the gains at once, as
    /// there is nothing to glide from.
    pub(super) fn restart(&mut self, gains: EqGains) {
        self.set_gains(gains);
        self.passed = Recent::default();
        self.remember(self.passed);
        self.gains = self.target;
        self.headroom_db = self.target_headroom_db;
        self.update_filters();
        self.level = from_db(-self.headroom_db);
        self.level_step = 0.0;
        self.blocks_left = 0;
        self.frames_left = 0;
        self.idle = self.is_flat();
    }

    pub(super) fn process(&mut self, frame: StereoFrame) -> StereoFrame {
        if self.frames_left == 0 && !self.idle {
            self.next_block();
        }
        if self.idle {
            for (recent, sample) in self.passed.iter_mut().zip(frame) {
                *recent = [f64::from(sample), recent[0]];
            }
            return frame;
        }
        self.frames_left -= 1;
        self.level += self.level_step;
        let mut out = frame;
        for (side, sample) in out.iter_mut().enumerate() {
            let mut x = f64::from(*sample) * self.level;
            for band in &mut self.bands[..self.in_use] {
                x = band.process(side, x);
            }
            *sample = x as f32;
        }
        out
    }

    fn next_block(&mut self) {
        self.level = from_db(-self.headroom_db);
        self.level_step = 0.0;
        // Silence fades into numbers that are slow to compute, and a broken sample
        // would be remembered for ever.
        for band in &mut self.bands {
            for sample in [&mut band.before, &mut band.after]
                .into_iter()
                .flat_map(|recent| recent.as_flattened_mut())
            {
                if !sample.is_normal() {
                    *sample = 0.0;
                }
            }
        }
        if self.blocks_left > 0 {
            let left = self.blocks_left as f64;
            for (gain, target) in self.gains.iter_mut().zip(self.target) {
                *gain += (target - *gain) / left;
            }
            // In step with the gains: the peak on the way is then never above
            // the headroom on the way.
            self.headroom_db += (self.target_headroom_db - self.headroom_db) / left;
            self.blocks_left -= 1;
            self.update_filters();
            self.level_step = (from_db(-self.headroom_db) - self.level) / BLOCK_FRAMES as f64;
        } else if self.is_flat() && self.has_settled() {
            self.passed = self.bands[0].before;
            self.idle = true;
            return;
        }
        self.frames_left = BLOCK_FRAMES;
    }

    /// Go on as if this had been passing through flat filters.
    fn remember(&mut self, sound: Recent) {
        for band in &mut self.bands {
            band.before = sound;
            band.after = sound;
        }
    }

    /// Whether nothing is left of earlier gains, once the filters are flat.
    fn has_settled(&self) -> bool {
        self.bands[..self.in_use].iter().all(|band| {
            let before = band.before.as_flattened().iter();
            before
                .zip(band.after.as_flattened())
                .all(|(x, y)| (x - y).abs() < INAUDIBLE)
        })
    }

    fn is_flat(&self) -> bool {
        self.target.iter().all(|gain| *gain == 0.0)
    }

    fn update_filters(&mut self) {
        for (band, gain) in self.bands[..self.in_use].iter_mut().zip(self.gains) {
            band.filter = band.filter_at(gain);
        }
    }

    /// Loudest point of all bands together at the target gains. Neighbours add
    /// up, so it can be above the highest slider.
    fn peak_db(&self) -> f64 {
        let mut filters = self.bands.map(|band| band.filter);
        for ((filter, band), gain) in filters.iter_mut().zip(&self.bands).zip(self.target) {
            *filter = band.filter_at(gain);
        }
        // Twelve points per octave from 15.6 Hz, which fall on the bands.
        let step = 2f64.powf(1.0 / 12.0);
        let mut hz = 1000.0 / 64.0;
        let mut peak = 1.0f64;
        while hz < self.rate / 2.0 {
            let phi = (PI * hz / self.rate).sin().powi(2);
            let power = filters[..self.in_use]
                .iter()
                .map(|f| f.power(phi))
                .product();
            peak = peak.max(power);
            hz *= step;
        }
        10.0 * peak.log10()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f64 = 48_000.0;

    fn one_band(band: usize, gain_db: f32) -> EqGains {
        let mut gains = [0.0; 10];
        gains[band] = gain_db;
        gains
    }

    fn tone(hz: f64, rate: f64, level: f64, i: usize) -> StereoFrame {
        let v = ((2.0 * PI * hz * i as f64 / rate).sin() * level) as f32;
        [v, -v]
    }

    /// Highest sample of a full-scale tone once the filters have settled.
    fn settled_peak(gains: EqGains, hz: f64, rate: f64) -> f32 {
        let mut eq = Equalizer::new(rate);
        eq.restart(gains);
        let n = (rate * 0.3) as usize;
        let mut peak = 0.0f32;
        for i in 0..n {
            let [l, r] = eq.process(tone(hz, rate, 1.0, i));
            assert_eq!(l, -r);
            if i > n / 2 {
                peak = peak.max(l.abs());
            }
        }
        peak
    }

    fn assert_gain(gains: EqGains, hz: f64, expected_db: f32) {
        let db = 20.0 * settled_peak(gains, hz, RATE).log10();
        assert!((db - expected_db).abs() < 0.3, "{hz} Hz: {db} dB");
    }

    #[test]
    fn a_band_is_heard_at_its_gain_below_the_headroom() {
        // A boost keeps its band at full scale and turns the rest down.
        assert_gain(one_band(5, 12.0), 1000.0, 0.0);
        assert_gain(one_band(5, 12.0), 62.0, -12.0);
        assert_gain(one_band(0, 6.0), 31.0, 0.0);
        assert_gain(one_band(0, 6.0), 1000.0, -6.0);
        // A cut needs no headroom, and leaves the rest as it was.
        assert_gain(one_band(5, -12.0), 1000.0, -12.0);
        assert_gain(one_band(5, -12.0), 62.0, 0.0);
        let mut both = one_band(2, 6.0);
        both[7] = -6.0;
        assert_gain(both, 125.0, 0.0);
        assert_gain(both, 4000.0, -12.0);
    }

    #[test]
    fn a_full_scale_tone_never_clips() {
        let presets = EqPreset::ALL.map(|preset| {
            let eq = EqSetting {
                preset,
                ..EqSetting::default()
            };
            eq.gains()
        });
        let zigzag = std::array::from_fn(|band| if band % 2 == 0 { 12.0 } else { -12.0 });
        for gains in presets.into_iter().chain([[12.0; 10], [-12.0; 10], zigzag]) {
            for hz in [31.0, 45.0, 90.0, 180.0, 1000.0, 1450.0, 5800.0, 11_000.0] {
                let peak = settled_peak(gains, hz, RATE);
                // Between two points of the search it can be a hair above.
                assert!(peak < 1.01, "{gains:?} at {hz} Hz: {peak}");
            }
        }
    }

    #[test]
    fn flat_passes_every_bit() {
        let mut eq = Equalizer::new(RATE);
        eq.restart([0.0; 10]);
        for i in 0..1000 {
            let frame = tone(440.0, RATE, 0.7, i);
            assert_eq!(eq.process(frame), frame);
        }
    }

    #[test]
    fn changing_the_gains_does_not_click() {
        for hz in [40.0, 100.0, 1000.0] {
            let mut eq = Equalizer::new(RATE);
            let level = 0.5;
            // Largest step between two samples of the tone itself.
            let own_step = (2.0 * PI * hz / RATE * level) as f32;
            let mut last = 0.0;
            for i in 0..48_000 {
                match i {
                    5_000 => eq.set_gains([12.0; 10]),
                    // Turned round before it got there.
                    6_000 => eq.set_gains([-12.0; 10]),
                    15_000 => eq.set_gains(one_band(1, 12.0)),
                    25_000 => eq.set_gains([0.0; 10]),
                    _ => {}
                }
                let frame = tone(hz, RATE, level, i);
                let out = eq.process(frame);
                let step = (out[0] - last).abs();
                assert!(step < own_step * 1.2, "{hz} Hz, frame {i}: {step}");
                last = out[0];
                if i > 40_000 {
                    assert_eq!(out, frame);
                }
            }
            assert!(eq.idle);
        }
    }

    #[test]
    fn a_change_is_complete_in_a_moment() {
        let mut eq = Equalizer::new(RATE);
        eq.set_gains(one_band(5, 6.0));
        for i in 0..2_500 {
            eq.process(tone(440.0, RATE, 0.5, i));
        }
        assert_eq!(eq.blocks_left, 0);
        assert!((eq.gains[5] - 6.0).abs() < 1e-9);
    }

    #[test]
    fn a_low_sample_rate_leaves_the_high_bands_out() {
        let rate = 8000.0;
        assert_eq!(Equalizer::new(rate).in_use, 7);
        for hz in [31.0, 1000.0, 3900.0] {
            assert!(settled_peak([12.0; 10], hz, rate) < 1.01);
        }
        // Only bands that are left out: nothing to do.
        let mut eq = Equalizer::new(rate);
        eq.restart(one_band(9, 12.0));
        assert!(eq.idle);
    }

    #[test]
    fn broken_gains_do_no_harm() {
        let mut eq = Equalizer::new(RATE);
        eq.set_gains([
            f32::NAN,
            f32::INFINITY,
            99.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
        ]);
        for i in 0..5_000 {
            let out = eq.process(tone(125.0, RATE, 1.0, i));
            assert!(out.iter().all(|s| s.is_finite()));
        }
        assert_eq!(eq.target[..3], [0.0, 0.0, 12.0]);
    }

    #[test]
    fn a_broken_sample_is_forgotten() {
        let mut eq = Equalizer::new(RATE);
        eq.restart([3.0; 10]);
        eq.process([f32::NAN, f32::INFINITY]);
        for i in 0..100 {
            let out = eq.process(tone(440.0, RATE, 0.5, i));
            assert!(i < 40 || out.iter().all(|s| s.is_finite()));
        }
    }

    #[test]
    fn moving_a_band_starts_from_the_preset() {
        let mut eq = EqSetting {
            preset: EqPreset::Bass,
            ..EqSetting::default()
        };
        assert_eq!(eq.applied_gains(), [0.0; 10]);
        eq.set_band(9, 99.0);
        assert!(eq.on && eq.preset == EqPreset::Custom);
        assert_eq!(eq.applied_gains()[0], 6.0);
        assert_eq!(eq.applied_gains()[9], EQ_RANGE_DB);
    }

    #[test]
    fn preset_keys_are_read_back_and_stay_in_range() {
        for preset in EqPreset::ALL {
            assert_eq!(EqPreset::from_key(preset.key()), Some(preset));
            let eq = EqSetting {
                preset,
                ..EqSetting::default()
            };
            assert!(eq.gains().iter().all(|g| g.abs() <= EQ_RANGE_DB));
        }
        assert_eq!(EqPreset::from_key("unknown"), None);
    }
}
