//! What the page knows, independent of the browser.

use std::collections::HashSet;

use crate::api::{SearchResult, State};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Info,
    Ok,
    Error,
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
    pub searching: bool,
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
            searching: false,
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
    /// How many more songs may be added; unknown before the first answer.
    pub fn pending_left(&self) -> Option<usize> {
        let me = &self.data.as_ref()?.me;
        Some(me.limit.saturating_sub(me.pending_count))
    }

    pub fn set_status(&mut self, message: impl Into<String>, tone: Tone) {
        self.search_status = Some((message.into(), tone));
    }
}
