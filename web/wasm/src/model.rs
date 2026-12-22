//! What the page knows, independent of the browser.

use std::collections::HashSet;

use crate::api::{SearchResult, State};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Info,
    Ok,
    Error,
}

/// Set while `results` are the songs of a playlist.
pub struct PlaylistInfo {
    pub title: String,
    pub truncated: bool,
}

pub struct Model {
    pub name: String,
    pub data: Option<State>,
    pub offline: bool,
    pub query: String,
    /// The query that produced `results`.
    pub last_query: String,
    pub results: Vec<SearchResult>,
    pub added: HashSet<String>,
    pub playlist: Option<PlaylistInfo>,
    /// A link that is both a song and a playlist, waiting for the user's choice.
    pub link_choice: Option<String>,
    pub searching: bool,
    /// Whether the text search behind `results` asked for songs.
    pub searched_songs: Option<bool>,
    pub adding: bool,
    pub removing: HashSet<String>,
    pub install_busy: bool,
    pub mode: String,
    pub key: i32,
    pub search_status: Option<(String, Tone)>,
    /// Message, is it an error, and a number that tells toasts apart.
    pub toast: Option<(String, bool, u32)>,
    pub toast_seq: u32,
    /// `Some` while the name dialog is open; holds its error.
    pub name_dialog: Option<String>,
}

impl Default for Model {
    fn default() -> Self {
        Self {
            name: String::new(),
            data: None,
            offline: false,
            query: String::new(),
            last_query: String::new(),
            results: Vec::new(),
            added: HashSet::new(),
            playlist: None,
            link_choice: None,
            searching: false,
            searched_songs: None,
            adding: false,
            removing: HashSet::new(),
            install_busy: false,
            mode: "karaoke".to_string(),
            key: 0,
            search_status: None,
            toast: None,
            toast_seq: 0,
            name_dialog: None,
        }
    }
}

impl Model {
    /// How many more songs may be added; `None` before the first answer and
    /// when there is no limit.
    pub fn pending_left(&self) -> Option<usize> {
        let me = &self.data.as_ref().filter(|d| d.me.limit > 0)?.me;
        Some(me.limit.saturating_sub(me.pending_count))
    }

    pub fn set_status(&mut self, message: impl Into<String>, tone: Tone) {
        self.search_status = Some((message.into(), tone));
    }
}
