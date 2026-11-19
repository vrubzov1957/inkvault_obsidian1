//! Pure helpers moved out of `window.rs` in iteration 68 (plan phase 2).
//!
//! Moved verbatim; `pub(super)` and the `use find_helpers::*;` in `mod.rs` keep every call site
//! unchanged.

use super::*;
use crate::i18n::{tr, tr_args};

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
    let index = (active_index.min(total - 1) + 1).to_string();
    let total_label = total.to_string();
    let args = [("index", index.as_str()), ("total", total_label.as_str())];
    if total == 1 {
        tr_args("{index} of {total} match", &args)
    } else {
        tr_args("{index} of {total} matches", &args)
    }
}

/// The match a stepper lands on when it is anchored on the caret rather than on the active index.
///
/// Sublime Text 4 is the model: once the caret has been moved after a Find/Next/Previous, the next
/// press starts from the caret again. Forward asks for the first match at or after it; backward asks
/// for the last match strictly before it. A match the caret sits **inside** is skipped in both
/// directions — the reader is already in that occurrence, so "next" has to mean the following one,
/// and "previous" the one before it. A caret exactly on a match's start or end is not inside it:
/// forward takes a match starting there, backward takes one ending there.
///
/// Neither direction wraps, which is the steppers' documented edge behaviour: `None` means the
/// caret is past the last match (forward) or before the first one (backward), and the caller says so
/// on the find strip instead of jumping to the other end of the note.
#[must_use]
pub(super) fn find_match_index_from_caret(
    ranges: &[Range<SourceOffset>],
    caret: SourceOffset,
    forward: bool,
) -> Option<usize> {
    let caret = caret.0;
    if forward {
        ranges.iter().position(|range| range.start.0 >= caret)
    } else {
        ranges.iter().rposition(|range| range.end.0 <= caret)
    }
}

/// What one press of a find stepper (`↓`/`↑`, Enter, Shift+Enter) does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FindStepper {
    /// Show the hit the counter already names, because there is no caret to anchor on.
    Reveal,
    /// Move to this hit. The steppers never wrap.
    Move { index: usize },
    /// There is no hit on that side. The caller says so on the find strip.
    Edge,
}

/// The target of one stepper press, as a pure decision over the caret and the match set.
///
/// The anchor is always the **caret** in the pressed direction, until the active hit came from a
/// find navigation and the caret has not moved since. That is Sublime Text 4's rule, and it is what
/// makes the first press after a query edit direction-aware: with the caret at the end of the note,
/// `↑` must find the **last** hit, not the first one the counter happened to anchor on.
///
/// So:
///
/// 1. Before the active hit has been shown, or once the caret has moved since the previous
///    navigation, the caret is the anchor: forward is the first match at/after it, backward the
///    last match ending at/before it ([`find_match_index_from_caret`]). No match on that side is the
///    edge; the steppers never wrap.
/// 2. Otherwise the stepper walks one index at a time from the active hit, stopping at each edge.
///    Find navigation does not move the document caret, so repeated presses keep this rule.
///
/// `Reveal` is the fallback when there is no document caret at all. `None` means the set is empty
/// and the press is not a position.
#[must_use]
pub(super) fn find_stepper_step(
    ranges: &[Range<SourceOffset>],
    active_index: usize,
    revealed: bool,
    forward: bool,
    caret: Option<SourceOffset>,
    navigation_caret: Option<SourceOffset>,
) -> Option<FindStepper> {
    let len = ranges.len();
    if len == 0 {
        return None;
    }
    // "The caret is the anchor" is true on the first press and after the reader has moved it. A
    // recorded offset that still equals the live one means the last position came from navigation.
    let caret_anchors = !revealed || navigation_caret != caret;
    if caret_anchors && let Some(caret) = caret {
        return Some(match find_match_index_from_caret(ranges, caret, forward) {
            Some(index) => FindStepper::Move { index },
            None => FindStepper::Edge,
        });
    }
    if !revealed {
        return Some(FindStepper::Reveal);
    }
    // A stale index can outlive a shrunken set; clamping keeps "last" meaning last.
    let active = active_index.min(len - 1);
    if forward {
        if active + 1 >= len {
            Some(FindStepper::Edge)
        } else {
            Some(FindStepper::Move { index: active + 1 })
        }
    } else if active == 0 {
        Some(FindStepper::Edge)
    } else {
        Some(FindStepper::Move { index: active - 1 })
    }
}

/// What one press of the `Find` control does.
///
/// The control is deliberately expressed in **match indexes**, not in source lines and not in
/// screen coordinates (iteration 115, correction pass). Its previous helper chose the first match
/// whose *source line* was below the top block. A soft-wrapped paragraph is one block, one source
/// line and arbitrarily many matches, so that rule skipped every hit in the paragraph being read
/// and, when the paragraph held the only hits, kept naming the first one: the reported "next does
/// nothing, the screen jerks and comes back".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FindControlStep {
    /// Show the hit the caret names. The caret is the anchor on the first press after a query edit
    /// (or after the reader moved it), so this is direction-aware even though the control only
    /// searches forward. Nothing at/after the caret wraps to the first hit.
    RevealAt { index: usize, wrapped: bool },
    /// The active hit has been shown and nothing moved: advance one hit, wrapping at the end.
    Advance { index: usize, wrapped: bool },
}

/// The target of one `Find` press.
///
/// There is no screen input here on purpose. Screen-relative starting points cannot be expressed
/// reliably while a block can be taller than the viewport, and the source-line rule produced both
/// reported failures: skipping every hit inside the visible wrapped block, and choosing the same
/// hit on every press. "Anchor on the caret once, then advance and wrap" is total: every press
/// changes the active match or reports the wrap, and no press can leave the index where it was.
#[must_use]
pub(super) fn find_control_step(
    ranges: &[Range<SourceOffset>],
    active_index: usize,
    revealed: bool,
    caret: Option<SourceOffset>,
    navigation_caret: Option<SourceOffset>,
) -> Option<FindControlStep> {
    let len = ranges.len();
    if len == 0 {
        return None;
    }
    let caret_anchors = !revealed || navigation_caret != caret;
    if caret_anchors && let Some(caret) = caret {
        return Some(match find_match_index_from_caret(ranges, caret, true) {
            Some(index) => FindControlStep::RevealAt {
                index,
                wrapped: false,
            },
            // Find is the coarse gesture and it wraps: past the last hit means the first one.
            None => FindControlStep::RevealAt {
                index: 0,
                wrapped: true,
            },
        });
    }
    if !revealed {
        return Some(FindControlStep::RevealAt {
            index: active_index.min(len - 1),
            wrapped: false,
        });
    }
    // A stale index can outlive a shrunken set; clamping it keeps the next answer in range.
    let active = active_index.min(len - 1);
    let next = active.saturating_add(1);
    Some(if next < len {
        FindControlStep::Advance {
            index: next,
            wrapped: false,
        }
    } else {
        FindControlStep::Advance {
            index: 0,
            wrapped: true,
        }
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

    /// A moved caret re-anchors the stepper on both sides, including every edge of the set.
    ///
    /// The cases are adjacent on purpose: a caret exactly on the boundary between two hits must go
    /// forward to the second and backward to the first, and a caret inside a hit must skip it in
    /// both directions. These are the cases that used to be decided by source lines, where two hits
    /// on one line were indistinguishable.
    #[test]
    fn a_moved_caret_picks_the_adjacent_hit_at_every_edge() {
        let ranges = [
            SourceOffset(10)..SourceOffset(15),
            SourceOffset(15)..SourceOffset(20),
            SourceOffset(40)..SourceOffset(50),
        ];
        let step = |caret: usize, forward: bool| {
            find_stepper_step(
                &ranges,
                0,
                true,
                forward,
                Some(SourceOffset(caret)),
                // A recorded caret far from every live one: every case here is "the caret moved".
                Some(SourceOffset(999)),
            )
        };
        // On the shared edge: forward opens the second hit, backward stays on the first.
        assert_eq!(step(15, true), Some(FindStepper::Move { index: 1 }));
        assert_eq!(step(15, false), Some(FindStepper::Move { index: 0 }));
        // Inside a hit: skipped in both directions.
        assert_eq!(step(17, true), Some(FindStepper::Move { index: 2 }));
        assert_eq!(step(17, false), Some(FindStepper::Move { index: 0 }));
        // Before everything: backward is the edge, forward is the first hit.
        assert_eq!(step(0, false), Some(FindStepper::Edge));
        assert_eq!(step(0, true), Some(FindStepper::Move { index: 0 }));
        // After everything: forward is the edge, backward is the last hit.
        assert_eq!(step(90, true), Some(FindStepper::Edge));
        assert_eq!(step(90, false), Some(FindStepper::Move { index: 2 }));
        // An empty set is not a position, whatever the caret says.
        assert_eq!(
            find_stepper_step(
                &[],
                0,
                true,
                true,
                Some(SourceOffset(5)),
                Some(SourceOffset(0))
            ),
            None
        );
    }

    /// Without a moved caret the stepper reveals once, then walks one index and stops at each edge.
    #[test]
    fn the_stepper_reveals_once_then_stops_at_each_edge() {
        let ranges = [
            SourceOffset(10)..SourceOffset(15),
            SourceOffset(20)..SourceOffset(25),
            SourceOffset(30)..SourceOffset(35),
        ];
        let step = |active: usize, revealed: bool, forward: bool| {
            find_stepper_step(&ranges, active, revealed, forward, None, None)
        };
        // The counter names hit 1, the writer has not seen it: the first press shows it.
        assert_eq!(step(0, false, true), Some(FindStepper::Reveal));
        assert_eq!(step(2, false, false), Some(FindStepper::Reveal));
        // Then one hit at a time, in both directions.
        assert_eq!(step(0, true, true), Some(FindStepper::Move { index: 1 }));
        assert_eq!(step(1, true, false), Some(FindStepper::Move { index: 0 }));
        // Each edge is reported, never wrapped.
        assert_eq!(step(2, true, true), Some(FindStepper::Edge));
        assert_eq!(step(0, true, false), Some(FindStepper::Edge));
        // A stale index is clamped to the set it is read against.
        assert_eq!(step(99, true, true), Some(FindStepper::Edge));
        assert_eq!(step(99, true, false), Some(FindStepper::Move { index: 1 }));
        // A recorded caret that agrees with the live one is the index rule, not the caret rule.
        assert_eq!(
            find_stepper_step(
                &ranges,
                1,
                true,
                true,
                Some(SourceOffset(22)),
                Some(SourceOffset(22))
            ),
            Some(FindStepper::Move { index: 2 })
        );
        // No caret at all cannot have moved; the index rule still applies.
        assert_eq!(
            find_stepper_step(&ranges, 1, true, true, None, Some(SourceOffset(22))),
            Some(FindStepper::Move { index: 2 })
        );
    }

    /// `Find` walks every hit on one soft-wrapped line, and wraps exactly once at the end.
    ///
    /// The regression this pins: the old helper keyed on source lines, so five hits inside one
    /// wrapped paragraph all had the same line. Once that line was the top line, "first line below
    /// the top" skipped all five and either jumped to another paragraph or wrapped to the first hit
    /// forever. The sequence below must visit all five and then wrap; it must never repeat an index
    /// before the wrap.
    #[test]
    fn the_find_control_walks_all_hits_on_one_wrapped_line_and_wraps_once() {
        // Five hits on one line: none of them can be told apart by a source line, which is what
        // the retired helper did.
        let ranges = match_ranges(5);
        let mut active = 0;
        let mut visited = Vec::new();
        for _ in 0..ranges.len() - 1 {
            let step = find_control_step(&ranges, active, true, None, None)
                .expect("a non-empty set has a target");
            let FindControlStep::Advance { index, wrapped } = step else {
                panic!("a shown active hit advances on the next press");
            };
            assert!(
                !wrapped,
                "the wrap must be the last press, not an earlier one"
            );
            assert_ne!(index, active, "a press must change the active hit");
            active = index;
            visited.push(index);
        }
        assert_eq!(visited, vec![1, 2, 3, 4]);
        assert_eq!(
            find_control_step(&ranges, active, true, None, None),
            Some(FindControlStep::Advance {
                index: 0,
                wrapped: true
            }),
            "the next press wraps to the first hit and says so"
        );
    }

    /// The first `Find` press is anchored on the caret and wraps; a single hit still reports the
    /// wrap instead of standing still silently.
    #[test]
    fn the_first_find_press_starts_after_the_caret_and_wraps() {
        let ranges = match_ranges(4);
        // A caret in the gap before the third hit: forward is that hit, not the stored index.
        assert_eq!(
            find_control_step(&ranges, 0, false, Some(SourceOffset(16)), None),
            Some(FindControlStep::RevealAt {
                index: 2,
                wrapped: false
            })
        );
        // A caret past everything wraps to the first hit and says so.
        assert_eq!(
            find_control_step(&ranges, 0, false, Some(SourceOffset(999)), None),
            Some(FindControlStep::RevealAt {
                index: 0,
                wrapped: true
            })
        );
        // No caret: the counter's match is revealed, as before.
        assert_eq!(
            find_control_step(&ranges, 2, false, None, None),
            Some(FindControlStep::RevealAt {
                index: 2,
                wrapped: false
            })
        );
        // One hit, already shown: the press wraps to itself and says so.
        let one = match_ranges(1);
        assert_eq!(
            find_control_step(&one, 0, true, None, None),
            Some(FindControlStep::Advance {
                index: 0,
                wrapped: true
            })
        );
        assert_eq!(find_control_step(&[], 0, true, None, None), None);
        assert_eq!(find_control_step(&[], 0, false, None, None), None);
        // A stale index is clamped rather than trusted, and the answer stays in range.
        assert_eq!(
            find_control_step(&ranges, 99, true, None, None),
            Some(FindControlStep::Advance {
                index: 0,
                wrapped: true
            })
        );
    }

    /// The first stepper press is direction-aware: the caret at the end of the note makes `↑` find
    /// the last hit, while `↓` there is an edge rather than a jump to the first one.
    ///
    /// This is the reader's report in test form: with the caret placed at the bottom, pressing Up
    /// must find the bottom-most hit, not the topmost one the query counter happened to anchor on.
    #[test]
    fn the_first_stepper_press_uses_the_caret_direction() {
        let ranges = match_ranges(4);
        // At the very end: forward is an edge, backward is the last hit. Not revealed, and the
        // result anchored this same caret — so the old rule would have revealed the active index.
        let step = |caret: usize, forward: bool| {
            find_stepper_step(
                &ranges,
                0,
                false,
                forward,
                Some(SourceOffset(caret)),
                Some(SourceOffset(caret)),
            )
        };
        assert_eq!(step(999, true), Some(FindStepper::Edge));
        assert_eq!(step(999, false), Some(FindStepper::Move { index: 3 }));
        // At the very start: the mirror image.
        assert_eq!(step(0, true), Some(FindStepper::Move { index: 0 }));
        assert_eq!(step(0, false), Some(FindStepper::Edge));
        // Between hits: forward is the next one, backward the previous one.
        assert_eq!(step(16, true), Some(FindStepper::Move { index: 2 }));
        assert_eq!(step(16, false), Some(FindStepper::Move { index: 1 }));
    }

    fn match_ranges(len: usize) -> Vec<Range<SourceOffset>> {
        (0..len)
            .map(|index| {
                let start = index * 10;
                SourceOffset(start)..SourceOffset(start + 4)
            })
            .collect()
    }

    /// A moved caret is the anchor of the next navigation, as in Sublime Text 4.
    #[test]
    fn a_moved_caret_chooses_the_nearest_match_above_or_below() {
        let ranges = [
            SourceOffset(10)..SourceOffset(15),
            SourceOffset(40)..SourceOffset(45),
            SourceOffset(80)..SourceOffset(85),
        ];
        // Between matches: forward is the next one, backward the one just passed.
        assert_eq!(
            find_match_index_from_caret(&ranges, SourceOffset(30), true),
            Some(1)
        );
        assert_eq!(
            find_match_index_from_caret(&ranges, SourceOffset(30), false),
            Some(0)
        );
        // Inside a match: it is skipped in both directions — the reader is already in it.
        assert_eq!(
            find_match_index_from_caret(&ranges, SourceOffset(42), true),
            Some(2)
        );
        assert_eq!(
            find_match_index_from_caret(&ranges, SourceOffset(42), false),
            Some(0)
        );
        // Exactly on an edge: forward takes a match starting there, backward one ending there.
        assert_eq!(
            find_match_index_from_caret(&ranges, SourceOffset(40), true),
            Some(1)
        );
        assert_eq!(
            find_match_index_from_caret(&ranges, SourceOffset(45), false),
            Some(1)
        );
        // No match in that direction is an edge, not a wrap.
        assert_eq!(
            find_match_index_from_caret(&ranges, SourceOffset(90), true),
            None
        );
        assert_eq!(
            find_match_index_from_caret(&ranges, SourceOffset(5), false),
            None
        );
    }
}
