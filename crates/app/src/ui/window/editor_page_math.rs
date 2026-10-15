//! Pure helpers moved out of `window.rs` in iteration 68 (plan phase 2).
//!
//! Moved verbatim; `pub(super)` and the `use editor_page_math::*;` in `mod.rs` keep every call site
//! unchanged.

use super::*;

/// How far along its travel an editor scroll tween is at `step` of `frames`, in `0.0..=1.0`.
///
/// The curve is a cubic ease-out, `1 - (1 - t)^3`: most of the distance is covered early and the
/// last frames settle gently, which is what makes a jump read as travel instead of as a teleport.
/// `scroll_editor_to_top` drives the same curve from the other end (its remaining distance decays
/// as `(1 - t)^3` towards zero), the minimap's click animation uses the line form below, and a page
/// turn interpolates its own pixel span with it directly, so every animated scroll in the editor
/// decelerates the same way.
///
/// It is a function of the step alone and saturates at both ends, which is what lets a page turn
/// put the *same* number into its pixel span and into its line span: the two animations then agree
/// frame for frame without either having to know about the other.
#[must_use]
pub(super) fn editor_scroll_eased(step: u8, frames: u8) -> f32 {
    let t = f32::from(step) / f32::from(frames.max(1));
    1.0 - (1.0 - t).powi(3)
}

/// The source line an editor scroll tween should be showing at `step` of `frames`.
///
/// Both directions saturate rather than wrap, so a tween can never overshoot its target even if a
/// step lands on a rounding boundary.
#[must_use]
pub(super) fn editor_scroll_tween_line(
    start_line: usize,
    target_line: usize,
    step: u8,
    frames: u8,
) -> usize {
    let eased = editor_scroll_eased(step, frames);
    if target_line >= start_line {
        start_line.saturating_add(((target_line - start_line) as f32 * eased).round() as usize)
    } else {
        start_line.saturating_sub(((start_line - target_line) as f32 * eased).round() as usize)
    }
}

/// The y a page turn puts at the top of the viewport: one viewport on, less the overlap.
///
/// A page step is a **distance on the screen**, so it is expressed as a y in the list's own
/// coordinates — the coordinate the rows are painted in — and never as a number of items or source
/// lines. Items and lines are both wrong units for it: a step of `n` items is a different number of
/// pixels on every screen because a block is a heading one moment and a four-line paragraph the next,
/// and the reader is watching pixels. `viewport_bottom - overlap_px` is one viewport minus the
/// overlap, exactly, on every page.
///
/// `None` when the overlap leaves no step at all — a viewport shorter than the overlap would turn a
/// page turn into a no-op that still recorded a history entry.
#[must_use]
pub(super) fn editor_page_target_y(
    viewport_bottom: f32,
    viewport_height: f32,
    overlap_px: f32,
) -> Option<f32> {
    (viewport_height - overlap_px > 1.0).then_some(viewport_bottom - overlap_px)
}

/// The list offset that puts `target_y` at the top of the viewport.
///
/// The only address the list accepts is `(item, pixels into that item)`, so the target has to be
/// named as a painted block plus how far into that block it sits. That is exactly why the step is
/// computed in pixels: `offset_in_item` is a pixel offset, so a target in the middle of a block is
/// representable, and the overlap can be a real distance rather than a whole block. Landing on a
/// block boundary instead is what makes the overlap come out as "two lines" on one turn and
/// "nothing" on the next.
///
/// The rows are the item boxes the previous frame painted, top to bottom, with `bounds` in window
/// coordinates: the list places the item at the scroll top with its top at
/// `viewport_top - offset_in_item` and every following item directly below it.
///
/// **The arithmetic is done relative to the first painted row, which makes it a statement about the
/// content rather than about the screen.** The distance between two rows' tops is a property of the
/// document alone — the frame's own scroll position cancels out of it — so the answer does not
/// depend on *where* the frame was captured, only on which blocks it painted. That matters because
/// the frame is routinely older than the reader's position: the rows are captured during one render
/// and read on a later turn, and an animated page turn scrolls the list to a new block every 14 ms
/// while frames land every ~16.7 ms, so a turn can arrive with the list already a block further on
/// than the frame describes. Measuring in window coordinates instead — comparing `target_y` against
/// `bounds.top()` directly — silently charges the turn for that gap: the target works out as
/// `content(frame) + step`, measured from wherever the frame was captured. One frame behind and the
/// turn asks for the position the reader is already at, which is no move at all.
///
/// `current` is the position the list is at now, and it is what the page is measured *from*: the
/// reader's content offset is read off the row for the block they are scrolled to, plus their pixel
/// offset into it. `None` when that row was not painted — a frame from before the reader's position
/// cannot say where they are, and guessing would name a place the frame never showed.
#[must_use]
pub(super) fn editor_page_offset_for_y(
    rows: &[EditorPointerRowLayout],
    item_count: usize,
    viewport_top: f32,
    viewport_bottom: f32,
    target_y: f32,
    current: ListOffset,
) -> Option<ListOffset> {
    if target_y < viewport_top - 0.5 || target_y > viewport_bottom + 0.5 {
        return None;
    }
    let base = rows.iter().find(|row| row.block_index < item_count)?;
    let base_top = f32::from(base.bounds.origin.y);
    let rel = |row: &EditorPointerRowLayout| f32::from(row.bounds.origin.y) - base_top;

    // Where the reader is, in the same content space. The row for the block the list is scrolled to
    // is the one the frame can be asked about, because the list paints that block even when its top
    // sits above the viewport and the content mask clips it.
    let witness = rows
        .iter()
        .find(|row| row.block_index == current.item_ix && row.block_index < item_count)?;
    let reader = rel(witness) + f32::from(current.offset_in_item);

    // One page is the distance from the top of the reader's screen to `target_y`, so the step is
    // taken from the reader and not from the frame.
    let target = reader + (target_y - viewport_top);

    let mut anchor: Option<&EditorPointerRowLayout> = None;
    for row in rows {
        if row.block_index >= item_count {
            continue;
        }
        // The rows are painted in order, so the last one whose top is at or above the target is the
        // one the target falls in. Keeping the *last* rather than the first is what makes the search
        // correct for a target inside a block: a block contributes one row, and a later block starts
        // below the target only if the target is in an earlier one.
        //
        // An anchor whose own height the target overshoots is still the right answer, not an error:
        // the list turns `(item, offset)` into the linear scroll position `top_of(item) + offset`, so
        // an offset past the end of a block simply names a point in a later one, at exactly the
        // content distance asked for. That is what lets a turn land beyond the painted rows instead
        // of being refused.
        if rel(row) <= target {
            anchor = Some(row);
        }
    }
    let anchor = anchor?;
    Some(ListOffset {
        item_ix: anchor.block_index,
        offset_in_item: px((target - rel(anchor)).max(0.0)),
    })
}

/// The list offset that puts `target_units` — a position in the editor's stable source-line unit
/// space — at the top of the viewport.
///
/// This is the pull-up half of a centred reveal. The find bar's "show me the match" and the Undo
/// that follows a single find-bar replacement both land a row in the middle of the viewport by
/// putting the block that holds it at the top and then moving the viewport back up by half a screen.
///
/// The pull-up is resolved here, **by index**, and never with `ListState::scroll_by`. `scroll_by`
/// adds its distance to `cursor.start().height` at the current item and then seeks the item that
/// contains the result — i.e. it resolves the distance through the list's measured-height summary.
/// The editor list is virtual and measures only what it paints, so every block between the document
/// start and a far hit is counted as zero height: the summary is a lower bound on the document, and
/// a pull-up resolved against it lands *short* — above the hit. That is the report this answers: a
/// find step that moved the note but showed nothing, because the match was left below the viewport.
/// The page-turn path already refuses `scroll_by` for the same reason and addresses its landing by
/// index instead (see [`editor_page_offset_for_y`]); this is the same answer for the same defect.
///
/// The two steps are the two the scrollbar's own `progress -> offset` direction takes, and they are
/// deliberately the same functions: the block that contains the position
/// ([`DisplayMap::block_index_for_source_line`]), and the pixels from that block's top to the
/// position ([`stable_offset_within_block`], the exact inverse of the fraction the forward direction
/// divides by). One source->offset mapping in the app rather than two that can drift apart.
///
/// `block_line_height` is the height of one line **as that block lays it out**, which is what the
/// caller's `editor_block_line_metric` answers: the block's own painted line height when a frame has
/// reached it — which is where the wrap factor lives — and the settings estimate for a block no
/// frame has reached. The *choice of block* is therefore approximate for a block never painted, but
/// the offset inside the chosen block is exact for it, and the landing is anchored to a real block
/// boundary rather than to a height sum that does not describe the document.
#[must_use]
pub(super) fn editor_offset_for_units(
    map: &DisplayMap,
    target_units: f32,
    item_count: usize,
    block_line_height: impl Fn(usize) -> f32,
) -> ListOffset {
    if item_count == 0 {
        return ListOffset {
            item_ix: 0,
            offset_in_item: px(0.0),
        };
    }
    let item_ix = map
        .block_index_for_source_line(target_units.max(0.0).floor() as usize)
        .unwrap_or(0)
        .min(item_count.saturating_sub(1));
    let offset_in_item = map
        .source_line_range_for_block(item_ix)
        .map(|range| {
            let span = stable_block_span(&range);
            stable_offset_within_block(target_units, range.start, block_line_height(item_ix), span)
        })
        .unwrap_or(px(0.0));
    ListOffset {
        item_ix,
        offset_in_item,
    }
}

/// The straight line a page turn travels, named as one scalar offset into one item.
///
/// The list reads a `ListOffset` as the linear position `top_of(item) + offset_in_item`, so an
/// offset into a *single* item is a distance on the page — and that makes a page turn one number.
/// The animation walks `from → to`, and every frame of it, the last one included, is a point on the
/// same straight line. The alternative — interpolating the travel through the *source lines* between
/// here and there — puts the intermediate frames on block boundaries and leaves the final frame to
/// correct the difference between a block's start and the landing. The reader sees that correction
/// as the page jumping a couple of lines *after* the animation has finished, which is worse than no
/// animation at all: the arrival is the one frame that has to be right, and it arrives late.
///
/// `anchor` is always an item whose top is at or above the **whole** path, so the offset never goes
/// negative. That is not decoration: the list paints its leading overdraw by walking *upward* from
/// `offset_in_item`, so a negative offset would have it fill the screen from items the reader has
/// already passed while the viewport claims to be somewhere else.
#[derive(Clone, Copy, Debug)]
pub(super) struct EditorPagePath {
    /// The item the whole path is expressed in. Its top is at or above both `from` and `to`.
    anchor: usize,
    /// The offset into `anchor` the turn starts at, in pixels.
    from: f32,
    /// The offset into `anchor` the turn arrives at, in pixels.
    to: f32,
}

impl EditorPagePath {
    /// The offset one frame of the turn lands on, `eased` being the curve's progress in `0.0..=1.0`.
    #[must_use]
    pub(super) fn at(self, eased: f32) -> ListOffset {
        ListOffset {
            item_ix: self.anchor,
            offset_in_item: px(self.from + (self.to - self.from) * eased),
        }
    }
}

/// The line a page down travels: from the reader to one page *below* them.
///
/// The anchor is the item the list is scrolled to — the top of the whole path — so the offset grows
/// from the reader's own offset into that item by one page and never goes negative.
#[must_use]
pub(super) fn editor_page_down_path(current: ListOffset, step: f32) -> EditorPagePath {
    let from = f32::from(current.offset_in_item);
    EditorPagePath {
        anchor: current.item_ix,
        from,
        to: from + step,
    }
}

/// The line a page up travels: from one page *above* the remembered destination down onto it.
///
/// The anchor is the destination's item, which is again the top of the whole path. The span is the
/// same page step as the page down that left this position, so the two turns are inverses: the
/// animation begins exactly where the reader is and ends exactly on the remembered position, with no
/// frame at either end doing anything the other frames did not.
#[must_use]
pub(super) fn editor_page_up_path(destination: ListOffset, step: f32) -> EditorPagePath {
    let to = f32::from(destination.offset_in_item);
    EditorPagePath {
        anchor: destination.item_ix,
        from: to + step,
        to,
    }
}

/// Whether two list offsets name the same position, to within the sub-pixel slack a layout round
/// trip can introduce.
#[must_use]
pub(super) fn editor_list_offsets_match(left: ListOffset, right: ListOffset) -> bool {
    left.item_ix == right.item_ix
        && (f32::from(left.offset_in_item) - f32::from(right.offset_in_item)).abs() < 0.5
}
