//! Thai titles for songs that YouTube Music names in Latin letters when asked
//! in English ("Ta Lay Jai" for "ทะเลใจ"). Artists keep their English names.

use std::ops::Range;
use std::time::Duration;

use serde_json::json;

use super::{Ytm, parse};
use crate::model::SearchResult;

/// Songs asked about at once. One that is gone fails its whole request.
const BATCH: usize = 50;
/// Titles are not worth holding up a list for longer.
const PATIENCE: Duration = Duration::from_secs(3);

fn has_thai(s: &str) -> bool {
    s.chars().any(|c| matches!(c, '\u{0E00}'..='\u{0E7F}'))
}

/// Where the guests are credited in `title`: "(feat. ...)", brackets included.
fn credit(title: &str, opening: &str) -> Option<Range<usize>> {
    let start = title.find(opening)?;
    let mut depth = 0;
    for (i, c) in title[start..].char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return Some(start..start + i + 1);
        }
    }
    None
}

/// `thai`, crediting guests by the names they have in `english`. None when the
/// song itself has no Thai name.
fn thai_title(english: &str, thai: &str) -> Option<String> {
    let mut title = thai.to_string();
    if let Some(theirs) = credit(thai, "(ร่วมกับ ") {
        let ours = credit(english, "(feat. ").map_or("", |at| &english[at]);
        title.replace_range(theirs, ours);
    }
    let title = title.trim();
    has_thai(title).then(|| title.to_string())
}

impl Ytm {
    /// Give `songs` their Thai titles. Those without one, or that could not be
    /// asked about, stay as they are.
    pub(super) async fn title_in_thai(&self, songs: &mut [SearchResult]) {
        let mut latin: Vec<&mut SearchResult> =
            songs.iter_mut().filter(|s| !has_thai(&s.title)).collect();
        for batch in latin.chunks_mut(BATCH) {
            let ids: Vec<&str> = batch.iter().map(|s| s.video_id.as_str()).collect();
            let asked = self.call_in_thai("music/get_queue", json!({ "videoIds": ids }));
            let answer = match tokio::time::timeout(PATIENCE, asked).await {
                Ok(Ok(answer)) => answer,
                Ok(Err(e)) => {
                    eprintln!("[ytm] ขอชื่อเพลงภาษาไทยไม่สำเร็จ: {e}");
                    continue;
                }
                // The next batch would likely wait as long.
                Err(_) => {
                    eprintln!("[ytm] ขอชื่อเพลงภาษาไทยไม่สำเร็จ: รอนานเกินไป");
                    return;
                }
            };
            let titles = parse::queue_titles(&answer);
            for song in batch {
                if let Some(title) = titles
                    .get(&song.video_id)
                    .and_then(|thai| thai_title(&song.title, thai))
                {
                    song.title = title;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::SearchKind;

    #[test]
    fn only_the_song_is_named_in_thai() {
        let named = |english, thai| thai_title(english, thai);
        assert_eq!(named("Ta Lay Jai", "ทะเลใจ").as_deref(), Some("ทะเลใจ"));
        assert_eq!(named("Yellow", "Yellow"), None);
        assert_eq!(named("Halzion", "ハルジオン"), None);
        assert_eq!(
            named(
                "Kwam Chuea (feat. Ad (Carabao)) [Live]",
                "ความเชื่อ (ร่วมกับ แอ๊ด) [Live]"
            )
            .as_deref(),
            Some("ความเชื่อ (feat. Ad (Carabao)) [Live]")
        );
        assert_eq!(named("Bad Boy (feat. Moon)", "Bad Boy (ร่วมกับ มูน)"), None);
        assert_eq!(named("Rak", "รัก (ร่วมกับ มูน)").as_deref(), Some("รัก"));
        assert_eq!(
            named("Rak", "รัก (ร่วมกับ มูน").as_deref(),
            Some("รัก (ร่วมกับ มูน")
        );
    }

    #[tokio::test]
    #[ignore = "hits live YouTube network"]
    async fn live_songs_are_titled_in_thai() {
        let ytm = Ytm::new();
        let found = ytm
            .search("คาราบาว ทะเลใจ", SearchKind::Songs)
            .await
            .unwrap();
        for song in &found.results {
            println!("{} — {}", song.title, song.artist);
        }
        assert!(
            found
                .results
                .iter()
                .any(|s| s.title == "ทะเลใจ" && s.artist == "Carabao")
        );
        let foreign = ytm
            .search("Coldplay Yellow", SearchKind::Songs)
            .await
            .unwrap();
        assert_eq!(foreign.results[0].title, "Yellow");
        let hits = ytm.hits().await.unwrap();
        hits.iter()
            .take(15)
            .for_each(|s| println!("hit: {} — {}", s.title, s.artist));
        let radio = ytm.radio("pJt9T_w8sN0", None).await.unwrap();
        for song in &radio.songs {
            println!("radio: {} — {}", song.title, song.artist);
        }
        assert!(radio.songs.iter().filter(|s| has_thai(&s.title)).count() > 10);
    }
}
