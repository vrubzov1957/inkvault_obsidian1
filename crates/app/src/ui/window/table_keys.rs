//! What a key means while the caret is inside a rendered table (iteration 105, item 2).
//!
//! The reader's report: `Enter` inside a cell shifted the whole table sideways *and* moved the caret
//! to the next row, which is two answers to one key and neither of them is what a table does
//! anywhere else. The model below is Obsidian's, stated as one rule per key:
//!
//! | Key | Result |
//! |---|---|
//! | `Enter` | the cell directly **below**, whole cell selected; a row is added when there is none |
//! | `Tab` | the next cell **right**, wrapping to the first cell of the next row; a row is added at the end |
//! | `Shift+Tab` | the previous cell, wrapping to the last cell of the previous row; a row is added above the first |
//! | `Shift+Enter` | a line break **inside** the cell |
//! | `Up` / `Down` | the cell above / below in the same column, keeping the column inside the cell |
//!
//! The geometry is read from the projection, not re-parsed from the text: the rendered row already
//! carries each cell's source range, and the rows of one table already share a `group` id. A second
//! pipe splitter here could disagree with the one that drew the table.
//!
//! This module is pure. The window owns the edit, the undo record and the selection; every decision
//! about *where* the caret goes is made here and tested without a window.

use super::*;

/// One physical row of the table the caret is in.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct TableRowGeometry {
    /// The row's source line, without its terminator.
    pub line: Range<usize>,
    pub kind: MarkdownTableRowKind,
    /// Each cell's source range, in column order.
    pub cells: Vec<Range<SourceOffset>>,
}

/// The table the caret is in, and where in it the caret sits.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct TableGeometry {
    pub rows: Vec<TableRowGeometry>,
    pub row: usize,
    pub column: usize,
    /// The caret's byte offset inside its cell.
    pub offset_in_cell: usize,
}

/// Which key asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TableKey {
    Enter,
    Tab,
    ShiftTab,
    Up,
    Down,
}

/// What the window should do about it.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum TablePlan {
    /// The gesture belongs to the table and the key must be consumed.
    ///
    /// `select` asks for the whole cell to be selected with the caret at its end; without it the
    /// caret lands `offset_in_cell` bytes into the cell (clamped), which is how `Up`/`Down` keep the
    /// reader's place across rows of different widths.
    Cell {
        range: Range<SourceOffset>,
        select: bool,
        offset_in_cell: usize,
    },
    /// Add a row and select the cell named by `cell`.
    AddRow {
        insert_at: usize,
        text: String,
        cell: Range<SourceOffset>,
    },
    /// Insert `text` at the caret: the line break inside a cell.
    Insert(&'static str),
    /// Not a table gesture: the caller keeps its ordinary handling.
    Pass,
}

/// The text a line break inside a table cell is written as.
///
/// A pipe-table row *is* a line, so a literal `\n` inside a cell would end the row and the table
/// with it. `<br>` is what Obsidian writes for the same gesture, and it is the only spelling of
/// "line break inside this cell" that a Markdown table can hold.
pub(super) const TABLE_CELL_LINE_BREAK: &str = "<br>";

/// Build the table geometry around `caret`, or `None` when the caret is not in a table cell.
///
/// `map` is the projection on screen. The caret's line names a block; a block that carries a
/// `table_row` is a rendered row, and every row of that table shares its `group` id. Rows are
/// contiguous in the map (a table is a run of consecutive lines), so the run is found by walking
/// outwards from the caret's own block — no scan of the document.
#[must_use]
pub(super) fn table_geometry_at(map: &DisplayMap, caret: SourceOffset) -> Option<TableGeometry> {
    let caret_block = map
        .blocks
        .partition_point(|block| block.source.end.0 <= caret.0)
        .min(map.blocks.len().saturating_sub(1));
    let block = map.blocks.get(caret_block)?;
    let row = block.table_row.as_ref()?;
    // A delimiter row is chrome: it is drawn as a rule, has no editable cell, and the reader can
    // only reach it by a gesture that is not a table gesture.
    if row.kind == MarkdownTableRowKind::Separator {
        return None;
    }
    let group = row.group;
    let mut first = caret_block;
    while first > 0
        && map.blocks[first - 1]
            .table_row
            .as_ref()
            .is_some_and(|other| other.group == group)
    {
        first -= 1;
    }
    let mut last = caret_block;
    while last + 1 < map.blocks.len()
        && map.blocks[last + 1]
            .table_row
            .as_ref()
            .is_some_and(|other| other.group == group)
    {
        last += 1;
    }
    let rows = map.blocks[first..=last]
        .iter()
        .map(|block| TableRowGeometry {
            line: block.source.start.0..block.source.end.0,
            kind: block
                .table_row
                .as_ref()
                .map_or(MarkdownTableRowKind::Body, |row| row.kind),
            cells: block
                .table_row
                .as_ref()
                .map(|row| row.cells.iter().map(|cell| cell.source.clone()).collect())
                .unwrap_or_default(),
        })
        .collect::<Vec<_>>();
    let row_index = caret_block - first;
    let cells = &rows.get(row_index)?.cells;
    if cells.is_empty() {
        return None;
    }
    // The caret can sit in the chrome between two cells — the pipes and the padding. It belongs to
    // the last cell that starts at or before it, which is the cell the reader was typing in: an
    // insertion at the end of a cell leaves the caret one byte past the cell's last character, not
    // inside the next one.
    let column = cells
        .iter()
        .rposition(|cell| cell.start.0 <= caret.0)
        .unwrap_or(0)
        .min(cells.len() - 1);
    let cell = &cells[column];
    let offset_in_cell = caret
        .0
        .saturating_sub(cell.start.0)
        .min(cell.end.0 - cell.start.0);
    Some(TableGeometry {
        rows,
        row: row_index,
        column,
        offset_in_cell,
    })
}

/// Resolve one key against the geometry.
///
/// `columns` of a row that has to be created is the header's, which is the only count a table can
/// agree on: a body row with a different count would not be a row of this table at all.
#[must_use]
pub(super) fn table_key_plan(table: &TableGeometry, key: TableKey) -> TablePlan {
    let columns = table.rows.first().map_or(0, |row| row.cells.len());
    match key {
        TableKey::Enter => match neighbour_row(table, table.row, false) {
            Some(row) => select_cell(table, row, table.column),
            None => add_row(table, columns, table.column, RowPlacement::Below),
        },
        TableKey::Tab => {
            if table.column + 1 < table.rows[table.row].cells.len() {
                select_cell(table, table.row, table.column + 1)
            } else if let Some(row) = neighbour_row(table, table.row, false) {
                select_cell(table, row, 0)
            } else {
                add_row(table, columns, 0, RowPlacement::Below)
            }
        }
        TableKey::ShiftTab => {
            if table.column > 0 {
                select_cell(table, table.row, table.column - 1)
            } else if let Some(row) = neighbour_row(table, table.row, true) {
                let last = table.rows[row].cells.len().saturating_sub(1);
                select_cell(table, row, last)
            } else {
                add_row(
                    table,
                    columns,
                    columns.saturating_sub(1),
                    RowPlacement::Above,
                )
            }
        }
        TableKey::Up => step_row(table, true),
        TableKey::Down => step_row(table, false),
    }
}

/// The nearest editable row above or below `from`, skipping the delimiter row.
///
/// The delimiter row (`| --- | --- |`) is drawn as a rule and its cells are `---` glyphs, not
/// content: `Enter` from the header must reach the first body row, not the rule, and `Up` from the
/// first body row must reach the header. Landing on it would put the caret in text the reader never
/// typed as a cell — and the first thing they typed there would turn the rule into a body row.
fn neighbour_row(table: &TableGeometry, from: usize, up: bool) -> Option<usize> {
    let mut index = from;
    loop {
        index = if up { index.checked_sub(1)? } else { index + 1 };
        let row = table.rows.get(index)?;
        if row.kind != MarkdownTableRowKind::Separator && !row.cells.is_empty() {
            return Some(index);
        }
    }
}

/// The range a cell's caret may use, with a padded cell pulled back inside the row.
///
/// A row with fewer cells than the header is padded by the projection with an empty cell whose
/// range sits at the row's end — one byte *past* the closing pipe. That offset is not a place the
/// reader can type: an insertion there produces `| c |x`, which ends the table. The padded cell's
/// caret belongs just inside the closing pipe instead, where the character joins the empty cell and
/// the row keeps its shape.
fn cell_caret_range(row: &TableRowGeometry, cell: &Range<SourceOffset>) -> Range<SourceOffset> {
    if cell.start.0 < cell.end.0 {
        return cell.clone();
    }
    let inside = row.line.end.saturating_sub(1).max(row.line.start);
    let at = SourceOffset(inside.min(cell.start.0));
    at..at
}

/// The source range of the cell a gesture on `caret` covers (iteration 106, item 4).
///
/// A pipe-table row *is* one source line, so the line gesture a third click performs selects every
/// cell of the row. Inside a rendered table the row is drawn as cells, and the cell is the unit the
/// reader pointed at — so the third click selects the cell's own text and nothing else.
///
/// `None` when the caret is not in an editable cell — prose, the delimiter row, or a padded cell that
/// holds no text at all — which leaves the caller's line gesture in place.
#[must_use]
pub(super) fn table_cell_range_at(
    map: &DisplayMap,
    caret: SourceOffset,
) -> Option<Range<SourceOffset>> {
    let table = table_geometry_at(map, caret)?;
    let row = table.rows.get(table.row)?;
    let cell = row.cells.get(table.column)?;
    let range = cell_caret_range(row, cell);
    (range.start.0 < range.end.0).then_some(range)
}

/// The plan for a key that needs a line break inside a cell.
#[must_use]
pub(super) fn table_line_break_plan() -> TablePlan {
    TablePlan::Insert(TABLE_CELL_LINE_BREAK)
}

fn select_cell(table: &TableGeometry, row: usize, column: usize) -> TablePlan {
    let Some(geometry) = table.rows.get(row) else {
        return TablePlan::Pass;
    };
    let cells = &geometry.cells;
    let Some(cell) = cells.get(column.min(cells.len().saturating_sub(1))) else {
        return TablePlan::Pass;
    };
    let range = cell_caret_range(geometry, cell);
    TablePlan::Cell {
        offset_in_cell: range.end.0 - range.start.0,
        range,
        select: true,
    }
}

/// `Up`/`Down` inside a table: the same column one row away, keeping the caret's place in the cell.
///
/// A column that does not exist in the neighbouring row (a malformed table) keeps the reader in the
/// same column instead of sliding them sideways: the projection pads a short row with an empty cell,
/// and `cell_caret_range` pulls that cell's caret back inside the row. At the first and last row
/// there is nothing above or below, so the gesture is the ordinary line movement's.
fn step_row(table: &TableGeometry, up: bool) -> TablePlan {
    let Some(target) = neighbour_row(table, table.row, up) else {
        return TablePlan::Pass;
    };
    let geometry = &table.rows[target];
    let cells = &geometry.cells;
    let column = table.column.min(cells.len() - 1);
    let range = cell_caret_range(geometry, &cells[column]);
    TablePlan::Cell {
        range,
        select: false,
        offset_in_cell: table.offset_in_cell,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RowPlacement {
    Above,
    Below,
}

/// Append a row and name the cell the caret should land in.
///
/// The row is written the way `add_row_edits` writes it — one empty cell per column — so the new row
/// is a row of the same table and the projection keeps one column model. The cell's source range is
/// computed from the row's own text, which is the only way to name a cell in a row that does not
/// exist yet.
fn add_row(
    table: &TableGeometry,
    columns: usize,
    column: usize,
    placement: RowPlacement,
) -> TablePlan {
    if columns == 0 {
        return TablePlan::Pass;
    }
    let mut text = String::from("|");
    for _ in 0..columns {
        text.push_str("  |");
    }
    let (insert_at, prefix_len) = match placement {
        RowPlacement::Below => {
            let Some(last) = table.rows.last() else {
                return TablePlan::Pass;
            };
            // After the last row's own newline: the row is inserted as a line of its own.
            (last.line.end, 1)
        }
        RowPlacement::Above => {
            let Some(first) = table.rows.first() else {
                return TablePlan::Pass;
            };
            (first.line.start, 0)
        }
    };
    // `|` then `  |` per column: the content of cell `k` is the two spaces at `1 + 3k .. 3 + 3k`,
    // and an empty cell's *trimmed* range is the empty range at its start.
    let cell_start = insert_at + prefix_len + 1 + 3 * column.min(columns - 1);
    let cell = SourceOffset(cell_start)..SourceOffset(cell_start);
    let text = match placement {
        RowPlacement::Below => format!("\n{text}"),
        RowPlacement::Above => format!("{text}\n"),
    };
    TablePlan::AddRow {
        insert_at,
        text,
        cell,
    }
}

/// The source span of the collapsed construct the caret is touching, if it is in a table cell.
///
/// `VisualRun::Replacement` is the projection's "these bytes draw as one thing" run, and inside a
/// rendered table it means exactly two constructs — the escaped pipe `\|` and the `<br>` tag — both
/// of which are one glyph on screen and several bytes in the source. A construct drawn as one glyph
/// has to be deleted and stepped over as one glyph, which is the rule CodeMirror states as an
/// atomic range; without it a `Backspace` after a `<br>` removed one of its four bytes, left `<br`
/// on screen, and took three more presses to clear (iteration 105, item 2d).
///
/// `forward` is the key's direction, not the caret's: `Delete` removes the construct starting at the
/// caret, `Backspace` the one ending at it. A caret **inside** a construct is answered in both
/// directions — that state is reachable by a click on a partially typed tag, and leaving it alone
/// would let the next keystroke split the tag in half.
///
/// Scoping this to a rendered table row is deliberate: a future replacement run elsewhere should not
/// silently inherit a deletion rule it was not designed for.
#[must_use]
pub(super) fn table_atomic_span(
    map: &DisplayMap,
    caret: SourceOffset,
    forward: bool,
) -> Option<Range<SourceOffset>> {
    let block_index = map
        .blocks
        .partition_point(|block| block.source.end.0 <= caret.0)
        .min(map.blocks.len().saturating_sub(1));
    let block = map.blocks.get(block_index)?;
    block.table_row.as_ref()?;
    // One construct at a time, as `(source span)`. Two shapes, both of them "one glyph, more than
    // one byte":
    //
    // * a `Replacement` run — the `<br>` tag;
    // * a hidden escape followed by the glyph it protects — `\|` is projected as a hidden backslash
    //   plus a one-byte `|` run, so the pair is the construct even though neither half is one.
    let mut constructs = Vec::new();
    for (index, run) in block.runs.iter().enumerate() {
        match run {
            inkvault_core::display_map::VisualRun::Replacement { source, .. } => {
                constructs.push(source.clone());
            }
            inkvault_core::display_map::VisualRun::Hidden { source }
                if source.end.0.saturating_sub(source.start.0) == 1 =>
            {
                if let Some(inkvault_core::display_map::VisualRun::Text {
                    source: text_source,
                    text,
                    ..
                }) = block.runs.get(index + 1)
                    && text_source.start == source.end
                    && text.starts_with('|')
                {
                    constructs.push(source.start..SourceOffset(text_source.start.0 + 1));
                }
            }
            _ => {}
        }
    }
    constructs.into_iter().find(|span| {
        if forward {
            span.start.0 <= caret.0 && caret.0 < span.end.0
        } else {
            span.start.0 < caret.0 && caret.0 <= span.end.0
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use inkvault_core::Revision;
    use inkvault_core::display_map::build_display_map_with_source_mode;

    /// A two-column table with a header, a delimiter row and two body rows.
    fn source() -> String {
        "# Notes\n\n| one | two |\n| --- | --- |\n| a | b |\n| c | d |\n\nafter\n".to_string()
    }

    fn map(source: &str) -> DisplayMap {
        build_display_map_with_source_mode(source, Revision(1), usize::MAX, None, false)
    }

    /// The caret offset of `needle` inside the source.
    fn at(source: &str, needle: &str) -> SourceOffset {
        SourceOffset(source.find(needle).expect("needle"))
    }

    #[test]
    fn the_caret_in_a_body_cell_names_its_row_and_column() {
        let source = source();
        let geometry = table_geometry_at(&map(&source), at(&source, "b |")).expect("a table cell");
        // Row 0 is the header, row 1 the delimiter, so the row holding `b` is row 2.
        assert_eq!(geometry.row, 2);
        assert_eq!(geometry.column, 1);
        assert_eq!(geometry.rows.len(), 4);
        assert_eq!(geometry.offset_in_cell, 0);
    }

    #[test]
    fn a_caret_in_the_chrome_belongs_to_the_cell_on_its_left() {
        let source = source();
        // One byte past `b`, which is the space before the closing pipe.
        let caret = SourceOffset(at(&source, "b |").0 + 1);
        let geometry = table_geometry_at(&map(&source), caret).expect("a table cell");
        assert_eq!(geometry.column, 1);
        assert_eq!(geometry.offset_in_cell, 1);
    }

    #[test]
    fn the_delimiter_row_is_not_a_cell() {
        let source = source();
        assert!(table_geometry_at(&map(&source), at(&source, "---")).is_none());
    }

    #[test]
    fn prose_is_not_a_table() {
        let source = source();
        assert!(table_geometry_at(&map(&source), at(&source, "Notes")).is_none());
    }

    #[test]
    fn enter_moves_down_one_row_in_the_same_column_and_selects_the_cell() {
        let source = source();
        let geometry = table_geometry_at(&map(&source), at(&source, "a |")).expect("a table cell");
        match table_key_plan(&geometry, TableKey::Enter) {
            TablePlan::Cell {
                range,
                select,
                offset_in_cell,
            } => {
                assert_eq!(&source[range.start.0..range.end.0], "c");
                assert!(select, "Enter selects the whole target cell");
                assert_eq!(
                    offset_in_cell, 1,
                    "the caret sits at the end of the selection"
                );
            }
            other => panic!("expected a cell, got {other:?}"),
        }
    }

    #[test]
    fn enter_on_the_last_row_adds_a_row_below() {
        let source = source();
        let geometry = table_geometry_at(&map(&source), at(&source, "c |")).expect("a table cell");
        match table_key_plan(&geometry, TableKey::Enter) {
            TablePlan::AddRow {
                insert_at,
                text,
                cell,
            } => {
                assert_eq!(text, "\n|  |  |");
                // The insertion lands after the last row's own line.
                let last = geometry.rows.last().expect("rows");
                assert_eq!(insert_at, last.line.end);
                // And the named cell is the first cell of the row that is about to exist.
                assert_eq!(cell.start.0, insert_at + 1 + 1);
                assert_eq!(cell.end.0, cell.start.0);
            }
            other => panic!("expected a new row, got {other:?}"),
        }
    }

    #[test]
    fn tab_walks_right_and_then_wraps_to_the_next_row() {
        let source = source();
        let first = table_geometry_at(&map(&source), at(&source, "a |")).expect("a table cell");
        match table_key_plan(&first, TableKey::Tab) {
            TablePlan::Cell { range, select, .. } => {
                assert_eq!(&source[range.start.0..range.end.0], "b");
                assert!(select);
            }
            other => panic!("expected the cell to the right, got {other:?}"),
        }
        let second = table_geometry_at(&map(&source), at(&source, "b |")).expect("a table cell");
        match table_key_plan(&second, TableKey::Tab) {
            TablePlan::Cell { range, .. } => {
                assert_eq!(
                    &source[range.start.0..range.end.0],
                    "c",
                    "wraps to the next row"
                );
            }
            other => panic!("expected a wrap, got {other:?}"),
        }
    }

    #[test]
    fn tab_on_the_last_cell_of_the_last_row_adds_a_row() {
        let source = source();
        let geometry = table_geometry_at(&map(&source), at(&source, "d |")).expect("a table cell");
        match table_key_plan(&geometry, TableKey::Tab) {
            TablePlan::AddRow { text, cell, .. } => {
                assert_eq!(text, "\n|  |  |");
                assert_eq!(cell.start.0, cell.end.0, "the first cell of the new row");
            }
            other => panic!("expected a new row, got {other:?}"),
        }
    }

    #[test]
    fn shift_tab_walks_left_and_then_wraps_to_the_previous_row() {
        let source = source();
        let right = table_geometry_at(&map(&source), at(&source, "b |")).expect("a table cell");
        match table_key_plan(&right, TableKey::ShiftTab) {
            TablePlan::Cell { range, .. } => {
                assert_eq!(&source[range.start.0..range.end.0], "a");
            }
            other => panic!("expected the cell to the left, got {other:?}"),
        }
        let left = table_geometry_at(&map(&source), at(&source, "c |")).expect("a table cell");
        match table_key_plan(&left, TableKey::ShiftTab) {
            TablePlan::Cell { range, .. } => {
                assert_eq!(&source[range.start.0..range.end.0], "b", "wraps upwards");
            }
            other => panic!("expected a wrap, got {other:?}"),
        }
    }

    #[test]
    fn shift_tab_on_the_first_cell_of_the_header_adds_a_row_above() {
        let source = source();
        let geometry = table_geometry_at(&map(&source), at(&source, "one")).expect("a table cell");
        assert_eq!(geometry.row, 0);
        match table_key_plan(&geometry, TableKey::ShiftTab) {
            TablePlan::AddRow {
                insert_at,
                text,
                cell,
            } => {
                let first = geometry.rows.first().expect("rows");
                assert_eq!(insert_at, first.line.start);
                assert_eq!(text, "|  |  |\n");
                assert_eq!(
                    cell.start.0,
                    insert_at + 1 + 3,
                    "the last cell of the new row"
                );
            }
            other => panic!("expected a new row above, got {other:?}"),
        }
    }

    #[test]
    fn up_and_down_stay_in_the_column_and_keep_the_place_inside_the_cell() {
        let source = source();
        // Two bytes into `a`? `a` is one byte; put the caret one byte past it, in the chrome.
        let caret = SourceOffset(at(&source, "a |").0 + 1);
        let geometry = table_geometry_at(&map(&source), caret).expect("a table cell");
        match table_key_plan(&geometry, TableKey::Down) {
            TablePlan::Cell {
                range,
                select,
                offset_in_cell,
            } => {
                assert_eq!(&source[range.start.0..range.end.0], "c");
                assert!(
                    !select,
                    "an arrow moves the caret, it does not select the cell"
                );
                assert_eq!(offset_in_cell, 1);
            }
            other => panic!("expected the cell below, got {other:?}"),
        }
        match table_key_plan(&geometry, TableKey::Up) {
            TablePlan::Cell { range, .. } => {
                assert_eq!(&source[range.start.0..range.end.0], "one");
            }
            other => panic!("expected the cell above, got {other:?}"),
        }
    }

    #[test]
    fn an_arrow_at_the_edge_of_the_table_is_not_a_table_gesture() {
        let source = source();
        let top = table_geometry_at(&map(&source), at(&source, "one")).expect("a table cell");
        assert_eq!(table_key_plan(&top, TableKey::Up), TablePlan::Pass);
        let bottom = table_geometry_at(&map(&source), at(&source, "d |")).expect("a table cell");
        assert_eq!(table_key_plan(&bottom, TableKey::Down), TablePlan::Pass);
    }

    #[test]
    fn a_short_row_keeps_the_column_and_lands_inside_the_row() {
        // The second body row has one cell where the header has two; the projection pads it with an
        // empty cell whose range sits one byte past the closing pipe. `Down` from the second column
        // must stay in the second column — and must not hand the caret an offset outside the row,
        // where the next keystroke would write `| c |x` and end the table.
        let source = "| one | two |\n| --- | --- |\n| a | b |\n| c |\n";
        let geometry = table_geometry_at(&map(source), at(source, "b |")).expect("a table cell");
        match table_key_plan(&geometry, TableKey::Down) {
            TablePlan::Cell { range, select, .. } => {
                assert!(!select);
                assert_eq!(range.start.0, range.end.0, "the padded cell holds no text");
                assert_eq!(
                    &source[range.start.0..],
                    "|\n",
                    "the caret sits just inside the row's closing pipe"
                );
            }
            other => panic!("expected the padded cell, got {other:?}"),
        }
    }

    #[test]
    fn enter_from_the_header_reaches_the_first_body_row_and_not_the_delimiter() {
        let source = source();
        let geometry = table_geometry_at(&map(&source), at(&source, "one")).expect("a table cell");
        assert_eq!(geometry.row, 0);
        match table_key_plan(&geometry, TableKey::Enter) {
            TablePlan::Cell { range, select, .. } => {
                assert_eq!(&source[range.start.0..range.end.0], "a");
                assert!(select);
            }
            other => panic!("expected the first body row, got {other:?}"),
        }
    }

    #[test]
    fn tab_and_shift_tab_step_over_the_delimiter_row() {
        let source = source();
        // The last header cell wraps into the first body row, not into `---`.
        let header = table_geometry_at(&map(&source), at(&source, "two")).expect("a table cell");
        match table_key_plan(&header, TableKey::Tab) {
            TablePlan::Cell { range, .. } => {
                assert_eq!(&source[range.start.0..range.end.0], "a");
            }
            other => panic!("expected the first body row, got {other:?}"),
        }
        // And the first body cell wraps back into the header's last cell, not into `---`.
        let body = table_geometry_at(&map(&source), at(&source, "a |")).expect("a table cell");
        match table_key_plan(&body, TableKey::ShiftTab) {
            TablePlan::Cell { range, .. } => {
                assert_eq!(&source[range.start.0..range.end.0], "two");
            }
            other => panic!("expected the header's last cell, got {other:?}"),
        }
    }

    #[test]
    fn the_line_break_is_br_and_not_a_newline() {
        assert_eq!(TABLE_CELL_LINE_BREAK, "<br>");
        assert_eq!(
            table_line_break_plan(),
            TablePlan::Insert(TABLE_CELL_LINE_BREAK)
        );
    }

    /// Iteration 105, item 2d: the tag is one glyph on screen, so one `Backspace` must clear all
    /// four of its bytes. Removing one left `<br` visible and took three more presses.
    #[test]
    fn a_delete_removes_the_whole_br_tag_and_never_half_of_it() {
        let source = "| A | B |\n| --- | --- |\n| one<br>two | x |\n";
        let map = map(source);
        let tag = at(source, "<br>");
        // The caret at the end of the tag, as it is right after typing it: `Backspace` takes the tag.
        assert_eq!(
            table_atomic_span(&map, SourceOffset(tag.0 + 4), false),
            Some(tag..SourceOffset(tag.0 + 4))
        );
        // The caret at its start: `Delete` takes the same four bytes.
        assert_eq!(
            table_atomic_span(&map, tag, true),
            Some(tag..SourceOffset(tag.0 + 4))
        );
        // A caret *inside* the tag is answered in both directions, or the next keystroke would split
        // the tag in half.
        let inside = SourceOffset(tag.0 + 2);
        assert_eq!(
            table_atomic_span(&map, inside, false),
            Some(tag..SourceOffset(tag.0 + 4))
        );
        assert_eq!(
            table_atomic_span(&map, inside, true),
            Some(tag..SourceOffset(tag.0 + 4))
        );
        // Away from the tag both directions answer nothing, so the ordinary edit runs.
        assert_eq!(
            table_atomic_span(&map, SourceOffset(tag.0 - 1), false),
            None
        );
        assert_eq!(table_atomic_span(&map, SourceOffset(tag.0 + 4), true), None);
    }

    /// The escaped pipe is the other collapsed construct of a table cell: two source bytes drawn as
    /// one glyph, so deleting it has to take both — one byte would leave a bare `|` and end the cell.
    #[test]
    fn a_delete_removes_the_whole_escaped_pipe() {
        let source = "| A | B |\n| --- | --- |\n| one \\| two | x |\n";
        let map = map(source);
        let escape = at(source, "\\|");
        assert_eq!(
            table_atomic_span(&map, SourceOffset(escape.0 + 2), false),
            Some(escape..SourceOffset(escape.0 + 2)),
            "runs: {:?}",
            map.blocks[2].runs
        );
    }

    /// And outside a table the same bytes are ordinary text: the rule is the table's, not the run's.
    #[test]
    fn prose_is_not_a_table_and_has_no_atomic_construct() {
        let source = "before<br>after\n";
        let map = map(source);
        assert_eq!(table_atomic_span(&map, SourceOffset(10), false), None);
    }

    /// Iteration 106, item 4: a third click selects the cell the pointer is in, not the row's line.
    #[test]
    fn a_third_click_selects_the_cell_and_not_the_row() {
        let source = source();
        let map = map(&source);
        let cell = table_cell_range_at(&map, at(&source, "b |")).expect("a table cell");
        assert_eq!(&source[cell.start.0..cell.end.0], "b");
        assert!(
            !source[cell.start.0..cell.end.0].contains('|'),
            "the row's pipes are chrome, not the selection"
        );
        // The header cell too, and the first column, so the answer is not "the last cell".
        let first = table_cell_range_at(&map, at(&source, "one")).expect("a header cell");
        assert_eq!(&source[first.start.0..first.end.0], "one");
    }

    #[test]
    fn prose_and_the_delimiter_row_have_no_cell_to_select() {
        let source = source();
        let map = map(&source);
        assert_eq!(table_cell_range_at(&map, at(&source, "Notes")), None);
        assert_eq!(table_cell_range_at(&map, at(&source, "---")), None);
        // A short row's real cell still selects its own text; the padded empty cell beside it has
        // nothing to select, which is why `table_cell_range_at` reports an empty range as `None`.
        let short = "| one | two |\n| --- | --- |\n| a | b |\n| c |\n";
        let short_map =
            build_display_map_with_source_mode(short, Revision(1), usize::MAX, None, false);
        assert_eq!(
            table_cell_range_at(&short_map, at(short, "c |")),
            Some(at(short, "c")..SourceOffset(at(short, "c").0 + 1))
        );
        assert_eq!(
            table_cell_range_at(&short_map, SourceOffset(short.trim_end().len())),
            None,
            "the padded cell holds no text"
        );
    }
}
