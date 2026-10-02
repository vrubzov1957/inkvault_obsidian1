use inkvault_core::{DocumentId, Revision, SourceOffset};
use std::{ops::Range, sync::Arc, time::Instant};

/// A transient message the find bar shows on its own event line.
///
/// The bar has a place for this: the strip under its rows. A regex that does not compile, or a
/// stepper that ran into the end of the match set, is *about this search* — putting it in the
/// window-wide notice dropped a toast over the note being searched and covered the text the match
/// was in. The message borrows the counter's line for its lifetime and then the counter comes back
/// on its own, so nothing has to be dismissed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FindEvent {
    pub message: String,
    /// An error reads in the error colour; a notice about an edge reads as chrome.
    pub is_error: bool,
    pub expires_at: Instant,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FindOptions {
    pub case_sensitive: bool,
    pub whole_word: bool,
    pub regex: bool,
}

/// Which of the find bar's two fields owns a keystroke, a paste and the caret.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FindField {
    /// The text being searched for.
    #[default]
    Query,
    /// The replacement text. Only reachable while the replace row is shown.
    Replace,
}

impl FindField {
    /// The other field, for Tab.
    #[must_use]
    pub const fn toggled(self) -> Self {
        match self {
            Self::Query => Self::Replace,
            Self::Replace => Self::Query,
        }
    }
}

/// The largest `char` boundary at or below `offset`, so a caret can never split a code point.
#[must_use]
pub fn floor_char_boundary(text: &str, offset: usize) -> usize {
    if offset >= text.len() {
        return text.len();
    }
    text.char_indices()
        .map(|(index, _)| index)
        .take_while(|index| *index <= offset)
        .last()
        .unwrap_or(0)
}

/// The smallest `char` boundary strictly above `offset`, so a forward delete removes one code point.
#[must_use]
pub fn next_char_boundary(text: &str, offset: usize) -> usize {
    if offset >= text.len() {
        return text.len();
    }
    text.char_indices()
        .map(|(index, _)| index)
        .find(|index| *index > offset)
        .unwrap_or(text.len())
}

/// The smallest `char` boundary strictly below `offset`, so a backspace removes one code point.
#[must_use]
pub fn previous_char_boundary(text: &str, offset: usize) -> usize {
    if offset == 0 {
        return 0;
    }
    text.char_indices()
        .map(|(index, _)| index)
        .take_while(|index| *index < offset)
        .last()
        .unwrap_or(0)
}

/// How wide the find bar lays itself out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FindBarWidth {
    /// A fixed, content-independent width. The bar must not resize itself as matches come and go:
    /// its controls are hit targets, and a bar that widens when the query stops matching moves the
    /// button the pointer is heading for.
    #[default]
    Standard,
    /// The bar spans the editor between the left inset and the right inset the editor already
    /// reserves, so a long query and a long replacement are readable at once. Bounded below by
    /// `FIND_BAR_MIN_WIDTH` so a narrow window cannot collapse it onto its own controls.
    Full,
}

impl FindBarWidth {
    #[must_use]
    pub const fn toggled(self) -> Self {
        match self {
            Self::Standard => Self::Full,
            Self::Full => Self::Standard,
        }
    }
}

/// Which match the next find result should make active, expressed as a *source offset* rather than
/// as an index.
///
/// A replacement rewrites the document, so the match set that arrives afterwards is a different
/// list: the replaced match may be gone and every later match has moved by the length difference.
/// An index chosen before the edit would name a different match after it. An offset survives the
/// edit for the cases that matter -- text before the replaced match is untouched -- so the intent is
/// recorded as an offset and resolved once the new set exists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FindRevealAnchor {
    /// The first match at or after the offset. What `replace ↓` asks for, anchored on the caret the
    /// insertion left behind.
    FirstAtOrAfter(SourceOffset),
    /// The last match strictly before the offset. What `replace ↑` asks for, because the caret sits
    /// *after* the text that was just written and would otherwise resolve to the following match.
    LastBefore(SourceOffset),
}

#[derive(Clone, Debug)]
pub struct FindState {
    pub open: bool,
    pub input_focused: bool,
    pub query: String,
    pub options: FindOptions,
    pub active_index: usize,
    pub generation: u64,
    pub last_request: Option<(DocumentId, Revision, String, FindOptions)>,
    pub document: Option<DocumentId>,
    pub revision: Option<Revision>,
    pub result_query: String,
    pub result_options: FindOptions,
    pub ranges: Arc<[Range<SourceOffset>]>,
    pub error: Option<String>,
    /// Which field a keystroke or paste belongs to.
    pub field: FindField,
    /// Whether the replace row is expanded. The compact find bar stays the default; replace is
    /// opt-in because most finds are read-only.
    pub replace_visible: bool,
    pub replace_query: String,
    /// Caret byte offset in `query`. Always on a `char` boundary.
    pub query_caret: usize,
    /// Caret byte offset in `replace_query`. Always on a `char` boundary.
    pub replace_caret: usize,
    /// Fixed end of the `query` selection. Equal to `query_caret` when nothing is selected.
    ///
    /// The pair `(anchor, caret)` is the whole selection model: a caret alone cannot express
    /// `Cmd+A`, `Cmd+C`, `Cmd+X` or a double-click word selection, and the platform asks for the
    /// selected range on every input callback.
    pub query_anchor: usize,
    /// Fixed end of the `replace_query` selection.
    pub replace_anchor: usize,
    /// Set when the *query* (or an option) changed, so the next result must re-anchor the active
    /// match on the caret.
    ///
    /// Anchoring and revealing are separate questions and are asked separately, because a query edit
    /// answers *yes* to the first and *no* to the second. A result is also re-applied when the
    /// *document* changes under an open bar; that re-application refreshes the match set without
    /// re-anchoring and without scrolling, or a writer typing in the note while the bar is open was
    /// being yanked to the active hit on every keystroke.
    ///
    /// Anchoring without scrolling is what makes the bar non-intrusive: the matches light up as the
    /// query is typed, and the viewport moves only when a navigation control asks it to. A bar that
    /// scrolled on every keystroke moved the note out from under the caret that was editing it.
    pub anchor_on_result: bool,
    /// Set when the user asked to *see* a match -- the `Find` button, the up/down steppers, a
    /// replacement. Consumed once by `apply_find_result`, which scrolls to the active match.
    ///
    /// Independent of [`Self::anchor_on_result`] because both can be pending for the same result:
    /// typing a query and pressing `Find` before the worker answers must anchor *and* reveal.
    pub reveal_on_result: bool,
    /// How wide the bar is laid out.
    pub width: FindBarWidth,
    /// The last regex syntax error reported to the user, so an invalid pattern is announced once
    /// rather than on every keystroke that keeps it invalid.
    pub reported_error: Option<String>,
    /// Whether the active match has been shown since the query last changed.
    ///
    /// A query edit picks an active match but does not move the viewport, so the counter can name a
    /// match the writer has not seen. The first stepper press reveals *that* match rather than
    /// stepping past it, which keeps the counter and the stepper telling the same story.
    pub revealed: bool,
    /// Where the next result should put the active match, when the request was made before the
    /// result existed. Consumed once, by `apply_find_result`.
    pub pending_reveal: Option<FindRevealAnchor>,
    /// The message the bar's event strip is currently showing instead of the counter.
    ///
    /// Cleared by the frame pump once it expires; see [`FindEvent`].
    pub event: Option<FindEvent>,
    /// How far the strip has cross-faded from the counter to [`Self::event`].
    ///
    /// `0.0` is the counter alone and `1.0` the message alone; the two are painted as stacked layers
    /// with alphas that sum to one. Driven by the frame pump rather than derived in the render, so
    /// the fade is a function of elapsed time and not of how often the view happens to repaint.
    ///
    /// The event is kept until this has reached `0.0`, so an expiring message fades out instead of
    /// being cut.
    pub event_fade: f32,
}

impl Default for FindState {
    fn default() -> Self {
        Self {
            open: false,
            input_focused: false,
            query: String::new(),
            options: FindOptions::default(),
            active_index: 0,
            generation: 0,
            last_request: None,
            document: None,
            revision: None,
            result_query: String::new(),
            result_options: FindOptions::default(),
            ranges: Arc::from([]),
            error: None,
            field: FindField::Query,
            replace_visible: false,
            replace_query: String::new(),
            query_caret: 0,
            replace_caret: 0,
            query_anchor: 0,
            replace_anchor: 0,
            anchor_on_result: false,
            reveal_on_result: false,
            width: FindBarWidth::default(),
            reported_error: None,
            revealed: false,
            pending_reveal: None,
            event: None,
            event_fade: 0.0,
        }
    }
}

impl FindState {
    /// The text of the field that currently owns the keyboard.
    #[must_use]
    pub fn focused_text(&self) -> &str {
        match self.field {
            FindField::Query => &self.query,
            FindField::Replace => &self.replace_query,
        }
    }

    /// The caret byte offset in the focused field, clamped onto a `char` boundary.
    #[must_use]
    pub fn focused_caret(&self) -> usize {
        let (text, caret) = match self.field {
            FindField::Query => (self.query.as_str(), self.query_caret),
            FindField::Replace => (self.replace_query.as_str(), self.replace_caret),
        };
        floor_char_boundary(text, caret)
    }

    /// The fixed end of the focused field's selection, clamped onto a `char` boundary.
    #[must_use]
    pub fn focused_anchor(&self) -> usize {
        let (text, anchor) = match self.field {
            FindField::Query => (self.query.as_str(), self.query_anchor),
            FindField::Replace => (self.replace_query.as_str(), self.replace_anchor),
        };
        floor_char_boundary(text, anchor)
    }

    /// The focused field's selection as a normalized byte range.
    ///
    /// The caret is the moving end and the anchor the fixed one; the pair is normalized here so no
    /// caller has to know which end is which. Both ends are clamped onto `char` boundaries and to
    /// the field, so a selection can never split a code point.
    #[must_use]
    pub fn focused_selection(&self) -> Range<usize> {
        let anchor = self.focused_anchor();
        let caret = self.focused_caret();
        anchor.min(caret)..anchor.max(caret)
    }

    /// The focused field's selected text, or `None` when nothing is selected.
    #[must_use]
    pub fn focused_selection_text(&self) -> Option<String> {
        let range = self.focused_selection();
        (!range.is_empty()).then(|| self.focused_text()[range].to_owned())
    }

    /// Move the focused field's caret to `caret`, clamped onto a `char` boundary, collapsing any
    /// selection onto it.
    pub fn set_focused_caret(&mut self, caret: usize) {
        self.set_focused_selection(caret, caret);
    }

    /// Set the focused field's selection from an anchor (the fixed end) and a caret (the moving
    /// end). Both are clamped onto `char` boundaries.
    pub fn set_focused_selection(&mut self, anchor: usize, caret: usize) {
        match self.field {
            FindField::Query => {
                self.query_anchor = floor_char_boundary(&self.query, anchor);
                self.query_caret = floor_char_boundary(&self.query, caret);
            }
            FindField::Replace => {
                self.replace_anchor = floor_char_boundary(&self.replace_query, anchor);
                self.replace_caret = floor_char_boundary(&self.replace_query, caret);
            }
        }
    }

    /// Select the whole focused field, as `Cmd+A` does.
    pub fn select_all_focused(&mut self) {
        let end = self.focused_text().len();
        self.set_focused_selection(0, end);
    }

    /// Insert `text` at the focused field's caret, replacing any selection, and leave the caret
    /// after it.
    pub fn insert_into_focused(&mut self, text: &str) {
        let range = self.focused_selection();
        let caret = range.start;
        match self.field {
            FindField::Query => {
                self.query.replace_range(range, text);
                self.query_caret = caret + text.len();
                self.query_anchor = self.query_caret;
            }
            FindField::Replace => {
                self.replace_query.replace_range(range, text);
                self.replace_caret = caret + text.len();
                self.replace_anchor = self.replace_caret;
            }
        }
    }

    /// Replace `range` in the focused field with `text`, leaving the caret after the insertion and
    /// collapsing the selection onto it.
    ///
    /// `range` is clamped to the field and to `char` boundaries, so a platform call carrying a stale
    /// UTF-16 range cannot split a code point.
    pub fn replace_in_focused(&mut self, range: Range<usize>, text: &str) {
        let (field, start, end) = {
            let source = self.focused_text();
            let start = floor_char_boundary(source, range.start);
            let end = floor_char_boundary(source, range.end.max(start));
            (self.field, start, end)
        };
        match field {
            FindField::Query => {
                self.query.replace_range(start..end, text);
                self.query_caret = start + text.len();
                self.query_anchor = self.query_caret;
            }
            FindField::Replace => {
                self.replace_query.replace_range(start..end, text);
                self.replace_caret = start + text.len();
                self.replace_anchor = self.replace_caret;
            }
        }
    }

    /// Delete the focused field's selection, or one code point before its caret when the selection
    /// is empty.
    pub fn backspace_focused(&mut self) {
        let selection = self.focused_selection();
        if !selection.is_empty() {
            self.replace_in_focused(selection, "");
            return;
        }
        let caret = selection.start;
        if caret == 0 {
            return;
        }
        let start = previous_char_boundary(self.focused_text(), caret);
        self.replace_in_focused(start..caret, "");
    }

    /// Delete the focused field's selection, or one code point at its caret when the selection is
    /// empty.
    pub fn delete_focused(&mut self) {
        let selection = self.focused_selection();
        if !selection.is_empty() {
            self.replace_in_focused(selection, "");
            return;
        }
        let caret = selection.start;
        let end = next_char_boundary(self.focused_text(), caret);
        if end == caret {
            return;
        }
        self.replace_in_focused(caret..end, "");
    }

    /// Move the focused field's caret one code point, collapsing a selection onto the edge it is
    /// moving towards unless `extend` is set.
    pub fn move_caret_by(&mut self, forward: bool, extend: bool) {
        let selection = self.focused_selection();
        if !extend && !selection.is_empty() {
            let collapsed = if forward {
                selection.end
            } else {
                selection.start
            };
            self.set_focused_caret(collapsed);
            return;
        }
        let caret = selection.end.min(self.focused_text().len());
        let next = if forward {
            next_char_boundary(self.focused_text(), caret)
        } else {
            previous_char_boundary(self.focused_text(), caret)
        };
        if extend {
            let anchor = self.focused_anchor();
            self.set_focused_selection(anchor, next);
        } else {
            self.set_focused_caret(next);
        }
    }

    /// Move the focused field's caret to the start or the end of the field, extending the selection
    /// when `extend` is set.
    pub fn caret_to_edge(&mut self, end: bool, extend: bool) {
        let caret = if end { self.focused_text().len() } else { 0 };
        if extend {
            let anchor = self.focused_anchor();
            self.set_focused_selection(anchor, caret);
        } else {
            self.set_focused_caret(caret);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caret_helpers_never_split_a_code_point() {
        let text = "a😀b";
        // 😀 occupies bytes 1..5.
        assert_eq!(floor_char_boundary(text, 3), 1);
        assert_eq!(next_char_boundary(text, 1), 5);
        assert_eq!(previous_char_boundary(text, 5), 1);
        assert_eq!(floor_char_boundary(text, 99), text.len());
        assert_eq!(next_char_boundary(text, 99), text.len());
        assert_eq!(previous_char_boundary(text, 0), 0);
    }

    #[test]
    fn insertion_and_deletion_follow_the_focused_field() {
        let mut state = FindState {
            open: true,
            replace_visible: true,
            query: "vault".into(),
            query_caret: 5,
            // The caret is the moving end and the anchor the fixed one, so a caret placed at the end
            // of the text with no selection has to move both. Leaving the anchor at its default
            // would describe a selection of the whole field, and the insertion below would replace
            // it instead of appending.
            query_anchor: 5,
            ..FindState::default()
        };
        state.insert_into_focused("s");
        assert_eq!(state.query, "vaults");
        assert_eq!(state.query_caret, 6);

        state.field = FindField::Replace;
        state.insert_into_focused("хранилище");
        assert_eq!(state.replace_query, "хранилище");
        assert_eq!(state.replace_caret, "хранилище".len());
        assert_eq!(state.query, "vaults");

        state.backspace_focused();
        assert_eq!(state.replace_query, "хранилищ");
        assert_eq!(state.replace_caret, "хранилищ".len());
    }

    #[test]
    fn backspace_and_delete_stop_at_the_field_edges() {
        let mut state = FindState::default();
        state.backspace_focused();
        assert_eq!(state.query, "");
        state.delete_focused();
        assert_eq!(state.query, "");

        state.insert_into_focused("ab");
        state.set_focused_caret(0);
        state.delete_focused();
        assert_eq!(state.query, "b");
        assert_eq!(state.query_caret, 0);
    }

    #[test]
    fn replacing_a_stale_utf16_range_collapses_onto_char_boundaries() {
        let mut state = FindState {
            query: "a😀b".into(),
            query_caret: 0,
            ..FindState::default()
        };
        // A platform range that lands inside the emoji collapses onto its floor boundary rather
        // than panicking on a split code point.
        state.replace_in_focused(1..3, "X");
        assert_eq!(state.query, "aX😀b");
        assert_eq!(state.query_caret, 2);
        assert!(state.query.is_char_boundary(state.query_caret));
    }

    #[test]
    fn select_all_copies_and_replaces_the_whole_field() {
        let mut state = FindState {
            open: true,
            query: "needle".into(),
            query_caret: 3,
            query_anchor: 3,
            ..FindState::default()
        };
        state.select_all_focused();
        assert_eq!(state.focused_selection(), 0..6);
        assert_eq!(state.focused_selection_text().as_deref(), Some("needle"));

        // Typing over a selection replaces it rather than inserting beside it.
        state.insert_into_focused("thread");
        assert_eq!(state.query, "thread");
        assert_eq!(state.query_caret, 6);
        assert_eq!(state.focused_selection(), 6..6);
        assert!(state.focused_selection_text().is_none());
    }

    #[test]
    fn backspace_and_delete_remove_the_selection_before_a_single_code_point() {
        let mut state = FindState {
            open: true,
            query: "vault".into(),
            ..FindState::default()
        };
        state.set_focused_selection(1, 4);
        assert_eq!(state.focused_selection(), 1..4);
        state.backspace_focused();
        assert_eq!(state.query, "vt");
        assert_eq!(state.query_caret, 1);

        state.set_focused_selection(0, 1);
        state.delete_focused();
        assert_eq!(state.query, "t");
        assert_eq!(state.query_caret, 0);

        // An empty selection still deletes exactly one code point.
        state.delete_focused();
        assert_eq!(state.query, "");
    }

    #[test]
    fn arrow_motion_collapses_a_selection_and_shift_extends_it() {
        let mut state = FindState {
            open: true,
            query: "abcdef".into(),
            ..FindState::default()
        };
        state.set_focused_selection(1, 4);
        // A plain arrow collapses onto the edge it moves towards, without stepping past it.
        state.move_caret_by(false, false);
        assert_eq!(state.focused_selection(), 1..1);
        state.set_focused_selection(1, 4);
        state.move_caret_by(true, false);
        assert_eq!(state.focused_selection(), 4..4);

        // Shift keeps the anchor and moves only the caret.
        state.set_focused_caret(2);
        state.move_caret_by(true, true);
        state.move_caret_by(true, true);
        assert_eq!(state.focused_selection(), 2..4);
        state.caret_to_edge(true, true);
        assert_eq!(state.focused_selection(), 2..6);
        state.caret_to_edge(false, true);
        assert_eq!(state.focused_selection(), 0..2);
    }

    #[test]
    fn the_two_fields_keep_independent_selections() {
        let mut state = FindState {
            open: true,
            replace_visible: true,
            query: "find".into(),
            replace_query: "replace".into(),
            ..FindState::default()
        };
        state.select_all_focused();
        assert_eq!(state.focused_selection(), 0..4);
        state.field = FindField::Replace;
        state.set_focused_selection(0, 3);
        assert_eq!(state.focused_selection_text().as_deref(), Some("rep"));
        state.field = FindField::Query;
        assert_eq!(state.focused_selection(), 0..4);
    }

    #[test]
    fn anchoring_and_revealing_are_asked_for_separately() {
        let mut state = FindState::default();
        assert!(!state.anchor_on_result);
        assert!(!state.reveal_on_result);
        // A query edit anchors without revealing: the matches light up, the viewport stays put.
        state.anchor_on_result = true;
        assert!(state.anchor_on_result);
        assert!(!state.reveal_on_result);
        // A navigation control reveals; the two flags are independent, so both can be pending.
        state.reveal_on_result = true;
        assert!(state.anchor_on_result);
        assert!(state.reveal_on_result);
    }

    #[test]
    fn the_bar_starts_at_its_standard_width_and_toggles_between_two() {
        assert_eq!(FindState::default().width, FindBarWidth::Standard);
        assert_eq!(FindBarWidth::Standard.toggled(), FindBarWidth::Full);
        assert_eq!(FindBarWidth::Full.toggled(), FindBarWidth::Standard);
    }
}
