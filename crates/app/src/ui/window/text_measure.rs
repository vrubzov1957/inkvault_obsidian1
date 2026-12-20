//! Pure helpers moved out of `window.rs` in iteration 68 (plan phase 2).
//!
//! Moved verbatim; `pub(super)` and the `use text_measure::*;` in `mod.rs` keep every call site
//! unchanged.

use super::*;

pub(super) fn shaped_single_line_width(
    window: &mut Window,
    text: &str,
    font_family: &str,
    font_size_px: f32,
) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let runs = [TextRun {
        len: text.len(),
        font: font(font_family.to_owned()),
        color: Hsla::from(TEXT),
        background_color: None,
        underline: None,
        strikethrough: None,
    }];
    f32::from(
        window
            .text_system()
            .shape_line(text.to_owned().into(), px(font_size_px), &runs, None)
            .width,
    )
}

/// The widest a horizontal tab may grow, in logical pixels before zoom (iteration 123, item 1).
pub(super) const TAB_MAX_WIDTH: f32 = 250.0;
/// The tab label's padding, trailing border and state glyph box, in the same units.
const TAB_LABEL_LEADING: f32 = 12.0;
const TAB_LABEL_TRAILING: f32 = 4.0;
const TAB_BORDER: f32 = 1.0;
const TAB_GLYPH_BOX: f32 = 24.0;
/// Safety room so a shaped label never lands one pixel into the clipped box (iteration 123).
const TAB_ELLIPSIS_ROOM: f32 = 1.0;

/// Pixel budget for a horizontal tab label when `trailing_icons` state glyphs sit beside it.
///
/// The tab's real width comes from the previous frame's painted row: tabs are flex-sized, so the
/// box they share depends on the strip width and the tab count. Budgeting against that measured
/// width (and falling back to [`TAB_MAX_WIDTH`] before the first paint) is what lets a long name end
/// in `…` instead of clipping mid-glyph when many tabs share a narrow strip. The remaining room is
/// what the leading padding, the close box, the state glyphs and the border leave.
#[must_use]
pub(super) fn tab_label_width_budget(
    zoom: f32,
    trailing_icons: usize,
    measured_tab_width: Option<f32>,
) -> f32 {
    let tab_width = measured_tab_width.unwrap_or(TAB_MAX_WIDTH * zoom);
    let fixed = (TAB_LABEL_LEADING + TAB_LABEL_TRAILING + TAB_BORDER) * zoom
        + TAB_GLYPH_BOX * zoom * (1.0 + trailing_icons as f32);
    let budget = tab_width - fixed - TAB_ELLIPSIS_ROOM * zoom;
    budget.max(16.0)
}

/// UTF-8-safe trailing ellipsis for the GPUI text-overflow workaround above. The caller
/// supplies the actual pixel budget; binary search keeps shaping bounded even for deep paths.
pub(super) fn trailing_ellipsis_to_width(
    window: &mut Window,
    value: &str,
    max_width_px: f32,
    font_family: &str,
    font_size_px: f32,
) -> String {
    if value.is_empty() || max_width_px <= 0.5 {
        return String::new();
    }
    if shaped_single_line_width(window, value, font_family, font_size_px) <= max_width_px {
        return value.to_owned();
    }
    let ellipsis = "…";
    if shaped_single_line_width(window, ellipsis, font_family, font_size_px) > max_width_px {
        return String::new();
    }
    let mut boundaries = value
        .char_indices()
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    if boundaries.first().copied() != Some(0) {
        boundaries.insert(0, 0);
    }
    boundaries.push(value.len());

    let mut low = 0usize;
    let mut high = boundaries.len().saturating_sub(1);
    let mut best = 0usize;
    while low <= high {
        let mid = low + (high - low) / 2;
        let end = boundaries[mid];
        let candidate = format!("{}…", &value[..end]);
        if shaped_single_line_width(window, &candidate, font_family, font_size_px) <= max_width_px {
            best = end;
            low = mid.saturating_add(1);
        } else if mid == 0 {
            break;
        } else {
            high = mid - 1;
        }
    }
    format!("{}…", &value[..best])
}

/// A single-line excerpt of `value` that still contains `focus`, clipped to `max_width_px`.
///
/// [`trailing_ellipsis_to_width`] keeps the head of a string, which is the right cut for a file
/// name but the wrong one for a search snippet: the match sits somewhere in the middle, and cutting
/// from the left alone pushes it past the visible edge exactly when the reader needs to see it. This
/// centres the excerpt on `focus` instead -- biased left of centre -- so a row's second line always
/// shows the matched text, and returns every prepared `ranges` entry rebased onto the excerpt so the
/// caller can highlight without re-scanning for terms on the render path.
///
/// The character budget comes from one measurement of the whole value
/// (`average_advance = total_width / char_count`) rather than a per-character shaping loop, and the
/// exact clip is then delegated back to [`trailing_ellipsis_to_width`], which only ever removes
/// characters from the *tail*. That ordering is the whole trick: because the match is placed left of
/// centre, a tail-only trim can never cut it off.
#[must_use]
pub(super) fn excerpt_around_ranges_to_width(
    window: &mut Window,
    value: &str,
    focus: Range<usize>,
    ranges: &[Range<usize>],
    max_width_px: f32,
    font_family: &str,
    font_size_px: f32,
) -> (String, Vec<Range<usize>>) {
    /// Head-anchored cut with every range rebased onto the shorter text.
    fn head_cut(
        window: &mut Window,
        value: &str,
        ranges: &[Range<usize>],
        max_width_px: f32,
        font_family: &str,
        font_size_px: f32,
    ) -> (String, Vec<Range<usize>>) {
        let clipped =
            trailing_ellipsis_to_width(window, value, max_width_px, font_family, font_size_px);
        let rebased = ranges
            .iter()
            .filter_map(|range| {
                let start = clamp_char_boundary(&clipped, range.start.min(clipped.len()));
                let end = clamp_char_boundary(&clipped, range.end.min(clipped.len()));
                (start < end).then_some(start..end)
            })
            .collect();
        (clipped, rebased)
    }

    if value.is_empty() || max_width_px <= 0.5 {
        return (String::new(), Vec::new());
    }
    // Nothing to centre on when the caller has no usable match: an empty range, a range past the
    // end, or one that does not sit on char boundaries. The head cut is still the right answer.
    let focus_is_real = focus.start < focus.end
        && focus.end <= value.len()
        && value.is_char_boundary(focus.start)
        && value.is_char_boundary(focus.end);
    if !focus_is_real {
        return head_cut(
            window,
            value,
            ranges,
            max_width_px,
            font_family,
            font_size_px,
        );
    }
    let total = shaped_single_line_width(window, value, font_family, font_size_px);
    if total <= max_width_px {
        return (value.to_owned(), ranges.to_vec());
    }
    let char_count = value.chars().count();
    let focus_start_char = value[..focus.start].chars().count();
    let focus_chars = value[focus.start..focus.end].chars().count().max(1);
    let Some(char_window) = match_centred_char_window(
        char_count,
        focus_start_char,
        focus_chars,
        total,
        max_width_px,
    ) else {
        return head_cut(
            window,
            value,
            ranges,
            max_width_px,
            font_family,
            font_size_px,
        );
    };
    let (start_char, end_char) = (char_window.start, char_window.end);
    let byte_at = |char_index: usize| {
        value
            .char_indices()
            .nth(char_index)
            .map_or(value.len(), |(index, _)| index)
    };
    let start_byte = byte_at(start_char);
    let end_byte = byte_at(end_char);
    let mut excerpt = String::new();
    if start_char > 0 {
        excerpt.push('…');
    }
    let body_offset = excerpt.len();
    excerpt.push_str(&value[start_byte..end_byte]);
    if end_char < char_count {
        excerpt.push('…');
    }
    let clipped =
        trailing_ellipsis_to_width(window, &excerpt, max_width_px, font_family, font_size_px);
    let shift = body_offset as isize - start_byte as isize;
    let rebased = ranges
        .iter()
        .filter_map(|range| {
            let start =
                clamp_char_boundary(&clipped, (range.start as isize + shift).max(0) as usize);
            let end = clamp_char_boundary(&clipped, (range.end as isize + shift).max(0) as usize);
            let end = end.min(clipped.len());
            let start = start.min(end);
            (start < end).then_some(start..end)
        })
        .collect();
    (clipped, rebased)
}

/// Which char range of a value a match-centred excerpt should cover.
///
/// Split out of [`excerpt_around_ranges_to_width`] so the placement rule can be exercised without a
/// text system: `total_width_px` is the measured width of the whole value, and the character budget
/// follows from its average advance. `None` means there is nothing to centre on -- the value has no
/// characters, the measurement is degenerate, or the focus is outside it -- and the caller falls
/// back to its head-anchored cut.
///
/// The match is placed a third of the way in rather than exactly centred. That is what makes the
/// caller's tail-only clip safe: if the average advance over-estimates the real budget the excerpt
/// comes out too long, the clip trims it from the right, and the match is still far enough left to
/// survive. Half the slack would put it on the boundary instead, where any over-estimate loses it.
#[must_use]
pub(super) fn match_centred_char_window(
    char_count: usize,
    focus_start_char: usize,
    focus_chars: usize,
    total_width_px: f32,
    max_width_px: f32,
) -> Option<Range<usize>> {
    if char_count == 0 || focus_chars == 0 || focus_start_char >= char_count || max_width_px <= 0.5
    {
        return None;
    }
    let average_advance = total_width_px / char_count as f32;
    if !average_advance.is_finite() || average_advance <= 0.0 {
        return None;
    }
    let budget = ((max_width_px / average_advance).floor() as usize).max(1);
    let start = if focus_chars >= budget {
        // The match alone fills the line; there is no slack to spend on leading context.
        focus_start_char
    } else {
        focus_start_char.saturating_sub((budget - focus_chars) / 3)
    };
    let end = start.saturating_add(budget).min(char_count);
    (start < end).then_some(start..end)
}

/// The index of the **visual row** that `byte` starts, from the byte each wrap boundary opens.
///
/// A boundary byte opens the row *below* it: gpui paints the glyph that sits exactly on a boundary
/// at the start of the next row (`WrappedLine::paint` resets the glyph origin to `origin.x` and
/// advances y when it reaches the boundary). Its own `TextLayout::position_for_index` resolves that
/// same byte to the row *above* instead, which is the disagreement `caret_position_for_index`
/// already documents — so the count is "at or before", and everything that has to agree with the
/// paint asks this rather than re-deriving it.
pub(super) fn wrapped_row_index(boundaries: impl Iterator<Item = usize>, byte: usize) -> usize {
    boundaries.filter(|&boundary| boundary <= byte).count()
}

/// Split a byte range into one `(row, start, end)` triple per **visual row** it spans.
///
/// A match that soft-wraps is not one rectangle. The row it starts on ends at the wrap point and the
/// row below starts again at the layout's left edge, so a single box drawn from the range's first and
/// last x would cover the empty space to the right of both rows -- the outline would be a box around
/// nothing.
///
/// The rows are found by counting wrap boundaries, which is the only place they exist, and with the
/// same "a boundary byte opens the row *below*" convention [`wrapped_row_index`] documents. That is
/// why the last row comes from `end - 1` and not from `end`: a range that stops exactly on a
/// boundary ends on the row *above* it, and asking about `end` would open a row the range never
/// reaches.
///
/// `boundaries` must be ascending and every entry must be a valid byte index into the line. `len` is
/// the line's length in bytes.
pub(super) fn match_row_segments(
    boundaries: &[usize],
    len: usize,
    range: Range<usize>,
) -> Vec<(usize, usize, usize)> {
    let start = range.start.min(len);
    let end = range.end.min(len);
    if start >= end {
        return Vec::new();
    }
    let first_row = wrapped_row_index(boundaries.iter().copied(), start);
    let last_row = wrapped_row_index(boundaries.iter().copied(), end - 1);
    let mut segments = Vec::with_capacity(last_row + 1 - first_row);
    for row in first_row..=last_row {
        let row_start = if row == 0 {
            0
        } else {
            // `get`, not `[row - 1]`: the count above is of boundaries *at or before* a byte, and a
            // duplicate boundary would make the count outrun the index. An unresolvable row start
            // degrades to the line start rather than panicking inside a paint.
            boundaries.get(row - 1).copied().unwrap_or(0)
        };
        let row_end = boundaries.get(row).copied().unwrap_or(len);
        let segment_start = start.max(row_start);
        let segment_end = end.min(row_end);
        if segment_start < segment_end {
            segments.push((row, segment_start, segment_end));
        }
    }
    segments
}
