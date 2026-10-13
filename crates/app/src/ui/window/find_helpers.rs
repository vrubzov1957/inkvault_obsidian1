//! Pure helpers moved out of `window.rs` in iteration 68 (plan phase 2).
//!
//! Moved verbatim; `pub(super)` and the `use find_helpers::*;` in `mod.rs` keep every call site
//! unchanged.

use super::*;

/// The byte ranges of `text` that a regex reads as syntax rather than as text to search for.
///
/// Offsets come from `char_indices`, so each range is on a `char` boundary and a multi-byte
/// character cannot be split by a highlight.
///
/// The scan is still a character rule and not a parse — it never has to decide whether a `(` has a
/// matching `)` — but it does look one character ahead for a backslash, because that is the one
/// piece of regex syntax that can be recognised without understanding the pattern around it:
///
/// * a `\` is syntax, and the character it protects is **not** — `\.` searches for a full stop, so
///   the `.` has to read as text while the `\` reads as the escape it is;
/// * a `\` at the very end of the field escapes nothing yet. It is still drawn as syntax, which is
///   the honest answer while the writer is mid-escape: the next character they type will be the one
///   it applies to.
///
/// Everything else is a straight membership test against [`FIND_REGEX_METACHARACTERS`]. Group
/// matching, class ranges and quantifier bodies are deliberately *not* attempted: a half-finished
/// group would make a real parser disagree with itself between two keystrokes, and the shading would
/// flicker on and off for reasons the writer cannot see.
#[must_use]
pub(super) fn find_regex_shaded_ranges(text: &str) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut characters = text.char_indices().peekable();
    while let Some((index, ch)) = characters.next() {
        if ch == '\\' {
            ranges.push(index..index + ch.len_utf8());
            // The escaped character keeps the body colour. Consuming it here is also what stops a
            // `\\` from shading the `\` that follows it as if it were a fresh escape.
            characters.next();
            continue;
        }
        if FIND_REGEX_METACHARACTERS.contains(&ch) {
            ranges.push(index..index + ch.len_utf8());
        }
    }
    ranges
}

/// One segment of a find field, with the pattern's syntax drawn a shade lighter than the rest.
///
/// The ranges come from [`find_regex_shaded_ranges`], which is a character rule with one character
/// of lookahead for a backslash — not a parse of the pattern. See that function for why the escape
/// is the one thing worth recognising and group matching is not.
///
/// Returns one shaped run, not one element per character: the text layout is what preserves the
/// spaces inside a query, and splitting the segment at every shaded character would put a layout
/// seam next to each one.
pub(super) fn find_field_text_run(text: &str, shade_pattern_syntax: bool) -> StyledText {
    let highlights = if shade_pattern_syntax {
        find_regex_shaded_ranges(text)
            .into_iter()
            .map(|range| {
                (
                    range,
                    HighlightStyle {
                        color: Some(Hsla::from(TEXT_MUTED)),
                        ..Default::default()
                    },
                )
            })
            .collect()
    } else {
        Vec::new()
    };
    StyledText::new(text.to_owned()).with_highlights(highlights)
}

/// How a replacement is reported on the bar's strip.
///
/// In *characters*, not matches, and both sides of the edit: the matched text is gone by the time
/// the message is read, so its length is the only evidence left of what was there, and "3 matches"
/// says nothing about whether the edit was a typo fix or a deletion. `removed` is measured on the
/// pre-edit source, which is why the caller builds this before applying the transaction.
///
/// A single replacement drops the match count -- there is only one, and the sentence is shorter
/// without it. A batch keeps it, because "40 characters became 24" is not by itself an answer to
/// "how many places did you change".
/// The find bar's counter reading: which hit is active, out of how many.
///
/// A sentence rather than `3/20`. The slash form reads as a fraction, or as an ordinal in a list, and
/// neither is what the number is -- it is the position of one hit inside the set the query found.
/// The words "of" and the noun say that without a legend.
///
/// `active_index` is clamped rather than trusted: it can outlive a match set that just shrank, and a
/// reading that named a hit the set does not have would be worse than a stale one.
pub(super) fn find_count_label(active_index: usize, total: usize) -> String {
    if total == 0 {
        return "No matches".to_owned();
    }
    format!(
        "{} of {total} {}",
        active_index.min(total - 1) + 1,
        if total == 1 { "match" } else { "matches" }
    )
}

/// The outline quads for the find matches that fall inside one shaped layout.
///
/// The find bar's matches are *outlined* rather than filled, so the matched text keeps its own
/// background and the only filled match is the one the steppers are on. `HighlightStyle` has no
/// border field, so the outline has to be a quad painted over the text -- and a quad needs a
/// rectangle, which for a soft-wrapped match is one rectangle per visual row.
///
/// `visible_offset` is the row-relative byte at which `layout` begins, and it is the whole point of
/// this function. A row whose Markdown marker hangs is shaped as **two** layouts -- the marker and
/// the text after it -- and a range is only drawable in the layout whose byte space contains it.
/// Rebasing here, once, is what keeps the callers from each having to remember: the caller that
/// rebases against the wrong text draws the box over the marker instead of over the match, and the
/// caller that never built an overlay at all is the one whose list items show no highlight whatever.
///
/// Ranges are clamped to the layout rather than trusted. A match that straddles the marker/body
/// boundary contributes its part to each half, and a match wholly in the other half contributes
/// nothing -- so a range can never name bytes this layout does not hold.
///
/// Answers `None` when nothing falls inside, so the caller can skip the child entirely instead of
/// adding an element that paints nothing.
pub(super) fn find_match_outline_overlay(
    layout: EditorTextLayout,
    visible_offset: usize,
    ranges: &[Range<usize>],
    active: Option<&Range<usize>>,
) -> Option<AnyElement> {
    // "Is there anything to draw at all" is the one decision that does not need the layout, and it
    // is taken here because it is the only one that *can* be: `TextLayout::len` unwraps the
    // *shaped* inner, and a row's layout is shaped in `prepaint`, which runs after `render` has
    // already built the row. Reading the length while the row was being built panicked on every
    // row whose Markdown prefix hangs -- and, because the outline is built for both halves of such
    // a row, it took the whole window with it. The span and the clamp are resolved in the paint
    // closure instead, where the layout is shaped; that is also where `range_row_rects` reads it.
    if ranges.is_empty() {
        return None;
    }
    let ranges = ranges.to_vec();
    let active = active.cloned();
    Some(
        canvas(
            |_, _, _| (),
            move |_, _, window, _| {
                let span = visible_offset..visible_offset.saturating_add(layout.len());
                let rebased = |range: &Range<usize>| {
                    let start = range.start.max(span.start);
                    let end = range.end.min(span.end);
                    (start < end).then(|| start - span.start..end - span.start)
                };
                let local = ranges.iter().filter_map(rebased).collect::<Vec<_>>();
                let active = active.as_ref().and_then(rebased);
                for range in &local {
                    let color = if Some(range) == active.as_ref() {
                        Hsla::from(ACTIVE_SEARCH_MATCH_BG)
                    } else {
                        Hsla::from(SEARCH_MATCH_OUTLINE)
                    };
                    for rect in layout.range_row_rects(range.clone()) {
                        // Dilated by the stroke width so the stroke lands *outside* the matched
                        // glyphs: gpui paints a border inside the quad's bounds, and the bounds here
                        // are the text's own extent, so an undilated quad would shave a pixel off the
                        // first and last character of every match.
                        window.paint_quad(
                            outline(
                                rect.dilate(px(FIND_MATCH_OUTLINE_WIDTH)),
                                color,
                                BorderStyle::default(),
                            )
                            .corner_radii(Corners::all(px(FIND_MATCH_CORNER_RADIUS)))
                            .border_widths(Edges::all(px(FIND_MATCH_OUTLINE_WIDTH))),
                        );
                    }
                }
            },
        )
        .absolute()
        .top(rems(0.0 / 16.0))
        .left(rems(0.0 / 16.0))
        .size_full()
        .into_any_element(),
    )
}

pub(super) fn clip_highlights(
    highlights: &[(std::ops::Range<usize>, HighlightStyle)],
    slice: std::ops::Range<usize>,
) -> Vec<(std::ops::Range<usize>, HighlightStyle)> {
    highlights
        .iter()
        .filter_map(|(range, style)| {
            let start = range.start.max(slice.start);
            let end = range.end.min(slice.end);
            (start < end).then(|| (start - slice.start..end - slice.start, *style))
        })
        .collect()
}
