//! Fades the stage in whenever it changes to another song or page.

use super::Page;

const FADE_SECS: f64 = 0.45;

#[derive(Default)]
pub struct Fade {
    /// The page shown last; empty for the idle page, which the program opens on.
    shown: String,
    since: Option<f64>,
}

impl Fade {
    /// How visible `page` is at `now`, in seconds.
    pub fn opacity(&mut self, page: &Page, now: f64) -> f32 {
        let (kind, id) = match page {
            Page::Score(card) => ("score ", card.song_id.as_str()),
            Page::Song(song) => ("song ", song.id.as_str()),
            Page::Next(song) => ("next ", song.id.as_str()),
            Page::Idle => ("", ""),
        };
        self.at(format!("{kind}{id}"), now)
    }

    fn at(&mut self, page: String, now: f64) -> f32 {
        if self.shown != page {
            self.shown = page;
            self.since = Some(now);
        }
        let Some(since) = self.since else {
            return 1.0;
        };
        let left = 1.0 - ((now - since) / FADE_SECS).clamp(0.0, 1.0);
        // Quick at first, so that the screen is never empty for long.
        (1.0 - left * left) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fades_in_once_per_page() {
        let mut fade = Fade::default();
        let mut at = |page: &str, now| fade.at(page.to_string(), now);
        assert_eq!(at("", 0.0), 1.0);
        assert_eq!(at("song a", 5.0), 0.0);
        let half = at("song a", 5.0 + FADE_SECS / 2.0);
        assert!(half > 0.5 && half < 1.0);
        assert_eq!(at("song a", 6.0), 1.0);
        assert_eq!(at("song a", 90.0), 1.0);
        assert_eq!(at("song b", 91.0), 0.0);
    }
}
