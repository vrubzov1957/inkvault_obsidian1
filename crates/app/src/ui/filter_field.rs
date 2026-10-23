//! The single-line filter field the shell's list filters are made of.
//!
//! Two surfaces filter a list by typing: the left sidebar's file filter and the right pane's heading
//! filter. They are the same control — the same caret, the same UTF-16 selection, the same word
//! segmentation, the same drag, the same IME marked range, the same cross on the right — so they are
//! the same code. This module holds what can be reasoned about (and tested) without a window: the
//! field's state and its text editing. The markup and the platform input wiring stay on
//! `WorkspaceWindow`, because they need `cx` and a text system.
//!
//! Nothing here knows what the field filters. A filter is a *view* of a list, so the field owns the
//! query and the caller owns the projection.
//!
//! Iteration 76 added a fourth target that is not a filter at all: the Read Aloud settings panel's
//! proxy address. The shell has exactly one single-line editor — the caret, the UTF-16 selection,
//! the drag, the clipboard and the IME all live here — and a second editor built for one settings
//! row would be a parallel mechanism for something that already works. What that target does *not*
//! have is a list: [`FilterField::matches`] and [`FilterField::match_range`] are never asked of it.

use crate::i18n::tr;
use std::ops::Range;

use crate::ui::window::text_utf16::{utf8_offset_for_utf16_in_str, word_range_utf16};

/// Which single-line field a pointer event, a key or a command is addressed to.
///
/// The fields share one implementation, so every dispatch point — pointer, caret motion, drag,
/// clipboard, select-all, platform input — has to say which one it means. A `bool` would compile and
/// would be unreadable at the call site.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterTarget {
    /// The left sidebar's name filter, above the file tree.
    Sidebar,
    /// The right pane's heading filter, in place of the pane's header strip.
    Outline,
    /// The right pane's vertical tab list, filtering the open tabs by name (iteration 87, item 9).
    ///
    /// A *filter*, not a search: it narrows the tabs already open, and a name that is not open cannot
    /// be found here — that is the file list's job, and it is the one thing this row must not grow
    /// into.
    VerticalTabs,
    /// The git source-control panel's changed-files filter, in the panel's own header row
    /// (iteration 73, item 9).
    GitChanges,
    /// The Git history popup's revision filter (iteration 91, item 1).
    ///
    /// A filter over the revisions already listed for the active note: it narrows by the commit's
    /// date and its subject, never by a path — the popup is about one note, and the note is already
    /// the question. It is the same control as the other four because the reader asked for exactly
    /// that: the caret, the selection, the IME, the drag and the clear cross must behave as they do
    /// in the file list, and a second single-line editor built for a popup would be a parallel
    /// mechanism for something that already works.
    GitHistory,
    /// The Read Aloud settings panel's proxy address (iteration 76).
    ///
    /// Not a filter. It is here because it is the same *control*, and it is the reason the enum is
    /// named for what it addresses rather than for what the other three do with the text.
    ReadAloudProxy,
}

impl FilterTarget {
    /// How many targets there are — the length of [`Self::ALL`] and of every per-field slot array
    /// in the window.
    ///
    /// A named constant rather than a literal `6` at the array declarations: the two arrays are
    /// sized from it, `ALL` is sized from it, and the test below asserts that `ALL` has exactly
    /// this many entries. Adding a variant is then a compile error in the one place that must
    /// grow, instead of an index that runs off the end of a five-slot array.
    pub const COUNT: usize = 6;

    /// Every target the workspace routes platform input through, in the order it tests them.
    ///
    /// The Settings window's font filter is deliberately absent. It is the same *control* — it holds
    /// a [`FilterField`] and edits it with the same methods — but it is a different window's field:
    /// the workspace never paints it, never routes a keystroke to it, and sizes its per-field slot
    /// arrays from this array. A variant here would give it an `index()` past the end of those
    /// arrays and a match arm in `filter_field()` for a field the workspace does not own, so the
    /// Settings window keeps its own ids and its own placeholder instead.
    pub const ALL: [Self; Self::COUNT] = [
        Self::Sidebar,
        Self::Outline,
        Self::VerticalTabs,
        Self::GitChanges,
        Self::GitHistory,
        Self::ReadAloudProxy,
    ];

    /// This target's slot in the window's per-field cells — the painted bounds and the drag anchor.
    ///
    /// The fields are painted in the same frame, so one shared cell would only ever describe the
    /// last one painted; the slot is what lets a press on any field resolve to the right text.
    #[must_use]
    pub fn index(self) -> usize {
        match self {
            Self::Sidebar => 0,
            Self::Outline => 1,
            Self::VerticalTabs => 2,
            Self::GitChanges => 3,
            Self::GitHistory => 4,
            Self::ReadAloudProxy => 5,
        }
    }

    /// Element id of the field's row.
    ///
    /// Static strings rather than a formatted id: GPUI keys element state by id, and an id built per
    /// frame from a format string is both an allocation and a chance for the fields to collide.
    /// Four accessors rather than one prefix plus a suffix, for the same reason — a `format!` at the
    /// call site is the thing that can collide.
    #[must_use]
    pub fn row_id(self) -> &'static str {
        match self {
            Self::Sidebar => "sidebar-filter",
            Self::Outline => "outline-filter",
            Self::VerticalTabs => "vertical-tabs-filter",
            Self::GitChanges => "git-changes-filter",
            Self::GitHistory => "git-history-filter",
            Self::ReadAloudProxy => "read-aloud-proxy",
        }
    }

    /// Element id of the bordered box the query is painted in.
    #[must_use]
    pub fn input_id(self) -> &'static str {
        match self {
            Self::Sidebar => "sidebar-filter-input",
            Self::Outline => "outline-filter-input",
            Self::VerticalTabs => "vertical-tabs-filter-input",
            Self::GitChanges => "git-changes-filter-input",
            Self::GitHistory => "git-history-filter-input",
            Self::ReadAloudProxy => "read-aloud-proxy-input",
        }
    }

    /// Element id of the text run, which ends where the clear control begins.
    #[must_use]
    pub fn text_id(self) -> &'static str {
        match self {
            Self::Sidebar => "sidebar-filter-text",
            Self::Outline => "outline-filter-text",
            Self::VerticalTabs => "vertical-tabs-filter-text",
            Self::GitChanges => "git-changes-filter-text",
            Self::GitHistory => "git-history-filter-text",
            Self::ReadAloudProxy => "read-aloud-proxy-text",
        }
    }

    /// Element id of the cross that clears the field.
    #[must_use]
    pub fn clear_id(self) -> &'static str {
        match self {
            Self::Sidebar => "sidebar-filter-clear",
            Self::Outline => "outline-filter-clear",
            Self::VerticalTabs => "vertical-tabs-filter-clear",
            Self::GitChanges => "git-changes-filter-clear",
            Self::GitHistory => "git-history-filter-clear",
            Self::ReadAloudProxy => "read-aloud-proxy-clear",
        }
    }

    /// The field's empty-state text.
    ///
    /// Every branch but the proxy example is a message: an empty filter field is the one piece of
    /// chrome the reader sees before any content exists, so it is also the first thing that betrays
    /// an untranslated screen.
    #[must_use]
    pub fn placeholder(self) -> &'static str {
        match self {
            Self::Sidebar => tr("Filter by name…"),
            Self::Outline => tr("Filter headings…"),
            Self::VerticalTabs => tr("Filter tabs…"),
            Self::GitChanges => tr("Filter changed files…"),
            Self::GitHistory => tr("Filter by date or message…"),
            // An example rather than an instruction: the accepted forms are four and the hint under
            // the row names the rest. An address is not language, so it is not a message id.
            Self::ReadAloudProxy => "socks5h://127.0.0.1:2080",
        }
    }

    /// What the clear control's hover tooltip says.
    ///
    /// The tooltip names *what is cleared*, not "clear": the two fields sit in different panels and a
    /// bare "Clear" would not say which list is about to come back.
    #[must_use]
    pub fn clear_tooltip(self) -> &'static str {
        match self {
            Self::Sidebar => tr("Clear the name filter"),
            Self::Outline => tr("Clear the heading filter"),
            Self::VerticalTabs => tr("Clear the tab filter"),
            Self::GitChanges => tr("Clear the changed-files filter"),
            Self::GitHistory => tr("Clear the history filter"),
            Self::ReadAloudProxy => tr("Clear the proxy address"),
        }
    }

    /// The field's text size in points, before the interface zoom.
    ///
    /// One number for both fields, and one place it is read from: the painter shapes the query at
    /// this size and the point-to-offset arithmetic walks the same string at the same size, so a
    /// second literal is a caret that lands in the wrong gap between two glyphs.
    #[must_use]
    pub fn text_size(self) -> f32 {
        FILTER_TEXT_SIZE
    }
}

/// The filter field's text size in points, before the interface zoom.
pub const FILTER_TEXT_SIZE: f32 = 11.0;

/// The height of the **row** one filter field is centred in, in points before the interface zoom.
///
/// One number for every surface, and that is the whole point of it (iteration 87, item 2). The field
/// box is `FILTER_INPUT_HEIGHT` tall and the row centres it, so the distance from the top of the
/// window to the box is `(row - input) / 2` — which means two rows of *different* heights put the two
/// fields at different heights even though both are drawn by the same code. The sidebar's row was 36
/// (the tab strip's height, which it must continue) and the right pane's was 34, so the heading
/// filter sat one pixel higher than the name filter. The reader saw it; the fix is to make the row
/// height a property of the *control*, so a third surface cannot invent a fourth answer.
pub const FILTER_ROW_HEIGHT: f32 = 36.0;

/// The height of the field's own bordered box, in points before the interface zoom.
pub const FILTER_INPUT_HEIGHT: f32 = 26.0;

/// One single-line filter field: its text, and where the caret and the selection are in it.
///
/// The text is addressed in UTF-16 code units because that is what the platform text-input protocol
/// hands over, while every edit is applied in bytes. `utf8_offset_for_utf16_in_str` is the one
/// conversion between the two and it is applied at the same boundary every time.
#[derive(Clone, Debug)]
pub struct FilterField {
    /// The typed text. One line by construction: `replace_text` folds pasted newlines to spaces.
    pub query: String,
    /// Whether this field currently owns the keyboard. Exactly one field in the shell is focused.
    pub focused: bool,
    /// The selection in UTF-16 code units, always normalized (start <= end).
    pub selection_utf16: Range<usize>,
    /// Which end of `selection_utf16` the caret is on.
    pub selection_reversed: bool,
    /// The IME's marked (composing) range, in UTF-16 code units, while a composition is in flight.
    pub marked_range_utf16: Option<Range<usize>>,
}

impl Default for FilterField {
    fn default() -> Self {
        Self {
            query: String::new(),
            focused: false,
            selection_utf16: 0..0,
            selection_reversed: false,
            marked_range_utf16: None,
        }
    }
}

impl FilterField {
    /// The query in the one form every filter compares against: trimmed and folded.
    ///
    /// Folding once, here, is what keeps two views of the same list from disagreeing about whether
    /// `Target.md` matches `target`: two call sites each doing their own `to_lowercase` is two
    /// chances to answer differently.
    #[must_use]
    pub fn folded(&self) -> String {
        self.query.trim().to_lowercase()
    }

    /// Whether this field owns the keyboard, i.e. whether the platform's text input belongs to it.
    #[must_use]
    pub fn accepts_platform_input(&self) -> bool {
        self.focused
    }

    /// The length of the query in UTF-16 code units — the coordinate space of every range here.
    #[must_use]
    pub fn len_utf16(&self) -> usize {
        self.query.encode_utf16().count()
    }

    /// Clamp a range the platform handed over to this field's text, or `None` if it is out of bounds.
    #[must_use]
    pub fn normalized_range(&self, range: &Range<usize>) -> Option<Range<usize>> {
        let total = self.len_utf16();
        if range.start > total || range.end > total {
            return None;
        }
        Some(range.start.min(range.end)..range.start.max(range.end))
    }

    /// The selection, clamped to the text, or a caret at the end when the stored range is stale.
    #[must_use]
    fn clamped_selection(&self) -> Range<usize> {
        self.normalized_range(&self.selection_utf16)
            .unwrap_or_else(|| {
                let end = self.len_utf16();
                end..end
            })
    }

    /// Where the caret is, in UTF-16 code units.
    #[must_use]
    pub fn caret_utf16(&self) -> usize {
        let range = self.clamped_selection();
        if self.selection_reversed {
            range.start
        } else {
            range.end
        }
    }

    /// The end of the selection the caret is *not* on — what a shift-extension anchors to.
    #[must_use]
    fn anchor_utf16(&self, range: &Range<usize>) -> usize {
        if self.selection_reversed {
            range.end
        } else {
            range.start
        }
    }

    /// Move the selection, collapsing the marked range.
    ///
    /// Both ends are clamped to the text, so a caller that computed a caret from a stale length
    /// cannot store a range that names no text.
    pub fn set_selection(&mut self, anchor: usize, caret: usize) {
        let total = self.len_utf16();
        let anchor = anchor.min(total);
        let caret = caret.min(total);
        self.selection_utf16 = anchor.min(caret)..anchor.max(caret);
        self.selection_reversed = caret < anchor;
        self.marked_range_utf16 = None;
    }

    /// The UTF-16 range of the word under `caret_utf16`.
    ///
    /// `word_range_utf16` is the same segmenter the find bar, the rename field and the sidebar search
    /// already use, so a double click selects the same span in every field in the shell.
    #[must_use]
    pub fn word_utf16(&self, caret_utf16: usize) -> Range<usize> {
        word_range_utf16(&self.query, caret_utf16)
    }

    /// The caret one character to the left or right, in UTF-16 code units.
    ///
    /// Steps by `len_utf16` of the neighbouring character, so an astral character (a surrogate pair)
    /// is one step and not two.
    #[must_use]
    pub fn adjacent_caret_utf16(&self, caret: usize, forward: bool) -> usize {
        let total = self.len_utf16();
        let caret = caret.min(total);
        let byte = utf8_offset_for_utf16_in_str(&self.query, caret, false);
        if forward {
            self.query[byte..]
                .chars()
                .next()
                .map(|ch| caret.saturating_add(ch.len_utf16()).min(total))
                .unwrap_or(total)
        } else {
            self.query[..byte]
                .chars()
                .next_back()
                .map(|ch| caret.saturating_sub(ch.len_utf16()))
                .unwrap_or(0)
        }
    }

    /// Move the caret one character, optionally extending the selection.
    ///
    /// A collapsed motion on a non-empty selection goes to the near edge instead of stepping: that is
    /// what every text field does, and it is the only way to leave a selection with one arrow press.
    pub fn move_caret(&mut self, forward: bool, extend: bool) {
        let range = self.clamped_selection();
        let caret = if self.selection_reversed {
            range.start
        } else {
            range.end
        };
        if !extend && !range.is_empty() {
            let collapsed = if forward { range.end } else { range.start };
            self.set_selection(collapsed, collapsed);
            return;
        }
        let anchor = self.anchor_utf16(&range);
        let next = self.adjacent_caret_utf16(caret, forward);
        self.set_selection(if extend { anchor } else { next }, next);
    }

    /// Move the caret to the start or the end of the text, optionally extending the selection.
    pub fn move_caret_to_edge(&mut self, end: bool, extend: bool) {
        let range = self.normalized_range(&self.selection_utf16).unwrap_or(0..0);
        let anchor = self.anchor_utf16(&range);
        let caret = if end { self.len_utf16() } else { 0 };
        self.set_selection(if extend { anchor } else { caret }, caret);
    }

    /// Replace the selected (or marked, or requested) range with `new_text`.
    ///
    /// The precedence is IME first, then the live selection, then the range the platform asked for —
    /// in that order, because a composition in flight owns the caret until it commits.
    ///
    /// The value is one line and it is compared against one line of text, so a pasted newline becomes
    /// a space rather than truncating the filter at the first line break.
    ///
    /// Returns whether the query changed, so the caller can reset the caret blink exactly once.
    pub fn replace_text(
        &mut self,
        requested: Option<Range<usize>>,
        new_text: &str,
        marked_selection: Option<Range<usize>>,
    ) -> bool {
        let mut replacement = self.clamped_selection();
        if let Some(marked) = self.marked_range_utf16.clone() {
            if let Some(normalized) = self.normalized_range(&marked) {
                replacement = normalized;
            }
        } else if replacement.is_empty()
            && let Some(requested) = requested
            && let Some(normalized) = self.normalized_range(&requested)
        {
            replacement = normalized;
        }
        let start = utf8_offset_for_utf16_in_str(&self.query, replacement.start, false);
        let end = utf8_offset_for_utf16_in_str(&self.query, replacement.end, true);
        let text = new_text.replace("\r\n", " ").replace(['\r', '\n'], " ");
        self.query.replace_range(start..end, &text);
        let inserted = text.encode_utf16().count();
        let inserted_range = replacement.start..replacement.start.saturating_add(inserted);
        if let Some(relative) = marked_selection {
            self.marked_range_utf16 = Some(inserted_range.clone());
            let anchor = inserted_range
                .start
                .saturating_add(relative.start.min(inserted));
            let caret = inserted_range
                .start
                .saturating_add(relative.end.min(inserted));
            self.selection_utf16 = anchor.min(caret)..anchor.max(caret);
            self.selection_reversed = caret < anchor;
        } else {
            self.marked_range_utf16 = None;
            let caret = inserted_range.end;
            self.selection_utf16 = caret..caret;
            self.selection_reversed = false;
        }
        true
    }

    /// Delete the selection, or one character either side of the caret. Returns whether anything was
    /// removed, so a backspace at the start of an empty field is a no-op rather than a notification.
    pub fn delete_text(&mut self, backward: bool) -> bool {
        let range = self.clamped_selection();
        let delete = if !range.is_empty() {
            range
        } else {
            let caret = self.caret_utf16();
            let adjacent = self.adjacent_caret_utf16(caret, !backward);
            if adjacent == caret {
                return false;
            }
            adjacent.min(caret)..adjacent.max(caret)
        };
        self.replace_text(Some(delete), "", None)
    }

    /// The selected text, or `None` when the selection is empty.
    #[must_use]
    pub fn selected_text(&self) -> Option<String> {
        let range = self.normalized_range(&self.selection_utf16)?;
        if range.is_empty() {
            return None;
        }
        let start = utf8_offset_for_utf16_in_str(&self.query, range.start, false);
        let end = utf8_offset_for_utf16_in_str(&self.query, range.end, true);
        self.query.get(start..end).map(str::to_owned)
    }

    /// Empty the query and collapse the caret, keeping the keyboard.
    ///
    /// Returns whether anything was cleared, so the caller does not notify on a no-op.
    pub fn clear(&mut self) -> bool {
        if self.query.is_empty() {
            return false;
        }
        self.query.clear();
        self.selection_utf16 = 0..0;
        self.selection_reversed = false;
        self.marked_range_utf16 = None;
        true
    }

    /// Select the whole query.
    ///
    /// A one-line field has no line to select, so `Cmd+A` means "all of it" — the same answer the
    /// third click gives.
    pub fn select_all(&mut self) {
        let end = self.len_utf16();
        self.selection_utf16 = 0..end;
        self.selection_reversed = false;
        self.marked_range_utf16 = None;
    }

    /// Whether `text` contains the folded query, case-insensitively.
    ///
    /// The one place a filter decides what matches, so the sidebar's two views and the outline cannot
    /// answer differently about the same heading — and so a row the filter kept is a row the
    /// highlighter can mark. This is [`Self::match_range`] asked as a yes/no question rather than as a
    /// place, and it is written in terms of it so the two cannot drift.
    #[must_use]
    pub fn matches(&self, text: &str) -> bool {
        let needle = self.folded();
        needle.is_empty() || folded_match(&needle, text).is_some()
    }

    /// The byte range of the first case-insensitive occurrence of the query in `text`.
    ///
    /// The filtered rows paint this range, so a reader can see *why* a row is on screen instead of
    /// having to guess which characters the query hit. It is the same rule [`Self::matches`] answers.
    ///
    /// The range is in `text`'s own bytes, which is the space a highlight needs. A lowercased copy is
    /// **not** usable as an index space: lowercasing can change a character's byte length — `İ` folds
    /// to two characters — so an offset found in the copy can land inside a character of the
    /// original.
    ///
    /// `None` for an empty query, because an empty filter matches everything: there is no substring
    /// that made any particular row match.
    #[must_use]
    pub fn match_range(&self, text: &str) -> Option<Range<usize>> {
        folded_match(&self.folded(), text)
    }
}

/// The one matching rule, as a place rather than a yes: the first byte range of `text` whose
/// lowercased form equals `needle`.
///
/// Free rather than a method so [`FilterField::matches`] and [`FilterField::match_range`] can share
/// it without folding the query twice — the sidebar asks this once per row per frame, over every
/// file in the vault, and `folded` allocates.
fn folded_match(needle: &str, text: &str) -> Option<Range<usize>> {
    if needle.is_empty() {
        return None;
    }
    if needle.is_ascii() {
        // The common query is ASCII, and a byte-wise comparison needs no allocation. Starting only
        // at character boundaries keeps the result a valid slice, and a UTF-8 continuation byte
        // (>= 0x80) is never equal to an ASCII byte, so a match can neither begin nor end inside a
        // character.
        let needle = needle.as_bytes();
        let haystack = text.as_bytes();
        for (start, _) in text.char_indices() {
            let Some(end) = start.checked_add(needle.len()) else {
                break;
            };
            if end > haystack.len() {
                break;
            }
            if haystack[start..end].eq_ignore_ascii_case(needle) {
                return Some(start..end);
            }
        }
        return None;
    }
    // Fold one character at a time and compare as we go, so the match is measured in the original
    // string. The accumulation stops as soon as it is longer than the needle, which is the point
    // past which it can never equal it.
    for (start, _) in text.char_indices() {
        let mut folded = String::new();
        for (offset, ch) in text[start..].char_indices() {
            let end = start + offset + ch.len_utf8();
            folded.extend(ch.to_lowercase());
            if folded.len() > needle.len() {
                break;
            }
            if folded == needle {
                return Some(start..end);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_target_has_a_distinct_prefix_placeholder_and_tooltip() {
        assert_eq!(
            FilterTarget::ALL.len(),
            FilterTarget::COUNT,
            "ALL and the arrays the window sizes from it must agree, or a target has no slot"
        );
        let mut prefixes = FilterTarget::ALL
            .iter()
            .map(|target| target.row_id())
            .collect::<Vec<_>>();
        let total = prefixes.len();
        prefixes.sort_unstable();
        prefixes.dedup();
        assert_eq!(prefixes.len(), total, "two fields share a row id");
        // The four ids a field's markup uses are four *different* strings per target and across
        // targets: a `format!` at the call site is the thing that would collide.
        let mut ids = Vec::new();
        for target in FilterTarget::ALL {
            ids.extend([
                target.row_id(),
                target.input_id(),
                target.text_id(),
                target.clear_id(),
            ]);
        }
        let total_ids = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), total_ids, "two elements share an element id");
        let mut slots = FilterTarget::ALL
            .iter()
            .map(|target| target.index())
            .collect::<Vec<_>>();
        slots.sort_unstable();
        slots.dedup();
        assert_eq!(slots.len(), total, "two fields share a per-field cell slot");
        assert_eq!(
            slots.iter().copied().max(),
            Some(total - 1),
            "a slot is outside the arrays the window sizes from ALL"
        );
        for target in FilterTarget::ALL {
            assert!(
                !target.placeholder().is_empty(),
                "{target:?} has no placeholder"
            );
            assert!(
                !target.clear_tooltip().is_empty(),
                "{target:?} has no tooltip"
            );
        }
    }

    #[test]
    fn a_fresh_field_is_empty_unfocused_and_collapsed() {
        let field = FilterField::default();
        assert!(field.query.is_empty());
        assert!(!field.focused);
        assert!(!field.accepts_platform_input());
        assert_eq!(field.selection_utf16, 0..0);
        assert_eq!(field.caret_utf16(), 0);
        assert_eq!(field.selected_text(), None);
        assert!(
            field.matches("anything"),
            "an empty filter matches everything"
        );
    }

    #[test]
    fn typing_moves_the_caret_and_folds_newlines_to_spaces() {
        let mut field = FilterField::default();
        field.replace_text(None, "he", None);
        field.replace_text(None, "llo", None);
        assert_eq!(field.query, "hello");
        assert_eq!(field.caret_utf16(), 5);
        field.replace_text(None, "a\nb", None);
        assert_eq!(field.query, "helloa b", "a pasted newline becomes a space");
    }

    #[test]
    fn deletion_removes_the_selection_or_one_character_and_stops_at_the_edges() {
        let mut field = FilterField::default();
        field.replace_text(None, "abc", None);
        assert!(field.delete_text(true));
        assert_eq!(field.query, "ab");
        field.set_selection(0, 2);
        assert!(field.delete_text(true));
        assert_eq!(field.query, "");
        assert!(
            !field.delete_text(true),
            "backspace on an empty field is a no-op"
        );
        assert!(
            !field.delete_text(false),
            "delete on an empty field is a no-op"
        );
    }

    #[test]
    fn an_astral_character_is_one_caret_step_and_not_two() {
        let mut field = FilterField::default();
        field.replace_text(None, "a😀b", None);
        // a = 1 unit, 😀 = 2 units (a surrogate pair), b = 1 unit.
        assert_eq!(field.len_utf16(), 4);
        field.set_selection(4, 4);
        field.move_caret(false, false);
        assert_eq!(field.caret_utf16(), 3, "the caret lands before the pair");
        field.move_caret(false, false);
        assert_eq!(
            field.caret_utf16(),
            1,
            "and the pair is crossed in one more step"
        );
    }

    #[test]
    fn a_collapsed_arrow_on_a_selection_goes_to_the_near_edge() {
        let mut field = FilterField::default();
        field.replace_text(None, "abcdef", None);
        field.set_selection(1, 4);
        field.move_caret(false, false);
        assert_eq!(field.caret_utf16(), 1, "left collapses to the left edge");
        field.set_selection(1, 4);
        field.move_caret(true, false);
        assert_eq!(field.caret_utf16(), 4, "right collapses to the right edge");
        field.set_selection(1, 4);
        field.move_caret(true, true);
        assert_eq!(field.caret_utf16(), 5, "shift-right extends instead");
    }

    #[test]
    fn clear_empties_the_query_and_reports_whether_it_did() {
        let mut field = FilterField::default();
        assert!(!field.clear(), "clearing an empty field is a no-op");
        field.replace_text(None, "note", None);
        assert!(field.clear());
        assert!(field.query.is_empty());
        assert_eq!(field.caret_utf16(), 0);
    }

    #[test]
    fn select_all_takes_the_whole_query_and_the_caret_lands_at_its_end() {
        let mut field = FilterField::default();
        field.replace_text(None, "heading", None);
        field.set_selection(2, 2);
        field.select_all();
        assert_eq!(field.selection_utf16, 0..7);
        assert!(
            !field.selection_reversed,
            "the caret is at the end, not the start"
        );
        assert_eq!(field.caret_utf16(), 7);
        assert_eq!(field.selected_text().as_deref(), Some("heading"));
        // An empty field selects an empty range rather than panicking on a stale end.
        field.clear();
        field.select_all();
        assert_eq!(field.selection_utf16, 0..0);
    }

    #[test]
    fn both_targets_share_one_text_size() {
        // The painter and the point-to-offset arithmetic read the same number through the same
        // call, so the two surfaces cannot disagree about how wide the query is.
        for target in FilterTarget::ALL {
            assert_eq!(target.text_size(), FILTER_TEXT_SIZE, "{target:?}");
        }
    }

    /// Iteration 87, item 2: the two fields are drawn by the same code and centred in their rows, so
    /// the *row* height is what decides how far the box sits from the top of the window. One number,
    /// or the right pane's field is a pixel higher than the sidebar's.
    #[test]
    fn one_row_height_centres_every_field() {
        // The row must be tall enough for the box and its border, and the inset it produces is the
        // number both surfaces share. Both operands are constants, so the claim is a const
        // assertion — checked at every compile, not only under `cargo test`.
        const {
            assert!(FILTER_ROW_HEIGHT > FILTER_INPUT_HEIGHT);
        }
        let inset = (FILTER_ROW_HEIGHT - FILTER_INPUT_HEIGHT) / 2.0;
        assert!(inset >= 4.0, "a 2 px inset reads as a box touching the row");
        assert_eq!(inset, 5.0, "the inset the reader measured");
    }

    #[test]
    fn matching_trims_and_folds_both_sides() {
        let mut field = FilterField::default();
        field.replace_text(None, "  Target  ", None);
        assert!(field.matches("target.md"));
        assert!(field.matches("My TARGET"));
        assert!(!field.matches("other.md"));
        field.clear();
        assert!(field.matches(""), "an empty query matches the empty name");
    }

    #[test]
    fn a_stale_selection_clamps_instead_of_panicking() {
        let mut field = FilterField::default();
        field.replace_text(None, "ab", None);
        // Simulate a range left behind by a longer query (the platform can hand one over).
        field.selection_utf16 = 2..9;
        assert_eq!(
            field.caret_utf16(),
            2,
            "the stale range clamps to the end of the text"
        );
        // The stale range names no text, so it is discarded rather than used as a deletion span: the
        // caret sits at the end, which makes a forward delete a no-op and a backspace remove the
        // character before it — the same answer an empty selection gives.
        assert!(
            !field.delete_text(false),
            "a caret at the end has nothing to delete forward"
        );
        assert_eq!(field.query, "ab", "the no-op left the query alone");
        assert!(
            field.delete_text(true),
            "a backspace at the end still removes one character"
        );
        assert_eq!(field.query, "a");
    }

    #[test]
    fn a_match_range_marks_the_text_the_filter_matched() {
        let mut field = FilterField::default();
        field.replace_text(None, "  target  ", None);
        assert_eq!(
            field.match_range("my Target.md"),
            Some(3..9),
            "the range is the matched span of the original string, in its own bytes"
        );
        assert_eq!(field.match_range("TARGET"), Some(0..6));
        assert_eq!(
            field.match_range("other.md"),
            None,
            "a row the filter did not match has nothing to mark"
        );
    }

    #[test]
    fn an_empty_query_marks_nothing_but_still_matches() {
        let field = FilterField::default();
        assert_eq!(field.match_range("anything"), None);
        assert!(
            field.matches("anything"),
            "an empty filter shows everything, so it marks nothing"
        );
    }

    #[test]
    fn a_match_range_survives_multibyte_text() {
        let mut field = FilterField::default();
        field.replace_text(None, "заметка", None);
        // Two bytes per Cyrillic character, so the offset of the match counts the prefix's bytes
        // rather than its characters.
        assert_eq!(field.match_range("моя ЗАМЕТКА тут"), Some(7..21));
        assert_eq!(field.match_range("файл.md"), None);
    }

    #[test]
    fn a_match_range_is_measured_in_the_original_not_in_a_lowercased_copy() {
        let mut field = FilterField::default();
        // `İ` (U+0130) lowercases to **two** characters (`i` + U+0307), so a lowercased copy of the
        // text is longer than the text. An offset taken from the copy would land inside a character
        // of the original; the range here is the original's own bytes.
        field.replace_text(None, "İ", None);
        assert_eq!(field.match_range("i\u{307}stanbul"), Some(0..3));
        assert_eq!(field.match_range("istanbul"), None);
    }

    #[test]
    fn matches_and_match_range_answer_the_same_question() {
        let mut field = FilterField::default();
        for (query, text) in [
            ("a", "banana"),
            ("a", "zzz"),
            ("AB", "ab"),
            ("İ", "i\u{307}stanbul"),
            ("заметка", "моя ЗАМЕТКА тут"),
            ("", "x"),
        ] {
            field.replace_text(None, query, None);
            assert_eq!(
                field.matches(text),
                field.match_range(text).is_some(),
                "the yes/no answer and the place must agree about {query:?} in {text:?}"
            );
        }
    }
}
