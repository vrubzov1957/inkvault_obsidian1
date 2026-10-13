//! Pure helpers moved out of `window.rs` in iteration 68 (plan phase 2).
//!
//! Moved verbatim; `pub(super)` and the `use table_layout::*;` in `mod.rs` keep every call site
//! unchanged.

use super::*;

/// Shape `text` as a single unwrapped line and return its width in pixels.
///
/// A table's column widths have to be exact for the typography that is actually on screen, so the
/// representative strings the projection selected are measured with the real text system instead of
/// estimated from character counts. `weight` matters: header cells render bold, and a bold run is
/// wider than the regular one it would otherwise be measured with.
pub(super) fn measure_table_text(
    text: &str,
    font_family: &str,
    font_size: f32,
    weight: FontWeight,
    window: &mut Window,
) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let mut base = font(font_family.to_owned());
    base.weight = weight;
    let mut widest = 0.0f32;
    // A table cell is parsed from a single source line and therefore cannot contain a newline, but
    // `shape_line` panics on one, so split defensively and keep the widest line.
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        let runs = [TextRun {
            len: line.len(),
            font: base.clone(),
            color: Hsla::from(TEXT),
            background_color: None,
            underline: None,
            strikethrough: None,
        }];
        let shaped =
            window
                .text_system()
                .shape_line(line.to_owned().into(), px(font_size), &runs, None);
        widest = widest.max(f32::from(shaped.width));
    }
    widest
}

/// Measure — or reuse — the min-content and max-content pixel width of every column of one table.
///
/// The result is cached on the table's shared `Arc<MarkdownTableColumns>` plus the typography
/// generation, so every row of the table resolves the same widths and only the first row of the
/// first frame pays for shaping.
pub(super) fn table_column_metrics_px(
    columns: &Arc<MarkdownTableColumns>,
    cache: &Rc<RefCell<EditorTableMetricsCache>>,
    typography_generation: u64,
    font_family: &str,
    font_size: f32,
    window: &mut Window,
) -> Arc<EditorTableMetrics> {
    if let Some(metrics) = cache.borrow().get(columns, typography_generation) {
        return metrics;
    }
    let mut min = Vec::with_capacity(columns.columns.len());
    let mut max = Vec::with_capacity(columns.columns.len());
    for column in &columns.columns {
        // The header row renders bold and body rows render regular, and a representative string does
        // not record which row it came from, so measure both weights and keep the wider. A column
        // then never clips whichever of its rows happens to be the widest.
        let min_width = measure_table_text(
            &column.longest_token,
            font_family,
            font_size,
            FontWeight::NORMAL,
            window,
        )
        .max(measure_table_text(
            &column.longest_token,
            font_family,
            font_size,
            FontWeight::BOLD,
            window,
        ));
        let max_width = measure_table_text(
            &column.longest_cell,
            font_family,
            font_size,
            FontWeight::NORMAL,
            window,
        )
        .max(measure_table_text(
            &column.longest_cell,
            font_family,
            font_size,
            FontWeight::BOLD,
            window,
        ));
        min.push(min_width);
        max.push(max_width.max(min_width));
    }
    let metrics = Arc::new(EditorTableMetrics { min, max });
    cache
        .borrow_mut()
        .insert(columns.clone(), typography_generation, metrics.clone());
    metrics
}

/// Split the width a table row has to fill into one border-box width per cell.
///
/// `readable_width` is the row's own border-box width. The row spends its left and right edge on
/// chrome, every cell spends its horizontal padding, and every cell past the first also spends the
/// vertical rule that separates it from its neighbour. Only what remains of the row can hold text,
/// so the CSS automatic table layout runs on that remainder and each cell gets its own chrome added
/// back afterwards.
///
/// Whenever the content fits, the result sums to exactly `readable_width - 2 * TABLE_ROW_EDGE_WIDTH`.
/// That is what keeps the right edge of the last column flush with the rest of the text column
/// instead of drifting by a padding or a border per cell.
pub(super) fn table_cell_box_widths(
    min: &[f32],
    max: &[f32],
    readable_width: f32,
    cell_padding: f32,
) -> Vec<f32> {
    let overhead = |cell_index: usize| {
        2.0 * cell_padding
            + if cell_index > 0 {
                TABLE_CELL_RULE_WIDTH
            } else {
                0.0
            }
    };
    let total_overhead: f32 = (0..min.len().max(max.len())).map(overhead).sum();
    let available_content = (readable_width - 2.0 * TABLE_ROW_EDGE_WIDTH - total_overhead).max(1.0);
    distribute_table_column_widths(min, max, available_content)
        .into_iter()
        .enumerate()
        .map(|(cell_index, content_width)| content_width + overhead(cell_index))
        .collect()
}
