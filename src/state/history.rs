//! Songs that were sung, kept between runs. Only the details needed to queue a
//! song again are saved, never its audio.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::model::{PlayMode, SearchResult, Song};

const MAX_ENTRIES: usize = 500;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HistoryEntry {
    /// Id of the queued song, to update its key when it finishes.
    pub id: String,
    pub video_id: String,
    pub title: String,
    pub artist: String,
    pub duration_secs: Option<f64>,
    pub owner_name: String,
    pub mode: PlayMode,
    pub key: i32,
    /// Unix seconds.
    pub played_at: u64,
}

impl HistoryEntry {
    pub fn meta(&self) -> SearchResult {
        SearchResult {
            video_id: self.video_id.clone(),
            title: self.title.clone(),
            artist: self.artist.clone(),
            duration_secs: self.duration_secs,
            song: false,
        }
    }
}

pub struct History {
    path: PathBuf,
    /// Oldest first.
    entries: Vec<HistoryEntry>,
}

impl History {
    pub fn load(path: PathBuf) -> Self {
        let entries = match std::fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_else(|e| {
                // Keep the unreadable file instead of overwriting it.
                eprintln!("[history] อ่านประวัติไม่ได้: {e}");
                let _ = std::fs::rename(&path, path.with_extension("json.bak"));
                Vec::new()
            }),
            Err(_) => Vec::new(),
        };
        Self { path, entries }
    }

    /// Newest first.
    pub fn newest(&self, limit: usize) -> Vec<HistoryEntry> {
        self.entries.iter().rev().take(limit).cloned().collect()
    }

    pub fn add(&mut self, song: &Song) {
        let played_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        self.entries.push(HistoryEntry {
            id: song.id.clone(),
            video_id: song.video_id.clone(),
            title: song.title.clone(),
            artist: song.artist.clone(),
            duration_secs: song.duration_secs,
            owner_name: song.owner_name.clone(),
            mode: song.mode,
            key: song.key,
            played_at,
        });
        let extra = self.entries.len().saturating_sub(MAX_ENTRIES);
        self.entries.drain(..extra);
        self.save();
    }

    /// Remember the key the song ended up being sung in.
    pub fn set_key(&mut self, id: &str, key: i32) {
        if let Some(entry) = self.entries.iter_mut().rev().find(|e| e.id == id)
            && entry.key != key
        {
            entry.key = key;
            self.save();
        }
    }

    /// Forget everything.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.save();
    }

    fn save(&self) {
        let write = || -> std::io::Result<()> {
            if let Some(dir) = self.path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            // Replace in one step, so a crash cannot leave half a file.
            let tmp = self.path.with_extension("json.tmp");
            std::fs::write(&tmp, serde_json::to_string(&self.entries)?)?;
            std::fs::rename(tmp, &self.path)
        };
        if let Err(e) = write() {
            eprintln!("[history] บันทึกประวัติไม่สำเร็จ: {e}");
        }
    }
}
