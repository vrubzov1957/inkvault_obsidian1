use crate::spotlight::{
    commands::SpotlightCommandMatch,
    model::{SpotlightItem, SpotlightItemKey, SpotlightScope},
};
use inkvault_core::{DocumentId, QueryGeneration, Revision, SourceOffset, quick_open::PathItem};
use inkvault_search_index::{
    QueryInterpretation, SearchHit, SearchOptions, SearchScope, SearchStats,
};
use std::{
    ops::Range,
    sync::Arc,
    time::{Duration, Instant},
};

/// Duration of the Spotlight result-surface height transition. macOS Spotlight eases the result
/// background over a short interval; 180 ms sits inside the same perceptual band and stays short
/// enough that a fast typist never waits for the surface to catch up.
pub const SPOTLIGHT_RESULTS_ANIMATION: Duration = Duration::from_millis(180);

/// Bounds of the animated Spotlight result surface, in CSS pixels.
pub const SPOTLIGHT_RESULTS_MIN_HEIGHT: f32 = 96.0;
pub const SPOTLIGHT_RESULTS_MAX_HEIGHT: f32 = 360.0;

/// Vertical padding contributed by the result surface's `p_2`, in CSS pixels.
pub const SPOTLIGHT_RESULTS_PADDING: f32 = 16.0;

/// Fraction of the window height at which the Spotlight query field is pinned. macOS Spotlight
/// keeps the field fixed slightly above the middle and grows the result surface downwards, so the
/// row the user is typing into never moves while results stream in.
pub const SPOTLIGHT_FIELD_ANCHOR: f32 = 0.3;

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

/// Height interpolation for the Spotlight result surface.
///
/// macOS Spotlight pins the query field and eases the result background whenever the number of
/// rows changes. GPUI's keyed `with_animation` cannot express that: it restarts only when the
/// element id changes and always eases away from the element's own initial state, so a height that
/// depends on freshly measured children either never re-animates or collapses towards zero first.
/// The view therefore owns the interpolator and asks for another frame while the tween is running.
///
/// **Frame demand is part of the contract.** [`Self::advance`] reports whether the surface still
/// needs another frame; the view must answer that by calling `Window::request_animation_frame`
/// from inside its render, which is what GPUI's own `AnimationElement` does. Calling `cx.notify()`
/// there instead silently does nothing: `Window::draw` sets a draw phase before rendering views,
/// and `WindowInvalidator::invalidate_view` refuses to mark the window dirty while a draw phase is
/// active. A `cx.notify()`-driven tween therefore advances only when some unrelated event happens
/// to redraw the window, which by then is past the 180 ms budget and reads as a delayed snap
/// instead of an animation.
#[derive(Clone, Debug)]
pub struct SpotlightResultsHeight {
    current: f32,
    target: f32,
    from: f32,
    started_at: Instant,
    running: bool,
}

impl Default for SpotlightResultsHeight {
    fn default() -> Self {
        Self {
            current: SPOTLIGHT_RESULTS_MIN_HEIGHT,
            target: SPOTLIGHT_RESULTS_MIN_HEIGHT,
            from: SPOTLIGHT_RESULTS_MIN_HEIGHT,
            started_at: Instant::now(),
            running: false,
        }
    }
}

impl SpotlightResultsHeight {
    /// Height currently applied to the result surface, in CSS pixels.
    #[must_use]
    pub fn current(&self) -> f32 {
        self.current
    }

    /// Collapse the tween back to its settled opening size.
    ///
    /// The result surface is rebuilt from scratch every time Spotlight opens, so a height that
    /// survived from the previous session would size the first frame after the stale row count:
    /// opening a one-row query after a twelve-row one would flash the surface at the twelve-row
    /// height before easing down. Resetting on open (and on close, so a torn-down surface cannot
    /// leak its size into the next one) keeps the opening frame at [`SPOTLIGHT_RESULTS_MIN_HEIGHT`].
    pub fn reset(&mut self) {
        self.reset_at(Instant::now());
    }

    /// Time-injected form of [`Self::reset`].
    fn reset_at(&mut self, now: Instant) {
        self.current = SPOTLIGHT_RESULTS_MIN_HEIGHT;
        self.from = SPOTLIGHT_RESULTS_MIN_HEIGHT;
        self.target = SPOTLIGHT_RESULTS_MIN_HEIGHT;
        self.started_at = now;
        self.running = false;
    }

    /// Retarget the tween at `target` (CSS pixels, already clamped) and advance it to now.
    ///
    /// Returns `true` while the surface still needs another frame. Retargeting always starts from
    /// the height currently on screen, so a burst of asynchronous results eases continuously
    /// instead of jumping back to the top of the curve for every update.
    pub fn advance(&mut self, target: f32) -> bool {
        self.advance_at(target, Instant::now())
    }

    /// Time-injected form of [`Self::advance`]. Kept separate so the easing can be exercised
    /// deterministically instead of racing the wall clock.
    fn advance_at(&mut self, target: f32, now: Instant) -> bool {
        if (target - self.target).abs() > 0.5 {
            self.from = self.current;
            self.target = target;
            self.started_at = now;
            self.running = true;
        }
        if !self.running {
            self.current = self.target;
            return false;
        }
        let progress = now.saturating_duration_since(self.started_at).as_secs_f32()
            / SPOTLIGHT_RESULTS_ANIMATION.as_secs_f32();
        if progress >= 1.0 {
            self.current = self.target;
            self.running = false;
            return false;
        }
        self.current = self.from + (self.target - self.from) * spotlight_ease_in_out(progress);
        true
    }
}

/// Quadratic ease-in-out. Mirrors `gpui::ease_in_out` so the surface stays on the framework's
/// curve without making the model layer depend on the UI crate.
fn spotlight_ease_in_out(delta: f32) -> f32 {
    if delta < 0.5 {
        2.0 * delta * delta
    } else {
        let x = -2.0 * delta + 2.0;
        1.0 - x * x / 2.0
    }
}

/// Resolve the target height of the Spotlight result surface, in CSS pixels.
///
/// `measured_content_height` is the intrinsic height of the emitted rows, captured during the
/// previous prepaint. Before the first measurement it is zero, so the row estimate keeps the
/// surface from opening at a visibly wrong size on the frame Spotlight appears.
#[must_use]
pub fn spotlight_results_surface_height(measured_content_height: f32, row_count: usize) -> f32 {
    let content = if measured_content_height > 0.5 {
        measured_content_height
    } else {
        row_count as f32 * 50.0
    };
    (content + SPOTLIGHT_RESULTS_PADDING)
        .clamp(SPOTLIGHT_RESULTS_MIN_HEIGHT, SPOTLIGHT_RESULTS_MAX_HEIGHT)
}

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
    pub last_dispatched_options: SearchOptions,
    pub forced_raw: bool,
    /// Treat the query as a Rust regular expression. Regex execution stays on the search worker.
    pub regex_search: bool,
    /// Verify occurrence ranges with exact case after FTS candidate narrowing.
    pub case_sensitive: bool,
    /// Require Unicode word boundaries around literal/regex matches.
    pub whole_word: bool,
    /// Enables keyboard-layout and typo intelligence. The persisted setting keeps its historical
    /// `loose_search` name for schema compatibility; the product surface calls this Smart Match.
    pub loose_search: bool,
    pub interpretation: Option<QueryInterpretation>,
    pub stats: SearchStats,
    pub spotlight_navigation_layout: Option<String>,
    pub indexing: Option<(usize, usize)>,
    pub pending_jump: Option<PendingSearchJump>,
    pub highlight_generation: u64,
    pub highlight_last_request: Option<(DocumentId, Revision, String, SearchOptions)>,
    pub highlight_document: Option<DocumentId>,
    pub highlight_revision: Option<Revision>,
    pub highlight_query: String,
    pub highlight_ranges: Arc<[Range<SourceOffset>]>,
    /// Animated height of the Spotlight result surface. See [`SpotlightResultsHeight`].
    pub spotlight_results_height: SpotlightResultsHeight,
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

    #[must_use]
    pub fn options(&self) -> SearchOptions {
        SearchOptions {
            regex: self.regex_search,
            case_sensitive: self.case_sensitive,
            whole_word: self.whole_word,
            smart_match: self.loose_search,
        }
    }

    pub fn clear_spotlight_async_results(&mut self) {
        self.spotlight_content.clear();
        self.last_dispatched_query.clear();
        self.last_dispatched_scope = None;
        self.last_dispatched_forced_raw = false;
        self.last_dispatched_options = SearchOptions::default();
        self.interpretation = None;
        self.stats = SearchStats::default();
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
            last_dispatched_options: SearchOptions::default(),
            forced_raw: false,
            regex_search: false,
            case_sensitive: false,
            whole_word: false,
            loose_search: true,
            interpretation: None,
            stats: SearchStats::default(),
            spotlight_navigation_layout: None,
            indexing: None,
            pending_jump: None,
            highlight_generation: 0,
            highlight_last_request: None,
            highlight_document: None,
            highlight_revision: None,
            highlight_query: String::new(),
            highlight_ranges: Arc::from([]),
            spotlight_results_height: SpotlightResultsHeight::default(),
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

    #[test]
    fn spotlight_surface_height_uses_measurement_and_falls_back_to_row_estimate() {
        // Before the first prepaint there is no measurement, so the row estimate sizes the surface
        // on the frame Spotlight opens.
        assert_eq!(spotlight_results_surface_height(0.0, 1), 96.0);
        assert_eq!(spotlight_results_surface_height(0.0, 3), 166.0);
        // A measurement wins, including its share of the surface padding.
        assert_eq!(spotlight_results_surface_height(120.0, 3), 136.0);
        // Both inputs stay inside the documented bounds.
        assert_eq!(
            spotlight_results_surface_height(0.0, 100),
            SPOTLIGHT_RESULTS_MAX_HEIGHT
        );
        assert_eq!(
            spotlight_results_surface_height(4.0, 0),
            SPOTLIGHT_RESULTS_MIN_HEIGHT
        );
    }

    #[test]
    fn spotlight_surface_height_eases_from_the_visible_height_and_settles() {
        let mut height = SpotlightResultsHeight::default();
        let start = Instant::now();
        assert_eq!(height.current(), SPOTLIGHT_RESULTS_MIN_HEIGHT);

        // Settled at its initial target: nothing to animate.
        assert!(!height.advance_at(SPOTLIGHT_RESULTS_MIN_HEIGHT, start));
        assert_eq!(height.current(), SPOTLIGHT_RESULTS_MIN_HEIGHT);

        // A new target starts a tween that reports that another frame is needed, and the first frame
        // still shows the height the surface already had instead of collapsing towards zero.
        assert!(height.advance_at(300.0, start));
        assert_eq!(height.current(), SPOTLIGHT_RESULTS_MIN_HEIGHT);

        // Halfway along the ease-in-out curve the surface sits strictly between the two heights.
        let halfway = start + SPOTLIGHT_RESULTS_ANIMATION / 2;
        assert!(height.advance_at(300.0, halfway));
        let mid = height.current();
        assert!(mid > SPOTLIGHT_RESULTS_MIN_HEIGHT && mid < 300.0);

        // Retargeting mid-flight resumes from the height currently on screen, never from a jump.
        let retarget = halfway + SPOTLIGHT_RESULTS_ANIMATION / 4;
        assert!(height.advance_at(200.0, retarget));
        let resumed = height.current();
        assert!(resumed >= mid.min(200.0) - 1.0);
        assert!(resumed <= mid.max(200.0) + 1.0);

        // The tween lands exactly on its target once the duration has elapsed, and stops asking for
        // more frames.
        let settled = retarget + SPOTLIGHT_RESULTS_ANIMATION;
        assert!(!height.advance_at(200.0, settled));
        assert!((height.current() - 200.0).abs() < 0.5);
        assert!(!height.advance_at(200.0, settled));
    }

    #[test]
    fn spotlight_easing_matches_the_framework_curve() {
        assert_eq!(spotlight_ease_in_out(0.0), 0.0);
        assert_eq!(spotlight_ease_in_out(1.0), 1.0);
        assert!((spotlight_ease_in_out(0.5) - 0.5).abs() < f32::EPSILON);
        assert!(spotlight_ease_in_out(0.25) < 0.25);
        assert!(spotlight_ease_in_out(0.75) > 0.75);
    }

    #[test]
    fn spotlight_surface_height_reset_returns_to_the_settled_opening_size() {
        let mut height = SpotlightResultsHeight::default();
        let start = Instant::now();

        // A finished tween leaves the surface at the previous session's size.
        assert!(height.advance_at(320.0, start));
        assert!(!height.advance_at(320.0, start + SPOTLIGHT_RESULTS_ANIMATION));
        assert!((height.current() - 320.0).abs() < 0.5);

        // Reopening Spotlight must not open at that size: the next frame has to be the minimum, and
        // the tween must be idle so a stale retarget cannot animate away from a leaked height.
        height.reset_at(start + SPOTLIGHT_RESULTS_ANIMATION * 2);
        assert_eq!(height.current(), SPOTLIGHT_RESULTS_MIN_HEIGHT);
        assert!(!height.advance_at(
            SPOTLIGHT_RESULTS_MIN_HEIGHT,
            start + SPOTLIGHT_RESULTS_ANIMATION * 3
        ));
        assert_eq!(height.current(), SPOTLIGHT_RESULTS_MIN_HEIGHT);

        // And a fresh target still eases from the minimum rather than from the leaked size.
        let reopened = start + SPOTLIGHT_RESULTS_ANIMATION * 4;
        assert!(height.advance_at(300.0, reopened));
        assert_eq!(height.current(), SPOTLIGHT_RESULTS_MIN_HEIGHT);
        assert!(height.advance_at(300.0, reopened + SPOTLIGHT_RESULTS_ANIMATION / 2));
        assert!(height.current() > SPOTLIGHT_RESULTS_MIN_HEIGHT);
        assert!(height.current() < 300.0);
    }

    #[test]
    fn spotlight_surface_height_animates_across_many_frames_instead_of_snapping() {
        // A tween that snapped would need a single frame, or would jump straight to the target on
        // the second one. Drive it at 60 Hz and require a long, strictly monotonic ramp: that is
        // the property the view depends on when it keeps requesting animation frames.
        let mut height = SpotlightResultsHeight::default();
        let mut now = Instant::now();
        let frame = Duration::from_micros(16_667);

        assert!(height.advance_at(300.0, now));
        let mut heights = vec![height.current()];
        let mut frames = 1usize;
        loop {
            now += frame;
            let running = height.advance_at(300.0, now);
            heights.push(height.current());
            frames += 1;
            if !running {
                break;
            }
            assert!(frames < 120, "the tween never settled; heights={heights:?}");
        }

        // 180 ms at 60 Hz is about eleven frames; require a healthy fraction of that so a shortened
        // or instant transition fails here instead of shipping as a visible snap.
        assert!(
            frames >= 8,
            "the transition only spanned {frames} frames: {heights:?}"
        );
        assert!(
            (heights.last().copied().unwrap() - 300.0).abs() < 0.5,
            "the tween did not land on its target: {heights:?}"
        );
        // Every intermediate frame moved forward, and no single frame covered the whole distance.
        for window in heights.windows(2) {
            assert!(
                window[1] >= window[0] - f32::EPSILON,
                "the surface moved backwards: {heights:?}"
            );
            assert!(
                window[1] - window[0] < 300.0 - SPOTLIGHT_RESULTS_MIN_HEIGHT,
                "a single frame covered the whole transition: {heights:?}"
            );
        }
    }
}
