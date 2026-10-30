//! Pure source edits for the rendered table's add-row / add-column controls (iteration 102, item 4c).
//!
//! A rendered table is a projection of pipe-table source. Adding a row or a column therefore *is*
//! a source edit, and the only honest way to make it is a guarded transaction over the exact lines
//! the projection called a table: no line outside the table is touched, and a stale projection is
//! refused rather than rewriting whatever moved into its offsets.
//!
//! This module owns the text shape only. The window owns the editor, the undo record and the
//! re-projection; the tests below drive the same functions the window calls.

use super::table_keys::TableKey;
use super::*;
use inkvault_core::document::GuardedEdit;

/// One source line of a rendered table, as the projection named it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct TableLine {
    pub range: Range<usize>,
    pub kind: MarkdownTableRowKind,
    pub columns: usize,
}

/// The edits that append one empty column to every row of `lines`.
///
/// The new cell is left-aligned: its delimiter cell is `---`. A row that ends with `|` gains
/// `  |` (which is how `| a | b |` becomes `| a | b |  |`); a row written without the outer pipe
/// gains ` *  |` shape that still leaves an empty cell after the splitter's trailing-empty rule.
/// The separator row gains a delimiter cell rather than an empty one, or the table would stop
/// being a table the moment it was edited.
pub(super) fn add_column_edits(source: &str, lines: &[TableLine]) -> Vec<GuardedEdit> {
    let mut edits = Vec::with_capacity(lines.len());
    for line in lines {
        let Some(text) = source.get(line.range.clone()) else {
            return Vec::new();
        };
        let ends_with_pipe = text.trim_end().ends_with('|');
        let addition = if line.kind == MarkdownTableRowKind::Separator {
            if ends_with_pipe {
                "  --- |"
            } else {
                " | --- |"
            }
        } else if ends_with_pipe {
            "  |"
        } else {
            " |  |"
        };
        // Insert at the line's own end, before its newline: the newline is not part of `range`.
        edits.push(GuardedEdit {
            range: SourceOffset(line.range.end)..SourceOffset(line.range.end),
            expected: String::new(),
            replacement: addition.to_owned(),
        });
    }
    edits
}

/// The edit that appends one empty row after the table's last row.
///
/// The row has the same number of cells as the table's first line, so the projection keeps one
/// column model. It starts on its own line; a file that already ends with a newline keeps that
/// newline after the new row, and a file that does not gets the row as its last line.
pub(super) fn add_row_edits(source: &str, lines: &[TableLine]) -> Vec<GuardedEdit> {
    let Some(last) = lines.last() else {
        return Vec::new();
    };
    let columns = lines.first().map_or(0, |line| line.columns);
    if columns == 0 || source.get(last.range.clone()).is_none() {
        return Vec::new();
    }
    let mut row = String::from("\n|");
    for _ in 0..columns {
        row.push_str("  |");
    }
    vec![GuardedEdit {
        range: SourceOffset(last.range.end)..SourceOffset(last.range.end),
        expected: String::new(),
        replacement: row,
    }]
}

/// The keys a table cell owns, and what the window does about them (iteration 105, item 2).
///
/// The decisions live in [`super::table_keys`], which is pure and tested without a window. This is
/// the half that needs one: it reads the projection for the geometry, applies the edit or the
/// selection, and tells the rest of the editor that something changed.
impl WorkspaceWindow {
    /// Handle one keystroke while the caret is inside a table cell. Returns whether the table took it.
    ///
    /// Every branch here is the reader's own description of the gesture, and the reason it is one
    /// function is that the keys are one gesture family: `Enter` moves down, `Tab` moves right,
    /// `Shift+Tab` moves left, the arrows move within the column, and `Shift+Enter` breaks the line
    /// *inside* the cell. Splitting them across the four arms of `on_key_down` would let one of them
    /// forget that a cell can be empty or that a row can be missing.
    pub(super) fn handle_table_key(
        &mut self,
        event: &KeyDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        let modifiers = &event.keystroke.modifiers;
        if modifiers.platform || modifiers.control || modifiers.alt {
            return false;
        }
        let key = event.keystroke.key.as_str();
        // The key is checked before the geometry: this runs for every keystroke in the window, and
        // most of them are letters.
        if !matches!(key, "enter" | "tab" | "up" | "down") {
            return false;
        }
        // One geometry per keypress, not one per branch: every branch below needs the same table,
        // and asking twice would walk the projection twice for one arrow.
        let Some(table) = self.table_geometry_at_caret() else {
            return false;
        };
        let plan = match (key, modifiers.shift) {
            ("enter", true) => super::table_keys::table_line_break_plan(),
            ("enter", false) => super::table_keys::table_key_plan(&table, TableKey::Enter),
            ("tab", false) => super::table_keys::table_key_plan(&table, TableKey::Tab),
            ("tab", true) => super::table_keys::table_key_plan(&table, TableKey::ShiftTab),
            // The arrows are a **visual** line first and a cell second (iteration 105, item 2c): a
            // cell whose text wrapped, or which holds a `<br>`, is several lines tall on screen, and
            // jumping straight to the neighbouring cell walked over every line in between. The
            // visual step needs the row's painted layout, so when it cannot answer — the row is not
            // painted — the cell jump below is still the fallback.
            ("up", shift) => {
                if self.table_vertical_step(&table, true, shift) {
                    return true;
                }
                super::table_keys::table_key_plan(&table, TableKey::Up)
            }
            ("down", shift) => {
                if self.table_vertical_step(&table, false, shift) {
                    return true;
                }
                super::table_keys::table_key_plan(&table, TableKey::Down)
            }
            _ => return false,
        };
        self.apply_table_plan_value(event, plan, cx)
    }

    /// The table around the caret, from the projection on screen.
    ///
    /// The projection, not a re-parse: the rendered row already carries every cell's source range,
    /// and a second splitter here could disagree with the one that drew the table.
    pub(super) fn table_geometry_at_caret(&self) -> Option<super::table_keys::TableGeometry> {
        let document_id = self.vault.active_document?;
        let document = self.vault.documents.get(&document_id)?;
        let map = self.editor.current_projection()?;
        super::table_keys::table_geometry_at(map, document.editor.cursor_offset())
    }

    /// Move the caret one **visual line** up or down inside a table cell.
    ///
    /// The reader's report: a cell whose text wrapped — or which holds a `<br>` — is several lines
    /// tall on screen, and `Up` from the line below jumped straight into the previous cell, over
    /// every line in between. A rendered table row has no layout of its own (the table places the
    /// cells), so "one line up" is answered from the cell's own shaped text, which is captured where
    /// the cell was painted. Three answers, in order:
    ///
    /// 1. the previous/next line of the **same cell**;
    /// 2. the previous/next **cell of the same column**, entered at its last line going up and its
    ///    first going down — which is what "one line further" means at a cell's edge;
    /// 3. `false`, which hands the gesture back to the caller: the table's edge, or a row that is not
    ///    painted (the visual rows are the layout's, and an unpainted row has none).
    ///
    /// Nothing here runs during a frame. It reads the layouts prepaint already recorded, so the
    /// render path pays nothing for it — which is the constraint the reader set for this fix.
    fn table_vertical_step(
        &mut self,
        table: &super::table_keys::TableGeometry,
        up: bool,
        extend: bool,
    ) -> bool {
        let Some(document_id) = self.vault.active_document else {
            return false;
        };
        // Where the cell jump would go, if anywhere. It already steps over the delimiter row, so the
        // two answers cannot disagree about which cell is "above". `None` is not a refusal: a cell
        // broken by `<br>` has lines of its own even on the table's first row, where there is no
        // cell above — so the visual step still runs, with the current cell as its only candidate.
        let neighbour = match super::table_keys::table_key_plan(
            table,
            if up { TableKey::Up } else { TableKey::Down },
        ) {
            super::table_keys::TablePlan::Cell { range, .. } => Some(range),
            _ => None,
        };
        let Some(map) = self.editor.current_projection() else {
            return false;
        };
        let Some(caret) = self
            .vault
            .documents
            .get(&document_id)
            .map(|document| document.editor.cursor_offset())
        else {
            return false;
        };
        let cell = table.rows[table.row].cells[table.column].clone();
        let target = {
            let rows = self.editor_pointer_rows.borrow();
            table_vertical_target(&rows, map, caret, &cell, neighbour.as_ref(), up)
        };
        let Some(target) = target else {
            return false;
        };
        let Some(document) = self.vault.documents.get_mut(&document_id) else {
            return false;
        };
        if document.editor.set_cursor(target, extend).is_err() {
            return false;
        }
        self.vertical_caret_x = None;
        self.vertical_caret_column = None;
        self.sync_reveal_to_active_cursor();
        self.ensure_active_caret_visible();
        true
    }

    /// Delete the whole collapsed construct the caret is touching, if there is one.
    ///
    /// The reader's report: a `<br>` inside a cell is drawn as a line break, so the tag itself is
    /// invisible — and `Backspace` after it removed **one byte**, which left `<b>` or `<br` visible
    /// and took three or four presses to clear. A construct that is drawn as one glyph has to be
    /// deleted as one glyph; that is the same rule CodeMirror states as an atomic range, and it is
    /// the only rule under which what the reader sees and what the key does agree.
    pub(super) fn table_atomic_delete(&mut self, forward: bool, cx: &mut Context<Self>) -> bool {
        if self.editor_is_read_only() {
            return false;
        }
        let Some(document_id) = self.vault.active_document else {
            return false;
        };
        let Some(span) = self.table_atomic_span(forward) else {
            return false;
        };
        let outcome = {
            let Some(document) = self.vault.documents.get_mut(&document_id) else {
                return false;
            };
            let Ok(outcome) = document.editor.replace(span.start.0..span.end.0, "") else {
                return false;
            };
            document.mark_edited();
            outcome
        };
        self.platform_edit_applied(document_id, &outcome, cx);
        true
    }

    /// Step the caret over a collapsed construct as one unit.
    ///
    /// The same rule as [`Self::table_atomic_delete`], for the arrows: a caret that lands *inside*
    /// a `<br>` is a caret in a tag nobody can see, and the next character typed there would make
    /// the tag stop being a tag. Stepping over it keeps the tag a single object for every gesture
    /// that can reach it.
    pub(super) fn table_atomic_step(&mut self, forward: bool, extend: bool) -> bool {
        let Some(document_id) = self.vault.active_document else {
            return false;
        };
        // With a selection open, an arrow collapses it rather than moving the caret: the step below
        // would jump over the tag and leave the selection standing.
        if self
            .vault
            .documents
            .get(&document_id)
            .and_then(|document| document.editor.selection())
            .is_some_and(|(anchor, head)| anchor != head)
        {
            return false;
        }
        let Some(span) = self.table_atomic_span(forward) else {
            return false;
        };
        let target = if forward { span.end } else { span.start };
        let Some(document) = self.vault.documents.get_mut(&document_id) else {
            return false;
        };
        if document.editor.set_cursor(target, extend).is_err() {
            return false;
        }
        self.vertical_caret_x = None;
        self.vertical_caret_column = None;
        self.sync_reveal_to_active_cursor();
        self.ensure_active_caret_visible();
        true
    }

    /// The source span of the collapsed construct the caret is touching, if it is in a table cell.
    ///
    /// The rule itself lives in [`super::table_keys::table_atomic_span`], which is pure and tested
    /// against a real projection; this is only the half that needs the window's own state.
    fn table_atomic_span(&self, forward: bool) -> Option<Range<SourceOffset>> {
        let document_id = self.vault.active_document?;
        let document = self.vault.documents.get(&document_id)?;
        let caret = document.editor.cursor_offset();
        let map = self.editor.current_projection()?;
        super::table_keys::table_atomic_span(map, caret, forward)
    }

    fn apply_table_plan_value(
        &mut self,
        event: &KeyDownEvent,
        plan: super::table_keys::TablePlan,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(document_id) = self.vault.active_document else {
            return false;
        };
        match plan {
            super::table_keys::TablePlan::Pass => false,
            super::table_keys::TablePlan::Cell {
                range,
                select,
                offset_in_cell,
            } => {
                // `Shift` on an arrow extends the selection instead of replacing it; the anchor is
                // read before the move, because the move is what a selection is measured from.
                let anchor = self
                    .vault
                    .documents
                    .get(&document_id)
                    .and_then(|document| document.editor.selection())
                    .map(|(anchor, _)| anchor);
                let Some(document) = self.vault.documents.get_mut(&document_id) else {
                    return false;
                };
                let caret = SourceOffset(
                    range
                        .start
                        .0
                        .saturating_add(offset_in_cell)
                        .min(range.end.0),
                );
                let applied = if select {
                    // The whole cell, with the caret at its end: `select` anchors at the start and
                    // puts the head where the reader will type next.
                    document.editor.select(range.start, range.end).is_ok()
                } else if event.keystroke.modifiers.shift {
                    document
                        .editor
                        .select(anchor.unwrap_or(caret), caret)
                        .is_ok()
                } else {
                    document.editor.set_cursor(caret, false).is_ok()
                };
                if !applied {
                    return false;
                }
                self.vertical_caret_x = None;
                self.vertical_caret_column = None;
                self.sync_reveal_to_active_cursor();
                self.ensure_active_caret_visible();
                true
            }
            super::table_keys::TablePlan::AddRow {
                insert_at,
                text,
                cell,
            } => {
                let outcome = {
                    let Some(document) = self.vault.documents.get_mut(&document_id) else {
                        return false;
                    };
                    let Ok(outcome) = document.editor.replace(insert_at..insert_at, &text) else {
                        return false;
                    };
                    document.mark_edited();
                    // The new row does not exist in the projection yet, so the caret is placed by
                    // source offset into the text that was just written.
                    let _ = document.editor.set_cursor(cell.start, false);
                    outcome
                };
                self.platform_edit_applied(document_id, &outcome, cx);
                true
            }
            super::table_keys::TablePlan::Insert(text) => {
                let outcome = {
                    let Some(document) = self.vault.documents.get_mut(&document_id) else {
                        return false;
                    };
                    let Ok(outcome) = document.editor.insert(text) else {
                        return false;
                    };
                    document.mark_edited();
                    outcome
                };
                self.platform_edit_applied(document_id, &outcome, cx);
                true
            }
        }
    }
}

/// Where `Up`/`Down` puts the caret inside a table, or `None` when the frame cannot answer.
///
/// ## Why this is a hit test and not arithmetic
///
/// The reader's report: in a cell whose text soft-wrapped, `Up` from the second visual line jumped
/// to the *cell* above instead of to the line above. A rendered table row has no layout of its own,
/// so "the line above" cannot be asked of one layout — a cell is one layout per `<br>`-separated
/// line, and each of those may wrap again. What the frame does have is one painted box per line of
/// every cell, captured at prepaint. So the question is answered the way the pointer answers it:
/// take the caret's own point, move it one line height, and ask which painted line contains it.
/// That is the same test the mouse uses, which is why a click and an arrow now agree about where a
/// line is — and it costs nothing during a frame, because the boxes already exist.
///
/// The candidates are the caret's cell and **the same column** of the neighbouring row, so the
/// answer can never slide into a column beside it: a narrow cell's right edge is not the reader's x.
fn table_vertical_target(
    rows: &[EditorPointerRowLayout],
    map: &DisplayMap,
    caret: SourceOffset,
    cell: &Range<SourceOffset>,
    neighbour: Option<&Range<SourceOffset>>,
    up: bool,
) -> Option<SourceOffset> {
    // The candidates: the caret's own cell, and the same column of the row above or below when the
    // table has one. Both are needed for the caret's own line — a `<br>` cell's line can sit in
    // either span, depending on which side of the break the caret is — and only these, so the
    // answer cannot slide into a column beside it.
    let candidate = |span: &Range<SourceOffset>| {
        within(cell, span) || neighbour.is_some_and(|neighbour| within(neighbour, span))
    };
    // The caret's own line: the painted box of the caret's cell whose source span holds the caret.
    // A cell broken by `<br>` has one box per line, and the caret at the break belongs to the line
    // *below* it — which is why the box with the greatest start wins a tie.
    let mut origin: Option<(Point<Pixels>, Pixels)> = None;
    for row in rows {
        let painted = row.cells.borrow();
        let Some(block) = map.blocks.get(row.block_index) else {
            continue;
        };
        let Some(visible) = editor_block::source_to_visible_byte(block, caret) else {
            continue;
        };
        for entry in painted.iter() {
            if !candidate(&entry.source) {
                continue;
            }
            if entry.source.start.0 > caret.0 || caret.0 > entry.source.end.0 {
                continue;
            }
            let local = visible.saturating_sub(entry.visible_offset);
            // An **empty** line has no glyph to name a position for — the line a trailing `<br>`
            // leaves behind is exactly that — so its own box origin answers, the same fallback the
            // caret's own painting uses.
            let position = entry
                .layout
                .caret_position_for_index(local)
                .unwrap_or_else(|| entry.layout.bounds().origin);
            origin = Some((position, entry.layout.line_height()));
        }
    }
    let (position, line_height) = origin?;
    // Half a line above, one and a half below: the *centre* of the neighbouring line, whatever the
    // caret's own y is inside its line.
    let offset = if up { -0.5 } else { 1.5 };
    let target = Point::new(
        position.x,
        px(f32::from(position.y) + offset * f32::from(line_height)),
    );
    // The line the moved point lands on, among the same candidates.
    for row in rows {
        let painted = row.cells.borrow();
        let Some(block) = map.blocks.get(row.block_index) else {
            continue;
        };
        for entry in painted.iter() {
            if !candidate(&entry.source) {
                continue;
            }
            if !entry.bounds.contains(&target) {
                continue;
            }
            let index = entry
                .layout
                .index_for_position(target)
                .unwrap_or_else(|nearest| nearest)
                .min(entry.layout.len());
            let visible = entry.visible_offset.saturating_add(index);
            return Some(inkvault_core::display_map::visible_byte_to_source_in_span(
                block,
                entry.visible_offset..entry.visible_offset + entry.layout.len(),
                entry.source.clone(),
                visible,
            ));
        }
    }
    None
}

/// Whether a painted line's source span lies inside one cell's.
fn within(cell: &Range<SourceOffset>, span: &Range<SourceOffset>) -> bool {
    span.start.0 >= cell.start.0 && span.end.0 <= cell.end.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(source: &str) -> Vec<TableLine> {
        // The same line spans `source_lines` produces, for a two-column table.
        let mut out = Vec::new();
        let mut at = 0usize;
        let mut kind = 0;
        for line in source.split_inclusive('\n') {
            let text = line.strip_suffix('\n').unwrap_or(line);
            if text.contains('|') {
                out.push(TableLine {
                    range: at..at + text.len(),
                    kind: if kind == 1 {
                        MarkdownTableRowKind::Separator
                    } else if kind == 0 {
                        MarkdownTableRowKind::Header
                    } else {
                        MarkdownTableRowKind::Body
                    },
                    columns: 2,
                });
                kind += 1;
            }
            at += line.len();
        }
        out
    }

    fn apply(source: &str, edits: &[GuardedEdit]) -> String {
        let mut out = source.to_owned();
        for edit in edits.iter().rev() {
            out.replace_range(edit.range.start.0..edit.range.end.0, &edit.replacement);
        }
        out
    }

    #[test]
    fn a_column_is_appended_to_every_row_and_the_separator_stays_a_separator() {
        let source = "| a | b |\n| --- | --- |\n| c | d |\n";
        let rows = lines(source);
        let edited = apply(source, &add_column_edits(source, &rows));
        assert_eq!(edited, "| a | b |  |\n| --- | --- |  --- |\n| c | d |  |\n");
        assert_eq!(
            edited.lines().next().map(|line| line.matches('|').count()),
            Some(4)
        );
    }

    #[test]
    fn a_column_works_on_rows_without_outer_pipes() {
        let source = "a | b\n--- | ---\nc | d\n";
        let rows = lines(source);
        let edited = apply(source, &add_column_edits(source, &rows));
        assert_eq!(edited, "a | b |  |\n--- | --- | --- |\nc | d |  |\n");
    }

    #[test]
    fn a_row_is_appended_after_the_last_row() {
        let source = "| a | b |\n| --- | --- |\n| c | d |\n";
        let rows = lines(source);
        let edited = apply(source, &add_row_edits(source, &rows));
        assert_eq!(edited, "| a | b |\n| --- | --- |\n| c | d |\n|  |  |\n");
    }
}
