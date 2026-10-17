//! Pure helpers moved out of `window.rs` in iteration 68 (plan phase 2).
//!
//! Moved verbatim; `pub(super)` and the `use editor_scroll::*;` in `mod.rs` keep every call site
//! unchanged.

use super::*;

pub(super) fn caret_visibility_scroll_delta(
    caret_top: f32,
    caret_height: f32,
    viewport_top: f32,
    viewport_bottom: f32,
) -> f32 {
    let viewport_height = (viewport_bottom - viewport_top).max(0.0);
    if viewport_height <= 0.5 {
        return 0.0;
    }
    let caret_height = caret_height.max(1.0).min(viewport_height);
    let margin = (caret_height * 0.35)
        .min(8.0)
        .min(((viewport_height - caret_height) * 0.5).max(0.0));
    let safe_top = viewport_top + margin;
    let safe_bottom = viewport_bottom - margin;
    let caret_bottom = caret_top + caret_height;
    if caret_top < safe_top {
        caret_top - safe_top
    } else if caret_bottom > safe_bottom {
        caret_bottom - safe_bottom
    } else {
        0.0
    }
}

/// Signed pixels per drag-selection autoscroll tick for a pointer at `pointer_y`, or `None` while the
/// pointer is far enough inside the viewport that the selection should not scroll by itself.
///
/// Positive scrolls the document forward (the viewport moves down). Speed ramps from zero at the
/// inner edge of the band to `EDITOR_DRAG_AUTOSCROLL_MAX_STEP` once the pointer is past the edge, so
/// a drag that only grazes the band creeps while one pulled well outside scrolls at full speed.
pub(super) fn editor_drag_autoscroll_step(
    pointer_y: f32,
    viewport_top: f32,
    viewport_height: f32,
) -> Option<f32> {
    if viewport_height <= 1.0 {
        return None;
    }
    let bottom = viewport_top + viewport_height;
    // Never let the two bands meet: on a very short viewport their inner edges would overlap and the
    // pointer could never leave the autoscroll region.
    let band = EDITOR_DRAG_AUTOSCROLL_BAND
        .min(viewport_height / 2.0)
        .max(1.0);
    let (depth, direction) = if pointer_y < viewport_top + band {
        ((viewport_top + band) - pointer_y, -1.0_f32)
    } else if pointer_y > bottom - band {
        (pointer_y - (bottom - band), 1.0_f32)
    } else {
        return None;
    };
    let ramp = (depth / band).clamp(0.0, 1.0);
    Some(direction * EDITOR_DRAG_AUTOSCROLL_MAX_STEP * ramp)
}

/// Resolve one frame of editor scrollbar / minimap geometry.
///
/// `observed` is the `(top_units, visible_units, at_real_bottom)` triple from
/// `editor_scrollbar_observed_units`, i.e. the measured rows captured by the previous completed
/// prepaint.
///
/// The extent deliberately keeps the stable source-unit authority: measured row heights change
/// whenever materialized rows are re-shaped, and letting those measurements drive the thumb length
/// or the minimap marker height made both of them resize while dragging a selection.
///
/// The position comes from `position`: the capture for a list something else moved, the stable units
/// for a list a hand is dragging. Always preferring the capture is what removes the frame-by-frame
/// alternation between two formulas that a wheel gesture used to produce, and it is still right for a
/// wheel — but it is wrong for a drag, and ADR-0076 narrows the rule to say so.
///
/// `at_real_bottom` is passed through unchanged, from the capture, whichever authority names the
/// position; the caller that produced it is responsible for withholding a stale end-of-document claim.
/// It is *not* subject to `position`, because only a measurement can know that the document end is on
/// screen, and dropping it while a hand drags would put the bottom of the track out of reach.
pub(super) fn editor_scrollbar_frame_units(
    total_units: f32,
    stable_visible_units: f32,
    stable_top_units: f32,
    observed: Option<(f32, f32, bool)>,
    position: EditorPositionAuthority,
) -> EditorScrollbarFrameUnits {
    let (top_units, at_real_bottom) = match observed {
        // The captured `visible_units` is intentionally ignored so the extent keeps one authority.
        Some((observed_top_units, _, at_real_bottom)) => {
            let top = match position {
                EditorPositionAuthority::Measured => observed_top_units,
                EditorPositionAuthority::Stable => stable_top_units,
            };
            (top, at_real_bottom)
        }
        None => (stable_top_units, false),
    };
    EditorScrollbarFrameUnits {
        total_units,
        visible_units: stable_visible_units,
        top_units: top_units.clamp(0.0, total_units),
        at_real_bottom,
    }
}

/// How many **source lines** a viewport of `viewport_visual_rows` rows shows in a document that is
/// `total_units` source lines tall and `total_visual_rows` wrapped rows tall.
///
/// The editor wraps at the readable column, so a source line is not one row: `total_visual_rows`
/// counts the wrapped rows and `total_units` the source lines, and their ratio is the document's own
/// wrap factor. The scrollbar counts in source lines, so the viewport's source-line height is its row
/// count **scaled by that factor**. The factor is the document-wide one, so it does not change while
/// the reader scrolls and the thumb's extent stays still; using the raw row count was correct only
/// for a document that never wraps, and on a wrapping one it made the extent too long and the
/// progress run ahead of the content.
pub(super) fn wrap_aware_visible_units(
    total_units: f32,
    viewport_visual_rows: f32,
    total_visual_rows: f32,
) -> f32 {
    let total_visual = total_visual_rows.max(1.0);
    let wrap_factor = (viewport_visual_rows / total_visual).clamp(0.0, 1.0);
    (total_units * wrap_factor).clamp(1.0, total_units.max(1.0))
}

pub(super) fn scrollbar_progress_from_units(
    top_units: f32,
    total_units: f32,
    visible_units: f32,
) -> f32 {
    let max_top_units = (total_units - visible_units).max(0.0);
    if max_top_units <= f32::EPSILON {
        return 0.0;
    }
    (top_units / max_top_units).clamp(0.0, 1.0)
}

/// The mean painted height of the captured lines belonging to `block_index`, in pixels.
///
/// One entry of `rows` is one *line* of one block, and its painted height already contains every
/// wrapped row that line occupies. So the mean is that block's per-line height **with the wrap
/// factor in it** — a block of wrapped prose answers with the height of its wrapped lines, not with
/// the height one unwrapped row would have had.
///
/// The **mean** rather than the sum, deliberately: a block taller than the painted band would
/// otherwise be sized by the part of it that happened to be on screen, and would grow as the reader
/// scrolled through it. The mean of whatever was painted is representative instead, and it is the
/// quantity the two directions of the scrollbar mapping both need to agree on.
///
/// `None` when the block contributed no usable line, which is the caller's cue to fall back to the
/// settings estimate. Split out of `WorkspaceWindow::editor_block_line_height` so it can be tested
/// against hand-built rows, without a text system.
pub(super) fn measured_block_line_height(
    rows: &[EditorPointerRowLayout],
    block_index: usize,
) -> Option<f32> {
    let mut total = 0.0_f32;
    let mut count = 0_u32;
    for row in rows {
        if row.block_index != block_index {
            continue;
        }
        let height = f32::from(row.bounds.size.height);
        if !height.is_finite() || height <= 0.0 {
            continue;
        }
        total += height;
        count += 1;
    }
    (count > 0).then(|| total / count as f32)
}

/// How many source lines one visual block spans, never zero.
///
/// A block is one list item, and its line span is what the editor's stable scrollbar units are
/// counted in. `max(1)` keeps a block that spans no line at all — a collapsed or empty one — from
/// dividing by zero in the two directions below.
pub(super) fn stable_block_span(range: &std::ops::Range<usize>) -> usize {
    range.end.saturating_sub(range.start).max(1)
}

/// The pixel height of one block in the editor's **stable** unit space, from the height of one of
/// its lines.
///
/// The one definition of a block's height, used by both directions of the scrollbar mapping:
/// `editor_scrollbar_units` divides an item's pixel offset by it to get the thumb's progress, and
/// `editor_scrollbar_target_offset` multiplies by it to turn a progress back into an offset. They
/// have to agree or the round trip stops being the identity — and a drag that does not round-trip is
/// a drag that jumps.
///
/// `line_height` is one line's height **as this block really lays it out**, and it is the caller's
/// job to supply the best one it has — [`WorkspaceWindow::editor_block_line_height`] prefers the
/// block's own painted height and falls back to the settings estimate. The distinction is the whole
/// of iteration 63's second field report: a source line is not a painted line, because the editor
/// wraps at the readable column, so a block of `span` source lines is `span` **wrapped** rows tall.
/// Sizing it by the settings metric alone made every wrapped block short, and a drag then moved the
/// note at a fraction of the pointer's rate inside that block and jumped at its end.
///
/// `max(line_height)` keeps a block that spans no line at all — a collapsed or empty one — from
/// dividing by zero in the two directions below.
pub(super) fn stable_block_height(line_height: f32, span: usize) -> f32 {
    (line_height * span as f32).max(line_height)
}

/// How far into a block a pixel offset reaches, as a fraction of the block's stable height.
///
/// The forward direction: a `ListOffset`'s `offset_in_item` to the units the thumb is placed in.
///
/// The magnitude is taken because the offset is a distance and the reader is on either side of the
/// block's top depending on who wrote it: the app writes a positive one (see
/// [`stable_offset_within_block`]), while GPUI's own autoscroll path can store a negative one
/// (`list.rs:825`, `:851`). Both name the same distance.
pub(super) fn stable_fraction_within_block(
    offset_in_item: Pixels,
    line_height: f32,
    span: usize,
) -> f32 {
    (f32::from(offset_in_item).abs() / stable_block_height(line_height, span)).clamp(0.0, 0.999)
}

/// The pixel offset inside a block that names `target_units`, in the same stable space.
///
/// The inverse direction, and the exact inverse of [`stable_fraction_within_block`]: for
/// `target_units = block_start + fraction * span` it returns `stable_block_height * fraction`.
/// `block_start` is the block's first source line, so `target_units` and `block_start` are in the
/// same unit — which is what makes the two functions compose to the identity.
///
/// **The sign is part of the contract, and it is positive.** `ListOffset::offset_in_item` is the
/// distance from the block's own top to the viewport's top — a magnitude *into* the block, never out
/// of it. GPUI 0.2.2 assumes exactly that, in five places at once:
///
/// * `list.rs:333` — `cursor.start().height + current_offset.offset_in_item`;
/// * `list.rs:467` — `summary.height + logical_scroll_top.offset_in_item - drag_offset`;
/// * `list.rs:482` — `let start_y = cursor.start().height + scroll_top.offset_in_item;`
/// * `list.rs:707` — `scroll_top.offset_in_item = scroll_top.offset_in_item.max(px(0.))`;
/// * `list.rs:813` — `item_origin.y -= layout_response.scroll_top.offset_in_item`.
///
/// A negative offset therefore does not scroll *backwards*; it pushes the block **down** by its own
/// magnitude (the last line above is a subtraction of a negative), and the reader sees the text drift
/// the wrong way until the block changes and it snaps forward. That is the reported
/// "text goes down, then jumps up" — once per block, all the way down the note.
pub(super) fn stable_offset_within_block(
    target_units: f32,
    block_start: usize,
    line_height: f32,
    span: usize,
) -> Pixels {
    let fraction = ((target_units - block_start as f32) / span as f32).clamp(0.0, 0.999);
    px(stable_block_height(line_height, span) * fraction)
}

pub(super) fn center_fixed_row_list_item(list: &ListState, index: usize, row_height: f32) {
    let viewport_height = f32::from(list.viewport_bounds().size.height).max(row_height.max(1.0));
    let visible_rows = (viewport_height / row_height.max(1.0)).floor().max(1.0) as usize;
    list.scroll_to(ListOffset {
        item_ix: index.saturating_sub(visible_rows / 2),
        offset_in_item: px(0.0),
    });
}

/// Give a name list a new length while keeping the reader where they were (iteration 79, item 4).
///
/// A `ListState` can only learn a new count through `reset`, and `reset` returns it to the top. That
/// is invisible when the list is rebuilt by a keystroke and wrong when it is rebuilt by an
/// asynchronous catalog: the Settings font picker starts with a handful of names, the installed-font
/// read lands 10–30 s later, and the reader who was scrolling through the catalog was thrown back to
/// the first entry. The anchor is the **name** at the top of the viewport, not its index — the new
/// catalog is a different list, so an index would point at a different font.
pub(super) fn reset_named_list_keeping_top(
    list: &ListState,
    previous_top: Option<&str>,
    names: &[String],
) {
    list.reset(names.len());
    let Some(name) = previous_top else {
        return;
    };
    if let Some(index) = names.iter().position(|candidate| candidate == name) {
        list.scroll_to(ListOffset {
            item_ix: index,
            offset_in_item: px(0.0),
        });
    }
}

/// The name at the top of a name list's viewport, for [`reset_named_list_keeping_top`].
pub(super) fn list_top_name(list: &ListState, names: &[String]) -> Option<String> {
    names.get(list.logical_scroll_top().item_ix).cloned()
}

pub(super) fn vertical_scrollbar_geometry(
    viewport_height: f32,
    visible_fraction: f32,
    progress: f32,
    min_thumb: f32,
) -> Option<(f32, f32)> {
    if viewport_height <= 0.5 || !(0.0..1.0).contains(&visible_fraction) {
        return None;
    }
    let thumb_height =
        (viewport_height * visible_fraction).clamp(min_thumb.min(viewport_height), viewport_height);
    let travel = viewport_height - thumb_height;
    if travel <= 0.5 {
        return None;
    }
    Some((travel * progress.clamp(0.0, 1.0), thumb_height))
}
