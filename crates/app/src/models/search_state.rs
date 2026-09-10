use crate::spotlight::{
    commands::SpotlightCommandMatch,
    model::{SpotlightItem, SpotlightItemKey, SpotlightScope},
};
use inkvault_core::{DocumentId, QueryGeneration, Revision, SourceOffset, quick_open::PathItem};
use inkvault_search_index::{QueryInterpretation, SearchHit, SearchScope};
use std::{ops::Range, sync::Arc, time::Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchMode {
    None,
    Spotlight,
    Global,
}

#[derive(Clone, Debug)]
pub struct PendingSearchJump {
    pub relative_path: String,
    pub terms: Arc<[String]>,
    /// Fast-path exact indexed-body occurrence captured with a content result. Revalidated
    /// against the current document before use because the index may lag an edit.
    pub range_hint: Option<Range<usize>>,
}

#[derive(Clone, Debug)]
struct SearchInputSnapshot {
    query: String,
    selection_utf16: Range<usize>,
    selection_reversed: bool,
}

const SEARCH_INPUT_HISTORY_LIMIT: usize = 100;

pub struct SearchState {
    pub mode: SearchMode,
    /// Logical text-input focus. Global search may remain visible while the editor owns typing.
    pub input_focused: bool,
    pub query: String,
    /// Platform text-input selection for the active one-line search field, in UTF-16 code units.
    pub input_selection_utf16: Range<usize>,
    /// Whether the active caret is at the start of `input_selection_utf16`.
    pub input_selection_reversed: bool,
    /// Active IME marked range for the active search field, in UTF-16 code units.
    pub input_marked_range_utf16: Option<Range<usize>>,
    /// Bounded one-line edit history shared by Spotlight and persistent global search.
    input_undo: Vec<SearchInputSnapshot>,
    input_redo: Vec<SearchInputSnapshot>,
    pub spotlight_commands: Vec<SpotlightCommandMatch>,
    pub spotlight_paths: Vec<PathItem>,
    pub spotlight_content: Vec<SearchHit>,
    pub spotlight_recent_files: Vec<PathItem>,
    pub spotlight_recent_queries: Vec<String>,
    pub spotlight_scope: Option<SpotlightScope>,
    /// Immediate navigation-first tranche for the persistent search panel. FTS remains the
    /// content authority and arrives asynchronously; these rows are derived from the existing
    /// Nucleo quick-open catalog so every keystroke changes the visible list immediately.
    pub global_paths: Vec<PathItem>,
    pub global_results: Vec<SearchHit>,
    pub selected: usize,
    pub generation: QueryGeneration,
    pub changed_at: Option<Instant>,
    pub last_dispatched_query: String,
    pub last_dispatched_scope: Option<SearchScope>,
    pub last_dispatched_forced_raw: bool,
    pub forced_raw: bool,
    /// Enables keyboard-layout and typo intelligence. When false, both navigation and FTS use
    /// the literal query exactly as typed. This preference is session-local by design.
    pub loose_search: bool,
    pub interpretation: Option<QueryInterpretation>,
    pub spotlight_navigation_layout: Option<String>,
    pub indexing: Option<(usize, usize)>,
    pub pending_jump: Option<PendingSearchJump>,
    pub highlight_generation: u64,
    pub highlight_last_request: Option<(DocumentId, Revision, String)>,
    pub highlight_document: Option<DocumentId>,
    pub highlight_revision: Option<Revision>,
    pub highlight_query: String,
    pub highlight_ranges: Arc<[Range<SourceOffset>]>,
}

impl SearchState {
    #[must_use]
    pub fn spotlight_len(&self) -> usize {
        if self.spotlight_scope.as_ref().is_some_and(|scope| {
            scope.kind == crate::spotlight::model::SpotlightScopeKind::CurrentFile
        }) {
            return 0;
        }
        if self.spotlight_scope.is_some() {
            return self.spotlight_content.len();
        }
        if self.query.trim().is_empty() {
            return self
                .spotlight_commands
                .len()
                .saturating_add(self.spotlight_recent_files.len())
                .saturating_add(self.spotlight_recent_queries.len());
        }
        self.spotlight_commands
            .len()
            .saturating_add(self.spotlight_paths.len())
            .saturating_add(self.spotlight_content.len())
    }

    #[must_use]
    pub fn spotlight_item_at(&self, index: usize) -> Option<SpotlightItem> {
        if self.spotlight_scope.as_ref().is_some_and(|scope| {
            scope.kind == crate::spotlight::model::SpotlightScopeKind::CurrentFile
        }) {
            return None;
        }
        if self.spotlight_scope.is_some() {
            return self
                .spotlight_content
                .get(index)
                .cloned()
                .map(SpotlightItem::Content);
        }
        if self.query.trim().is_empty() {
            if let Some(command) = self.spotlight_commands.get(index) {
                return Some(SpotlightItem::Command(command.clone()));
            }
            let index = index.saturating_sub(self.spotlight_commands.len());
            if let Some(item) = self.spotlight_recent_files.get(index) {
                return Some(SpotlightItem::Path(item.clone()));
            }
            return self
                .spotlight_recent_queries
                .get(index.saturating_sub(self.spotlight_recent_files.len()))
                .cloned()
                .map(SpotlightItem::RecentQuery);
        }

        if let Some(command) = self.spotlight_commands.get(index) {
            return Some(SpotlightItem::Command(command.clone()));
        }
        let index = index.saturating_sub(self.spotlight_commands.len());
        if let Some(item) = self.spotlight_paths.get(index) {
            return Some(SpotlightItem::Path(item.clone()));
        }
        self.spotlight_content
            .get(index.saturating_sub(self.spotlight_paths.len()))
            .cloned()
            .map(SpotlightItem::Content)
    }

    #[must_use]
    pub fn spotlight_key_at(&self, index: usize) -> Option<SpotlightItemKey> {
        self.spotlight_item_at(index).map(|item| item.key())
    }

    pub fn restore_spotlight_selection(&mut self, key: Option<SpotlightItemKey>) {
        let Some(key) = key else {
            self.selected = self.selected.min(self.spotlight_len().saturating_sub(1));
            return;
        };
        if let Some(index) = (0..self.spotlight_len())
            .find(|index| self.spotlight_key_at(*index).as_ref() == Some(&key))
        {
            self.selected = index;
        } else {
            self.selected = self.selected.min(self.spotlight_len().saturating_sub(1));
        }
    }

    pub fn reset_input_caret_to_end(&mut self) {
        let end = self.query.encode_utf16().count();
        self.input_selection_utf16 = end..end;
        self.input_selection_reversed = false;
        self.input_marked_range_utf16 = None;
    }

    pub fn clear_input_history(&mut self) {
        self.input_undo.clear();
        self.input_redo.clear();
    }

    pub fn checkpoint_input_edit(&mut self) {
        let snapshot = SearchInputSnapshot {
            query: self.query.clone(),
            selection_utf16: self.input_selection_utf16.clone(),
            selection_reversed: self.input_selection_reversed,
        };
        if self.input_undo.last().is_some_and(|previous| {
            previous.query == snapshot.query
                && previous.selection_utf16 == snapshot.selection_utf16
                && previous.selection_reversed == snapshot.selection_reversed
        }) {
            return;
        }
        self.input_undo.push(snapshot);
        if self.input_undo.len() > SEARCH_INPUT_HISTORY_LIMIT {
            self.input_undo.remove(0);
        }
        self.input_redo.clear();
    }

    pub fn undo_input_edit(&mut self) -> bool {
        let Some(previous) = self.input_undo.pop() else {
            return false;
        };
        self.input_redo.push(SearchInputSnapshot {
            query: self.query.clone(),
            selection_utf16: self.input_selection_utf16.clone(),
            selection_reversed: self.input_selection_reversed,
        });
        self.query = previous.query;
        self.input_selection_utf16 = previous.selection_utf16;
        self.input_selection_reversed = previous.selection_reversed;
        self.input_marked_range_utf16 = None;
        true
    }

    pub fn redo_input_edit(&mut self) -> bool {
        let Some(next) = self.input_redo.pop() else {
            return false;
        };
        self.input_undo.push(SearchInputSnapshot {
            query: self.query.clone(),
            selection_utf16: self.input_selection_utf16.clone(),
            selection_reversed: self.input_selection_reversed,
        });
        self.query = next.query;
        self.input_selection_utf16 = next.selection_utf16;
        self.input_selection_reversed = next.selection_reversed;
        self.input_marked_range_utf16 = None;
        true
    }

    pub fn clear_spotlight_async_results(&mut self) {
        self.spotlight_content.clear();
        self.last_dispatched_query.clear();
        self.last_dispatched_scope = None;
        self.last_dispatched_forced_raw = false;
        self.interpretation = None;
        self.spotlight_navigation_layout = None;
    }
}

impl Default for SearchState {
    fn default() -> Self {
        Self {
            mode: SearchMode::None,
            input_focused: false,
            query: String::new(),
            input_selection_utf16: 0..0,
            input_selection_reversed: false,
            input_marked_range_utf16: None,
            input_undo: Vec::new(),
            input_redo: Vec::new(),
            spotlight_commands: Vec::new(),
            spotlight_paths: Vec::new(),
            spotlight_content: Vec::new(),
            spotlight_recent_files: Vec::new(),
            spotlight_recent_queries: Vec::new(),
            spotlight_scope: None,
            global_paths: Vec::new(),
            global_results: Vec::new(),
            selected: 0,
            generation: QueryGeneration(0),
            changed_at: None,
            last_dispatched_query: String::new(),
            last_dispatched_scope: None,
            last_dispatched_forced_raw: false,
            forced_raw: false,
            loose_search: true,
            interpretation: None,
            spotlight_navigation_layout: None,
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

#[cfg(test)]
mod tests {
    use super::*;
    use inkvault_core::{FileId, VaultRelativePath, quick_open::PathItemKind};

    #[test]
    fn spotlight_input_caret_uses_utf16_units() {
        let mut state = SearchState {
            mode: SearchMode::Spotlight,
            query: "A😀я".into(),
            ..SearchState::default()
        };
        state.input_selection_utf16 = 0..0;
        state.input_marked_range_utf16 = Some(0..1);
        state.reset_input_caret_to_end();
        assert_eq!(state.input_selection_utf16, 4..4);
        assert!(!state.input_selection_reversed);
        assert!(state.input_marked_range_utf16.is_none());
    }

    #[test]
    fn search_input_history_restores_query_and_utf16_selection() {
        let mut state = SearchState {
            mode: SearchMode::Global,
            query: "A😀я".into(),
            ..SearchState::default()
        };
        state.input_selection_utf16 = 1..3;
        state.input_selection_reversed = true;
        state.checkpoint_input_edit();

        state.query = "changed".into();
        state.input_selection_utf16 = 7..7;
        state.input_selection_reversed = false;
        assert!(state.undo_input_edit());
        assert_eq!(state.query, "A😀я");
        assert_eq!(state.input_selection_utf16, 1..3);
        assert!(state.input_selection_reversed);

        assert!(state.redo_input_edit());
        assert_eq!(state.query, "changed");
        assert_eq!(state.input_selection_utf16, 7..7);
        assert!(!state.input_selection_reversed);
    }

    #[test]
    fn duplicate_search_input_checkpoints_do_not_consume_history() {
        let mut state = SearchState {
            query: "same".into(),
            ..SearchState::default()
        };
        state.reset_input_caret_to_end();
        state.checkpoint_input_edit();
        state.checkpoint_input_edit();
        state.query.push('!');
        assert!(state.undo_input_edit());
        assert_eq!(state.query, "same");
        assert!(!state.undo_input_edit());
    }

    #[test]
    fn current_file_spotlight_scope_is_highlight_only_and_has_no_selectable_rows() {
        let state = SearchState {
            mode: SearchMode::Spotlight,
            query: "needle".into(),
            spotlight_scope: Some(SpotlightScope::current_file(
                "note.md".into(),
                "note.md".into(),
            )),
            spotlight_content: vec![SearchHit {
                generation: QueryGeneration(1),
                index_file_id: 1,
                relative_path: "other.md".into(),
                title: None,
                snippet: "needle".into(),
                terms: Arc::from(vec!["needle".to_owned()]),
                match_range: None,
                match_index: None,
                match_count: None,
                score: 0.0,
                rank: Default::default(),
            }],
            ..SearchState::default()
        };
        assert_eq!(state.spotlight_len(), 0);
        assert!(state.spotlight_item_at(0).is_none());
    }

    #[test]
    fn late_content_publish_can_restore_selection_by_stable_path_key() {
        let mut state = SearchState {
            mode: SearchMode::Spotlight,
            query: "note".into(),
            spotlight_paths: vec![PathItem {
                file_id: FileId(1),
                kind: PathItemKind::Markdown,
                relative_path: VaultRelativePath("notes/a.md".into()),
                file_name: "a.md".into(),
                title: None,
            }],
            ..SearchState::default()
        };
        state.selected = 0;
        let key = state.spotlight_key_at(state.selected);
        state.spotlight_content.push(SearchHit {
            generation: QueryGeneration(1),
            index_file_id: 1,
            relative_path: "other.md".into(),
            title: None,
            snippet: "note".into(),
            terms: Arc::from(vec!["note".to_owned()]),
            match_range: None,
            match_index: None,
            match_count: None,
            score: 0.0,
            rank: Default::default(),
        });
        state.restore_spotlight_selection(key);
        assert_eq!(state.selected, 0);
        assert!(matches!(
            state.spotlight_item_at(0),
            Some(SpotlightItem::Path(_))
        ));
    }
}
