use inkvault_core::{QueryGeneration, quick_open::PathItem};
use inkvault_search_index::SearchHit;
use std::{sync::Arc, time::Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchMode {
    None,
    QuickOpen,
    Global,
}

#[derive(Clone, Debug)]
pub struct PendingSearchJump {
    pub relative_path: String,
    pub terms: Arc<[String]>,
}

pub struct SearchState {
    pub mode: SearchMode,
    /// Logical text-input focus. Global search may remain visible while the editor owns typing.
    pub input_focused: bool,
    pub query: String,
    pub quick_results: Vec<PathItem>,
    pub global_results: Vec<SearchHit>,
    pub selected: usize,
    pub generation: QueryGeneration,
    pub changed_at: Option<Instant>,
    pub last_dispatched_query: String,
    pub indexing: Option<(usize, usize)>,
    pub pending_jump: Option<PendingSearchJump>,
}

impl Default for SearchState {
    fn default() -> Self {
        Self {
            mode: SearchMode::None,
            input_focused: false,
            query: String::new(),
            quick_results: Vec::new(),
            global_results: Vec::new(),
            selected: 0,
            generation: QueryGeneration(0),
            changed_at: None,
            last_dispatched_query: String::new(),
            indexing: None,
            pending_jump: None,
        }
    }
}
