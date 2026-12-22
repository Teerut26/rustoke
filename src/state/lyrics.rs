//! Lyrics (LRCLIB) for songs already in the queue: reload + manual selection.

use std::sync::Arc;

use super::Shared;
use crate::lyrics;
use crate::model::Lyrics;

const SONG_GONE: &str = "ไม่พบเพลงนี้ในคิวแล้ว";

impl Shared {
    /// Title/artist/duration for an existing pending or currently playing song.
    pub fn song_lyrics_source(&self, song_id: &str) -> Option<(String, String, Option<f64>)> {
        let inner = self.inner.lock().unwrap();
        let song = inner
            .pending
            .iter()
            .chain(&inner.current)
            .find(|s| s.id == song_id)?;
        Some((song.title.clone(), song.artist.clone(), song.duration_secs))
    }

    /// Replace the lyrics shown for a pending or currently playing song.
    pub fn set_song_lyrics(&self, song_id: &str, lyrics: Lyrics) -> Result<(), String> {
        let mut guard = self.inner.lock().unwrap();
        let inner = &mut *guard;
        let song = inner
            .pending
            .iter_mut()
            .chain(&mut inner.current)
            .find(|s| s.id == song_id)
            .ok_or_else(|| SONG_GONE.to_string())?;
        song.lyrics = Arc::new(lyrics);
        song.lyrics_offset_ms = 0;
        Ok(())
    }

    /// Re-run automatic LRCLIB lookup and apply the best match.
    pub async fn reload_song_lyrics(&self, song_id: &str) -> Result<(), String> {
        let (title, artist, duration) = self
            .song_lyrics_source(song_id)
            .ok_or_else(|| SONG_GONE.to_string())?;
        let lyrics = lyrics::fetch_lyrics(&self.http, &title, &artist, duration).await;
        if lyrics.is_empty() {
            return Err("ไม่พบเนื้อเพลงจาก LRCLIB".to_string());
        }
        self.set_song_lyrics(song_id, lyrics)
    }
}
