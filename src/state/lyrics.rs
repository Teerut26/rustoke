//! Lyrics for songs already in the queue: reload + manual selection.

use std::sync::Arc;
use std::time::Instant;

use super::Shared;
use super::pipeline::song_log;
use super::separation::lyrics_offset_ms;
use crate::lyrics;
use crate::model::{Lyrics, Song};

const SONG_GONE: &str = "ไม่พบเพลงนี้ในคิวแล้ว";

impl Shared {
    /// Look up a song's lyrics while it downloads or already plays. Words picked
    /// by hand in the meantime stay.
    pub(super) async fn load_lyrics(&self, song_id: &str, duration: Option<f64>) {
        let Some((title, artist, _)) = self.song_lyrics_source(song_id) else {
            return;
        };
        song_log(song_id, "โหลดเนื้อเพลงจากทุกแหล่ง…");
        let started = Instant::now();
        let (lyrics, source) = lyrics::fetch_lyrics(&self.http, &title, &artist, duration).await;
        song_log(
            song_id,
            format!(
                "✓ เนื้อเพลง source={} synced={} lines, words={}, plain={} ({:.1}s)",
                source.map_or("-", |provider| provider.name()),
                lyrics.synced.len(),
                lyrics.synced.iter().any(|line| !line.words.is_empty()),
                lyrics.plain.is_some(),
                started.elapsed().as_secs_f32()
            ),
        );
        let mut wanted = false;
        self.change_song(song_id, |song| {
            song.lyrics_loading = false;
            wanted = song.lyrics.is_empty();
        });
        if wanted && !lyrics.is_empty() {
            let _ = self.set_song_lyrics(song_id, lyrics);
        }
    }

    /// Change a pending or currently playing song. Returns whether it was found.
    pub(super) fn change_song(&self, song_id: &str, change: impl FnOnce(&mut Song)) -> bool {
        let mut guard = self.inner.lock().unwrap();
        let inner = &mut *guard;
        let mut songs = inner.pending.iter_mut().chain(&mut inner.current);
        songs.find(|s| s.id == song_id).map(change).is_some()
    }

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
        // Read the vocal before locking for the change.
        let stems = {
            let inner = self.inner.lock().unwrap();
            let mut songs = inner.pending.iter().chain(&inner.current);
            songs
                .find(|s| s.id == song_id)
                .and_then(|s| s.stems.clone())
        };
        let offset = stems.map_or(0, |stems| lyrics_offset_ms(&stems, &lyrics));
        let found = self.change_song(song_id, |song| {
            song.set_lyrics(Arc::new(lyrics), offset);
        });
        found.then_some(()).ok_or_else(|| SONG_GONE.to_string())
    }

    /// Re-run the automatic lookup and apply the best match.
    pub async fn reload_song_lyrics(&self, song_id: &str) -> Result<(), String> {
        let (title, artist, duration) = self
            .song_lyrics_source(song_id)
            .ok_or_else(|| SONG_GONE.to_string())?;
        let (lyrics, _) = lyrics::fetch_lyrics(&self.http, &title, &artist, duration).await;
        if lyrics.is_empty() {
            return Err("ไม่พบเนื้อเพลงจากทุกแหล่ง".to_string());
        }
        self.set_song_lyrics(song_id, lyrics)
    }
}
