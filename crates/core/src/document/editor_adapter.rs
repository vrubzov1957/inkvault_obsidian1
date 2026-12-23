use crate::{
    CoreError, CoreResult, Revision, SourceOffset,
    document::{BatchEditError, SourceTextEdit},
    markdown::{is_thematic_break, projection::markdown_list_prefix},
};
use floem_editor_core::{
    cursor::Cursor,
    selection::Selection,
    xi_rope::{Rope, RopeDelta, rope::Utf16CodeUnitsMetric},
};
use std::{
    ops::Range,
    time::{Duration, Instant},
};

#[derive(Clone, Debug)]
pub struct EditOutcome {
    pub revision: Revision,
    pub old_range: Range<SourceOffset>,
    pub new_range: Range<SourceOffset>,
    pub delta: RopeDelta,
}

/// One guarded replacement for [`EditorAdapter::apply_ranged_edits_as_transaction`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuardedEdit {
    pub range: Range<SourceOffset>,
    /// Must equal `source[range]` or the whole transaction is refused.
    pub expected: String,
    pub replacement: String,
}

/// Why a guarded transaction was refused. Every variant leaves the document untouched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RangedEditError {
    /// An IME marked-text composition was open. Checked before anything else, and *not* committed.
    CompositionActive,
    /// `source[range] != expected` for the edit at `index`.
    GuardMismatch { index: usize },
    /// `range` is not a UTF-8 boundary pair inside the document, for the edit at `index`.
    InvalidBoundary { index: usize },
    /// The ranges do not strictly increase, or one starts before the previous one ended.
    Unordered,
    /// No edits were given.
    Empty,
}

impl std::fmt::Display for RangedEditError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CompositionActive => write!(f, "an IME composition is open"),
            Self::GuardMismatch { index } => {
                write!(f, "edit {index} does not match the text it expected")
            }
            Self::InvalidBoundary { index } => {
                write!(f, "edit {index} is not on a character boundary")
            }
            Self::Unordered => write!(f, "the edits are not sorted and disjoint"),
            Self::Empty => write!(f, "no edits were given"),
        }
    }
}

impl std::error::Error for RangedEditError {}

/// The only InkVault module allowed to import concrete Floem editor-core/xi-rope types.
///
/// Bootstrap v1 deliberately keeps a tiny snapshot history around the upstream cursor+rope
/// semantics. It is bounded and replaceable by Buffer's full undo grouping after the GPUI input
/// bridge is compiled on the pinned toolchain; the public contract remains revision/delta based.
pub struct EditorAdapter {
    rope: Rope,
    cursor: Cursor,
    revision: Revision,
    undo: Vec<(Rope, Cursor)>,
    redo: Vec<(Rope, Cursor)>,
    /// Snapshot taken before an IME marked-text composition starts. Intermediate marked-text
    /// replacements intentionally do not create separate undo entries; `finish_composition`
    /// commits this single pre-composition snapshot to the normal bounded undo stack.
    composition_undo: Option<(Rope, Cursor)>,
    /// The typing burst that currently shares the top undo snapshot (iteration 123, item 6).
    undo_group: Option<ActiveUndoGroup>,
}

/// Which single-step gesture a coalesced undo group holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UndoGroupKind {
    /// A single typed character.
    Insert,
    /// A single grapheme deleted before the caret.
    Backspace,
    /// A single grapheme deleted after the caret.
    DeleteForward,
}

/// The live typing burst: its kind, the source span it covers, and when its last edit landed.
#[derive(Clone, Copy, Debug)]
struct ActiveUndoGroup {
    kind: UndoGroupKind,
    start: usize,
    end: usize,
    started: Instant,
    at: Instant,
}

/// How long a typing burst keeps one undo snapshot (iteration 123, item 6).
///
/// A pause longer than this, a different edit kind, a newline, a paste, a selection edit, or any
/// cursor/selection movement closes the group so the next edit gets a snapshot of its own. The
/// history still holds 256 snapshots, so grouped typing keeps hundreds of undo steps.
const UNDO_COALESCE_WINDOW: Duration = Duration::from_millis(1_200);

/// The longest one undo group may absorb continuous typing (iteration 125, item 3).
///
/// A pause of 1.2 s already closes a burst; this ceiling closes it even when the writer keeps
/// typing without a pause, so continuous input produces a snapshot roughly every two seconds
/// instead of one unbounded step for the whole paragraph.
const UNDO_GROUP_MAX_AGE: Duration = Duration::from_secs(2);

/// How many undo snapshots the history keeps.
const UNDO_HISTORY_LIMIT: usize = 256;

impl Clone for EditorAdapter {
    fn clone(&self) -> Self {
        Self {
            rope: self.rope.clone(),
            cursor: self.cursor.clone(),
            revision: self.revision,
            undo: self.undo.clone(),
            redo: self.redo.clone(),
            composition_undo: self.composition_undo.clone(),
            undo_group: self.undo_group,
        }
    }
}

/// How many selection snapshots a live cursor may keep.
///
/// `floem_editor_core::Cursor::history_selections` is append-only in the pinned `=0.2.0` crate and
/// is never read by any code in the dependency tree. Every `set_offset`/`set_insert` pushes the
/// previous [`Selection`], so a plain editing session would grow it without a bound. A small tail
/// keeps the field meaningful for any future caller without making the cursor's cost unbounded.
const CURSOR_HISTORY_LIMIT: usize = 16;

/// A cursor for an undo/redo/composition record: the same caret and selection mode, without the
/// dependency's write-only selection history.
///
/// The history is copied by `Cursor::clone`. Storing a clone in each of the 256 undo records turns
/// one keystroke into a copy of the whole history: a live 1 GB process held 12 million 32-byte
/// `Vec<SelRegion>` blocks plus 304–720 KB `Vec<Selection>` buffers, all belonging to these
/// snapshots. The edit history that undo has to restore is the rope and the selection mode, not
/// this dead list.
fn snapshot_cursor(cursor: &Cursor) -> Cursor {
    let mut snapshot = cursor.clone();
    snapshot.history_selections.clear();
    snapshot
}

/// Keep a live cursor's append-only selection history bounded.
fn trim_cursor_history(cursor: &mut Cursor) {
    let excess = cursor
        .history_selections
        .len()
        .saturating_sub(CURSOR_HISTORY_LIMIT);
    if excess > 0 {
        cursor.history_selections.drain(..excess);
    }
}

impl EditorAdapter {
    #[must_use]
    pub fn new(text: &str) -> Self {
        Self {
            rope: Rope::from(text),
            cursor: Cursor::origin(false),
            revision: Revision(0),
            undo: Vec::new(),
            redo: Vec::new(),
            composition_undo: None,
            undo_group: None,
        }
    }

    /// Replace the whole buffer from an external reload, **advancing** the revision instead of
    /// minting a fresh one.
    ///
    /// `Revision` is the identity a document's content is addressed by. Every revision-addressed
    /// cache (`EditorViewState::source_snapshot`, `projection_for_language`, `document_stats_label`),
    /// the find-in-file paint gate, the spellcheck gate and the revision-bound speech plans
    /// (ADR-0035) all treat `(document_id, revision)` as naming one immutable content. Rebuilding
    /// the adapter with [`Self::new`] would reset the counter to `Revision(0)`, so two *different*
    /// contents would share one identity: a cache filled before the reload would answer for the
    /// content after it, and a plan or match set computed against the old text would still look
    /// current. A reload therefore advances the revision exactly like an edit does, and the undo
    /// history is discarded because it describes a buffer that no longer exists.
    pub fn reload_source(&mut self, text: &str) {
        self.rope = Rope::from(text);
        self.cursor = Cursor::origin(false);
        self.undo.clear();
        self.redo.clear();
        self.composition_undo = None;
        self.undo_group = None;
        self.revision.0 = self.revision.0.wrapping_add(1);
    }

    #[must_use]
    pub fn revision(&self) -> Revision {
        self.revision
    }
    #[must_use]
    pub fn len(&self) -> usize {
        self.rope.len()
    }
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rope.len() == 0
    }
    #[must_use]
    pub fn cursor_offset(&self) -> SourceOffset {
        SourceOffset(self.cursor.offset())
    }
    #[must_use]
    pub fn selection(&self) -> Option<(SourceOffset, SourceOffset)> {
        self.cursor
            .get_selection()
            .map(|(a, b)| (SourceOffset(a), SourceOffset(b)))
    }
    #[must_use]
    pub fn source(&self) -> String {
        String::from(&self.rope)
    }

    /// The document's text over `range`, without materialising the whole buffer.
    ///
    /// [`Self::source`] answers every question by copying the note, which is the right shape for a
    /// caller that wants all of it and the wrong shape for the one that does not. The spelling
    /// guard asks "does this window still spell what it spelled" — at most 256 bytes — and it asks
    /// it on every proposal that comes back from the worker, i.e. on the keystroke path. On a 5 MB
    /// note that difference is 5 MB per boundary character.
    ///
    /// `None` when the range is inverted, past the end, or not on a pair of codepoint boundaries;
    /// the rope answers with a `Cow`, so a range that happens to sit inside one leaf costs no
    /// allocation at all.
    #[must_use]
    pub fn slice(&self, range: Range<usize>) -> Option<String> {
        if range.start > range.end || range.end > self.rope.len() {
            return None;
        }
        if !self.rope.is_codepoint_boundary(range.start)
            || !self.rope.is_codepoint_boundary(range.end)
        {
            return None;
        }
        Some(self.rope.slice_to_cow(range).into_owned())
    }

    /// The zero-based physical source line a byte offset sits on.
    ///
    /// This is the answer three reveal paths in the window ask for on every keystroke — "which line
    /// is the caret on" — and all three used to obtain it by copying the whole note and counting the
    /// newlines in front of the caret, which is O(document) per keystroke for a one-line answer.
    /// `Rope::line_of_offset` is the same number in O(log n): it counts the line breaks before the
    /// offset, exactly like `source[..offset].bytes().filter(|byte| *byte == b'\n').count()`.
    ///
    /// The offset is clamped rather than refused. Callers pass a caret that the buffer may have
    /// moved out from under them (an edit landing between the read and the question), and a
    /// clamped line is a slightly stale answer where a panic is a dead window.
    #[must_use]
    pub fn source_line_for_offset(&self, offset: usize) -> usize {
        self.rope.line_of_offset(offset.min(self.rope.len()))
    }

    /// The byte range of the physical line an offset sits on, without its terminator.
    ///
    /// The companion of [`Self::source_line_for_offset`] for the callers that need the line's *text*
    /// and not only its number: `insert_markdown_newline` and `insert_markdown_separator` both read
    /// one line to decide what to insert, and both used to materialise the whole note to do it — on
    /// every `Enter`, which is the keystroke a reader presses most often after a letter.
    #[must_use]
    pub fn line_span(&self, offset: usize) -> Range<usize> {
        let offset = offset.min(self.rope.len());
        let line = self.rope.line_of_offset(offset);
        let start = self.rope.offset_of_line(line);
        // The next line begins one byte after this line's terminator, so the terminator is the byte
        // between them. On the last line there is no next line and the range runs to the end. Both
        // are O(log n); asking for the text and searching it would have been O(rest of the note).
        let last_line = self.rope.line_of_offset(self.rope.len());
        let end = if line < last_line {
            self.rope.offset_of_line(line + 1) - 1
        } else {
            self.rope.len()
        };
        start..end.max(start)
    }

    /// Move the dependency cursor and keep its write-only selection history bounded.
    ///
    /// `set_offset` pushes the previous `Selection` in `Insert` mode; routing every movement through
    /// one place is what keeps a later call site from reintroducing an unbounded history.
    fn move_cursor(&mut self, offset: usize, modify: bool, new_cursor: bool) {
        self.cursor.set_offset(offset, modify, new_cursor);
        trim_cursor_history(&mut self.cursor);
    }

    /// Close the current typing burst so the next edit gets its own undo snapshot.
    fn break_undo_group(&mut self) {
        self.undo_group = None;
    }

    pub fn set_cursor(&mut self, offset: SourceOffset, modify: bool) -> CoreResult<()> {
        self.validate_offset(offset.0)?;
        self.break_undo_group();
        self.move_cursor(offset.0, modify, false);
        Ok(())
    }

    pub fn select(&mut self, start: SourceOffset, end: SourceOffset) -> CoreResult<()> {
        self.validate_offset(start.0)?;
        self.break_undo_group();
        self.validate_offset(end.0)?;
        self.cursor.set_insert(Selection::region(start.0, end.0));
        trim_cursor_history(&mut self.cursor);
        Ok(())
    }

    /// Select the lexical run under a UTF-8 byte offset. Unicode letters/digits and `_` form
    /// words; whitespace and punctuation form their own contiguous runs so double-click remains
    /// predictable even outside ASCII text.
    pub fn select_word_at(&mut self, offset: SourceOffset) -> CoreResult<()> {
        self.validate_offset(offset.0)?;
        let source = self.source();
        if source.is_empty() {
            return self.select(SourceOffset(0), SourceOffset(0));
        }

        let mut probe = offset.0.min(source.len());
        if probe == source.len() {
            probe = source[..probe]
                .char_indices()
                .next_back()
                .map(|(index, _)| index)
                .unwrap_or(0);
        }
        let target = source[probe..]
            .chars()
            .next()
            .ok_or(CoreError::InvalidOffset {
                offset: probe,
                len: source.len(),
            })?;
        let class = selection_char_class(target);

        let mut start = probe;
        for (index, ch) in source[..probe].char_indices().rev() {
            if selection_char_class(ch) != class {
                break;
            }
            start = index;
        }

        let mut end = probe;
        for ch in source[probe..].chars() {
            if selection_char_class(ch) != class {
                break;
            }
            end += ch.len_utf8();
        }
        self.select(SourceOffset(start), SourceOffset(end))
    }

    /// Select the full logical line containing `offset`, excluding the line ending.
    pub fn select_line_at(&mut self, offset: SourceOffset) -> CoreResult<()> {
        self.validate_offset(offset.0)?;
        let source = self.source();
        let at = offset.0.min(source.len());
        let line_start = source[..at].rfind('\n').map_or(0, |index| index + 1);
        let line_end = source[at..]
            .find('\n')
            .map_or(source.len(), |index| at + index);
        self.select(SourceOffset(line_start), SourceOffset(line_end))
    }

    /// Insert `text` at the caret, or replace the selection with it.
    ///
    /// A selection is an **anchor and a head**, and the head is not necessarily the larger offset.
    /// `floem_editor_core` keeps the pair in the order it was made -- `SelRegion` carries `min()`
    /// and `max()` precisely because `SelRegion::new(42, 1)` is a legal region -- and
    /// `Cursor::get_selection` hands that raw pair back. A drag from right to left, or an extension
    /// with `Shift+Left`, therefore yields `start > end`, which is an inverted range that
    /// [`Self::replace`] refuses. [`Self::backspace`], [`Self::delete_forward`] and
    /// [`Self::insert_markdown_separator`] all normalize with `min`/`max` themselves; an insert
    /// that did not was silently *refused* instead, so a paste or an Enter over a backwards
    /// selection became a no-op behind the caller's `.ok()?` -- the reader could delete the
    /// selection but never replace it. The normalization belongs here, on the one operation every
    /// insertion goes through, so no call site can forget it.
    pub fn insert(&mut self, text: &str) -> CoreResult<EditOutcome> {
        let selection = self.selection().map_or_else(
            || {
                let at = self.cursor_offset().0;
                (at, at)
            },
            |(anchor, head)| (anchor.0.min(head.0), anchor.0.max(head.0)),
        );
        let (start, end) = selection;
        self.finish_composition();
        let typed_char = start == end && text.chars().count() == 1 && !text.contains(['\n', '\r']);
        self.replace_impl_with_group(
            start..end,
            text,
            true,
            typed_char.then_some(UndoGroupKind::Insert),
        )
    }

    /// Apply a platform text-input replacement using the same undo grouping as [`Self::insert`].
    ///
    /// GPUI delivers normal typing through `InputHandler::replace_text_in_range`, which used to call
    /// [`Self::replace`] and therefore closed the typing group on every keystroke (iteration 125,
    /// item 3). A single character inserted at a caret continues the live burst; a paste, a selection
    /// replacement, a newline or a composition keeps its own snapshot.
    pub fn replace_platform_input(
        &mut self,
        range: Range<usize>,
        text: &str,
    ) -> CoreResult<EditOutcome> {
        self.finish_composition();
        let typed_char = range.start == range.end
            && self.cursor_offset().0 == range.start
            && text.chars().count() == 1
            && !text.contains(['\n', '\r']);
        self.replace_impl_with_group(
            range,
            text,
            true,
            typed_char.then_some(UndoGroupKind::Insert),
        )
    }

    pub fn backspace(&mut self) -> CoreResult<Option<EditOutcome>> {
        if let Some((a, b)) = self.selection().filter(|(a, b)| a != b) {
            return self.replace(a.0.min(b.0)..a.0.max(b.0), "").map(Some);
        }
        let cursor = self.cursor.offset();
        if cursor == 0 {
            return Ok(None);
        }
        let previous = self.rope.prev_grapheme_offset(cursor).unwrap_or(0);
        self.finish_composition();
        self.replace_impl_with_group(previous..cursor, "", true, Some(UndoGroupKind::Backspace))
            .map(Some)
    }

    pub fn delete_forward(&mut self) -> CoreResult<Option<EditOutcome>> {
        if let Some((a, b)) = self.selection().filter(|(a, b)| a != b) {
            return self.replace(a.0.min(b.0)..a.0.max(b.0), "").map(Some);
        }
        let cursor = self.cursor.offset();
        if cursor >= self.rope.len() {
            return Ok(None);
        }
        let next = self
            .rope
            .next_grapheme_offset(cursor)
            .unwrap_or(self.rope.len());
        self.finish_composition();
        self.replace_impl_with_group(cursor..next, "", true, Some(UndoGroupKind::DeleteForward))
            .map(Some)
    }

    /// Move the caret to the start or the end of its logical line.
    ///
    /// `Fn+←`/`Fn+→` are `Home`/`End` on macOS, and this is the operation those keys name. The line
    /// is the **source** line, not the visual row a soft wrap produces: the editor edits Markdown
    /// source, and a wrapped paragraph is still one line. The terminator is not a column, so `End`
    /// lands after the last character and typing there appends instead of starting a new line.
    pub fn move_line_edge(&mut self, to_start: bool, modify: bool) -> CoreResult<()> {
        self.break_undo_group();
        let offset = self.cursor_offset().0.min(self.rope.len());
        let span = self.line_span(offset);
        self.move_cursor(if to_start { span.start } else { span.end }, modify, false);
        Ok(())
    }

    pub fn move_grapheme(&mut self, right: bool, modify: bool) -> CoreResult<()> {
        self.break_undo_group();
        let current = self.cursor.offset();
        let next = if right {
            self.rope
                .next_grapheme_offset(current)
                .unwrap_or(self.rope.len())
        } else {
            self.rope.prev_grapheme_offset(current).unwrap_or(0)
        };
        self.move_cursor(next, modify, false);
        Ok(())
    }

    /// Move to the previous/next logical line while preserving the preferred grapheme column.
    ///
    /// The adapter owns this fallback because it is the only layer allowed to touch xi-rope
    /// grapheme boundaries. The GPUI layer keeps the preferred column across a sequence of
    /// vertical moves. Soft-wrapped visual-row navigation can later replace the target selection
    /// with shaped-layout x coordinates without changing the editor/document contract.
    pub fn move_vertical_line(
        &mut self,
        down: bool,
        preferred_column: Option<usize>,
        modify: bool,
    ) -> CoreResult<usize> {
        self.break_undo_group();
        let current = self.cursor.offset();
        let row = self.rope.line_of_offset(current);
        let last_row = self.rope.line_of_offset(self.rope.len());
        let column = preferred_column.unwrap_or_else(|| self.grapheme_column_at(current));
        let target_row = if down {
            if row >= last_row {
                // Editors conventionally make a terminal Down useful: when there is no visual
                // row below, land at the end of the final logical row instead of becoming a
                // no-op. The symmetric Up behavior below lands at the start of the first row.
                self.move_cursor(self.rope.len(), modify, false);
                return Ok(column);
            }
            row + 1
        } else {
            if row == 0 {
                self.move_cursor(0, modify, false);
                return Ok(column);
            }
            row - 1
        };

        let target_start = self.rope.offset_of_line(target_row);
        let target_end = if target_row < last_row {
            self.rope.offset_of_line(target_row + 1).saturating_sub(1)
        } else {
            self.rope.len()
        };
        let mut target = target_start;
        for _ in 0..column {
            let Some(next) = self.rope.next_grapheme_offset(target) else {
                break;
            };
            if next > target_end {
                break;
            }
            target = next;
        }
        self.move_cursor(target.min(target_end), modify, false);
        Ok(column)
    }

    fn grapheme_column_at(&self, offset: usize) -> usize {
        let row = self.rope.line_of_offset(offset);
        let mut probe = self.rope.offset_of_line(row);
        let mut column = 0usize;
        while probe < offset {
            let Some(next) = self.rope.next_grapheme_offset(probe) else {
                break;
            };
            if next > offset {
                break;
            }
            probe = next;
            column += 1;
        }
        column
    }

    /// Insert a Markdown-aware newline.
    ///
    /// Non-empty list items continue their marker. Pressing Enter on an empty item removes the
    /// marker instead, matching the editing contract used by Live Preview list rows.
    pub fn insert_markdown_newline(&mut self) -> CoreResult<EditOutcome> {
        if self.selection().is_some_and(|(a, b)| a != b) {
            return self.insert("\n");
        }

        let cursor = self.cursor.offset();
        let span = self.line_span(cursor);
        let line_start = span.start;
        let Some(line) = self.slice(span) else {
            return self.insert("\n");
        };
        let line = line.as_str();
        let Some(prefix) = markdown_list_prefix(line) else {
            return self.insert("\n");
        };
        let relative_cursor = cursor - line_start;
        if relative_cursor < prefix.content_start {
            return self.insert("\n");
        }

        if line[prefix.content_start..].trim().is_empty() {
            let marker_start = line_start + prefix.indent_len;
            let marker_end = line_start + prefix.content_start;
            let outcome = self.replace(marker_start..marker_end, "")?;
            self.set_cursor(SourceOffset(marker_start), false)?;
            return Ok(outcome);
        }

        self.insert(&format!(
            "\n{}{}",
            &line[..prefix.indent_len],
            prefix.continuation
        ))
    }

    /// Insert a Markdown thematic break as a paragraph of its own.
    ///
    /// The break is written with a blank line above and below it, because that is the only shape
    /// CommonMark reads as a thematic break in every context: a `---` directly under a paragraph is
    /// a setext heading underline, and a `---` directly under a table row is a delimiter row. A
    /// non-empty selection is replaced by the break itself, which is what "turn this into a rule"
    /// means.
    ///
    /// The caret ends on the break line, and the command is a no-op when the caret's line already
    /// holds a break -- so the gesture cannot stack two rules on top of each other.
    pub fn insert_markdown_separator(&mut self) -> CoreResult<Option<EditOutcome>> {
        if let Some((a, b)) = self.selection().filter(|(a, b)| a != b) {
            let start = a.0.min(b.0);
            let end = a.0.max(b.0);
            let outcome = self.replace(start..end, "---")?;
            self.set_cursor(SourceOffset(start + 3), false)?;
            return Ok(Some(outcome));
        }

        let cursor = self.cursor.offset();
        let span = self.line_span(cursor);
        let line_end = span.end;
        let Some(line) = self.slice(span) else {
            return Ok(None);
        };
        let line = line.as_str();

        if is_thematic_break(line) {
            return Ok(None);
        }

        // A blank caret line already separates the neighbours, so it only needs one newline in
        // front of the break; a line holding content needs a blank line added above it.
        let line_is_blank = line.trim().is_empty();
        // The insertion point sits *before* the caret line's own newline, so that newline is still
        // there afterwards and already terminates whatever the insertion leaves open. The suffix
        // therefore only has to end the break line itself -- one newline -- except when the source
        // already has a blank line directly below, in which case the break line's terminator is all
        // that is missing and the suffix is empty. Writing `"\n\n"` here instead would open a second
        // blank line below the rule, which is the asymmetry the "blank lines above and below"
        // contract exists to prevent.
        // Two bytes, not the rest of the note: the question is whether a blank line follows.
        let below = self
            .slice(line_end..(line_end + 2).min(self.rope.len()))
            .unwrap_or_default();
        let blank_line_below = below.starts_with("\n\n");
        let prefix = if line_is_blank { "\n" } else { "\n\n" };
        let suffix = if blank_line_below { "" } else { "\n" };
        let insertion = format!("{prefix}---{suffix}");
        let outcome = self.replace(line_end..line_end, &insertion)?;
        self.set_cursor(SourceOffset(line_end + prefix.len() + 3), false)?;
        Ok(Some(outcome))
    }

    /// Toggle a Markdown task marker at `offset` as one editor transaction. The offset must fall
    /// inside an existing `[ ]`, `[x]`, or `[X]` task marker on a list item.
    pub fn toggle_task_checkbox_at(
        &mut self,
        offset: SourceOffset,
    ) -> CoreResult<Option<EditOutcome>> {
        self.validate_offset(offset.0)?;
        let source = self.source();
        let line_start = source[..offset.0].rfind('\n').map_or(0, |index| index + 1);
        let line_end = source[offset.0..]
            .find('\n')
            .map_or(source.len(), |index| offset.0 + index);
        let line = &source[line_start..line_end];
        let Some(prefix) = markdown_list_prefix(line) else {
            return Ok(None);
        };
        let Some(marker) = prefix.task_marker else {
            return Ok(None);
        };
        let absolute = (line_start + marker.start)..(line_start + marker.end);
        if offset.0 < absolute.start || offset.0 >= absolute.end {
            return Ok(None);
        }

        let state = source.as_bytes().get(absolute.start + 1).copied();
        let replacement = match state {
            Some(b' ') => "x",
            Some(b'x' | b'X') => " ",
            _ => return Ok(None),
        };
        let cursor = self.cursor_offset();
        let outcome = self.replace(absolute.start + 1..absolute.start + 2, replacement)?;
        // Replacement length is stable, so preserving the existing caret is always valid and
        // avoids a task click unexpectedly moving keyboard focus into the marker.
        self.set_cursor(cursor, false)?;
        Ok(Some(outcome))
    }

    /// Indent every logical line touched by a non-empty selection, or insert four spaces at the
    /// caret when no range is selected. Existing tab bytes are never normalized.
    pub fn indent_selection_or_insert(&mut self) -> CoreResult<Option<EditOutcome>> {
        let Some((a, b)) = self.selection().filter(|(a, b)| a != b) else {
            return self.insert("    ").map(Some);
        };
        let source = self.source();
        let start = a.0.min(b.0);
        let end = a.0.max(b.0);
        let line_start = source[..start].rfind('\n').map_or(0, |index| index + 1);
        let last_touched =
            if end > start && source.as_bytes().get(end.saturating_sub(1)) == Some(&b'\n') {
                end.saturating_sub(1)
            } else {
                end
            };
        let line_end = source[last_touched..]
            .find('\n')
            .map_or(source.len(), |index| last_touched + index);
        let region = &source[line_start..line_end];
        let mut replacement = String::with_capacity(region.len() + 16);
        replacement.push_str("    ");
        replacement.push_str(&region.replace('\n', "\n    "));
        let outcome = self.replace(line_start..line_end, &replacement)?;
        self.select(
            SourceOffset(line_start),
            SourceOffset(line_start + replacement.len()),
        )?;
        Ok(Some(outcome))
    }

    /// Remove one indentation level (one tab or up to four leading spaces) from the selected
    /// logical lines, or from the current line when there is no selection.
    pub fn unindent_selection_or_line(&mut self) -> CoreResult<Option<EditOutcome>> {
        let source = self.source();
        let selection = self.selection().filter(|(a, b)| a != b);
        let (start, end, preserve_selection) = selection
            .map(|(a, b)| (a.0.min(b.0), a.0.max(b.0), true))
            .unwrap_or_else(|| {
                let cursor = self.cursor.offset();
                (cursor, cursor, false)
            });
        let line_start = source[..start].rfind('\n').map_or(0, |index| index + 1);
        let last_touched = if preserve_selection
            && end > start
            && source.as_bytes().get(end.saturating_sub(1)) == Some(&b'\n')
        {
            end.saturating_sub(1)
        } else {
            end
        };
        let line_end = source[last_touched..]
            .find('\n')
            .map_or(source.len(), |index| last_touched + index);
        let region = &source[line_start..line_end];
        let mut replacement = String::with_capacity(region.len());
        let mut changed = false;
        let mut first_removed = 0usize;
        for (index, line) in region.split('\n').enumerate() {
            if index > 0 {
                replacement.push('\n');
            }
            let remove = if line.starts_with('\t') {
                1
            } else {
                line.as_bytes()
                    .iter()
                    .take(4)
                    .take_while(|byte| **byte == b' ')
                    .count()
            };
            if index == 0 {
                first_removed = remove;
            }
            changed |= remove > 0;
            replacement.push_str(&line[remove..]);
        }
        if !changed {
            return Ok(None);
        }
        let old_cursor = self.cursor.offset();
        let outcome = self.replace(line_start..line_end, &replacement)?;
        if preserve_selection {
            self.select(
                SourceOffset(line_start),
                SourceOffset(line_start + replacement.len()),
            )?;
        } else {
            let relative = old_cursor.saturating_sub(line_start);
            let adjusted = relative.saturating_sub(first_removed.min(relative));
            self.set_cursor(
                SourceOffset(line_start + adjusted.min(replacement.len())),
                false,
            )?;
        }
        Ok(Some(outcome))
    }

    /// Surround the selection with `open`/`close` and keep the text selected (iteration 81, item 9).
    ///
    /// The typed-character counterpart of [`Self::toggle_markdown_wrap`]: pressing `"` with a word
    /// selected should quote that word, the way `Cmd+B` bolds it, rather than replace it. The two
    /// operations are deliberately separate methods rather than one with a mode, because they answer
    /// different questions: a *chord* toggles (pressing it again removes the markers), a *typed
    /// character* only ever wraps — nobody types a quote twice to unwrap a word.
    ///
    /// The text is selected again after the wrap, so the reader's next keystroke still replaces the
    /// word they had selected rather than appending beside it. One `replace` call, so the whole wrap
    /// is one undo step.
    ///
    /// `None` when there is no selection: a quote typed at a caret is an ordinary character, and
    /// inserting a pair there would leave the caret inside empty quotes the reader did not ask for.
    pub fn wrap_selection_with_pair(
        &mut self,
        open: &str,
        close: &str,
    ) -> CoreResult<Option<EditOutcome>> {
        let Some((a, b)) = self.selection().filter(|(a, b)| a != b) else {
            return Ok(None);
        };
        let start = a.0.min(b.0);
        let end = a.0.max(b.0);
        let Some(selected) = self.slice(start..end) else {
            return Ok(None);
        };
        let selected_len = selected.len();
        let replacement = format!("{open}{selected}{close}");
        let outcome = self.replace(start..end, &replacement)?;
        self.select(
            SourceOffset(start + open.len()),
            SourceOffset(start + open.len() + selected_len),
        )?;
        Ok(Some(outcome))
    }

    /// Insert a Markdown link `[label](url)` around the selection (iteration 125, item 4).
    ///
    /// `Cmd/Ctrl+K` follows the convention shared by Obsidian, Typora, Google Docs and VS Code:
    ///
    /// * a text selection becomes the label; a URL on the clipboard becomes the destination and
    ///   the caret lands after `)`, otherwise the destination is empty and the caret lands inside
    ///   `()` so the URL can be typed;
    /// * a selection that is itself a URL becomes the destination with an empty label and the caret
    ///   inside `[]`;
    /// * no selection inserts `[]()` (or `[](url)` when the clipboard holds a URL) with the caret
    ///   inside `[]`.
    ///
    /// One `replace` call, so the whole insertion is one undo step.
    pub fn insert_markdown_link(
        &mut self,
        clipboard_text: Option<&str>,
    ) -> CoreResult<EditOutcome> {
        let clipboard_url = clipboard_text
            .and_then(markdown_link_url)
            .map(str::to_owned);
        let selection = self.selection().filter(|(a, b)| a != b);
        let cursor = self.cursor_offset().0;
        let (start, end, selected) = if let Some((a, b)) = selection {
            let start = a.0.min(b.0);
            let end = a.0.max(b.0);
            let selected = self.slice(start..end).unwrap_or_default();
            (start, end, Some(selected))
        } else {
            (cursor, cursor, None)
        };
        let (replacement, caret_offset) = if let Some(selected) = selected.as_deref() {
            let trimmed = selected.trim();
            if !trimmed.is_empty() && markdown_link_url(trimmed).is_some() {
                let replacement = format!("[]({trimmed})");
                let caret = start + 1;
                (replacement, caret)
            } else if let Some(url) = clipboard_url.as_deref() {
                let replacement = format!("[{selected}]({url})");
                let caret = start + replacement.len();
                (replacement, caret)
            } else {
                let replacement = format!("[{selected}]()");
                let caret = start + selected.len() + 3;
                (replacement, caret)
            }
        } else if let Some(url) = clipboard_url.as_deref() {
            let replacement = format!("[]({url})");
            let caret = start + 1;
            (replacement, caret)
        } else {
            ("[]()".to_owned(), start + 1)
        };
        let outcome = self.replace(start..end, &replacement)?;
        self.set_cursor(SourceOffset(caret_offset.min(self.rope.len())), false)?;
        Ok(outcome)
    }

    /// Toggle an inline Markdown wrapper around the selection, or insert a paired wrapper at the
    /// caret when there is no selection. This keeps all source edits in the editor adapter so the
    /// UI never mutates UTF-8 byte ranges directly.
    pub fn toggle_markdown_wrap(&mut self, marker: &str) -> CoreResult<EditOutcome> {
        if marker.is_empty() {
            return Err(CoreError::InvalidOffset {
                offset: self.cursor.offset(),
                len: self.rope.len(),
            });
        }
        let source = self.source();
        if let Some((a, b)) = self.selection().filter(|(a, b)| a != b) {
            let start = a.0.min(b.0);
            let end = a.0.max(b.0);
            let selected = &source[start..end];

            if selected.len() >= marker.len() * 2
                && selected.starts_with(marker)
                && selected.ends_with(marker)
            {
                let inner = &selected[marker.len()..selected.len() - marker.len()];
                let inner_len = inner.len();
                let outcome = self.replace(start..end, inner)?;
                self.select(SourceOffset(start), SourceOffset(start + inner_len))?;
                return Ok(outcome);
            }

            if start >= marker.len()
                && source[..start].ends_with(marker)
                && source[end..].starts_with(marker)
            {
                let expanded_start = start - marker.len();
                let expanded_end = end + marker.len();
                let selected = selected.to_owned();
                let selected_len = selected.len();
                let outcome = self.replace(expanded_start..expanded_end, &selected)?;
                self.select(
                    SourceOffset(expanded_start),
                    SourceOffset(expanded_start + selected_len),
                )?;
                return Ok(outcome);
            }

            let replacement = format!("{marker}{selected}{marker}");
            let outcome = self.replace(start..end, &replacement)?;
            self.select(
                SourceOffset(start + marker.len()),
                SourceOffset(start + marker.len() + selected.len()),
            )?;
            return Ok(outcome);
        }

        let cursor = self.cursor.offset();
        if cursor >= marker.len()
            && source[..cursor].ends_with(marker)
            && source[cursor..].starts_with(marker)
        {
            let start = cursor - marker.len();
            let outcome = self.replace(start..cursor + marker.len(), "")?;
            self.set_cursor(SourceOffset(start), false)?;
            return Ok(outcome);
        }

        let pair = format!("{marker}{marker}");
        let outcome = self.replace(cursor..cursor, &pair)?;
        self.set_cursor(SourceOffset(cursor + marker.len()), false)?;
        Ok(outcome)
    }

    /// Toggle a fenced Markdown code block around the current source line or every physical line
    /// touched by the selection. If the target is already inside a fenced code block, remove that
    /// block's fences instead. The whole operation is one editor transaction/Undo step.
    pub fn toggle_markdown_code_block(&mut self) -> CoreResult<EditOutcome> {
        let source = self.source();
        let (selection_start, selection_end, had_selection) =
            self.selection().filter(|(a, b)| a != b).map_or_else(
                || {
                    let cursor = self.cursor.offset();
                    (cursor, cursor, false)
                },
                |(a, b)| (a.0.min(b.0), a.0.max(b.0), true),
            );
        let line_start = source[..selection_start]
            .rfind('\n')
            .map_or(0, |index| index + 1);
        let end_anchor = if selection_end > selection_start
            && source.as_bytes().get(selection_end.saturating_sub(1)) == Some(&b'\n')
        {
            selection_end - 1
        } else {
            selection_end
        };
        let line_end = source[end_anchor..]
            .find('\n')
            .map_or(source.len(), |index| end_anchor + index);

        if let Some(fenced) = fenced_code_container(&source, line_start, line_end) {
            let body = source[fenced.body_start..fenced.body_end].to_owned();
            let old_cursor = self.cursor.offset();
            let outcome = self.replace(fenced.range.clone(), &body)?;
            if had_selection {
                let selection_end = fenced.range.start + body.trim_end_matches('\n').len();
                self.select(
                    SourceOffset(fenced.range.start),
                    SourceOffset(selection_end),
                )?;
            } else {
                let mapped = if old_cursor <= fenced.body_start {
                    fenced.range.start
                } else if old_cursor >= fenced.body_end {
                    fenced.range.start + body.trim_end_matches('\n').len()
                } else {
                    fenced.range.start + old_cursor.saturating_sub(fenced.body_start)
                };
                self.set_cursor(
                    SourceOffset(mapped.min(fenced.range.start + body.len())),
                    false,
                )?;
            }
            return Ok(outcome);
        }

        let original = &source[line_start..line_end];
        let replacement = format!("```\n{original}\n```");
        let old_cursor = self.cursor.offset();
        let outcome = self.replace(line_start..line_end, &replacement)?;
        let body_start = line_start + 4;
        if had_selection {
            self.select(
                SourceOffset(body_start),
                SourceOffset(body_start + original.len()),
            )?;
        } else {
            let relative = old_cursor.saturating_sub(line_start).min(original.len());
            self.set_cursor(SourceOffset(body_start + relative), false)?;
        }
        Ok(outcome)
    }

    /// Toggle a Markdown ATX heading on the current line or every line touched by the selection.
    pub fn toggle_markdown_heading(&mut self, level: usize) -> CoreResult<EditOutcome> {
        let level = level.clamp(1, 6);
        let source = self.source();
        let (selection_start, selection_end, had_selection) =
            self.selection().filter(|(a, b)| a != b).map_or_else(
                || {
                    let cursor = self.cursor.offset();
                    (cursor, cursor, false)
                },
                |(a, b)| (a.0.min(b.0), a.0.max(b.0), true),
            );
        let line_start = source[..selection_start]
            .rfind('\n')
            .map_or(0, |index| index + 1);
        let end_anchor = if selection_end > selection_start
            && source.as_bytes().get(selection_end.saturating_sub(1)) == Some(&b'\n')
        {
            selection_end - 1
        } else {
            selection_end
        };
        let line_end = source[end_anchor..]
            .find('\n')
            .map_or(source.len(), |index| end_anchor + index);
        let original = &source[line_start..line_end];
        let desired = "#".repeat(level) + " ";
        let mut replacement = String::with_capacity(original.len() + desired.len());
        for (index, line) in original.split('\n').enumerate() {
            if index > 0 {
                replacement.push('\n');
            }
            let existing = markdown_heading_prefix_len(line);
            if existing == Some(desired.len()) {
                replacement.push_str(&line[desired.len()..]);
            } else {
                replacement.push_str(&desired);
                replacement.push_str(existing.map_or(line, |prefix| &line[prefix..]));
            }
        }

        let old_cursor = self.cursor.offset();
        let outcome = self.replace(line_start..line_end, &replacement)?;
        if had_selection {
            self.select(
                SourceOffset(line_start),
                SourceOffset(line_start + replacement.len()),
            )?;
        } else {
            let relative = old_cursor.saturating_sub(line_start);
            let old_prefix = markdown_heading_prefix_len(original).unwrap_or(0);
            let new_prefix = markdown_heading_prefix_len(&replacement).unwrap_or(0);
            let adjusted = if relative >= old_prefix {
                relative.saturating_sub(old_prefix) + new_prefix
            } else {
                new_prefix
            };
            self.set_cursor(
                SourceOffset(line_start + adjusted.min(replacement.len())),
                false,
            )?;
        }
        Ok(outcome)
    }

    /// Apply a sorted, non-overlapping source edit plan as exactly one undoable transaction.
    ///
    /// This is the generic safety seam used by optional document transforms. Callers must bind
    /// a proposal to the revision it was computed from; stale proposals never get rebased.
    pub fn apply_batch_as_transaction(
        &mut self,
        expected_revision: Revision,
        edits: &[SourceTextEdit],
    ) -> Result<Option<EditOutcome>, BatchEditError> {
        self.finish_composition();
        let current = self.revision();
        if current != expected_revision {
            return Err(BatchEditError::StaleRevision {
                expected: expected_revision,
                current,
            });
        }
        if edits.is_empty() {
            return Ok(None);
        }

        let source = self.source();
        let mut previous_end = 0usize;
        let mut replacement_len = source.len();
        for edit in edits {
            let start = edit.range.start.0;
            let end = edit.range.end.0;
            if start > end || end > source.len() {
                return Err(BatchEditError::InvalidRange {
                    start,
                    end,
                    len: source.len(),
                });
            }
            if !source.is_char_boundary(start) || !source.is_char_boundary(end) {
                return Err(BatchEditError::InvalidUtf8Boundary { start, end });
            }
            if start < previous_end {
                return Err(BatchEditError::OverlapOrUnsorted { start });
            }
            previous_end = end;
            replacement_len = replacement_len
                .saturating_sub(end - start)
                .saturating_add(edit.replacement.len());
        }

        let map_offset = |offset: usize| -> usize {
            let mut shift: isize = 0;
            for edit in edits {
                let start = edit.range.start.0;
                let end = edit.range.end.0;
                if offset < start {
                    break;
                }
                if offset <= end {
                    let mapped = start.saturating_add(edit.replacement.len());
                    return mapped.saturating_add_signed(shift);
                }
                shift += edit.replacement.len() as isize - (end - start) as isize;
            }
            offset.saturating_add_signed(shift)
        };
        let old_cursor = self.cursor.offset();
        let old_selection = self
            .selection()
            .filter(|(start, end)| start != end)
            .map(|(start, end)| (start.0, end.0));

        let mut transformed = String::with_capacity(replacement_len);
        let mut at = 0usize;
        for edit in edits {
            transformed.push_str(&source[at..edit.range.start.0]);
            transformed.push_str(&edit.replacement);
            at = edit.range.end.0;
        }
        transformed.push_str(&source[at..]);
        if transformed == source {
            return Ok(None);
        }

        let outcome = self
            .replace_impl(0..source.len(), &transformed, true)
            .map_err(|error| BatchEditError::Editor(error.to_string()))?;
        if let Some((start, end)) = old_selection {
            self.select(
                SourceOffset(map_offset(start)),
                SourceOffset(map_offset(end)),
            )
            .map_err(|error| BatchEditError::Editor(error.to_string()))?;
        } else {
            self.set_cursor(SourceOffset(map_offset(old_cursor)), false)
                .map_err(|error| BatchEditError::Editor(error.to_string()))?;
        }
        Ok(Some(outcome))
    }

    /// True while an IME marked-text composition is open.
    ///
    /// A composition owns the buffer until it commits, so a caller that is about to edit has to ask
    /// this *before* it changes anything: [`Self::apply_ranged_edits_as_transaction`] refuses with
    /// [`RangedEditError::CompositionActive`] rather than silently committing the composition the way
    /// [`Self::replace`] does.
    #[must_use]
    pub fn is_composing(&self) -> bool {
        self.composition_undo.is_some()
    }

    /// Apply a set of guarded replacements as one undoable transaction over the **smallest span that
    /// contains them all** (handbook §8.2, decision D12).
    ///
    /// Why this exists next to [`Self::apply_batch_as_transaction`]: that path replaces
    /// `0..source.len()`, and `rebase_source_ranges_after_edit` drops every range that intersects the
    /// replaced region — so a spelling correction routed through it would wipe the whole document's
    /// highlight. Here the replaced region is `first.start..last.end`, so highlight outside it
    /// survives untouched.
    ///
    /// The guard is the **exact text**, not a revision: a revision changes on every keystroke, while
    /// "the text under this range is still what I computed the correction from" is precisely the
    /// condition under which the correction is still valid.
    ///
    /// Checks run in a fixed order and none of them mutates: composition, empty list, ordering,
    /// UTF-8 boundaries, then each guard. On any error the document is untouched.
    pub fn apply_ranged_edits_as_transaction(
        &mut self,
        edits: &[GuardedEdit],
    ) -> Result<Option<EditOutcome>, RangedEditError> {
        // 1. Composition. Checked first and *not* committed: committing here would make a refused
        //    correction silently finish the user's IME session.
        if self.is_composing() {
            return Err(RangedEditError::CompositionActive);
        }
        if edits.is_empty() {
            return Err(RangedEditError::Empty);
        }

        let source = self.source();
        let mut previous_end = 0usize;
        for (index, edit) in edits.iter().enumerate() {
            let start = edit.range.start.0;
            let end = edit.range.end.0;
            if start > end || start < previous_end {
                return Err(RangedEditError::Unordered);
            }
            if end > source.len()
                || !source.is_char_boundary(start)
                || !source.is_char_boundary(end)
            {
                return Err(RangedEditError::InvalidBoundary { index });
            }
            previous_end = end;
        }
        for (index, edit) in edits.iter().enumerate() {
            if source[edit.range.start.0..edit.range.end.0] != edit.expected {
                return Err(RangedEditError::GuardMismatch { index });
            }
        }

        let first = edits[0].range.start.0;
        let last = edits[edits.len() - 1].range.end.0;
        let mut replacement = String::with_capacity(last - first);
        let mut at = first;
        for edit in edits {
            replacement.push_str(&source[at..edit.range.start.0]);
            replacement.push_str(&edit.replacement);
            at = edit.range.end.0;
        }
        replacement.push_str(&source[at..last]);

        if replacement == source[first..last] {
            // Every guard matched and nothing would move: not an error, and not an edit.
            return Ok(None);
        }

        let new_span_len = replacement.len();
        let old_cursor = self.cursor.offset();
        let old_selection = self
            .selection()
            .filter(|(start, end)| start != end)
            .map(|(start, end)| (start.0, end.0));
        // A position before the span does not move; a position inside it goes to the end of the
        // replacement; a position after it shifts by the size difference. `replace_impl` would do
        // this through the rope delta, but it puts the caret at the end of the replacement
        // unconditionally — and handbook §5.2.1 says a caret *outside* the window must not move.
        let map_offset = |offset: usize| -> usize {
            if offset <= first {
                offset
            } else if offset < last {
                first + new_span_len
            } else {
                offset - (last - first) + new_span_len
            }
        };

        let outcome = self
            .replace_impl(first..last, &replacement, true)
            .map_err(|_| RangedEditError::InvalidBoundary {
                index: edits.len() - 1,
            })?;
        if let Some((start, end)) = old_selection {
            self.select(
                SourceOffset(map_offset(start)),
                SourceOffset(map_offset(end)),
            )
            .map_err(|_| RangedEditError::InvalidBoundary {
                index: edits.len() - 1,
            })?;
        } else {
            self.set_cursor(SourceOffset(map_offset(old_cursor)), false)
                .map_err(|_| RangedEditError::InvalidBoundary {
                    index: edits.len() - 1,
                })?;
        }
        Ok(Some(outcome))
    }

    /// Replace the complete document as one undoable editor transaction.
    pub fn replace_all_as_transaction(&mut self, text: &str) -> CoreResult<EditOutcome> {
        let len = self.rope.len();
        self.replace(0..len, text)
    }

    pub fn replace(&mut self, range: Range<usize>, text: &str) -> CoreResult<EditOutcome> {
        self.finish_composition();
        self.break_undo_group();
        self.replace_impl(range, text, true)
    }

    /// Replace the current IME marked-text range without creating one undo record per platform
    /// composition update. The first call snapshots the document; `finish_composition` turns the
    /// whole composition into one undoable transaction.
    pub fn replace_composing(
        &mut self,
        range: Range<usize>,
        text: &str,
    ) -> CoreResult<EditOutcome> {
        // Validate before mutating composition/redo bookkeeping. Platform IME callbacks can carry
        // stale ranges across a document/layout transition; a rejected callback must be inert.
        self.validate_offset(range.start)?;
        self.validate_offset(range.end)?;
        if range.start > range.end {
            return Err(CoreError::InvalidOffset {
                offset: range.start,
                len: self.rope.len(),
            });
        }
        if self.composition_undo.is_none() {
            self.composition_undo = Some((self.rope.clone(), snapshot_cursor(&self.cursor)));
            self.redo.clear();
        }
        self.replace_impl(range, text, false)
    }

    /// Commit the current platform IME composition to the normal undo history.
    pub fn finish_composition(&mut self) {
        let Some(snapshot) = self.composition_undo.take() else {
            return;
        };
        self.undo.push(snapshot);
        if self.undo.len() > UNDO_HISTORY_LIMIT {
            self.undo.remove(0);
        }
        self.undo_group = None;
    }

    /// Replace the final marked-text range and close the composition as a single undo group.
    pub fn replace_and_finish_composition(
        &mut self,
        range: Range<usize>,
        text: &str,
    ) -> CoreResult<EditOutcome> {
        if self.composition_undo.is_some() {
            let outcome = self.replace_impl(range, text, false)?;
            self.finish_composition();
            Ok(outcome)
        } else {
            self.break_undo_group();
            self.replace_impl(range, text, true)
        }
    }

    fn replace_impl(
        &mut self,
        range: Range<usize>,
        text: &str,
        record_undo: bool,
    ) -> CoreResult<EditOutcome> {
        self.break_undo_group();
        self.replace_impl_with_group(range, text, record_undo, None)
    }

    /// Apply one edit and record undo history, optionally coalescing it into the live typing burst.
    ///
    /// `group` is `Some` only for a single typed character or a single-grapheme deletion. The edit
    /// joins the top snapshot when the kind matches, the time since the previous edit is within
    /// [`UNDO_COALESCE_WINDOW`], and the edit is contiguous with the burst (typing continues at the
    /// burst's end; backspace continues before its start; delete-forward stays at its start).
    fn replace_impl_with_group(
        &mut self,
        range: Range<usize>,
        text: &str,
        record_undo: bool,
        group: Option<UndoGroupKind>,
    ) -> CoreResult<EditOutcome> {
        self.validate_offset(range.start)?;
        self.validate_offset(range.end)?;
        if range.start > range.end {
            return Err(CoreError::InvalidOffset {
                offset: range.start,
                len: self.rope.len(),
            });
        }
        let base_len = self.rope.len();
        let delta = RopeDelta::simple_edit(range.clone(), Rope::from(text), base_len);
        let new_cursor = range.start + text.len();
        let now = Instant::now();
        if !record_undo {
            self.rope = delta.apply(&self.rope);
            self.cursor.apply_delta(&delta);
            self.move_cursor(new_cursor, false, false);
            self.revision.0 = self.revision.0.wrapping_add(1);
            return Ok(EditOutcome {
                revision: self.revision,
                old_range: SourceOffset(range.start)..SourceOffset(range.end),
                new_range: SourceOffset(range.start)..SourceOffset(new_cursor),
                delta,
            });
        }
        let coalesce = group.is_some_and(|kind| {
            self.undo_group.is_some_and(|active| {
                active.kind == kind
                    && now.saturating_duration_since(active.at) <= UNDO_COALESCE_WINDOW
                    && now.saturating_duration_since(active.started) < UNDO_GROUP_MAX_AGE
                    && match kind {
                        UndoGroupKind::Insert => {
                            range.start == active.end && range.start == self.cursor.offset()
                        }
                        UndoGroupKind::Backspace => range.end == active.start,
                        UndoGroupKind::DeleteForward => {
                            range.start == active.start && self.cursor.offset() == active.start
                        }
                    }
            })
        });
        if coalesce {
            if let Some(active) = self.undo_group.as_mut() {
                active.at = now;
                match active.kind {
                    UndoGroupKind::Insert => active.end = new_cursor,
                    UndoGroupKind::Backspace => active.start = range.start,
                    UndoGroupKind::DeleteForward => {}
                }
            }
        } else {
            self.undo
                .push((self.rope.clone(), snapshot_cursor(&self.cursor)));
            if self.undo.len() > UNDO_HISTORY_LIMIT {
                self.undo.remove(0);
            }
            self.redo.clear();
            self.undo_group = group.map(|kind| ActiveUndoGroup {
                kind,
                start: range.start,
                end: new_cursor,
                started: now,
                at: now,
            });
        }
        self.rope = delta.apply(&self.rope);
        self.cursor.apply_delta(&delta);
        self.move_cursor(new_cursor, false, false);
        self.revision.0 = self.revision.0.wrapping_add(1);
        Ok(EditOutcome {
            revision: self.revision,
            old_range: SourceOffset(range.start)..SourceOffset(range.end),
            new_range: SourceOffset(range.start)..SourceOffset(new_cursor),
            delta,
        })
    }

    pub fn undo(&mut self) -> bool {
        self.finish_composition();
        self.break_undo_group();
        let Some(previous) = self.undo.pop() else {
            return false;
        };
        self.redo
            .push((self.rope.clone(), snapshot_cursor(&self.cursor)));
        self.rope = previous.0;
        self.cursor = previous.1;
        self.revision.0 = self.revision.0.wrapping_add(1);
        true
    }

    pub fn redo(&mut self) -> bool {
        self.finish_composition();
        self.break_undo_group();
        let Some(next) = self.redo.pop() else {
            return false;
        };
        self.undo
            .push((self.rope.clone(), snapshot_cursor(&self.cursor)));
        self.rope = next.0;
        self.cursor = next.1;
        self.revision.0 = self.revision.0.wrapping_add(1);
        true
    }

    pub(crate) fn utf16_units_to(&self, offset: usize) -> CoreResult<usize> {
        self.validate_offset(offset)?;
        Ok(self.rope.count::<Utf16CodeUnitsMetric>(offset))
    }

    pub(crate) fn byte_offset_for_utf16(&self, offset: usize) -> CoreResult<usize> {
        let total = self.rope.count::<Utf16CodeUnitsMetric>(self.rope.len());
        if offset > total {
            return Err(CoreError::InvalidOffset { offset, len: total });
        }
        let byte_offset = self.rope.count_base_units::<Utf16CodeUnitsMetric>(offset);
        if self.rope.count::<Utf16CodeUnitsMetric>(byte_offset) != offset {
            return Err(CoreError::InvalidOffset { offset, len: total });
        }
        Ok(byte_offset)
    }

    pub(crate) fn point_for_offset(&self, offset: usize) -> CoreResult<(usize, usize)> {
        self.validate_offset(offset)?;
        let row = self.rope.line_of_offset(offset);
        let line_start = self.rope.offset_of_line(row);
        Ok((row, offset - line_start))
    }

    fn validate_offset(&self, offset: usize) -> CoreResult<()> {
        if offset > self.rope.len() || !self.rope.is_codepoint_boundary(offset) {
            return Err(CoreError::InvalidOffset {
                offset,
                len: self.rope.len(),
            });
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
struct FencedCodeContainer {
    range: Range<usize>,
    body_start: usize,
    body_end: usize,
}

fn fenced_code_container(
    source: &str,
    target_start: usize,
    target_end: usize,
) -> Option<FencedCodeContainer> {
    let mut open: Option<(usize, usize, u8, usize)> = None;
    let mut byte = 0usize;
    for raw_with_newline in source.split_inclusive('\n') {
        let raw = raw_with_newline
            .strip_suffix('\n')
            .unwrap_or(raw_with_newline);
        let line_start = byte;
        let line_end = line_start + raw.len();
        let line_end_with_newline = byte + raw_with_newline.len();
        if let Some((open_start, body_start, marker, width)) = open {
            if markdown_fence_marker(raw).is_some_and(|(candidate, candidate_width)| {
                candidate == marker
                    && candidate_width >= width
                    && markdown_fence_is_closing(raw, candidate, candidate_width)
            }) {
                if target_start >= open_start && target_end <= line_end {
                    return Some(FencedCodeContainer {
                        range: open_start..line_end_with_newline,
                        body_start,
                        body_end: line_start,
                    });
                }
                open = None;
            }
        } else if let Some((marker, width)) = markdown_fence_marker(raw)
            && markdown_fence_is_opening(raw, marker, width)
        {
            open = Some((line_start, line_end_with_newline, marker, width));
        }
        byte = line_end_with_newline;
    }
    None
}

fn markdown_fence_marker(line: &str) -> Option<(u8, usize)> {
    let trimmed = line.trim_start_matches([' ', '\t']);
    let marker = *trimmed.as_bytes().first()?;
    if !matches!(marker, b'`' | b'~') {
        return None;
    }
    let width = trimmed
        .as_bytes()
        .iter()
        .take_while(|byte| **byte == marker)
        .count();
    (width >= 3).then_some((marker, width))
}

fn markdown_fence_is_opening(line: &str, marker: u8, width: usize) -> bool {
    let trimmed = line.trim_start_matches([' ', '\t']);
    let info = trimmed.get(width..).unwrap_or_default();
    marker != b'`' || !info.contains('`')
}

fn markdown_fence_is_closing(line: &str, marker: u8, width: usize) -> bool {
    let trimmed = line.trim_start_matches([' ', '\t']);
    trimmed
        .as_bytes()
        .iter()
        .take_while(|byte| **byte == marker)
        .count()
        == width
        && trimmed.get(width..).unwrap_or_default().trim().is_empty()
}

/// A single-line link destination taken from the clipboard or from a selected URL.
///
/// Conservative on purpose: ordinary prose on the clipboard must not become the destination of
/// `Cmd+K` when the writer only means to turn the selected text into an empty `[]()`. Explicit
/// schemes are accepted, and a `www.` host is accepted because browsers copy it that way.
fn markdown_link_url(text: &str) -> Option<&str> {
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.len() > 2048 {
        return None;
    }
    if trimmed.chars().any(char::is_whitespace) {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    let has_scheme = [
        "http://",
        "https://",
        "mailto:",
        "tel:",
        "ftp://",
        "obsidian://",
        "file://",
        "zotero://",
    ]
    .iter()
    .any(|prefix| lower.starts_with(prefix));
    (has_scheme || lower.starts_with("www.")).then_some(trimmed)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SelectionCharClass {
    Word,
    Whitespace,
    Punctuation,
}

fn selection_char_class(ch: char) -> SelectionCharClass {
    if ch.is_alphanumeric() || ch == '_' {
        SelectionCharClass::Word
    } else if ch.is_whitespace() {
        SelectionCharClass::Whitespace
    } else {
        SelectionCharClass::Punctuation
    }
}

fn markdown_heading_prefix_len(line: &str) -> Option<usize> {
    let hashes = line.bytes().take_while(|byte| *byte == b'#').count();
    (1..=6)
        .contains(&hashes)
        .then_some(())
        .filter(|_| line.as_bytes().get(hashes) == Some(&b' '))
        .map(|_| hashes + 1)
}

#[cfg(test)]
mod batch_edit_tests {
    use super::*;

    #[test]
    fn batch_edits_apply_once_and_undo_exact_source() {
        let mut editor = EditorAdapter::new("* alpha  beta\n+ gamma\n");
        editor.set_cursor(SourceOffset(7), false).unwrap();
        let edits = vec![
            SourceTextEdit {
                range: SourceOffset(0)..SourceOffset(1),
                replacement: "-".into(),
            },
            SourceTextEdit {
                range: SourceOffset(7)..SourceOffset(9),
                replacement: " ".into(),
            },
            SourceTextEdit {
                range: SourceOffset(14)..SourceOffset(15),
                replacement: "-".into(),
            },
        ];
        let revision = editor.revision();
        let outcome = editor
            .apply_batch_as_transaction(revision, &edits)
            .unwrap()
            .expect("changed");
        assert_eq!(outcome.revision, Revision(1));
        assert_eq!(editor.source(), "- alpha beta\n- gamma\n");
        assert!(editor.undo());
        assert_eq!(editor.source(), "* alpha  beta\n+ gamma\n");
        assert_eq!(editor.cursor_offset(), SourceOffset(7));
    }

    /// Iteration 116: `Fn+←` / `Fn+→` are Home/End, and they move to the edge of the **source**
    /// line.
    ///
    /// The terminator is not a column: `End` on the first line of a two-line note must leave the
    /// caret before the newline, so the next typed character appends to that line rather than
    /// starting the next one. `Shift` extends instead of collapsing, and the last line has no
    /// terminator to stop at.
    #[test]
    fn home_and_end_move_the_caret_to_its_source_line_edges() {
        let mut editor = EditorAdapter::new("alpha beta\nsecond line\nlast");
        editor.set_cursor(SourceOffset(7), false).unwrap();
        editor.move_line_edge(false, false).unwrap();
        assert_eq!(
            editor.cursor_offset(),
            SourceOffset(10),
            "End stops before the newline"
        );
        editor.move_line_edge(true, false).unwrap();
        assert_eq!(
            editor.cursor_offset(),
            SourceOffset(0),
            "Home is the line start"
        );
        editor.move_line_edge(true, false).unwrap();
        assert_eq!(
            editor.cursor_offset(),
            SourceOffset(0),
            "Home at the start is a no-op"
        );

        // Shift extends to the edge instead of collapsing a selection.
        editor.set_cursor(SourceOffset(2), false).unwrap();
        editor.move_line_edge(false, true).unwrap();
        assert_eq!(
            editor.selection(),
            Some((SourceOffset(2), SourceOffset(10)))
        );
        assert_eq!(editor.cursor_offset(), SourceOffset(10));

        // The second line still stops before its terminator; the last has none, so End is the end
        // of the document.
        editor.set_cursor(SourceOffset(12), false).unwrap();
        editor.move_line_edge(false, false).unwrap();
        assert_eq!(editor.cursor_offset(), SourceOffset(22));
        editor.set_cursor(SourceOffset(24), false).unwrap();
        editor.move_line_edge(false, false).unwrap();
        assert_eq!(editor.cursor_offset(), SourceOffset(27));
        editor.move_line_edge(true, false).unwrap();
        assert_eq!(editor.cursor_offset(), SourceOffset(23));
    }

    #[test]
    fn reload_source_advances_the_revision_and_drops_history() {
        let mut editor = EditorAdapter::new("hello");
        editor.set_cursor(SourceOffset(5), false).unwrap();
        let before = editor.revision();

        editor.reload_source("hello world\nsecond line");

        // The revision must move: `(document_id, revision)` is the identity every
        // revision-addressed cache keys on, and a reload that reused the old revision would let a
        // pre-reload snapshot answer for the post-reload content.
        assert_ne!(editor.revision(), before);
        assert_eq!(editor.source(), "hello world\nsecond line");
        // The undo stack described the buffer that no longer exists.
        assert!(!editor.undo());
        assert_eq!(editor.source(), "hello world\nsecond line");
        assert_eq!(editor.cursor_offset(), SourceOffset(0));
    }

    #[test]
    fn consecutive_reloads_keep_the_revision_monotonic() {
        let mut editor = EditorAdapter::new("one");
        let start = editor.revision();
        editor.reload_source("two");
        let first = editor.revision();
        editor.reload_source("three");
        let second = editor.revision();

        assert_eq!(first.0, start.0.wrapping_add(1));
        assert_eq!(second.0, start.0.wrapping_add(2));
        assert_eq!(editor.source(), "three");
    }

    #[test]
    fn stale_or_overlapping_batch_is_inert() {
        let mut editor = EditorAdapter::new("hello");
        let stale = [SourceTextEdit {
            range: SourceOffset(0)..SourceOffset(1),
            replacement: "H".into(),
        }];
        assert!(matches!(
            editor.apply_batch_as_transaction(Revision(99), &stale),
            Err(BatchEditError::StaleRevision { .. })
        ));
        assert_eq!(editor.source(), "hello");

        let overlap = [
            SourceTextEdit {
                range: SourceOffset(0)..SourceOffset(3),
                replacement: "x".into(),
            },
            SourceTextEdit {
                range: SourceOffset(2)..SourceOffset(4),
                replacement: "y".into(),
            },
        ];
        assert!(matches!(
            editor.apply_batch_as_transaction(editor.revision(), &overlap),
            Err(BatchEditError::OverlapOrUnsorted { .. })
        ));
        assert_eq!(editor.source(), "hello");
    }

    #[test]
    fn batch_rejects_non_utf8_boundaries() {
        let mut editor = EditorAdapter::new("aéz");
        let edits = [SourceTextEdit {
            range: SourceOffset(2)..SourceOffset(3),
            replacement: "x".into(),
        }];
        assert!(matches!(
            editor.apply_batch_as_transaction(editor.revision(), &edits),
            Err(BatchEditError::InvalidUtf8Boundary { .. })
        ));
        assert_eq!(editor.source(), "aéz");
    }

    #[test]
    fn is_thematic_break_accepts_only_commonmark_breaks() {
        for line in ["---", "- - -", "-----", "***", "* * *", "___", "  ---  "] {
            assert!(is_thematic_break(line), "{line:?} is a thematic break");
        }
        for line in [
            "",
            "--",
            "**",
            "__",
            "-*-",
            "--x",
            "***a",
            "text",
            "- - - - x",
        ] {
            assert!(!is_thematic_break(line), "{line:?} is not a thematic break");
        }
    }

    #[test]
    fn separator_lands_between_blank_lines_on_a_content_line() {
        let mut editor = EditorAdapter::new("alpha\nbeta\n");
        editor.set_cursor(SourceOffset(5), false).unwrap();

        let outcome = editor
            .insert_markdown_separator()
            .unwrap()
            .expect("changed");

        // One blank line above and one below: the only shape CommonMark reads as a break in every
        // context, and the shape the writer asked for. The line's own newline already terminates
        // whatever follows, so the suffix must not add a second blank line.
        assert_eq!(editor.source(), "alpha\n\n---\n\nbeta\n");
        assert_eq!(outcome.revision, Revision(1));
        // The caret ends on the break line, ready for the next keystroke.
        assert_eq!(editor.cursor_offset(), SourceOffset(10));
        assert!(editor.undo());
        assert_eq!(editor.source(), "alpha\nbeta\n");
    }

    #[test]
    fn separator_reuses_an_existing_blank_line_instead_of_stacking_one() {
        let mut editor = EditorAdapter::new("alpha\n\nbeta\n");
        editor.set_cursor(SourceOffset(6), false).unwrap();

        editor
            .insert_markdown_separator()
            .unwrap()
            .expect("changed");

        assert_eq!(editor.source(), "alpha\n\n---\n\nbeta\n");
    }

    #[test]
    fn separator_adds_no_blank_line_when_the_neighbourhood_already_has_one() {
        // alpha, blank, blank, beta -- the caret sits on the first blank line, which is the line
        // that becomes the rule. Both sides already own a blank line, so the command must add none.
        let mut editor = EditorAdapter::new("alpha\n\n\nbeta\n");
        editor.set_cursor(SourceOffset(6), false).unwrap();

        editor
            .insert_markdown_separator()
            .unwrap()
            .expect("changed");

        assert_eq!(editor.source(), "alpha\n\n---\n\nbeta\n");
    }

    #[test]
    fn separator_closes_a_document_that_has_no_trailing_newline() {
        let mut editor = EditorAdapter::new("alpha");
        editor.set_cursor(SourceOffset(5), false).unwrap();

        editor
            .insert_markdown_separator()
            .unwrap()
            .expect("changed");

        // The break still ends the file with exactly one newline, so the file stays a valid
        // Markdown document rather than gaining a dangling empty last line.
        assert_eq!(editor.source(), "alpha\n\n---\n");
    }

    #[test]
    fn separator_replaces_a_non_empty_selection_with_the_break_alone() {
        let mut editor = EditorAdapter::new("alpha\nbeta\n");
        editor.select(SourceOffset(6), SourceOffset(10)).unwrap();

        editor
            .insert_markdown_separator()
            .unwrap()
            .expect("changed");

        // "turn this into a rule" means the selected text becomes the rule, not that the rule is
        // inserted next to it.
        assert_eq!(editor.source(), "alpha\n---\n");
        assert_eq!(editor.cursor_offset(), SourceOffset(9));
    }

    #[test]
    fn separator_is_inert_on_a_line_that_already_holds_a_break() {
        let mut editor = EditorAdapter::new("alpha\n- - -\nbeta\n");
        editor.set_cursor(SourceOffset(8), false).unwrap();

        assert!(editor.insert_markdown_separator().unwrap().is_none());
        assert_eq!(editor.source(), "alpha\n- - -\nbeta\n");
        assert_eq!(editor.revision(), Revision(0));
    }
}

#[cfg(test)]
mod cursor_history_tests {
    use super::*;

    #[test]
    fn selection_history_is_bounded_and_undo_snapshots_drop_it() {
        let mut editor = EditorAdapter::new("alpha beta gamma\n");
        for i in 0..400 {
            let at = i % 5;
            editor.set_cursor(SourceOffset(at), false).unwrap();
            editor.replace(at..at, "x").unwrap();
        }
        assert!(
            editor.cursor.history_selections.len() <= CURSOR_HISTORY_LIMIT,
            "live selection history grew to {}",
            editor.cursor.history_selections.len()
        );
        assert!(
            editor
                .undo
                .iter()
                .all(|(_, cursor)| cursor.history_selections.is_empty()),
            "an undo snapshot copied the selection history"
        );
    }

    #[test]
    fn undo_restores_caret_and_source_after_a_typed_edit() {
        let mut editor = EditorAdapter::new("abc\n");
        editor.set_cursor(SourceOffset(1), false).unwrap();
        editor.replace(1..1, "X").unwrap();
        assert_eq!(editor.source(), "aXbc\n");
        assert_eq!(editor.cursor_offset(), SourceOffset(2));
        assert!(editor.undo());
        assert_eq!(editor.source(), "abc\n");
        assert_eq!(editor.cursor_offset(), SourceOffset(1));
    }
    /// Age the live typing burst so the next edit is treated as a new step.
    fn age_undo_group(editor: &mut EditorAdapter) {
        if let Some(group) = editor.undo_group.as_mut() {
            group.at = Instant::now() - UNDO_COALESCE_WINDOW - Duration::from_millis(1);
        }
    }

    #[test]
    fn typed_characters_in_one_burst_share_a_single_undo_snapshot() {
        let mut editor = EditorAdapter::new("");
        for ch in ["a", "b", "c"] {
            editor.insert(ch).unwrap();
        }
        assert_eq!(editor.source(), "abc");
        assert_eq!(editor.cursor_offset(), SourceOffset(3));
        assert!(editor.undo());
        assert_eq!(editor.source(), "");
        assert_eq!(editor.cursor_offset(), SourceOffset(0));
        assert!(!editor.undo(), "the burst was one snapshot, not three");
        assert!(editor.redo());
        assert_eq!(editor.source(), "abc");
    }

    #[test]
    fn a_pause_longer_than_the_window_starts_a_new_undo_snapshot() {
        let mut editor = EditorAdapter::new("");
        editor.insert("a").unwrap();
        age_undo_group(&mut editor);
        editor.insert("b").unwrap();
        assert_eq!(editor.source(), "ab");
        assert!(editor.undo());
        assert_eq!(editor.source(), "a");
        assert!(editor.undo());
        assert_eq!(editor.source(), "");
    }

    #[test]
    fn switching_between_typing_and_backspace_starts_a_new_step() {
        let mut editor = EditorAdapter::new("");
        editor.insert("a").unwrap();
        editor.insert("b").unwrap();
        editor.backspace().unwrap();
        assert_eq!(editor.source(), "a");
        assert!(editor.undo());
        assert_eq!(editor.source(), "ab");
        assert!(editor.undo());
        assert_eq!(editor.source(), "");
    }

    #[test]
    fn repeated_backspace_in_one_burst_is_one_undo_step() {
        let mut editor = EditorAdapter::new("abcd");
        editor.set_cursor(SourceOffset(4), false).unwrap();
        editor.backspace().unwrap();
        editor.backspace().unwrap();
        assert_eq!(editor.source(), "ab");
        assert!(editor.undo());
        assert_eq!(editor.source(), "abcd");
        assert_eq!(editor.cursor_offset(), SourceOffset(4));
    }

    #[test]
    fn caret_movement_newline_and_paste_close_the_typing_burst() {
        let mut editor = EditorAdapter::new("");
        editor.insert("a").unwrap();
        editor.move_grapheme(false, false).unwrap();
        editor.insert("b").unwrap();
        assert_eq!(editor.source(), "ba");
        assert!(editor.undo());
        assert_eq!(editor.source(), "a");
        assert!(editor.undo());
        assert_eq!(editor.source(), "");

        let mut editor = EditorAdapter::new("");
        editor.insert("a").unwrap();
        editor.insert("\n").unwrap();
        editor.insert("b").unwrap();
        assert!(editor.undo());
        assert_eq!(editor.source(), "a\n");
        assert!(editor.undo());
        assert_eq!(editor.source(), "a");
        assert!(editor.undo());
        assert_eq!(editor.source(), "");

        let mut editor = EditorAdapter::new("");
        editor.insert("paste").unwrap();
        editor.insert("x").unwrap();
        assert!(editor.undo());
        assert_eq!(editor.source(), "paste");
        assert!(editor.undo());
        assert_eq!(editor.source(), "");
    }

    #[test]
    fn platform_typing_uses_the_grouped_insert_path() {
        let mut editor = EditorAdapter::new("");
        for ch in ["a", "b", "c"] {
            let caret = editor.cursor_offset().0;
            editor.replace_platform_input(caret..caret, ch).unwrap();
        }
        assert_eq!(editor.source(), "abc");
        assert!(editor.undo());
        assert_eq!(editor.source(), "");
    }

    #[test]
    fn a_continuous_burst_splits_after_the_maximum_group_age() {
        let mut editor = EditorAdapter::new("");
        editor.insert("a").unwrap();
        editor.insert("b").unwrap();
        // Pretend the burst started three seconds ago while the last edit was a moment ago.
        if let Some(group) = editor.undo_group.as_mut() {
            group.started = Instant::now() - UNDO_GROUP_MAX_AGE - Duration::from_millis(1);
        }
        editor.insert("c").unwrap();
        assert_eq!(editor.source(), "abc");
        assert!(editor.undo());
        assert_eq!(editor.source(), "ab");
        assert!(editor.undo());
        assert_eq!(editor.source(), "");
    }

    #[test]
    fn markdown_link_uses_selection_and_clipboard_url() {
        let mut editor = EditorAdapter::new("see docs here");
        editor.select(SourceOffset(4), SourceOffset(8)).unwrap();
        editor
            .insert_markdown_link(Some("https://example.com"))
            .unwrap();
        assert_eq!(editor.source(), "see [docs](https://example.com) here");
        assert_eq!(
            editor.cursor_offset(),
            SourceOffset("see [docs](https://example.com)".len())
        );
        assert!(editor.undo());
        assert_eq!(editor.source(), "see docs here");
    }

    #[test]
    fn markdown_link_leaves_caret_inside_empty_destination_without_url() {
        let mut editor = EditorAdapter::new("docs");
        editor.select(SourceOffset(0), SourceOffset(4)).unwrap();
        editor.insert_markdown_link(None).unwrap();
        assert_eq!(editor.source(), "[docs]()");
        assert_eq!(editor.cursor_offset(), SourceOffset(7));
    }

    #[test]
    fn markdown_link_moves_a_selected_url_into_the_destination() {
        let mut editor = EditorAdapter::new("https://example.com");
        editor.select(SourceOffset(0), SourceOffset(19)).unwrap();
        editor.insert_markdown_link(None).unwrap();
        assert_eq!(editor.source(), "[](https://example.com)");
        assert_eq!(editor.cursor_offset(), SourceOffset(1));
    }

    #[test]
    fn markdown_link_at_an_empty_caret_uses_a_clipboard_url() {
        let mut editor = EditorAdapter::new("");
        editor
            .insert_markdown_link(Some("  https://example.com  "))
            .unwrap();
        assert_eq!(editor.source(), "[](https://example.com)");
        assert_eq!(editor.cursor_offset(), SourceOffset(1));
        let mut editor = EditorAdapter::new("");
        editor.insert_markdown_link(Some("plain words")).unwrap();
        assert_eq!(editor.source(), "[]()");
        assert_eq!(editor.cursor_offset(), SourceOffset(1));
    }

    #[test]
    fn delete_forward_in_one_burst_is_one_undo_step_and_breaks_after_a_pause() {
        let mut editor = EditorAdapter::new("abcd");
        editor.set_cursor(SourceOffset(0), false).unwrap();
        editor.delete_forward().unwrap();
        editor.delete_forward().unwrap();
        assert_eq!(editor.source(), "cd");
        age_undo_group(&mut editor);
        editor.delete_forward().unwrap();
        assert_eq!(editor.source(), "d");
        assert!(editor.undo());
        assert_eq!(editor.source(), "cd");
        assert!(editor.undo());
        assert_eq!(editor.source(), "abcd");
    }
}
