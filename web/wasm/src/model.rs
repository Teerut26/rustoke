//! What the page knows, independent of the browser.

use std::collections::HashSet;

use serde_json::{Value, json};

use crate::api::{Collection, Recommend, SearchPage, SearchResult, Spelling, State};
use crate::text::{MIDI, MIDI_LINK, looks_like_url};

/// Recommended songs shown of each list at a time.
pub const RECOMMEND_SHOWN: usize = 5;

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
    /// Popular searches like the words typed.
    pub suggestions: Vec<String>,
    /// Changes with every key typed, to drop suggestions for older words.
    pub suggest_id: u32,
    /// Counts searches, to drop answers for an older one.
    pub search_id: u32,
    pub added: HashSet<String>,
    pub playlist: Option<PlaylistInfo>,
    /// A link that is both a song and a playlist, waiting for the user's choice.
    pub link_choice: Option<String>,
    pub recommend: Recommend,
    /// How many times other recommended songs were asked for.
    pub recommend_page: usize,
    pub recommend_loading: bool,
    pub searching: bool,
    /// What the text search behind the results listed (see `Model::listed`).
    pub searched: Option<String>,
    /// What a karaoke search lists: "songs", "albums", "artists" or "playlists".
    pub kind: String,
    pub adding: bool,
    /// A radio is being made.
    pub starting_radio: bool,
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
            suggestions: Vec::new(),
            suggest_id: 0,
            search_id: 0,
            added: HashSet::new(),
            playlist: None,
            link_choice: None,
            recommend: Recommend::default(),
            recommend_page: 0,
            recommend_loading: false,
            searching: false,
            searched: None,
            kind: "songs".to_string(),
            adding: false,
            starting_radio: false,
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
        match self.mode.as_str() {
            "karaoke" => &self.kind,
            MIDI => MIDI,
            _ => "videos",
        }
    }

    pub fn is_midi(&self) -> bool {
        self.mode == MIDI
    }

    pub fn midi_songs(&self) -> usize {
        self.data.as_ref().map_or(0, |d| d.server.midi_songs)
    }

    /// Take over the edited words. The answer is whether to suggest searches for them; the
    /// suggestions shown stay until the new ones arrive, so that the list does not flicker.
    pub fn set_query(&mut self, query: String) -> bool {
        self.query = query;
        self.link_choice = None;
        self.suggest_id += 1;
        let query = self.query.trim();
        let wanted = !self.is_midi() && !query.is_empty() && !looks_like_url(query);
        if !wanted {
            self.suggestions.clear();
        }
        wanted
    }

    /// Hide the suggestions, and forget any still on their way.
    pub fn close_suggestions(&mut self) {
        self.suggestions.clear();
        self.suggest_id += 1;
    }

    /// Select a mode. Between YouTube and the MIDI library nothing listed is valid any more, so
    /// it is dropped at once; the answer is then the query to search the new source for, if any.
    pub fn set_mode(&mut self, mode: String) -> Option<String> {
        let was_midi = self.is_midi();
        self.mode = mode;
        if self.is_midi() == was_midi {
            return None;
        }
        let had_search = self.searched.is_some();
        self.clear_results();
        self.added.clear();
        self.link_choice = None;
        self.search_status = None;
        let query = self.query.trim().to_string();
        if looks_like_url(&query) {
            if self.is_midi() {
                self.set_status(MIDI_LINK, Tone::Error);
            }
            return None;
        }
        // A blank query lists the whole library, but finds nothing on YouTube.
        (self.is_midi() || (had_search && !query.is_empty())).then_some(query)
    }

    /// What to ask the app for to have the song at `index` of the history again.
    pub fn history_song(&self, index: usize) -> Option<Value> {
        let song = self.data.as_ref()?.history.get(index)?;
        Some(json!({
            "video_id": song.video_id,
            "title": song.title,
            "artist": song.artist,
            "duration_secs": song.duration_secs,
            "mode": song.mode,
            "key": song.key,
            "exact": true,
        }))
    }

    /// Results, or the songs of a list, are on screen.
    pub fn lists_results(&self) -> bool {
        self.playlist.is_some() || !self.results.is_empty() || !self.collections.is_empty()
    }

    pub fn has_recommend(&self) -> bool {
        !self.recommend.similar.is_empty() || !self.recommend.hits.is_empty()
    }

    /// Nothing is searched, so the recommended songs fill the page.
    pub fn shows_recommend(&self) -> bool {
        let idle = !self.searching && self.link_choice.is_none() && !self.lists_results();
        idle && !self.is_midi() && self.has_recommend()
    }

    /// The part of a recommended list on screen. The end is followed by the start again.
    pub fn recommend_shown<'a>(&self, list: &'a [SearchResult]) -> Vec<&'a SearchResult> {
        let start = match list.len() {
            len if len > RECOMMEND_SHOWN => self.recommend_page * RECOMMEND_SHOWN % len,
            _ => 0,
        };
        let from_start = list.iter().cycle().skip(start);
        from_start.take(RECOMMEND_SHOWN.min(list.len())).collect()
    }

    /// The app has other recommended songs than the ones held.
    pub fn recommend_is_stale(&self) -> bool {
        let rev = self.data.as_ref().map_or(0, |d| d.recommend_rev);
        rev != 0 && rev != self.recommend.rev && !self.recommend_loading
    }

    pub fn set_recommend(&mut self, recommend: Recommend) {
        self.recommend = recommend;
        self.recommend_page = 0;
    }

    /// Drop the search, which brings the recommended songs back.
    pub fn close_search(&mut self) {
        self.clear_results();
        self.query.clear();
        self.link_choice = None;
        self.search_status = None;
    }

    /// Take over a new state from the app.
    pub fn set_state(&mut self, state: State) {
        if state.recommend_rev == 0 {
            self.set_recommend(Recommend::default());
        }
        self.data = Some(state);
        self.offline = false;
        if self.is_midi() && self.midi_songs() == 0 {
            // The host removed the library, and with it the button of this mode.
            self.set_mode("karaoke".to_string());
            self.set_status("ตอนนี้ไม่มีเพลง MIDI ให้เลือก กลับมาโหมดคาราโอเกะแล้ว", Tone::Info);
        }
    }

    /// Forget the last search or list, and any answer for it still on its way.
    pub fn clear_results(&mut self) {
        self.close_suggestions();
        self.searching = false;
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
