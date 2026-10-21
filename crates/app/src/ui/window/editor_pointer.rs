//! Pure helpers moved out of `window.rs` in iteration 68 (plan phase 2).
//!
//! Moved verbatim; `pub(super)` and the `use editor_pointer::*;` in `mod.rs` keep every call site
//! unchanged.

use super::*;

pub(super) fn editor_pointer_row_for_point(
    rows: &[EditorPointerRowLayout],
    point: Point<Pixels>,
) -> Option<EditorPointerRowLayout> {
    rows.iter()
        .filter(|row| {
            f32::from(point.y) >= f32::from(row.bounds.top())
                && f32::from(point.y) < f32::from(row.bounds.bottom())
        })
        .min_by_key(|row| row.block_index)
        .cloned()
}

/// The extra height the editor context menu needs for its spelling block.
///
/// The block is present whenever the menu was opened over a word the last pass **flagged**, and it is
/// made of up to `CONTEXT_MENU_SPELLING_ROWS` corrections plus one "Add to dictionary" row. Both
/// numbers are known before the menu is painted, because the corrections were resolved when it opened
/// and the flagged-ness is what put the block there at all. There is therefore no placeholder case to
/// reserve room for, and the estimate is the height rather than a guess at it.
///
/// The "Add to dictionary" row is counted **even when there is no correction to offer**. That is the
/// whole point of it: a word the platform flags but cannot correct is exactly the word a reader wants
/// to claim, and a menu that grew that row a frame after it opened would jump under the pointer. The
/// reader asked for the height to be final on the first paint; it is.
///
/// A free function rather than an inline `match` so the menu's geometry stays one screenful.
pub(super) fn spelling_block_height(menu: &ContextMenuState) -> f32 {
    let Some(spelling) = menu.spelling.as_ref() else {
        return 0.0;
    };
    let rows = spelling.suggestions.len().min(CONTEXT_MENU_SPELLING_ROWS);
    // +1 is the "Add to dictionary" row, which the block carries whether or not it has a correction
    // above it.
    (rows as f32 + 1.0) * CONTEXT_MENU_ROW_HEIGHT + CONTEXT_MENU_SEPARATOR_HEIGHT
}

/// The source offset under `point`, resolved from the rows painted during prepaint.
///
/// The editor's right-click path cannot ask the selection where the pointer is, because a
/// right-click must not move the caret. It therefore redoes the hit test against the same row
/// geometry a drag-selection uses — but with the plain hit test, not the selection variant: a
/// pointer outside the painted band has no word under it, and guessing the nearest row would
/// offer corrections for a word the user never clicked.
pub(super) fn editor_offset_for_pointer(
    rows: &[EditorPointerRowLayout],
    map: &DisplayMap,
    point: Point<Pixels>,
) -> Option<SourceOffset> {
    let row = editor_pointer_row_for_point(rows, point)?;
    let block = map.blocks.get(row.block_index)?;
    Some(source_offset_for_pointer_row(block, &row, point))
}

/// The source offset under `point` inside one captured row, resolving a rendered table cell first.
///
/// A rendered Markdown table row is the one row with no layout of its own: the table places the
/// cells, so the second column's glyphs are not where a layout of the concatenated cells would put
/// them, and measuring the pointer against such a layout would name a byte the reader is not
/// pointing at. Each cell is therefore measured where it was painted, and the cell under the
/// pointer answers.
///
/// A point in the row's own chrome — the border between two cells, the padding around the table —
/// is answered by the **nearest** cell rather than by nothing. That is what a text editor does with
/// a click past the end of a line, and it is the only answer that keeps a click on a column divider
/// inside the column the reader aimed at.
pub(super) fn source_offset_for_pointer_row(
    block: &VisualBlock,
    row: &EditorPointerRowLayout,
    point: Point<Pixels>,
) -> SourceOffset {
    if let Some(cell) = pointer_cell_for_point(&row.cells.borrow(), point) {
        return source_offset_for_pointer(
            block,
            Some(&cell.layout),
            cell.visible_offset,
            point,
            PointerScope::Segment,
        );
    }
    source_offset_for_pointer(
        block,
        row.layout.as_ref(),
        row.visible_offset,
        point,
        PointerScope::WholeRow,
    )
}

/// Which cell of a rendered Markdown table row answers for `point`.
///
/// The cell whose box contains the point wins. Failing that the **nearest** cell does, so that a
/// point in the row's own chrome — the border between two cells, the padding around the table —
/// still names a byte instead of nothing. That is what a text editor does with a click past the end
/// of a line, and it is the only answer that keeps a click on a column divider inside the column the
/// reader aimed at.
///
/// Split out from the mapping so the *choice* can be tested on its own: it depends only on where the
/// cells were painted, while turning the choice into a byte needs a text system.
pub(super) fn pointer_cell_for_point(
    cells: &[EditorPointerCellLayout],
    point: Point<Pixels>,
) -> Option<&EditorPointerCellLayout> {
    cells
        .iter()
        .find(|cell| cell.bounds.contains(&point))
        .or_else(|| {
            cells.iter().min_by(|left, right| {
                pointer_cell_horizontal_distance(left, point)
                    .total_cmp(&pointer_cell_horizontal_distance(right, point))
            })
        })
}

/// How far `point` is outside one cell, horizontally. Zero when the point is within the cell's
/// painted width, which is the case the caller is looking for.
pub(super) fn pointer_cell_horizontal_distance(
    cell: &EditorPointerCellLayout,
    point: Point<Pixels>,
) -> f32 {
    let x = f32::from(point.x);
    let left = f32::from(cell.bounds.left());
    let right = f32::from(cell.bounds.right());
    if x < left {
        left - x
    } else if x > right {
        x - right
    } else {
        0.0
    }
}

/// Resolve the row a drag-selection should extend to.
///
/// Unlike the plain hit test this also answers for a pointer that has left the painted band — above
/// the first painted row or below the last — because edge-autoscroll keeps growing the selection
/// while the pointer is held still outside the viewport. `source_offset_for_pointer` clamps the
/// horizontal lookup into the returned row, so a pointer below the band resolves to that row's end
/// and one above it to that row's start, exactly like a text editor.
pub(super) fn editor_pointer_row_for_selection(
    rows: &[EditorPointerRowLayout],
    point: Point<Pixels>,
) -> Option<EditorPointerRowLayout> {
    if let Some(row) = editor_pointer_row_for_point(rows, point) {
        return Some(row);
    }
    rows.iter()
        .min_by(|left, right| {
            pointer_row_vertical_distance(left, point)
                .total_cmp(&pointer_row_vertical_distance(right, point))
                .then_with(|| left.block_index.cmp(&right.block_index))
        })
        .cloned()
}

pub(super) fn pointer_row_vertical_distance(
    row: &EditorPointerRowLayout,
    point: Point<Pixels>,
) -> f32 {
    let y = f32::from(point.y);
    let top = f32::from(row.bounds.top());
    let bottom = f32::from(row.bounds.bottom());
    if y < top {
        top - y
    } else if y > bottom {
        y - bottom
    } else {
        0.0
    }
}

/// How far the layout answers for, as the pointer maps it.
///
/// * [`PointerScope::WholeRow`] — the layout paints the row's whole visible extent, so a pointer
///   outside its glyphs is outside the *block's* glyphs and reaches the block's own edges (see
///   [`PointerEdge`]).
/// * [`PointerScope::Segment`] — the layout paints one segment of the row (a rendered table
///   cell). A pointer outside the segment's glyphs is still between the block's glyphs — the
///   cell's neighbours are painted beside it — so only the interior hit test answers, and a
///   divider click stays inside the column the reader aimed at.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum PointerScope {
    WholeRow,
    Segment,
}

pub(super) fn source_offset_for_pointer(
    block: &VisualBlock,
    layout: Option<&EditorTextLayout>,
    visible_offset: usize,
    position: Point<Pixels>,
    scope: PointerScope,
) -> SourceOffset {
    let Some(layout) = layout else {
        return block
            .runs
            .iter()
            .find_map(|run| match run {
                inkvault_core::display_map::VisualRun::Image { source, .. } => Some(source.start),
                _ => None,
            })
            .unwrap_or(block.source.start);
    };
    if visible_offset > 0
        && f32::from(position.x) < f32::from(layout.bounds().origin.x)
        && let Some(task_marker) = block.task_marker.as_ref()
    {
        return task_marker.start;
    }
    let interior = layout
        .index_for_position(position)
        .unwrap_or_else(|nearest| nearest)
        .min(layout.len());
    let edge = match scope {
        PointerScope::WholeRow => pointer_edge_beyond_glyphs(
            layout.block_edge_for_pointer(position),
            interior,
            layout.len(),
        ),
        PointerScope::Segment => PointerEdge::Within,
    };
    pointer_source_offset(block, layout.len(), visible_offset, interior, edge)
}

/// The pointer's source offset, decided. Split from the geometry above so it can be tested
/// without a text system: everything here is byte arithmetic over the block's runs.
///
/// The interior path is the ordinary hit test: the layout-local byte under the pointer, rebased
/// by `visible_offset` and mapped through the block's runs. The two edges are the positions the
/// hit test can never produce, because it clamps — a pointer before the block's first glyph maps
/// to `block.source.start` and one past its last glyph to `block.source.end`, so the caret can
/// be placed outside a pair of hidden markers (say the `**` around a bolded word) by clicking in
/// the margins, exactly where the markers themselves are not painted.
pub(super) fn pointer_source_offset(
    block: &VisualBlock,
    layout_len: usize,
    visible_offset: usize,
    interior_local: usize,
    edge: PointerEdge,
) -> SourceOffset {
    match edge {
        PointerEdge::Before => block.source.start,
        PointerEdge::After => block.source.end,
        PointerEdge::Within => {
            let visible = visible_offset
                .saturating_add(interior_local.min(layout_len))
                .min(block.visible_text().len());
            visible_byte_to_source(block, visible)
        }
    }
}

/// A pointer the interior hit test could not place is past the block's glyphs, and that is the
/// block's end.
///
/// The edge classifier is geometric and speaks only for the last visual row; a layout whose row
/// count disagrees with the painted one — a phantom wrap boundary at the end of the line, a block
/// whose last row is the one *after* the glyphs — then answers `Within` for a pointer that is
/// visibly past the word. The interior hit test is the authority on "past the glyphs": it clamps
/// to the layout's length, and no byte of the visible text is at that index. The reader's
/// `**Proxy**` is exactly this case: clicking right of `y` must reach `block.source.end` even when
/// the trailing `**` paints no width to aim at.
///
/// Whole-row only. A table cell is measured as a segment, and a pointer past a cell's own text is
/// still between the row's glyphs — the next cell is painted beside it — so widening it to the
/// row's end would move a divider click to the wrong column.
pub(super) fn pointer_edge_beyond_glyphs(
    edge: PointerEdge,
    interior_local: usize,
    layout_len: usize,
) -> PointerEdge {
    if edge == PointerEdge::Within && interior_local.min(layout_len) >= layout_len {
        PointerEdge::After
    } else {
        edge
    }
}

/// Convert a visible-text byte into the byte space of the shaped body layout. Markdown list/task
/// prefixes are laid out separately, so source positions inside a bullet/checkbox prefix must map
/// to visual body column zero instead of leaking raw Markdown marker bytes into vertical movement.
pub(super) fn editor_body_layout_local_byte(
    visible_byte: usize,
    visible_offset: usize,
    layout_len: usize,
) -> usize {
    visible_byte
        .max(visible_offset)
        .saturating_sub(visible_offset)
        .min(layout_len)
}

#[cfg(test)]
mod tests {
    use super::*;
    use inkvault_core::display_map::{TextStyleId, VisualRun};

    const PROXY_SOURCE_LEN: usize = "**Proxy**".len();

    /// The block the iteration-87 report measures: a bolded word in autopreview, whose stars are
    /// hidden and therefore unreachable by any interior hit test.
    fn proxy_block() -> VisualBlock {
        VisualBlock {
            source: SourceOffset(0)..SourceOffset(PROXY_SOURCE_LEN),
            line_index: 0,
            raw_reveal: false,
            code_block: None,
            code_line_number: None,
            code_language: None,
            list_content_start: None,
            task_marker: None,
            table_row: None,
            block_style: TextStyleId::Body,
            runs: vec![
                VisualRun::Hidden {
                    source: SourceOffset(0)..SourceOffset(2),
                },
                VisualRun::Text {
                    source: SourceOffset(2)..SourceOffset(7),
                    text: "Proxy".into(),
                    style: TextStyleId::Body,
                },
                VisualRun::Hidden {
                    source: SourceOffset(7)..SourceOffset(9),
                },
            ],
        }
    }

    #[test]
    fn a_pointer_before_the_first_glyph_reaches_the_block_start() {
        assert_eq!(
            pointer_source_offset(&proxy_block(), 5, 0, 0, PointerEdge::Before),
            SourceOffset(0),
            "the leading ** must be reachable from the left margin"
        );
    }

    #[test]
    fn a_pointer_past_the_last_glyph_reaches_the_block_end() {
        assert_eq!(
            pointer_source_offset(&proxy_block(), 5, 0, 5, PointerEdge::After),
            SourceOffset(9),
            "the trailing ** must be reachable from the right margin"
        );
    }

    #[test]
    fn an_interior_pointer_still_maps_through_the_runs() {
        let block = proxy_block();
        assert_eq!(
            pointer_source_offset(&block, 5, 0, 0, PointerEdge::Within),
            SourceOffset(2)
        );
        assert_eq!(
            pointer_source_offset(&block, 5, 0, 3, PointerEdge::Within),
            SourceOffset(5)
        );
        assert_eq!(
            pointer_source_offset(&block, 5, 0, 5, PointerEdge::Within),
            SourceOffset(7)
        );
    }

    #[test]
    fn a_block_without_hidden_runs_maps_one_to_one() {
        let block = VisualBlock {
            source: SourceOffset(0)..SourceOffset(5),
            line_index: 0,
            raw_reveal: false,
            code_block: None,
            code_line_number: None,
            code_language: None,
            list_content_start: None,
            task_marker: None,
            table_row: None,
            block_style: TextStyleId::Body,
            runs: vec![VisualRun::Text {
                source: SourceOffset(0)..SourceOffset(5),
                text: "Proxy".into(),
                style: TextStyleId::Body,
            }],
        };

        assert_eq!(
            pointer_source_offset(&block, 5, 0, 2, PointerEdge::Within),
            SourceOffset(2)
        );
        // The edges coincide with the interior mapping when nothing is hidden: both margins name
        // the byte the glyph band's own ends name.
        assert_eq!(
            pointer_source_offset(&block, 5, 0, 0, PointerEdge::Before),
            SourceOffset(0)
        );
        assert_eq!(
            pointer_source_offset(&block, 5, 0, 5, PointerEdge::After),
            SourceOffset(5)
        );
    }

    /// The reader's report: with the stars hidden, a click past the `y` must reach the end of the
    /// block even when the edge classifier could not name the last row. The interior hit test
    /// clamps to the layout's length, which is not a byte of the visible text, and that is the
    /// signal: the pointer is past the word, so the answer is the block's own end.
    #[test]
    fn a_pointer_past_the_visible_glyphs_reaches_the_block_end() {
        let edge = pointer_edge_beyond_glyphs(PointerEdge::Within, 5, 5);
        assert_eq!(edge, PointerEdge::After);
        assert_eq!(
            pointer_source_offset(&proxy_block(), 5, 0, 5, edge),
            SourceOffset(PROXY_SOURCE_LEN),
            "past the last glyph is after the hidden `**`, not before it"
        );
        assert_eq!(
            pointer_edge_beyond_glyphs(PointerEdge::Within, 9, 5),
            PointerEdge::After,
            "an interior index beyond the layout clamps to the same end"
        );
    }

    /// A segment (table cell) is never widened: a divider click must stay in the aimed column.
    #[test]
    fn a_segment_keeps_its_own_edge_rule() {
        assert_eq!(
            pointer_edge_beyond_glyphs(PointerEdge::Within, 3, 3),
            PointerEdge::After,
            "the helper states the whole-row rule"
        );
        // The call site is what narrows it to WholeRow; a cell passes `Within` straight through.
        assert_eq!(
            pointer_source_offset(&proxy_block(), 5, 0, 3, PointerEdge::Within),
            SourceOffset(5)
        );
    }

    /// The left half of the last glyph is still the interior byte: the reader who aims at the
    /// letter gets the caret beside it, not past the hidden run.
    #[test]
    fn the_left_half_of_the_last_glyph_stays_before_the_hidden_run() {
        assert_eq!(
            pointer_source_offset(&proxy_block(), 5, 0, 4, PointerEdge::Within),
            SourceOffset(6),
            "`y` starts at source byte 6"
        );
    }

    #[test]
    fn an_edge_click_on_a_table_cell_stays_inside_the_segment() {
        // A cell is measured with `PointerScope::Segment`, which never produces an edge, so the
        // nearest cell answers with its own first or last byte — the divider click stays in the
        // aimed column rather than jumping to the row's source start.
        let block = proxy_block();
        assert_eq!(
            pointer_source_offset(&block, 5, 2, 0, PointerEdge::Within),
            SourceOffset(4)
        );
    }
}
