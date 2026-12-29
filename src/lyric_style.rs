//! How synced lyrics look on the stage: ready-made styles, and what the host
//! can change in them.

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::model::LyricFont;

/// Text colours that stay readable in both themes: each theme has its own shade.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LyricColor {
    /// White on dark, black on light.
    Text,
    /// Accent of the app.
    Accent,
    Blue,
    Cyan,
    Purple,
    Pink,
    Red,
    Orange,
    Yellow,
}

impl LyricColor {
    pub const ALL: [Self; 9] = [
        Self::Text,
        Self::Accent,
        Self::Blue,
        Self::Cyan,
        Self::Purple,
        Self::Pink,
        Self::Red,
        Self::Orange,
        Self::Yellow,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Text => "ขาว (ดำในธีมสว่าง)",
            Self::Accent => "เขียว",
            Self::Blue => "น้ำเงิน",
            Self::Cyan => "ฟ้า",
            Self::Purple => "ม่วง",
            Self::Pink => "ชมพู",
            Self::Red => "แดง",
            Self::Orange => "ส้ม",
            Self::Yellow => "เหลือง",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LyricLayout {
    /// The line being sung in the middle, the others gliding past.
    Scroll,
    /// Two lines taking turns, as on karaoke machines.
    TwoLines,
}

impl LyricLayout {
    pub const ALL: [Self; 2] = [Self::Scroll, Self::TwoLines];

    pub fn label(self) -> &'static str {
        match self {
            Self::Scroll => "เลื่อนหลายบรรทัด",
            Self::TwoLines => "สลับ 2 บรรทัด",
        }
    }
}

pub const SIZE_RANGE: RangeInclusive<u16> = 70..=150;
pub const SPACING_RANGE: RangeInclusive<u16> = 50..=300;
pub const UNSUNG_RANGE: RangeInclusive<u16> = 25..=100;
/// More would not show: the glow is then as strong as the letters.
pub const GLOW_RANGE: RangeInclusive<u16> = 0..=160;
pub const BLUR_RANGE: RangeInclusive<u16> = 0..=200;
pub const MOTION_RANGE: RangeInclusive<u16> = 0..=200;
/// Size of the translation. At the top it is as large as lyrics of the usual size.
pub const TRANSLATION_SIZE_RANGE: RangeInclusive<u16> = 60..=200;
pub const TRANSLATION_SIZE: u16 = 100;

/// Numbers are percentages; 100 is the usual look, except for `unsung_strength`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LyricStyle {
    pub layout: LyricLayout,
    pub sung: LyricColor,
    pub unsung: LyricColor,
    /// Opacity of words not being sung.
    pub unsung_strength: u16,
    pub size: u16,
    pub spacing: u16,
    pub glow: u16,
    /// Blur of the lines around the one being sung.
    pub blur: u16,
    /// How far letters jump as they are sung.
    pub motion: u16,
}

impl Default for LyricStyle {
    fn default() -> Self {
        LyricPreset::Standard.style()
    }
}

impl LyricStyle {
    /// The ready-made style this is, or none once something was changed.
    pub fn preset(&self) -> Option<LyricPreset> {
        LyricPreset::ALL.into_iter().find(|p| p.style() == *self)
    }

    /// Pulls numbers from an edited settings file back into range.
    pub fn clamped(mut self) -> Self {
        for (value, range) in [
            (&mut self.unsung_strength, UNSUNG_RANGE),
            (&mut self.size, SIZE_RANGE),
            (&mut self.spacing, SPACING_RANGE),
            (&mut self.glow, GLOW_RANGE),
            (&mut self.blur, BLUR_RANGE),
            (&mut self.motion, MOTION_RANGE),
        ] {
            *value = (*value).clamp(*range.start(), *range.end());
        }
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LyricPreset {
    Standard,
    Classic,
    Neon,
    Simple,
    Far,
}

impl LyricPreset {
    pub const ALL: [Self; 5] = [
        Self::Standard,
        Self::Classic,
        Self::Neon,
        Self::Simple,
        Self::Far,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Standard => "ค่าเริ่มต้น",
            Self::Classic => "ตู้คาราโอเกะ",
            Self::Neon => "นีออน",
            Self::Simple => "เรียบง่าย",
            Self::Far => "อ่านง่ายจากไกล",
        }
    }

    pub fn style(self) -> LyricStyle {
        let standard = LyricStyle {
            layout: LyricLayout::Scroll,
            sung: LyricColor::Accent,
            unsung: LyricColor::Text,
            unsung_strength: 42,
            size: 100,
            spacing: 100,
            glow: 100,
            blur: 100,
            motion: 100,
        };
        let plain = LyricStyle {
            glow: 0,
            blur: 0,
            motion: 0,
            ..standard
        };
        match self {
            Self::Standard => standard,
            Self::Classic => LyricStyle {
                layout: LyricLayout::TwoLines,
                sung: LyricColor::Blue,
                unsung_strength: 95,
                size: 130,
                ..plain
            },
            Self::Neon => LyricStyle {
                sung: LyricColor::Pink,
                unsung: LyricColor::Purple,
                unsung_strength: 60,
                size: 110,
                glow: 160,
                motion: 140,
                ..standard
            },
            Self::Simple => LyricStyle {
                sung: LyricColor::Text,
                ..plain
            },
            Self::Far => LyricStyle {
                sung: LyricColor::Yellow,
                unsung_strength: 75,
                size: 140,
                spacing: 150,
                ..plain
            },
        }
    }
}

/// Everything about the look of the lyrics.
#[derive(Clone, Copy, Debug)]
pub struct LyricLook {
    pub font: LyricFont,
    pub style: LyricStyle,
    /// In percent. Apart from `style`, so that neither the size of the lyrics
    /// nor a ready-made style changes it.
    pub translation_size: u16,
}

impl Default for LyricLook {
    fn default() -> Self {
        Self {
            font: LyricFont::default(),
            style: LyricStyle::default(),
            translation_size: TRANSLATION_SIZE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_are_in_range_and_told_apart() {
        for preset in LyricPreset::ALL {
            let style = preset.style();
            assert_eq!(style.clamped(), style);
            assert_eq!(style.preset(), Some(preset));
        }
        let changed = LyricStyle {
            size: 101,
            ..LyricStyle::default()
        };
        assert_eq!(changed.preset(), None);
    }
}
