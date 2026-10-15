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
        return source_offset_for_pointer(block, Some(&cell.layout), cell.visible_offset, point);
    }
    source_offset_for_pointer(block, row.layout.as_ref(), row.visible_offset, point)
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

pub(super) fn source_offset_for_pointer(
    block: &VisualBlock,
    layout: Option<&EditorTextLayout>,
    visible_offset: usize,
    position: Point<Pixels>,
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
    let local = layout
        .index_for_position(position)
        .unwrap_or_else(|nearest| nearest)
        .min(layout.len());
    if visible_offset > 0
        && f32::from(position.x) < f32::from(layout.bounds().origin.x)
        && let Some(task_marker) = block.task_marker.as_ref()
    {
        return task_marker.start;
    }
    let visible = visible_offset
        .saturating_add(local)
        .min(block.visible_text().len());
    visible_byte_to_source(block, visible)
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
