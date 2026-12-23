//! What the page knows, independent of the browser.

use std::collections::HashSet;

use crate::api::{Collection, SearchPage, SearchResult, Spelling, State};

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
    /// Albums, artists or playlists found. Kept while the songs of one are listed.
    pub collections: Vec<Collection>,
    /// Token of the search's next page.
    pub more: Option<String>,
    pub loading_more: bool,
    /// Wait for a tap before trying the next page again.
    pub more_failed: bool,
    pub spelling: Option<Spelling>,
    /// Counts searches, to drop pages of an older one.
    pub search_id: u32,
    pub added: HashSet<String>,
    pub playlist: Option<PlaylistInfo>,
    /// A link that is both a song and a playlist, waiting for the user's choice.
    pub link_choice: Option<String>,
    pub searching: bool,
    /// What the text search behind the results listed (see `Model::listed`).
    pub searched: Option<String>,
    /// What a karaoke search lists: "songs", "albums", "artists" or "playlists".
    pub kind: String,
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
            collections: Vec::new(),
            more: None,
            loading_more: false,
            more_failed: false,
            spelling: None,
            search_id: 0,
            added: HashSet::new(),
            playlist: None,
            link_choice: None,
            searching: false,
            searched: None,
            kind: "songs".to_string(),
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

    /// What a search lists now.
    pub fn listed(&self) -> &str {
        if self.mode == "karaoke" {
            &self.kind
        } else {
            "videos"
        }
    }

    /// Forget the last search or list, and any page of it still on its way.
    pub fn clear_results(&mut self) {
        self.searched = None;
        self.playlist = None;
        self.results.clear();
        self.collections.clear();
        self.more = None;
        self.loading_more = false;
        self.more_failed = false;
        self.spelling = None;
        self.search_id += 1;
    }

    /// Add a further page, without what is listed already.
    pub fn add_page(&mut self, page: SearchPage) {
        self.more = page.more;
        for song in page.results {
            if self.results.iter().all(|r| r.video_id != song.video_id) {
                self.results.push(song);
            }
        }
        for found in page.collections {
            if self.collections.iter().all(|c| c.id != found.id) {
                self.collections.push(found);
            }
        }
    }

    pub fn set_status(&mut self, message: impl Into<String>, tone: Tone) {
        self.search_status = Some((message.into(), tone));
    }
}
