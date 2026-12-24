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
    // Only the head of a representative string is measured (iteration 104, item 1b). Past the hard
    // cap a longer token cannot widen its column any further, so shaping the tail measures a number
    // nothing reads — and this runs on every keystroke in the table, because the representative
    // string is part of the metrics cache key.
    let text = match text
        .char_indices()
        .nth(TABLE_CELL_MEASURE_LIMIT_CHARS)
        .map(|(index, _)| index)
    {
        Some(index) => &text[..index],
        None => text,
    };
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
/// The result is cached on the table's shared `Arc<MarkdownTableColumns>` plus the typography,
/// inline-math and column width inputs, so every row of the table resolves the same widths and
/// only the first row of the first frame pays for shaping. Inline formula cells are measured from
/// their rendered-width placeholder instead of their LaTeX source (iteration 126).
#[allow(clippy::too_many_arguments)]
pub(super) fn table_column_metrics_px(
    columns: &Arc<MarkdownTableColumns>,
    cache: &Rc<RefCell<EditorTableMetricsCache>>,
    typography_generation: u64,
    inline_math_generation: u64,
    editor_width_px: u32,
    font_family: &str,
    font_size: f32,
    formula_px: u32,
    line_height: f32,
    max_formula_width: f32,
    inline_image_cache: &Rc<RefCell<InlineImageCache>>,
    inline_image_requests: &Sender<InlineImageRequest>,
    owner: InlineImageOwner,
    window: &mut Window,
) -> Arc<EditorTableMetrics> {
    if let Some(metrics) = cache.borrow().get(
        columns,
        typography_generation,
        inline_math_generation,
        editor_width_px,
    ) {
        return metrics;
    }
    // The character ceiling for this typography, resolved once per table: the font's `ch` advance
    // times the limit. `None` when the text system cannot answer, in which case the measured widths
    // are the only bound rather than a made-up pixel number.
    let character_cap = window
        .text_system()
        .ch_advance(
            window
                .text_system()
                .resolve_font(&font(font_family.to_owned())),
            px(font_size),
        )
        .ok()
        .map(|advance| f32::from(advance) * TABLE_COLUMN_MAX_CHARS as f32);
    let mut min = Vec::with_capacity(columns.columns.len());
    let mut max = Vec::with_capacity(columns.columns.len());
    let placeholder_widths = table_placeholder_widths(font_family, font_size, window);
    let mut formula_width = |latex: &str| -> Option<f32> {
        let state = formula_preview(
            latex,
            false,
            formula_px,
            inline_image_cache,
            inline_image_requests,
            owner,
        );
        match state {
            InlineImageState::Ready { width, height, .. } => {
                inline_formula_fit(width as f32, height as f32, max_formula_width, line_height)
                    .map(|(width, _)| width)
            }
            InlineImageState::Pending | InlineImageState::Failed => None,
        }
    };
    for column in &columns.columns {
        let (min_width, max_width) = if column.metric_cells.is_empty() {
            // Legacy fixtures carry only the two representative strings.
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
            (min_width, max_width)
        } else {
            let mut min_content = 0.0f32;
            let mut max_content = 0.0f32;
            for parts in &column.metric_cells {
                let rendered =
                    table_metric_cell_text(parts, &placeholder_widths, &mut formula_width);
                // The header row renders bold and body rows render regular, so measure both
                // weights and keep the wider.
                let cell_width = measure_table_text(
                    &rendered,
                    font_family,
                    font_size,
                    FontWeight::NORMAL,
                    window,
                )
                .max(measure_table_text(
                    &rendered,
                    font_family,
                    font_size,
                    FontWeight::BOLD,
                    window,
                ));
                max_content = max_content.max(cell_width);
                let token = inkvault_core::display_map::longest_unbreakable_token(&rendered);
                let token_width =
                    measure_table_text(token, font_family, font_size, FontWeight::NORMAL, window)
                        .max(measure_table_text(
                            token,
                            font_family,
                            font_size,
                            FontWeight::BOLD,
                            window,
                        ));
                min_content = min_content.max(token_width);
            }
            (min_content, max_content)
        };
        let (min_width, max_width) = clamp_table_widths(min_width, max_width, character_cap);
        min.push(min_width);
        max.push(max_width.max(min_width));
    }
    let metrics = Arc::new(EditorTableMetrics { min, max });
    cache.borrow_mut().insert(
        columns.clone(),
        typography_generation,
        inline_math_generation,
        editor_width_px,
        metrics.clone(),
    );
    metrics
}

/// Pixel advances for the placeholder alphabet at the table font.
fn table_placeholder_widths(
    font_family: &str,
    font_size: f32,
    window: &mut Window,
) -> editor_block::InlineMathPlaceholderWidths {
    let font_id = window
        .text_system()
        .resolve_font(&font(font_family.to_owned()));
    let advance = |ch: char| {
        window
            .text_system()
            .advance(font_id, px(font_size), ch)
            .map(|advance| f32::from(advance.width))
            .unwrap_or(font_size * 0.3)
    };
    editor_block::InlineMathPlaceholderWidths {
        nbsp: advance('\u{00A0}'),
        narrow_nbsp: advance('\u{202F}'),
        combining: advance('\u{034F}'),
        ascii: std::array::from_fn(|index| {
            advance(editor_block::INLINE_MATH_PLACEHOLDER_ASCII[index])
        }),
    }
}

/// Build one table cell's measurement text, replacing each inline formula's LaTeX with a
/// byte-preserving placeholder sized to its rendered width when the picture is ready.
fn table_metric_cell_text(
    parts: &[inkvault_core::display_map::MarkdownTableMetricPart],
    widths: &editor_block::InlineMathPlaceholderWidths,
    formula_width: &mut dyn FnMut(&str) -> Option<f32>,
) -> String {
    let mut out = String::new();
    for part in parts {
        match part {
            inkvault_core::display_map::MarkdownTableMetricPart::Text(text) => {
                out.push_str(text);
            }
            inkvault_core::display_map::MarkdownTableMetricPart::Math(latex) => {
                let placeholder = formula_width(latex).and_then(|target| {
                    editor_block::inline_math_placeholder(latex.len(), target, widths)
                });
                match placeholder {
                    Some(placeholder) => out.push_str(&placeholder),
                    // Pending/failed pictures keep the LaTeX width, the same fallback the cell
                    // itself shows while the formula raster is not ready.
                    None => out.push_str(latex),
                }
            }
        }
    }
    out
}

/// The longest a representative string is shaped for a column measurement, in characters.
///
/// Past the character ceiling no longer token can widen its column any further, so shaping the rest
/// of a 10 000-character token measures a number nothing reads — and it is measured again on every
/// keystroke inside the table, because the token is part of the metrics cache key.
const TABLE_CELL_MEASURE_LIMIT_CHARS: usize = 240;

/// The reader's ceiling on a rendered column's width, in the editor font's own characters
/// (iteration 104, item 1b).
///
/// Without it a single unbreakable token had no upper bound: a pasted URL or a base64 line made one
/// column thousands of pixels wide, the row scrolled sideways, and the reader could never see the
/// whole table. The limit is expressed in characters rather than pixels so it follows the typography
/// the reader chose — it is the same `ch` advance the editor's own wrap readouts use — and it is
/// deliberately light (a wide column may still be wide) because the alternative is a table that
/// rewraps every ordinary sentence.
const TABLE_COLUMN_MAX_CHARS: usize = 80;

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

/// One column's measured widths, bounded by the character ceiling.
///
/// Both bounds are clamped, not only the min-content one: a column with spare room is distributed up
/// to its max-content width, so leaving max-content unbounded would let exactly the token the limit
/// exists for widen the column as soon as the window had room for it.
#[must_use]
fn clamp_table_widths(min: f32, max: f32, cap: Option<f32>) -> (f32, f32) {
    match cap {
        Some(cap) => (min.min(cap), max.min(cap)),
        None => (min, max),
    }
}

/// The width of a rendered table's own border box, given the text column and the gutter its "add
/// column" control lives in (iteration 103, item 1c).
///
/// The control used to be an absolutely positioned overlay on the row's right edge, which put its
/// `+` **inside** the last cell: a click there was ambiguous between "add a column" and "put the
/// caret in this cell". Spending the gutter on chrome instead means the border box ends before the
/// control starts, so nothing overlaps anything. The two invariants are that the table is strictly
/// narrower than the column it sits in and that a degenerate column cannot produce a negative
/// width.
#[must_use]
pub(super) fn table_border_box_width(readable_width: f32, gutter: f32) -> f32 {
    if !readable_width.is_finite() || !gutter.is_finite() {
        return 1.0;
    }
    (readable_width - gutter).max(1.0)
}

/// The width a table row needs to draw its cells, borders included.
///
/// When the content fits, [`table_cell_box_widths`] has already made this exactly the readable
/// column, so the two agree. When it does not, this is *wider* — the CSS distribution refuses to go
/// below min-content — and the surplus is what the reader may travel sideways.
#[must_use]
pub(super) fn table_row_natural_width(box_widths: &[f32], edge_width: f32) -> f32 {
    box_widths.iter().sum::<f32>() + 2.0 * edge_width
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Iteration 104, item 1b: a column stops at the character ceiling. A long, unbroken token is
    /// measured, then clamped, so the text wraps at the limit instead of widening the cell — and a
    /// column that already fits is left exactly as measured.
    #[test]
    fn a_formula_metric_cell_uses_a_rendered_width_placeholder() {
        let widths = editor_block::InlineMathPlaceholderWidths {
            nbsp: 4.4,
            narrow_nbsp: 1.8,
            combining: 0.0,
            ascii: [4.2, 4.6, 5.6, 8.7, 9.6, 9.8, 14.2, 15.6],
        };
        let parts = [
            inkvault_core::display_map::MarkdownTableMetricPart::Text("a ".into()),
            inkvault_core::display_map::MarkdownTableMetricPart::Math("\\rightarrow".into()),
            inkvault_core::display_map::MarkdownTableMetricPart::Text(" b".into()),
        ];
        let mut width = |_: &str| Some(17.0_f32);
        let text = table_metric_cell_text(&parts, &widths, &mut width);
        assert!(text.starts_with("a "));
        assert!(text.ends_with(" b"));
        assert_eq!(text.len(), "a \\rightarrow b".len());
        assert!(!text.contains('\\'));
        // Pending pictures keep the source text as the fallback.
        let mut missing = |_: &str| None::<f32>;
        assert_eq!(
            table_metric_cell_text(&parts, &widths, &mut missing),
            "a \\rightarrow b"
        );
    }

    #[test]
    fn a_column_stops_at_the_character_ceiling() {
        assert_eq!(
            clamp_table_widths(4_000.0, 9_000.0, Some(700.0)),
            (700.0, 700.0)
        );
        assert_eq!(
            clamp_table_widths(300.0, 500.0, Some(700.0)),
            (300.0, 500.0)
        );
        // The ceiling follows the typography; when the text system cannot name one, the measured
        // widths are the only bound rather than a fabricated pixel number.        assert_eq!(clamp_table_widths(4_000.0, 9_000.0, None), (4_000.0, 9_000.0));

        // A single column bounded by the ceiling fits the readable column rather than scrolling:
        // the token wraps at the limit, which is the whole point of the bound.
        let (min, max) = clamp_table_widths(4_000.0, 9_000.0, Some(640.0));
        let widths = table_cell_box_widths(&[min], &[max], 700.0, 8.0);
        let total: f32 = widths.iter().sum::<f32>() + 2.0 * TABLE_ROW_EDGE_WIDTH;
        assert!(total <= 700.0 + 0.01, "the capped column fits: {widths:?}");
    }

    /// The character ceiling must not disturb a table whose content already fits: the columns keep
    /// exactly the widths the CSS distribution gives them, which is the property iteration 68
    /// introduced.
    #[test]
    fn a_fitting_table_keeps_its_distributed_widths() {
        let min = [100.0f32, 140.0];
        let max = [120.0f32, 180.0];
        let widths = table_cell_box_widths(&min, &max, 700.0, 8.0);
        assert!((widths.iter().sum::<f32>() + 2.0 - 700.0).abs() < 0.01);
    }

    /// Iteration 103, item 1c: the table's border box is narrower than the column by exactly the
    /// gutter, so the add-column control sits outside the border and inside no cell.
    #[test]
    fn a_table_spends_its_gutter_outside_the_border_box() {
        assert_eq!(table_border_box_width(700.0, 16.0), 684.0);
        // A column narrower than the gutter still yields a drawable table rather than a negative
        // width, and a non-finite input cannot poison the layout.
        assert_eq!(table_border_box_width(4.0, 16.0), 1.0);
        assert_eq!(table_border_box_width(f32::NAN, 16.0), 1.0);
        assert_eq!(table_border_box_width(700.0, f32::INFINITY), 1.0);
        // The gutter is the whole difference: the cells are distributed over what is left.
        let widths = table_cell_box_widths(
            &[100.0, 100.0],
            &[100.0, 100.0],
            table_border_box_width(700.0, 16.0),
            8.0,
        );
        assert!(
            widths.iter().sum::<f32>() + 2.0 <= 684.0 + 0.01,
            "the cells must fit the border box, not the column"
        );
    }
}

/// How far a table row can slide sideways, in pixels. Zero when the content fits.
///
/// This is the number the row is *allowed* to travel, not the number it is drawn at: a table that
/// stops overflowing (the window grew, the note was edited) has nothing to travel and must draw at
/// zero rather than at an offset only its old content could explain. That clamp lives in
/// [`clamp_table_scroll`], and it is applied on read for exactly this reason — the offset is
/// persisted across frames, the overflow is not.
#[must_use]
pub(super) fn table_horizontal_overflow(
    box_widths: &[f32],
    readable_width: f32,
    edge_width: f32,
) -> f32 {
    (table_row_natural_width(box_widths, edge_width) - readable_width).max(0.0)
}

/// A table row's horizontal offset, clamped to what the current layout can actually show.
///
/// A non-finite offset is answered as zero rather than clamped: `f32::clamp` panics on a NaN bound
/// and propagates a NaN value, and a table drawn at NaN is a table drawn nowhere.
#[must_use]
pub(super) fn clamp_table_scroll(offset: f32, overflow: f32) -> f32 {
    if !offset.is_finite() || !overflow.is_finite() {
        return 0.0;
    }
    offset.clamp(0.0, overflow.max(0.0))
}

/// What one wheel event does to a table: take the gesture, or leave it to the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum TableWheelClaim {
    /// The table takes the gesture and moves to this offset.
    Take(f32),
    /// The gesture is the page's; the table must not move and must not consume the event.
    Leave,
}

/// Decide whether a wheel event over a wide table belongs to the table or to the page.
///
/// The reader's report is the specification: on a MacBook trackpad a two-finger gesture moved *both*
/// the note and the table, so it was impossible to tell which way one was scrolling. The fix is not
/// a smaller delta — it is a rule that gives the whole gesture to exactly one scroller.
///
/// A trackpad gesture is never purely one axis: a swipe meant to go sideways carries a few pixels of
/// vertical, and a swipe meant to go down carries a few of horizontal. So the axis is decided by
/// **dominance**, which is also the rule gpui applies inside its own scroll containers
/// (`Style::allow_concurrent_scroll` is off by default and picks the dominant axis of a diagonal
/// gesture). Two further rules make the hand-off feel right at the edges:
///
/// * A tie goes to the page. `|dx| == |dy|` is a gesture with no direction, and moving the table on
///   a coin toss is worse than leaving the page alone.
/// * A gesture the table **cannot** obey is the page's. At the left edge a gesture that would push
///   the content further left would move nothing, so it is handed back rather than swallowed —
///   otherwise a reader parked at the edge of a wide table cannot scroll the note at all.
///
/// ## The sign (iteration 105)
///
/// A gesture is applied as `offset - delta_x`, not `offset + delta_x`. The offset is how far the
/// row's content is pushed *left*, so a gesture that moves the content right is a gesture that
/// **decreases** it — which is what a scroll position means everywhere else: gpui's own virtual
/// `List` advances its scroll top with `scroll_top - delta.y`, and the macOS backend hands
/// `scrollingDeltaX` straight through, so the sign that scrolls a list down is the sign that scrolls
/// a table right. The old `+` made the two axes disagree: one two-finger swipe pushed the table's
/// columns right and the note's text left. The reader named exactly that, and Obsidian behaves the
/// way the minus sign does.
///
/// The caller must not consume the event when this answers [`TableWheelClaim::Leave`]; consuming it
/// there is what produced the "the page will not scroll over this table" bug in the first cut.
#[must_use]
pub(super) fn table_wheel_claim(
    delta_x: f32,
    delta_y: f32,
    offset: f32,
    overflow: f32,
) -> TableWheelClaim {
    // A NaN or infinite delta is not a gesture. `clamp_table_scroll` already refuses one, but the
    // dominance comparison below would answer `false` for NaN and let the page have it for the wrong
    // reason; naming it here keeps the two answers separate.
    if !delta_x.is_finite() || !delta_y.is_finite() || !overflow.is_finite() {
        return TableWheelClaim::Leave;
    }
    // A wheel with no horizontal component at all is unambiguously the page's.
    if delta_x == 0.0 {
        return TableWheelClaim::Leave;
    }
    // Dominance, with the tie going to the page.
    if delta_x.abs() <= delta_y.abs() {
        return TableWheelClaim::Leave;
    }
    let next = clamp_table_scroll(offset - delta_x, overflow);
    if next == clamp_table_scroll(offset, overflow) {
        return TableWheelClaim::Leave;
    }
    TableWheelClaim::Take(next)
}
