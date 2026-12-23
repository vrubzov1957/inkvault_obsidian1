use super::*;

fn close(left: f32, right: f32) -> bool {
    (left - right).abs() < 0.01
}

/// The chrome a cell adds around its text, which is what the width arithmetic has to account
/// for: padding on both sides, plus the vertical rule every cell past the first draws.
fn chrome(cell_index: usize, padding: f32) -> f32 {
    2.0 * padding
        + if cell_index > 0 {
            TABLE_CELL_RULE_WIDTH
        } else {
            0.0
        }
}

#[test]
fn table_row_box_widths_fill_the_readable_column_exactly() {
    // A row that fits must end flush with the readable column: the only width the row keeps for
    // itself is its own left/right border. An off-by-one in the padding or rule bookkeeping
    // shows up here as a table whose right edge drifts away from the rest of the text.
    for columns in 1..=6usize {
        let min = vec![20.0; columns];
        let max = vec![60.0; columns];
        let widths = table_cell_box_widths(&min, &max, 700.0, TABLE_CELL_PADDING_X);
        assert_eq!(widths.len(), columns);
        let expected = 700.0 - 2.0 * TABLE_ROW_EDGE_WIDTH;
        assert!(
            close(widths.iter().sum::<f32>(), expected),
            "columns={columns} sum={} expected={expected}",
            widths.iter().sum::<f32>()
        );
    }
}

#[test]
fn table_row_box_widths_never_squeeze_text_below_min_content() {
    // Every cell must still hold its min-content text plus its own chrome, and a column may only
    // exceed max-content by the share of surplus the distribution handed it.
    let min = [48.0, 120.0, 16.0];
    let max = [90.0, 260.0, 16.0];
    for step in 0..=200 {
        let readable = 200.0 + step as f32 * 4.0;
        let widths = table_cell_box_widths(&min, &max, readable, TABLE_CELL_PADDING_X);
        for (index, width) in widths.iter().enumerate() {
            let floor = min[index] + chrome(index, TABLE_CELL_PADDING_X);
            assert!(
                *width >= floor - 0.01,
                "readable={readable} column={index} width={width} below its min-content floor {floor}"
            );
        }
    }
}

#[test]
fn table_row_box_widths_keep_the_columns_in_proportion() {
    // Replacing equal-width `flex_1` cells with a real automatic table layout is the point of
    // this iteration: a column holding a sentence has to end up far wider than one holding a
    // number. Equal cells would both have received 300 px in the roomy case below.
    let min = [40.0, 40.0];
    let max = [300.0, 40.0];
    let widths = table_cell_box_widths(&min, &max, 600.0, TABLE_CELL_PADDING_X);
    assert!(widths[0] > widths[1] * 2.0, "{widths:?}");
    assert!(widths[0] > 300.0 + chrome(0, TABLE_CELL_PADDING_X));
    assert!(widths[1] >= 40.0 + chrome(1, TABLE_CELL_PADDING_X));
    // Squeezed, the CSS rule hands the narrow column exactly its max-content width and nothing
    // more, while the wide column absorbs every remaining pixel.
    let widths = table_cell_box_widths(&min, &max, 200.0, TABLE_CELL_PADDING_X);
    assert!(
        close(widths[1], 40.0 + chrome(1, TABLE_CELL_PADDING_X)),
        "{widths:?}"
    );
    assert!(widths[0] > widths[1], "{widths:?}");
    assert!(close(
        widths.iter().sum::<f32>(),
        200.0 - 2.0 * TABLE_ROW_EDGE_WIDTH
    ));
}

#[test]
fn table_row_box_widths_degrade_honestly_when_nothing_fits() {
    // An unbreakable token wider than the whole column cannot be made to fit. The row is allowed
    // to overflow rather than clip the word, but every width must stay finite and at least the
    // min-content floor.
    let widths = table_cell_box_widths(
        &[400.0, 300.0],
        &[400.0, 300.0],
        120.0,
        TABLE_CELL_PADDING_X,
    );
    assert!(widths.iter().all(|width| width.is_finite()));
    assert!(widths[0] >= 400.0);
    assert!(widths[1] >= 300.0);
    // Degenerate inputs must not produce NaN or a negative width.
    let widths = table_cell_box_widths(&[], &[], 0.0, TABLE_CELL_PADDING_X);
    assert!(widths.is_empty());
    let widths = table_cell_box_widths(&[0.0], &[0.0], 0.0, TABLE_CELL_PADDING_X);
    assert_eq!(widths.len(), 1);
    assert!(widths[0] > 0.0 && widths[0].is_finite());
}

#[test]
fn table_cells_wrap_and_align_on_the_text_instead_of_the_block() {
    // The rendering contract this iteration established. `whitespace_nowrap` is what clipped long
    // cells, and `justify_*` can only move the whole text block, which would leave every wrapped
    // line left-aligned — so alignment has to be expressed as `text_align`, and the cell must be
    // a column stack whose default `align-items: stretch` gives the text the full cell width.
    // Iteration 68: the table renderer branch moved from the flat `window.rs` (then `mod.rs`) into
    // `editor_render.rs` together with `render_editor_block`, so that is the source this reads.
    let source = include_str!("editor_render.rs");
    let branch = source
        .split_once("if table.kind == MarkdownTableRowKind::Separator {")
        .expect("table renderer branch present")
        .1;
    let branch = branch
        .split_once("} else if is_code {")
        .expect("table branch ends before the code branch")
        .0;
    assert!(!branch.contains("whitespace_nowrap"));
    // Alignment is computed once from the parsed cell alignment and then applied to the text; the
    // variable name is part of the contract the iteration-112 refactor introduced, so the guard
    // reads it instead of pinning the old inline `match` expression.
    assert!(branch.contains("let cell_align = match cell.alignment {"));
    assert!(branch.contains("text_align(cell_align)"));
    assert!(branch.contains("flex_col()"));
    assert!(branch.contains("justify_center()"));
    assert!(branch.contains("distribute_table_column_widths") || branch.contains("box_widths"));
    // Every alignment the parser can produce maps to a distinct text alignment.
    assert!(branch.contains("TextAlign::Center"));
    assert!(branch.contains("TextAlign::Right"));
    assert!(branch.contains("TextAlign::Left"));
}

#[test]
fn table_column_metrics_are_cached_per_table_and_typography() {
    // The cache is what keeps shaping off the frame budget, and its key has to distinguish both
    // a different table and a different typography — otherwise a font change would silently keep
    // the old widths.
    let mut cache = EditorTableMetricsCache::default();
    let first = Arc::new(MarkdownTableColumns {
        columns: vec![inkvault_core::display_map::MarkdownTableColumn {
            longest_token: "token".into(),
            longest_cell: "a much longer cell".into(),
            metric_cells: Vec::new(),
        }],
    });
    let second = Arc::new(MarkdownTableColumns {
        columns: vec![inkvault_core::display_map::MarkdownTableColumn {
            longest_token: "other".into(),
            longest_cell: "another cell".into(),
            metric_cells: Vec::new(),
        }],
    });
    assert!(cache.get(&first, 1, 0, 0).is_none());
    cache.insert(
        first.clone(),
        1,
        0,
        0,
        Arc::new(EditorTableMetrics {
            min: vec![10.0],
            max: vec![90.0],
        }),
    );
    let hit = cache
        .get(&first, 1, 0, 0)
        .expect("same table, same typography");
    assert!(close(hit.min[0], 10.0) && close(hit.max[0], 90.0));
    // Same table, new typography: a miss, so the widths get re-measured for the new font.
    assert!(cache.get(&first, 2, 0, 0).is_none());
    // A new inline-math generation or editor width re-measures formula columns.
    assert!(cache.get(&first, 1, 1, 0).is_none());
    assert!(cache.get(&first, 1, 0, 1).is_none());
    // A different table is never served the first table's widths.
    assert!(cache.get(&second, 1, 0, 0).is_none());
}

/// A table that fits has nothing to scroll, and one that does not has exactly its surplus.
///
/// The reader's report (iteration 86, item 3) was a table squeezed into the readable column with its
/// last column running off the right edge: the CSS distribution had already refused to go below
/// min-content, so the row was *wider* than the column and simply clipped. The travel is that
/// surplus and nothing else — a row given more travel than it needs can be scrolled into empty
/// space, and a row given less hides the very column the reader is trying to reach.
#[test]
fn table_horizontal_travel_is_exactly_the_surplus_over_the_readable_column() {
    // Fits: the distribution spreads the surplus, so the row is exactly the column and travel is 0.
    for readable in [240.0f32, 400.0, 700.0, 1200.0] {
        let widths = table_cell_box_widths(
            &[40.0, 60.0],
            &[120.0, 200.0],
            readable,
            TABLE_CELL_PADDING_X,
        );
        assert!(
            close(
                table_horizontal_overflow(&widths, readable, TABLE_ROW_EDGE_WIDTH),
                0.0
            ),
            "readable={readable} widths={widths:?} must not scroll"
        );
    }
    // Does not fit: min-content is 400 + 300 of text, which no 300 px column can hold.
    let widths = table_cell_box_widths(
        &[400.0, 300.0],
        &[400.0, 300.0],
        300.0,
        TABLE_CELL_PADDING_X,
    );
    let natural = table_row_natural_width(&widths, TABLE_ROW_EDGE_WIDTH);
    let travel = table_horizontal_overflow(&widths, 300.0, TABLE_ROW_EDGE_WIDTH);
    assert!(close(travel, natural - 300.0), "{travel} vs {natural}");
    assert!(travel > 300.0, "the whole second column is off-screen");
    // The last column is reachable at the end of the travel and nowhere before it.
    assert!(close(natural - travel, 300.0));
}

/// The stored offset is clamped on **read**, so a table that stops overflowing draws at zero.
///
/// The offset outlives the layout that produced it — the window grows, the note is edited, the table
/// loses a column — and a number that is still "valid" in the sense of being finite would draw the
/// table shifted into empty space with its first column hidden. Clamping on read is what makes the
/// stored value a hint rather than a claim.
#[test]
fn a_stored_table_offset_is_clamped_to_the_layout_that_reads_it() {
    assert!(close(clamp_table_scroll(80.0, 100.0), 80.0));
    assert!(close(clamp_table_scroll(180.0, 100.0), 100.0));
    assert!(close(clamp_table_scroll(-40.0, 100.0), 0.0));
    // Nothing to scroll: every offset collapses to zero.
    assert!(close(clamp_table_scroll(80.0, 0.0), 0.0));
    // A NaN offset is answered as zero, not propagated into a paint position.
    assert!(close(clamp_table_scroll(f32::NAN, 100.0), 0.0));
    assert!(close(clamp_table_scroll(80.0, f32::NAN), 0.0));
    assert!(close(clamp_table_scroll(f32::INFINITY, 100.0), 0.0));
}

/// Every row of one table is drawn at the *same* offset, which is the whole point of keying it by
/// the table's group rather than keeping it in the row.
///
/// The row that is scrolled is not necessarily the row the reader is looking at, and a table whose
/// rows disagreed would shear at the boundary between two of them — the columns would stop lining up
/// exactly where the reader is reading. This asserts the shape of the lookup: one key per table,
/// shared by every row, and no key at all for a table that fits.
#[test]
fn a_table_offset_is_keyed_by_the_table_not_by_the_row() {
    use inkvault_core::display_map::MarkdownTableRowKind;

    let map = inkvault_core::display_map::build_display_map(
        "| a | b |\n| --- | --- |\n| 1 | 2 |\n",
        inkvault_core::Revision(1),
        usize::MAX,
    );
    let rows = map
        .blocks
        .iter()
        .filter_map(|block| block.table_row.as_ref())
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 3, "header, separator and one body row");
    // The separator carries no cells to draw, but it still belongs to the table -- and it still has
    // to answer with the table's group, or the two rows around it would scroll by different keys.
    assert_eq!(rows[0].kind, MarkdownTableRowKind::Header);
    assert!(rows.iter().all(|row| row.group == rows[0].group));
    // A second table in the same note is a different group, so its offset is its own.
    let two = inkvault_core::display_map::build_display_map(
        "| a |\n| --- |\n| 1 |\n\ntext\n\n| b |\n| --- |\n| 2 |\n",
        inkvault_core::Revision(1),
        usize::MAX,
    );
    let groups = two
        .blocks
        .iter()
        .filter_map(|block| block.table_row.as_ref())
        .map(|row| row.group)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(groups.len(), 2, "two tables, two offsets: {groups:?}");
}

/// A two-finger gesture on a trackpad is never one axis, so the table must not take a gesture whose
/// vertical component is the larger one.
///
/// This is the reader's report in its smallest form: with a "did the delta have an x" test, a swipe
/// meant to scroll the note moved the table sideways by the few pixels of horizontal noise the
/// gesture carried, while the note also scrolled — so both moved and neither answer was predictable.
#[test]
fn a_vertical_gesture_with_horizontal_noise_belongs_to_the_page() {
    // The shape of a real swipe down: 40 px of vertical travel, 2 px of the horizontal wobble every
    // trackpad produces.
    assert_eq!(
        table_wheel_claim(2.0, 40.0, 0.0, 300.0),
        TableWheelClaim::Leave
    );
    assert_eq!(
        table_wheel_claim(-2.0, 40.0, 100.0, 300.0),
        TableWheelClaim::Leave
    );
    // And a swipe sideways with a little vertical: the table takes it whole. A **leftward** swipe
    // (negative delta) is the one that pushes the row's content right, i.e. towards the columns
    // hidden on the left — which is the direction that has room at offset 0 (iteration 105).
    assert_eq!(
        table_wheel_claim(-40.0, 2.0, 0.0, 300.0),
        TableWheelClaim::Take(40.0)
    );
}

/// A gesture with no direction is the page's, and so is one the table cannot obey.
///
/// The tie rule keeps a 45-degree swipe from moving the table on a coin toss. The edge rule is the
/// one that matters in use: parked at the left edge of a wide table, a gesture that would push the
/// content further left must fall through to the note, or the reader cannot scroll the note at all
/// while the pointer is over the table.
#[test]
fn a_table_leaves_the_gesture_alone_when_it_has_nowhere_to_go() {
    // Equal magnitudes: no direction, so the page keeps it.
    assert_eq!(
        table_wheel_claim(30.0, 30.0, 0.0, 300.0),
        TableWheelClaim::Leave
    );
    assert_eq!(
        table_wheel_claim(-30.0, 30.0, 100.0, 300.0),
        TableWheelClaim::Leave
    );
    // At the left edge and asked to go further left. A rightward swipe (positive delta) is the one
    // that would decrease the offset below zero.
    assert_eq!(
        table_wheel_claim(20.0, 0.0, 0.0, 300.0),
        TableWheelClaim::Leave
    );
    // At the right edge and asked to go further right. A leftward swipe (negative delta) is the one
    // that would push the offset past the travel that is left.
    assert_eq!(
        table_wheel_claim(-20.0, 0.0, 300.0, 300.0),
        TableWheelClaim::Leave
    );
    // A table that does not overflow at all never takes the gesture, whatever the offset says.
    assert_eq!(
        table_wheel_claim(20.0, 0.0, 0.0, 0.0),
        TableWheelClaim::Leave
    );
    // A pure vertical wheel is the page's even in the middle of a wide table.
    assert_eq!(
        table_wheel_claim(0.0, -50.0, 150.0, 300.0),
        TableWheelClaim::Leave
    );
}

/// The table takes the gesture *and clamps it*, so a fast swipe cannot park the row past its own
/// last column and leave it there.
#[test]
fn a_claimed_gesture_is_clamped_to_the_travel_that_is_left() {
    // A long leftward swipe from the left edge is clamped at the far end of the travel.
    assert_eq!(
        table_wheel_claim(-500.0, 0.0, 0.0, 300.0),
        TableWheelClaim::Take(300.0)
    );
    // A long rightward swipe from part-way in is clamped at zero.
    assert_eq!(
        table_wheel_claim(500.0, 0.0, 120.0, 300.0),
        TableWheelClaim::Take(0.0)
    );
    // A NaN delta is not a gesture; answering `Take` here would move the row to a NaN offset.
    assert_eq!(
        table_wheel_claim(f32::NAN, 0.0, 10.0, 300.0),
        TableWheelClaim::Leave
    );
    assert_eq!(
        table_wheel_claim(20.0, f32::INFINITY, 10.0, 300.0),
        TableWheelClaim::Leave
    );
}

/// The two axes agree about which way a gesture points (iteration 105).
///
/// The reader's report was that one two-finger swipe moved the table one way and the note the other.
/// This is the rule in its smallest form: a gesture that scrolls *forward* — down the note, or
/// towards the columns hidden on the right — always **increases** the scroll position, and the
/// table's offset is a position, not a translation.
#[test]
fn a_forward_gesture_increases_the_scroll_position_on_both_axes() {
    // Forward = the wheel/gesture that advances through the document: negative delta on macOS,
    // which is the same sign gpui's `List` subtracts to advance its scroll top.
    assert_eq!(
        table_wheel_claim(-10.0, 0.0, 100.0, 300.0),
        TableWheelClaim::Take(110.0)
    );
    // Backward decreases it.
    assert_eq!(
        table_wheel_claim(10.0, 0.0, 100.0, 300.0),
        TableWheelClaim::Take(90.0)
    );
}
