//! Translates the lyrics of the song playing and those waiting, while the host
//! has that turned on. Nothing is sent anywhere otherwise.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use super::Shared;
use super::pipeline::song_log;
use super::queue::{Inner, rr_order};
use crate::config;
use crate::installer::app_data_dir;
use crate::lyrics::{Language, Translation, sweep_translations, translate};
use crate::model::{Heard, Lyrics, Song};

/// How long to wait before looking for new lyrics again.
const POLL: Duration = Duration::from_millis(500);
/// Pause after a failure, doubled each time it fails again.
const RETRY: Duration = Duration::from_secs(15);
const MAX_RETRY: Duration = Duration::from_secs(300);

/// The host's choice. The language is remembered while it is off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TranslationSetting {
    pub on: bool,
    pub language: Language,
}

/// The next song to translate: the one playing first, then in queue order.
fn next_song(inner: &Inner, language: Language) -> Option<(String, Arc<Lyrics>)> {
    let waiting = rr_order(inner);
    let mut songs = inner.current.iter().chain(waiting);
    let song = songs.find(|song| {
        let done = song.translation.as_ref();
        !song.mode.is_video()
            && !song.lyrics.is_empty()
            // More lines are coming: ask for all of them at once.
            && song.lyrics_heard != Some(Heard::Writing)
            && done.is_none_or(|done| done.language != language)
    })?;
    Some((song.id.clone(), song.lyrics.clone()))
}

/// Keep a translation unless the lyrics were replaced in the meantime. Lines that only
/// moved still mean the same.
fn keep(song: &mut Song, lyrics: &Arc<Lyrics>, translation: Translation) {
    if Arc::ptr_eq(&song.lyrics, lyrics) || song.lyrics.same_words(lyrics) {
        song.translation = Some(Arc::new(translation));
    }
}

impl Shared {
    pub fn translation(&self) -> TranslationSetting {
        *self.translation.lock().unwrap()
    }

    /// Persist and apply the choice, also to the song playing.
    pub fn set_translation(&self, setting: TranslationSetting) -> Result<(), String> {
        config::save_translation(setting)?;
        *self.translation.lock().unwrap() = setting;
        *self.translation_error.lock().unwrap() = None;
        self.translation_changed.notify_one();
        Ok(())
    }

    pub fn translation_size(&self) -> u16 {
        *self.translation_size.lock().unwrap()
    }

    /// Apply another size. Kept only once `save_translation_size` is called.
    pub fn set_translation_size(&self, size: u16) {
        *self.translation_size.lock().unwrap() = size;
    }

    pub fn save_translation_size(&self) -> Result<(), String> {
        config::save_translation_size(self.translation_size())
    }

    /// Why the last translation failed, until one works again.
    pub fn translation_error(&self) -> Option<String> {
        self.translation_error.lock().unwrap().clone()
    }
}

fn cache_dir() -> PathBuf {
    app_data_dir().join("translations")
}

/// Runs until the program closes.
pub async fn translation_loop(shared: Arc<Shared>) {
    let _ = tokio::task::spawn_blocking(|| sweep_translations(&cache_dir())).await;
    let mut retry = RETRY;
    loop {
        // Changing the setting also drops a request under way.
        tokio::select! {
            () = shared.shutdown.cancelled() => return,
            () = shared.translation_changed.notified() => retry = RETRY,
            pause = step(&shared, retry) => {
                retry = if pause > POLL { (retry * 2).min(MAX_RETRY) } else { RETRY };
                tokio::select! {
                    () = shared.shutdown.cancelled() => return,
                    () = shared.translation_changed.notified() => retry = RETRY,
                    () = tokio::time::sleep(pause) => {}
                }
            }
        }
    }
}

/// Translate one song if there is one to do. Returns how long to wait after.
async fn step(shared: &Shared, retry: Duration) -> Duration {
    let setting = shared.translation();
    if !setting.on {
        return POLL;
    }
    let next = next_song(&shared.inner.lock().unwrap(), setting.language);
    let Some((song_id, lyrics)) = next else {
        return POLL;
    };
    match translate(&shared.http, &cache_dir(), &lyrics, setting.language).await {
        Ok(translation) => {
            song_log(
                &song_id,
                format!(
                    "✓ แปลเนื้อเพลงเป็นภาษา{} {} บรรทัด",
                    setting.language.label(),
                    translation.len()
                ),
            );
            shared.change_song(&song_id, |song| keep(song, &lyrics, translation));
            *shared.translation_error.lock().unwrap() = None;
            Duration::ZERO
        }
        Err(error) => {
            song_log(&song_id, format!("แปลเนื้อเพลงไม่สำเร็จ: {error}"));
            *shared.translation_error.lock().unwrap() = Some(error);
            retry
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::queue::tests::song;
    use super::*;
    use crate::model::{PlayMode, SongStatus};

    fn with_lyrics(seq: u64) -> Song {
        let mut song = song(seq, "a", SongStatus::Ready);
        song.lyrics = Arc::new(Lyrics {
            synced: Vec::new(),
            plain: Some("hello".into()),
        });
        song
    }

    #[test]
    fn the_song_playing_goes_first_and_each_is_done_once_per_language() {
        let mut inner = Inner {
            current: Some(with_lyrics(1)),
            pending: vec![song(2, "a", SongStatus::Ready), with_lyrics(3)],
            ..Inner::default()
        };
        let next = |inner: &Inner, language| next_song(inner, language).map(|(id, _)| id);
        assert_eq!(next(&inner, Language::Thai).as_deref(), Some("id-1"));
        let done = Some(Arc::new(Translation::of(Language::Thai, &[])));
        inner.current.as_mut().unwrap().translation = done.clone();
        // The second song has no lyrics yet.
        assert_eq!(next(&inner, Language::Thai).as_deref(), Some("id-3"));
        inner.pending[1].translation = done;
        assert_eq!(next(&inner, Language::Thai), None);
        assert_eq!(next(&inner, Language::Korean).as_deref(), Some("id-1"));
        inner.current.as_mut().unwrap().mode = PlayMode::Video;
        assert_eq!(next(&inner, Language::Korean).as_deref(), Some("id-3"));
    }

    #[test]
    fn a_translation_of_replaced_lyrics_is_dropped() {
        let mut song = with_lyrics(1);
        let sent = song.lyrics.clone();
        let translation = Translation::of(Language::Thai, &[("hello", "สวัสดี")]);
        song.lyrics = Arc::new(Lyrics::default());
        keep(&mut song, &sent, translation.clone());
        assert!(song.translation.is_none());
        song.lyrics = sent.clone();
        keep(&mut song, &sent, translation);
        assert!(song.translation.is_some());
    }
}
