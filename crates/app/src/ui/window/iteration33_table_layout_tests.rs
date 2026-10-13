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
    assert!(branch.contains("text_align(match cell.alignment"));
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
        }],
    });
    let second = Arc::new(MarkdownTableColumns {
        columns: vec![inkvault_core::display_map::MarkdownTableColumn {
            longest_token: "other".into(),
            longest_cell: "another cell".into(),
        }],
    });
    assert!(cache.get(&first, 1).is_none());
    cache.insert(
        first.clone(),
        1,
        Arc::new(EditorTableMetrics {
            min: vec![10.0],
            max: vec![90.0],
        }),
    );
    let hit = cache.get(&first, 1).expect("same table, same typography");
    assert!(close(hit.min[0], 10.0) && close(hit.max[0], 90.0));
    // Same table, new typography: a miss, so the widths get re-measured for the new font.
    assert!(cache.get(&first, 2).is_none());
    // A different table is never served the first table's widths.
    assert!(cache.get(&second, 1).is_none());
}
