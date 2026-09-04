use inkvault_core::{DocumentId, QueryGeneration, Revision, SourceOffset, quick_open::PathItem};
use inkvault_search_index::SearchHit;
use std::{ops::Range, sync::Arc, time::Instant};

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
    pub highlight_generation: u64,
    pub highlight_last_request: Option<(DocumentId, Revision, String)>,
    pub highlight_document: Option<DocumentId>,
    pub highlight_revision: Option<Revision>,
    pub highlight_query: String,
    pub highlight_ranges: Arc<[Range<SourceOffset>]>,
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
            highlight_generation: 0,
            highlight_last_request: None,
            highlight_document: None,
            highlight_revision: None,
            highlight_query: String::new(),
            highlight_ranges: Arc::from([]),
        }
    }
}
