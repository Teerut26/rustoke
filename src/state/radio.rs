//! The song the auto queue follows, if somebody chose one: its radio on YouTube
//! Music fills the queue, instead of songs like all those in the queue. The task
//! of the auto queue adds the songs (`auto_queue::Filler`); this is what people
//! asked for.
//!
//! Follows the radio of Aeri (<https://github.com/grapedjuice/aeri>, GPL-3.0):
//! a song's own mix, and chips that put another mix in its place.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use serde::Serialize;

use super::queue::{Inner, check_owner};
use super::recommend::name_key;
use super::{DESKTOP_CLIENT_ID, DESKTOP_OWNER_NAME, Shared};
use crate::model::{PlayMode, SearchResult};
use crate::youtube;
use crate::ytm::{RadioPage, RadioStyle};

const NO_SONGS: &str = "ไม่พบเพลงแนวเดียวกับเพลงนี้ เลยเติมคิวตามเพลงนี้ไม่ได้";
const GONE: &str = "คิวอัตโนมัติไม่ได้เติมตามเพลงนี้แล้ว";

/// The radio that is on.
#[derive(Clone)]
pub(super) struct Station {
    id: u64,
    /// The song it was made from.
    seed: SearchResult,
    /// That song on YouTube Music, which the mixes are named after.
    pub(super) song_id: String,
    owner_id: String,
    owner_name: String,
    styles: Vec<RadioStyle>,
    selected: usize,
    /// The style asked for last, while its songs are on their way.
    picking: Option<usize>,
    /// The first songs of the selected style.
    pub(super) start: RadioPage,
    /// Changes when other songs have to take the place of those waiting.
    pub(super) rev: u64,
}

impl Station {
    /// The mix of the selected style.
    pub(super) fn mix(&self) -> Option<&str> {
        self.styles.get(self.selected).map(|s| s.mix.as_str())
    }

    /// The song it was made from is not one of those it adds.
    pub(super) fn is_seed(&self, video_id: &str) -> bool {
        self.seed.video_id == video_id || self.song_id == video_id
    }
}

#[derive(Default)]
pub(super) struct Radio {
    pub(super) station: Mutex<Option<Station>>,
    /// Numbers the radios asked for, so that only the last one starts.
    asks: AtomicU64,
    revs: AtomicU64,
}

/// The radio that is on, as screens show it.
#[derive(Serialize, Clone, Debug)]
pub struct RadioDto {
    pub id: u64,
    pub video_id: String,
    pub title: String,
    pub artist: String,
    pub owner_name: String,
    pub is_mine: bool,
    /// The last try to find more songs did not work out; it is tried again.
    pub failed: bool,
    pub styles: Vec<StyleDto>,
}

#[derive(Serialize, Clone, Debug)]
pub struct StyleDto {
    pub title: String,
    pub selected: bool,
    pub loading: bool,
}

/// The names YouTube Music gives in English. Genres are known by those names.
fn thai_title(title: &str) -> String {
    let thai = match title {
        "All" => "ทั้งหมด",
        "Familiar" => "คุ้นหู",
        "Popular" => "ยอดนิยม",
        "Discover" => "ค้นพบเพลงใหม่",
        "Deep cuts" => "เพลงหาฟังยาก",
        "Romance" => "โรแมนติก",
        "Party" => "ปาร์ตี้",
        "Workout" => "ออกกำลังกาย",
        "Pump-up" => "ปลุกใจ",
        "Upbeat" => "สนุกสดใส",
        "Chill" => "ชิล ๆ",
        "Relax" => "ผ่อนคลาย",
        "Sad" => "เศร้า",
        "Focus" => "มีสมาธิ",
        "Sleep" => "ก่อนนอน",
        "Downbeat" => "ช้า ๆ",
        _ => {
            let decade = title.strip_suffix('s').filter(|d| d.len() == 4);
            return match decade.and_then(|d| d.parse::<u32>().ok()) {
                Some(year @ 1900..2000) => format!("ยุค {}", year % 100),
                Some(year) => format!("ยุค {year}"),
                None => title.to_string(),
            };
        }
    };
    thai.to_string()
}

/// Whether the song plays or waits already, by its video or by name.
fn is_queued(inner: &Inner, song: &SearchResult) -> bool {
    let name = name_key(&song.title, &song.artist);
    let mut songs = inner.current.iter().chain(&inner.pending);
    songs.any(|s| {
        !s.status.is_failed()
            && (s.video_id == song.video_id || name_key(&s.title, &s.artist) == name)
    })
}

impl Shared {
    pub(super) fn station(&self) -> Option<Station> {
        self.radio.station.lock().unwrap().clone()
    }

    /// The radio that is on, from the point of view of `client_id`.
    pub fn radio(&self, client_id: &str) -> Option<RadioDto> {
        let station = self.radio.station.lock().unwrap();
        let station = station.as_ref()?;
        let styles = station.styles.iter().enumerate();
        Some(RadioDto {
            id: station.id,
            video_id: station.seed.video_id.clone(),
            title: station.seed.title.clone(),
            artist: station.seed.artist.clone(),
            owner_name: station.owner_name.clone(),
            is_mine: !client_id.is_empty() && station.owner_id == client_id,
            failed: self.auto_queue_failed(),
            styles: styles
                .map(|(index, style)| StyleDto {
                    title: thai_title(&style.title),
                    selected: index == station.selected,
                    loading: station.picking == Some(index),
                })
                .collect(),
        })
    }

    /// Have the auto queue follow a song, and turn it on. The song is queued for
    /// the person first, unless it plays or waits already.
    pub async fn start_radio(
        self: &Arc<Self>,
        client_id: &str,
        raw_name: &str,
        song: SearchResult,
        how: (PlayMode, i32),
    ) -> Result<(), String> {
        let limit = Some(self.queue_limit()).filter(|limit| *limit > 0);
        self.start_radio_with_limit((client_id, raw_name), song, how, limit)
            .await
    }

    /// The host machine is not bound by the limit of songs per person.
    pub async fn start_radio_desktop(
        self: &Arc<Self>,
        song: SearchResult,
        how: (PlayMode, i32),
    ) -> Result<(), String> {
        let owner = (DESKTOP_CLIENT_ID, DESKTOP_OWNER_NAME);
        self.start_radio_with_limit(owner, song, how, None).await
    }

    async fn start_radio_with_limit(
        self: &Arc<Self>,
        (client_id, raw_name): (&str, &str),
        seed: SearchResult,
        (mode, key): (PlayMode, i32),
        limit: Option<usize>,
    ) -> Result<(), String> {
        let (owner_id, owner_name) = check_owner(client_id, raw_name)?;
        if mode != PlayMode::Midi && !youtube::is_valid_video_id(&seed.video_id) {
            return Err("รหัสวิดีโอ YouTube ไม่ถูกต้อง".to_string());
        }
        let id = self.radio.asks.fetch_add(1, Ordering::Relaxed) + 1;
        let song_id = self.song_id(mode, &seed).await?;
        let song_id = song_id.ok_or_else(|| NO_SONGS.to_string())?;
        let start = self.ytm.radio(&song_id, None).await?;
        if start.songs.iter().all(|s| s.video_id == song_id) {
            return Err(NO_SONGS.to_string());
        }
        if self.radio.asks.load(Ordering::Relaxed) != id {
            return Err("คิวอัตโนมัติถูกเปลี่ยนพร้อมกันพอดี ระบบใช้ครั้งล่าสุด".to_string());
        }
        if !is_queued(&self.inner.lock().unwrap(), &seed) {
            let how = (mode, key);
            self.enqueue_with_limit(client_id, raw_name, seed.clone(), how, limit)?;
        }
        let styles = start.styles.clone();
        self.set_station(Station {
            id,
            seed,
            song_id,
            owner_id,
            owner_name,
            selected: styles.iter().position(|s| s.selected).unwrap_or(0),
            styles,
            picking: None,
            start,
            rev: self.next_rev(),
        });
        Ok(())
    }

    fn next_rev(&self) -> u64 {
        self.radio.revs.fetch_add(1, Ordering::Relaxed) + 1
    }

    fn set_station(&self, station: Station) {
        *self.radio.station.lock().unwrap() = Some(station);
        self.switch_auto_queue(true);
    }

    /// Also drops one that is still being looked up.
    pub(super) fn forget_station(&self) {
        self.radio.asks.fetch_add(1, Ordering::Relaxed);
        *self.radio.station.lock().unwrap() = None;
    }

    /// Change radio `id`, if it is still on and `client_id` may: the one who made
    /// it, or the host (`admin`).
    fn with_station<R>(
        &self,
        client_id: &str,
        id: u64,
        admin: bool,
        change: impl FnOnce(&mut Option<Station>) -> R,
    ) -> Result<R, String> {
        let mut slot = self.radio.station.lock().unwrap();
        let station = slot.as_ref().filter(|s| s.id == id);
        let station = station.ok_or_else(|| GONE.to_string())?;
        if !admin && (client_id.is_empty() || station.owner_id != client_id) {
            return Err("ปรับหรือยกเลิกได้เฉพาะคนที่เลือกเพลงนี้และเครื่องหลัก".to_string());
        }
        Ok(change(&mut slot))
    }

    /// Let the auto queue follow the songs in the queue again. It stays on, but
    /// the songs it added and that did not play yet are replaced.
    pub fn stop_radio(&self, client_id: &str, id: u64, admin: bool) -> Result<(), String> {
        self.with_station(client_id, id, admin, |slot| *slot = None)?;
        self.wake_auto_queue();
        Ok(())
    }

    /// Put the songs of another style in the place of those still to come. They
    /// stay when it has none.
    pub async fn pick_radio_style(
        self: &Arc<Self>,
        client_id: &str,
        id: u64,
        index: usize,
        admin: bool,
    ) -> Result<(), String> {
        let picked = self.with_station(client_id, id, admin, |slot| {
            let station = slot.as_mut()?;
            let mix = station.styles.get(index)?.mix.clone();
            station.picking = Some(index);
            Some((station.song_id.clone(), mix))
        })?;
        let (song_id, mix) = picked.ok_or_else(|| "ไม่พบแนวเพลงนี้".to_string())?;
        let answer = self.ytm.radio(&song_id, Some(&mix)).await;
        let rev = self.next_rev();
        self.with_station(client_id, id, admin, |slot| {
            // Another style may have been picked meanwhile, which wins.
            let Some(station) = slot.as_mut().filter(|s| s.picking == Some(index)) else {
                return Ok(());
            };
            station.picking = None;
            let start = answer?;
            if start.songs.is_empty() {
                return Err("แนวนี้ยังไม่มีเพลงให้เล่น ลองแนวอื่นดูนะ".to_string());
            }
            station.selected = index;
            station.start = start;
            station.rev = rev;
            Ok(())
        })??;
        self.wake_auto_queue();
        Ok(())
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::model::SongStatus;
    use crate::state::queue::tests::song;

    pub(in crate::state) fn station(rev: u64, start: RadioPage) -> Station {
        let style = |title: &str, mix: &str| RadioStyle {
            title: title.to_string(),
            mix: mix.to_string(),
            selected: title == "All",
        };
        Station {
            id: 1,
            seed: SearchResult {
                video_id: "vid000001".to_string(),
                title: "Song 1".to_string(),
                artist: "Artist".to_string(),
                duration_secs: None,
                song: true,
            },
            song_id: "vid000001".to_string(),
            owner_id: "p".to_string(),
            owner_name: "P".to_string(),
            styles: vec![
                style("All", "RDAMVMvid000001"),
                style("1980s", "RDATdzvid000001"),
            ],
            selected: 0,
            picking: None,
            start,
            rev,
        }
    }

    fn shared() -> Arc<Shared> {
        let (engine, _host) = crate::audio::init_null_audio(None);
        let commands = tokio::sync::mpsc::unbounded_channel().0;
        Shared::new(Default::default(), engine, commands)
    }

    #[test]
    fn styles_are_named_in_thai() {
        for (title, thai) in [
            ("All", "ทั้งหมด"),
            ("1980s", "ยุค 80"),
            ("2000s", "ยุค 2000"),
            ("Twee pop", "Twee pop"),
            ("Blues", "Blues"),
        ] {
            assert_eq!(thai_title(title), thai);
        }
    }

    #[tokio::test]
    async fn only_its_maker_and_the_host_control_it() {
        let shared = shared();
        assert!(shared.radio("p").is_none());
        shared.set_station(station(1, RadioPage::default()));
        assert!(shared.auto_queue(), "a guest can turn it on like this");
        assert!(shared.radio("p").unwrap().is_mine);
        assert!(!shared.radio("q").unwrap().is_mine && !shared.radio("").unwrap().is_mine);
        assert!(shared.stop_radio("q", 1, false).is_err());
        assert!(shared.stop_radio("", 1, false).is_err());
        assert!(shared.pick_radio_style("q", 1, 1, false).await.is_err());
        assert_eq!(shared.stop_radio("p", 2, false).unwrap_err(), GONE);
        assert!(shared.pick_radio_style("p", 1, 9, false).await.is_err());
        shared.stop_radio("p", 1, false).unwrap();
        assert!(shared.radio("p").is_none());
        assert!(
            shared.auto_queue(),
            "it goes on with the songs in the queue"
        );
        shared.set_station(station(2, RadioPage::default()));
        shared.stop_radio("", 1, true).unwrap();
        assert!(shared.radio("p").is_none());
    }

    #[test]
    fn a_song_in_the_queue_is_not_added_again() {
        let seed = station(1, RadioPage::default()).seed;
        let mut inner = Inner::default();
        assert!(!is_queued(&inner, &seed));
        inner.pending = vec![song(1, "p", SongStatus::Failed("x".into()))];
        assert!(!is_queued(&inner, &seed));
        inner.current = Some(song(1, "p", SongStatus::Ready));
        assert!(is_queued(&inner, &seed));
        inner.current.as_mut().unwrap().video_id = "other".into();
        assert!(is_queued(&inner, &seed), "another video of it");
    }

    #[tokio::test]
    #[ignore = "hits live YouTube network"]
    async fn live_radio_starts_and_changes_style() {
        let shared = shared();
        // Only the queue is looked at: nothing is downloaded.
        let _all = shared.download_sem.acquire_many(2).await.unwrap();
        let seed = SearchResult {
            video_id: "lYBUbBu4W08".to_string(),
            title: "Never Gonna Give You Up".to_string(),
            artist: "Rick Astley".to_string(),
            duration_secs: Some(214.0),
            song: true,
        };
        let how = (PlayMode::Karaoke, 0);
        shared.start_radio("p", "P", seed, how).await.unwrap();
        let mut filler = super::super::auto_queue::Filler::default();
        let mut before: Vec<String> = Vec::new();
        for style in 0..3 {
            if style > 0 {
                let picked = shared.pick_radio_style("p", 1, style, false).await;
                picked.unwrap();
            }
            for _ in 0..4 {
                shared.auto_queue_round(&mut filler).await;
            }
            let inner = shared.inner.lock().unwrap();
            let radio = shared.radio("p").unwrap();
            println!("{:?}", radio.styles[style]);
            let songs: Vec<_> = inner.pending.iter().filter(|s| s.is_auto()).collect();
            for song in &songs {
                println!("  {} — {}", song.title, song.artist);
            }
            assert_eq!(songs.len(), super::super::AUTO_QUEUE_SIZE - 1);
            let ids: Vec<_> = songs.iter().map(|s| s.id.clone()).collect();
            assert!(ids.iter().all(|id| !before.contains(id)));
            before = ids;
        }
        shared.request_shutdown();
    }
}
