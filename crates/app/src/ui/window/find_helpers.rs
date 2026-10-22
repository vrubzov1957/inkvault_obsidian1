//! Pure helpers moved out of `window.rs` in iteration 68 (plan phase 2).
//!
//! Moved verbatim; `pub(super)` and the `use find_helpers::*;` in `mod.rs` keep every call site
//! unchanged.

use super::*;
use crate::i18n::tr;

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
        return tr("No matches").to_owned();
    }
    format!(
        "{} of {total} {}",
        active_index.min(total - 1) + 1,
        if total == 1 { "match" } else { "matches" }
    )
}

/// The source line each match starts on, in **one** pass over the text.
///
/// `starts` must be in document order, which is what the find worker produces (`find_iter` walks the
/// haystack once). A line per match could be counted independently — `source[..offset]` for every
/// one — but a note with twenty thousand matches would then re-scan its own prefix twenty thousand
/// times on a click, and the reader would feel it on the largest note they have.
#[must_use]
pub(super) fn match_start_lines(
    source: &str,
    starts: impl IntoIterator<Item = usize>,
) -> Vec<usize> {
    let mut lines = Vec::new();
    let mut line = 0usize;
    let mut scanned = 0usize;
    for start in starts {
        let start = start.min(source.len());
        if start > scanned {
            line += source.get(scanned..start).map_or(0, |slice| {
                slice.bytes().filter(|byte| *byte == b'\n').count()
            });
            scanned = start;
        }
        lines.push(line);
    }
    lines
}

/// Where the `Find` control sends the reader, and whether it had to wrap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FindNext {
    pub(super) index: usize,
    /// The set was exhausted below the screen, so the answer is the first match in the note.
    pub(super) wrapped: bool,
}

/// The match `Find` lands on: the next one **below the top of the screen** (iteration 93, item 10).
///
/// The control used to show whichever match the counter named, wherever that was — often a match the
/// reader had already scrolled past. The screen is the reader's position, so it is what the gesture
/// starts from:
///
/// * the active match is on screen and below the top line → **the next match after it**, which is
///   what a second press should do;
/// * otherwise (the active match is above the screen, or the screen has been scrolled past it) → the
///   first match whose line is below the top visible line;
/// * nothing below → the first match in the note, `wrapped`.
///
/// A match that starts on the top visible line itself is not "below" it, so it is skipped when the
/// active match is elsewhere: the reader is looking at that line already, and a control that
/// re-showed it would appear to do nothing.
#[must_use]
pub(super) fn find_next_below(
    lines: &[usize],
    top_line: usize,
    active_index: usize,
    active_on_screen: bool,
) -> Option<FindNext> {
    if lines.is_empty() {
        return None;
    }
    let active_is_below = lines.get(active_index).is_some_and(|line| *line > top_line);
    if active_on_screen && active_is_below {
        let next = active_index.saturating_add(1);
        return Some(if next < lines.len() {
            FindNext {
                index: next,
                wrapped: false,
            }
        } else {
            FindNext {
                index: 0,
                wrapped: true,
            }
        });
    }
    Some(match lines.iter().position(|line| *line > top_line) {
        Some(index) => FindNext {
            index,
            wrapped: false,
        },
        None => FindNext {
            index: 0,
            wrapped: true,
        },
    })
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

#[cfg(test)]
mod tests {
    use super::*;

    /// One pass, in order, and a start that lands exactly on a line break belongs to the line the
    /// break ends.
    #[test]
    fn match_lines_are_counted_in_one_pass() {
        let source = "alpha\nbeta\ngamma";
        let lines = match_start_lines(source, [0, 6, 7, 11, 11, source.len()]);
        assert_eq!(lines, vec![0, 1, 1, 2, 2, 2]);
        // A start past the end is clamped rather than panicking: the match set can outlive an edit
        // by one frame, and a row of the note is the only thing worth answering with.
        assert_eq!(match_start_lines(source, [999]), vec![2]);
        assert!(match_start_lines("", []).is_empty());
    }

    /// `Find` starts from the screen, not from the counter: a match below the top visible line is
    /// the answer even when the active match is far above it, and a second press steps past the one
    /// it just showed (iteration 93, item 10).
    #[test]
    fn find_next_starts_from_the_screen_and_wraps_at_the_end() {
        // Matches on lines 1, 4, 4 and 9.
        let lines = [1usize, 4, 4, 9];
        // Nothing visible yet, active match above the screen: the first match below line 0.
        assert_eq!(
            find_next_below(&lines, 0, 3, false),
            Some(FindNext {
                index: 0,
                wrapped: false
            })
        );
        // Scrolled to line 4: a match on that line is not "below" it, so the answer is the one on
        // line 9.
        assert_eq!(
            find_next_below(&lines, 4, 0, false),
            Some(FindNext {
                index: 3,
                wrapped: false
            })
        );
        // The active match is on screen and below the top: step to the next one, even on the same
        // line, which is what a second press has to do.
        assert_eq!(
            find_next_below(&lines, 3, 1, true),
            Some(FindNext {
                index: 2,
                wrapped: false
            })
        );
        // The last match is on screen: the next one is the first in the note, and that is a wrap.
        assert_eq!(
            find_next_below(&lines, 3, 3, true),
            Some(FindNext {
                index: 0,
                wrapped: true
            })
        );
        // Nothing below the screen at all.
        assert_eq!(
            find_next_below(&lines, 9, 0, false),
            Some(FindNext {
                index: 0,
                wrapped: true
            })
        );
        // No matches is not a position.
        assert_eq!(find_next_below(&[], 0, 0, false), None);
    }
}
