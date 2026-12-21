//! Pure helpers moved out of `window.rs` in iteration 68 (plan phase 2).
//!
//! Moved verbatim; `pub(super)` and the `use editor_scroll::*;` in `mod.rs` keep every call site
//! unchanged.

use super::*;

/// How one frame of the deferred caret reveal ended.
///
/// The reveal is a request that survives until the caret is **settled**, not a number of frames: the
/// frame an edit lands has no layout for the block the edit created, and how many frames pass before
/// one exists is a property of the machine, not of the request. The three answers are what the
/// request's lifetime is decided on (iteration 90, item 4):
///
/// * [`Self::Settled`] -- the caret is inside the viewport; nothing more is owed.
/// * [`Self::Moved`] -- a scroll was issued for this frame; the next frame confirms it was enough.
/// * [`Self::Unresolved`] -- neither pass could answer (no current shaped layout, no current painted
///   row, or a row whose edges say nothing about the caret). Keep asking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CaretReveal {
    Settled,
    Moved,
    Unresolved,
}

impl CaretReveal {
    /// The answer a delta means: zero is a settled caret, anything else is a move.
    #[must_use]
    pub(super) fn from_delta(delta: f32) -> Self {
        if delta.abs() > 0.5 {
            Self::Moved
        } else {
            Self::Settled
        }
    }
}

/// Whether the deferred caret reveal has to keep rendering frames.
///
/// The rule the report of iteration 90, item 4 asks for: a reveal that could not answer keeps its
/// request alive until the **deadline**, and only a settled caret ends it early. Counting frames
/// instead (the machine this replaces) made the request expire while the frame that would have
/// answered was still on its way — 133 ms of frames at 60 Hz, which a slow prepaint can spend
/// without ever reaching the new block — and the viewport was then corrected only by the next
/// keystroke. `waited` is how long the request has been alive, so a `Moved` answer at 150 ms still
/// runs and the same answer past the deadline does not.
#[must_use]
pub(super) fn caret_reveal_keeps_running(answer: CaretReveal, waited: Duration) -> bool {
    match answer {
        CaretReveal::Settled => false,
        CaretReveal::Moved | CaretReveal::Unresolved => waited < CARET_REVEAL_BUDGET,
    }
}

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
/// Every number is in **visual rows**: one body-text row at
/// [`WorkspaceWindow::editor_scrollbar_row_height`]. This is the unit a browser-class editor uses:
/// the thumb's length is the viewport's share of the document's total height, and its position is
/// the scroll offset divided by the scrollable distance. The document's row total comes from a
/// synchronous, shape-keyed model, so the extent does not depend on which rows are on screen.
///
/// A source-line extent was tried first and is what made the thumb breathe; a source-line *position*
/// with a source-line extent was tried second and made it accelerate eightfold through short
/// hard-broken lines after crawling through a wrapped paragraph. Both defects are the same mistake:
/// a source line is not a visual row. The model this resolver reads counts the rows the glyphs will
/// occupy, and every block's contribution is continuous at its boundary.
pub(super) fn editor_scrollbar_frame_units(
    total_units: f32,
    visible_units: f32,
    top_units: f32,
) -> EditorScrollbarFrameUnits {
    let total = total_units.max(1.0);
    let visible = visible_units.clamp(1.0, total);
    let top = top_units.clamp(0.0, total);
    EditorScrollbarFrameUnits {
        total_units: total,
        visible_units: visible,
        top_units: top,
        // One row of tolerance, not half: at the real bottom the viewport's row count and the
        // document's own bottom-padding rows do not land on exactly the same fractional row (the
        // settings pitch and the painted padding round differently). A one-row window is under a
        // pixel of track on any real scrollbar and makes the last reachable frame report the end,
        // instead of leaving the thumb a hair short while the list refuses to move further.
        at_real_bottom: top + visible >= total - 1.0,
    }
}

/// Withdraw a scrollbar whose track the list itself says has nowhere to go.
///
/// The reader's report (iteration 89, item 7): a document shorter than the viewport flashes a
/// scrollbar for one frame on every Enter or paste. The cause is not the thumb's arithmetic but the
/// age of the evidence — `visible_units` is summed over the rows the previous prepaint **painted**,
/// while `total_units` is the projection's line count from *this* frame. An edit that creates a row
/// therefore reports `visible = total - 1` for exactly one frame, which is a scrollable document by
/// the unit arithmetic and a document that fits by every pixel on screen.
///
/// The list is the authority that can settle it, because its summary is the same previous prepaint
/// seen from the other side: when every row it has measured fits in the viewport, the maximum
/// scroll offset is zero, and a scrollbar with no track is not "one line hidden" — it is a
/// measurement saying there is nothing below. So the fitting frame answers `visible = total`, which
/// is the honest statement (all of the document is visible), and the thumb is not drawn.
///
/// A stale *visible* count on a document that really does scroll is untouched: there the measured
/// maximum offset is positive and the units pass through. That is why this is a reconciliation and
/// not a clamp on the estimate — a short document and a long one are told apart by a measurement,
/// never by a guess about which authority to trust.
#[must_use]
pub(super) fn editor_scrollbar_frame_content_fits(
    frame: EditorScrollbarFrameUnits,
    measured_max_offset: f32,
) -> EditorScrollbarFrameUnits {
    if !measured_max_offset.is_finite() || measured_max_offset > 0.5 {
        return frame;
    }
    EditorScrollbarFrameUnits {
        visible_units: frame.total_units,
        ..frame
    }
}

/// One frame of an inactive split pane's scrollbar, in the same visual rows as the active editor.
///
/// This is the read-only pane's counterpart of [`editor_scrollbar_units`]: the pane owns its own
/// list, its own visual-row model and its own captured rows, so the active editor's fields cannot
/// answer for it. The mapping is identical in every other respect — the extent is the viewport's
/// share of the pane document's visual rows, the position is the pane list's synchronous logical
/// top mapped through the block it sits in — because an inactive pane is the same editor model,
/// only without the caret. There is no measured-extent reconciliation here: the visual-row model is
/// rebuilt synchronously in the pane's render before this is read, so the one-frame stale visible
/// count the active editor reconciles cannot occur.
pub(super) fn split_scrollbar_frame_units(
    list: &ListState,
    model: Option<&EditorVisualRowsModel>,
    pointer_rows: &[EditorPointerRowLayout],
    row_height: f32,
    viewport_height: f32,
    item_count: usize,
) -> EditorScrollbarFrameUnits {
    let (total_units, visible_units, top_units) = split_scrollbar_units(
        list,
        model,
        pointer_rows,
        row_height,
        viewport_height,
        item_count,
    );
    editor_scrollbar_frame_units(total_units, visible_units, top_units)
}

fn split_scrollbar_units(
    list: &ListState,
    model: Option<&EditorVisualRowsModel>,
    pointer_rows: &[EditorPointerRowLayout],
    row_height: f32,
    viewport_height: f32,
    item_count: usize,
) -> (f32, f32, f32) {
    if item_count == 0 {
        return (1.0, 1.0, 0.0);
    }
    let row_height = row_height.max(1.0);
    let viewport_rows = (viewport_height / row_height).max(1.0);
    let logical_top = list.logical_scroll_top();
    let item_ix = logical_top.item_ix.min(item_count.saturating_sub(1));
    let Some(model) =
        model.filter(|model| model.block_count == item_count && !model.block_rows.is_empty())
    else {
        let total_units = item_count as f32;
        let visible_units = scrollbar_visible_rows(total_units, viewport_rows);
        let within_item =
            (f32::from(logical_top.offset_in_item).abs() / row_height).clamp(0.0, 0.999);
        let top_units = (item_ix as f32 + within_item).clamp(0.0, total_units);
        return (total_units, visible_units, top_units);
    };
    let total_units = model.total_rows.max(1.0);
    let visible_units = scrollbar_visible_rows(total_units, viewport_rows);
    let before = model.prefix_rows.get(item_ix).copied().unwrap_or(0.0);
    let span = model.block_rows.get(item_ix).copied().unwrap_or(0.0);
    let height = block_height_or_estimate(
        measured_block_line_height(pointer_rows, item_ix),
        row_height,
        span,
    );
    let top_units =
        visual_row_position(before, span, f32::from(logical_top.offset_in_item), height);
    (
        total_units,
        visible_units,
        top_units.clamp(0.0, total_units),
    )
}

/// The list offset that names `target_progress` for an inactive split pane's scrollbar — the exact
/// inverse of [`split_scrollbar_frame_units`], block by block, for the same reason
/// [`editor_scrollbar_target_offset`] is the inverse of the active editor's frame.
pub(super) fn split_scrollbar_target_offset(
    list: &ListState,
    model: Option<&EditorVisualRowsModel>,
    pointer_rows: &[EditorPointerRowLayout],
    row_height: f32,
    target_progress: f32,
    viewport_height: f32,
    item_count: usize,
) -> ListOffset {
    if item_count == 0 {
        return ListOffset {
            item_ix: 0,
            offset_in_item: px(0.0),
        };
    }
    if target_progress >= 0.999 {
        // Past-the-end request: `ListState` clamps it to the real bottom, including the editor's
        // bottom padding — the same landing the active editor's scrollbar uses.
        return ListOffset {
            item_ix: item_count,
            offset_in_item: px(0.0),
        };
    }
    let row_height = row_height.max(1.0);
    let frame = split_scrollbar_frame_units(
        list,
        model,
        pointer_rows,
        row_height,
        viewport_height,
        item_count,
    );
    let max_top_units = (frame.total_units - frame.visible_units).max(0.0);
    let target_units = max_top_units * target_progress.clamp(0.0, 1.0);
    if let Some(model) =
        model.filter(|model| model.block_count == item_count && !model.block_rows.is_empty())
    {
        let item_ix = visual_row_block_index(&model.prefix_rows, target_units)
            .min(item_count.saturating_sub(1));
        let before = model.prefix_rows.get(item_ix).copied().unwrap_or(0.0);
        let span = model.block_rows.get(item_ix).copied().unwrap_or(0.0);
        let height = block_height_or_estimate(
            measured_block_line_height(pointer_rows, item_ix),
            row_height,
            span,
        );
        return ListOffset {
            item_ix,
            offset_in_item: px(visual_row_offset(before, span, target_units, height)),
        };
    }
    let item_ix = (target_units.floor() as usize).min(item_count.saturating_sub(1));
    ListOffset {
        item_ix,
        offset_in_item: px(0.0),
    }
}

/// The session anchor of an inactive split pane's scroll: the source line of the block at its list
/// top, and the sub-block offset in whole pixels.
///
/// The counterpart of [`split_pane_scroll_offset`]. A pane switch saves the leaving pane through
/// this and restores the entering pane through the other, so the place the reader left a pane is
/// the place they find it again.
pub(super) fn split_pane_scroll_anchor(list: &ListState, map: &DisplayMap) -> (usize, u32) {
    let top = list.logical_scroll_top();
    let top_line = map
        .blocks
        .get(top.item_ix)
        .map_or(top.item_ix, |block| block.line_index);
    (top_line, rounded_scroll_offset_px(top.offset_in_item))
}

/// The list offset a saved `(top_line, top_offset_px)` anchor names in `map`'s projection.
///
/// The inverse of [`split_pane_scroll_anchor`]: the block index is resolved through the projection
/// itself, so a pane restored after its document was re-projected still lands on the block that
/// carries the saved source line.
pub(super) fn split_pane_scroll_offset(
    map: &DisplayMap,
    top_line: usize,
    top_offset_px: f32,
) -> ListOffset {
    let item_ix = map
        .block_index_for_source_line(top_line)
        .unwrap_or(0)
        .min(map.blocks.len().saturating_sub(1));
    ListOffset {
        item_ix,
        offset_in_item: px(top_offset_px),
    }
}

/// How far the **coarse** caret reveal may move the viewport to show one painted row, if at all.
///
/// This is the pass that runs when the shaped layout for the caret's line is not available — the
/// frame an edit lands on, or a row the projection has just created. It can only reason about the
/// row's painted **edges**, so it must refuse whenever the edges do not mean what they look like
/// (iteration 81, item 4, corrected after the first attempt):
///
/// * **A row the viewport already cuts.** Any row that overlaps the viewport — partially scrolled
///   out at the top, partially cut at the bottom, or spanning the whole viewport — is a row the
///   reader is typing *into*. Its edges say nothing about where the caret sits inside it: pulling
///   the row's top edge to the viewport's top yanks a long wrapped line a screenful upward on every
///   typed character even though the caret itself is comfortably visible. Declining is safe in
///   every such case, because the shaped pass has a frame budget for exactly this and answers with
///   the real caret geometry; when the caret genuinely sits in the hidden part, that pass moves the
///   view by the minimal distance, not by the row's full overflow. A row taller than the viewport
///   is the worst case of the same refusal, not a separate rule.
/// * **A row already fully inside.** Nothing to do, and saying so is what keeps a caller from
///   accumulating a rounding error into a drift.
///
/// What remains is a row entirely outside the viewport — a block the edit materialized below the
/// fold or recalled from above it. There the edges are unambiguous and the minimal edge-aligned
/// move is the reveal.
///
/// `margin` is the room left between the revealed edge and the viewport edge, in pixels — the same
/// contract the landing below keeps in blocks. Landing a row *exactly* on the bottom edge leaves
/// the next keystroke (and the caret's own height) one pixel outside, which is the "revealed, then
/// gone again" half of the reader's report. It is capped at the room available, so a row almost as
/// tall as the viewport is still fully visible, and it never applies to a row the viewport already
/// cuts.
///
/// `None` means *leave the viewport alone*.
#[must_use]
pub(super) fn coarse_reveal_scroll_delta(
    row_top: f32,
    row_bottom: f32,
    viewport_top: f32,
    viewport_bottom: f32,
    margin: f32,
) -> Option<f32> {
    let viewport_height = viewport_bottom - viewport_top;
    let row_height = row_bottom - row_top;
    if viewport_height <= 0.5 || row_height <= 0.0 {
        return None;
    }
    // A cut row is the reader's own place; its edges are not a caret. This one refusal covers the
    // taller-than-the-viewport case too — a row taller than the viewport always overlaps.
    let overlaps = row_bottom > viewport_top && row_top < viewport_bottom;
    if overlaps {
        return None;
    }
    let margin = margin.max(0.0).min((viewport_height - row_height).max(0.0));
    if row_bottom <= viewport_top {
        // Entirely above: the row's top edge lands `margin` below the viewport's top edge.
        Some(row_top - viewport_top - margin)
    } else {
        // Entirely below: the row's bottom edge lands `margin` above the viewport's bottom edge.
        Some(row_bottom - viewport_bottom + margin)
    }
}

/// The **minimal** pixel correction that brings one measured row wholly inside the viewport, or `0`
/// when it already is.
///
/// This is keyboard navigation's reveal rule (iteration 116, correction). The caret crosses the fold
/// one block at a time, and the row it is on is almost always painted in the list's overdraw band,
/// so its captured edges are an exact measurement of the distance the viewport has to travel. A
/// positive answer scrolls the document forward; a negative one backward; `0` is a settled caret.
///
/// Unlike [`coarse_reveal_scroll_delta`] this does **not** refuse a row the viewport cuts: for
/// navigation the cut row is exactly the row the press has to bring in. The caller must not pass a
/// row taller than the viewport — the shaped pass owns that case, because both edges of a tall row
/// can be outside while the caret sits comfortably inside it.
#[must_use]
pub(super) fn minimal_reveal_scroll_delta(
    row_top: f32,
    row_bottom: f32,
    viewport_top: f32,
    viewport_bottom: f32,
) -> f32 {
    if !row_top.is_finite()
        || !row_bottom.is_finite()
        || !viewport_top.is_finite()
        || !viewport_bottom.is_finite()
        || viewport_bottom - viewport_top <= 0.5
        || row_bottom <= row_top
    {
        return 0.0;
    }
    if row_bottom > viewport_bottom + 0.5 {
        row_bottom - viewport_bottom
    } else if row_top < viewport_top - 0.5 {
        row_top - viewport_top
    } else {
        0.0
    }
}

/// The fraction of an outstanding reveal travel one animation frame applies.
///
/// The app's page turns interpolate over a fixed nine frames; a reveal must instead absorb presses
/// that arrive between its own frames, so it approaches its distance geometrically. At a 14 ms frame
/// this is ~95% of the distance in nine frames — the same 126 ms the page turn takes — while a press
/// that lands mid-flight simply adds to what is left, which is what keeps a held arrow key one
/// continuous motion instead of a queue of interrupted ones.
pub(super) const REVEAL_TRAVEL_FRACTION: f32 = 0.4;

/// The pixel step one frame of a reveal travel applies, given what it still owes.
#[must_use]
pub(super) fn reveal_travel_step(remaining: f32) -> f32 {
    if !remaining.is_finite() {
        return 0.0;
    }
    remaining * REVEAL_TRAVEL_FRACTION
}

/// Where a reveal travel stands after a request, given where it stood before it.
///
/// Keyboard navigation's reveal is a *travel*, not a request: while the reader holds an arrow key,
/// the next press arrives before the previous travel has finished. The two kinds of request mean
/// different things, and the caret's line is what tells them apart:
///
///  * **the same line** — the deferred reveal pass re-asking after the last frame. Its distance is a
///    fresh measurement of what is still owed, so it *replaces* the remainder. Adding it would count
///    the same pixels twice; ignoring it would leave an estimate uncorrected.
///  * **another line** — a new key press. That caret is one row further, and the viewport owes both
///    corrections, so the distances add.
#[must_use]
pub(super) fn retarget_reveal_travel(
    current: Option<(usize, f32)>,
    line: usize,
    delta: f32,
) -> (usize, f32) {
    match current {
        Some((travel_line, _)) if travel_line == line => (line, delta),
        Some((_, remaining)) => (line, remaining + delta),
        None => (line, delta),
    }
}

/// The window of editor blocks the last completed prepaint showed **inside the viewport**, and how
/// many of them sat **fully** inside it.
///
/// This is the one row model the reveal can state without lying. A block is a heading one moment
/// and a five-row wrapped paragraph the next, so "how many rows fit in a viewport" has no single
/// answer — but "how many blocks did the last frame show, whole" does, and it is measured rather
/// than estimated: every block in it was laid out at the width the glyphs actually have. A reveal
/// that keeps that many blocks above the caret's own is guaranteed to fit them again, whatever the
/// document wraps into.
///
/// The range is the **visible** run, not the painted run (iteration 116, item 4). The list paints an
/// overdraw band past the fold; a row in that band has bounds and a shaped layout, but the reader
/// cannot see it. Treating painted overdraw as visible is what made the first `↓` past the fold a
/// no-op.
pub(super) struct EditorPaintedWindow {
    /// The first block index whose row overlaps the viewport.
    pub(super) first_ix: usize,
    /// The last block index whose row overlaps the viewport. The list paints a contiguous run, so
    /// every index between the two was painted too — an index inside this range is a row the reader
    /// can see, even when the capture no longer carries its bounds (a row the current frame
    /// invalidated).
    pub(super) last_ix: usize,
    /// How many of the painted blocks sat entirely inside the viewport.
    pub(super) fully_visible: usize,
}

/// Where a reveal must **land** to bring a row outside the visible window into view.
///
/// The third reveal pass, and the one that runs on the frame an edit lands: a multi-line paste puts
/// the caret on a line the projection has only just created, so there are no painted edges to ask
/// (the coarse pass) and no shaped layout (the precise pass) — only the caret's block **index**.
///
/// `None` answers "the caret is on screen already". The test is the painted window itself, not an
/// estimate of how many rows fit: the earlier form compared `target - top` against a row count
/// derived by dividing the viewport by one estimated row height, which is a statement about a
/// document where every block is one visual row. On a note that soft-wraps the viewport holds
/// *fewer* blocks than that estimate, so the test answered "visible" for a caret that sat below the
/// fold — the reveal declared the work done, the request was cancelled as settled, and the caret
/// stayed outside for as long as the reader kept typing. That is the second half of the report:
/// eight Enters, a jump without the app's own animation, and a caret that never comes back.
///
/// The landing keeps `window.fully_visible - 1 - margin_rows` blocks above the caret's own. Those
/// blocks demonstrably fit in the viewport — the last frame showed them whole — so the same run
/// fits again with the caret's block as the last one, whatever the blocks between here and there
/// turn out to weigh. The landing is an index for the same reason
/// [`reveal_landing_offset`] is: a distance resolves through the list's measured-height summary,
/// which is a lower bound on the document, and lands short.
#[must_use]
pub(super) fn unpainted_row_landing(
    target_ix: usize,
    window: &EditorPaintedWindow,
    margin_rows: usize,
) -> Option<ListOffset> {
    if target_ix >= window.first_ix && target_ix <= window.last_ix {
        return None;
    }
    if target_ix > window.last_ix {
        let keep = window
            .fully_visible
            .saturating_sub(1 + margin_rows)
            .min(target_ix);
        Some(ListOffset {
            item_ix: target_ix - keep,
            offset_in_item: px(0.0),
        })
    } else {
        let margin = margin_rows.min(target_ix);
        Some(ListOffset {
            item_ix: target_ix - margin,
            offset_in_item: px(0.0),
        })
    }
}

/// Whether an unpainted target is the next row outside the visible window, in either direction.
///
/// This is the one case where a one-row estimate is honest: the target is one block beyond the
/// rows the last frame showed, so one painted row's height is the best first step and the next
/// frame's measurement corrects it. A target farther away (a paste, a cleanup apply, an undo jump)
/// must use [`unpainted_row_landing`] once instead: stepping towards it one estimated row at a time
/// made several micro-corrections and could still stop with the caret off screen (iteration 124).
#[must_use]
pub(super) fn unpainted_row_is_adjacent(target_ix: usize, window: &EditorPaintedWindow) -> bool {
    target_ix == window.last_ix.saturating_add(1)
        || (window.first_ix > 0 && target_ix.saturating_add(1) == window.first_ix)
}

/// Where the viewport must **land** to reveal row `target_ix`, as a list offset rather than a
/// distance (iteration 91, item 4; the row count it keeps is measured since the second correction).
///
/// The two passes above answer *whether* the viewport moves and in which direction, in pixels. This
/// converts that answer into the offset the move travels to, and the conversion is not cosmetic:
/// `ListState::scroll_by` resolves a distance through the list's measured-height summary, and the
/// editor list measures only what it paints, so the summary is a **lower bound** on the document.
/// A distance that crosses rows no frame has painted therefore lands *short* — above the row it was
/// asked to reveal. An index names the row itself, so the landing is exact however little of the
/// document has been measured — and it can be travelled by the app's own scroll animation instead
/// of being applied as a raw jump.
///
/// `fully_visible_blocks` is the painted window's own answer to "how many blocks fit" — the same
/// fact [`unpainted_row_landing`] keeps above the caret. The earlier form derived it from
/// `viewport_height / row_height`, where `row_height` was the caret's own block: on a note that
/// wraps, the viewport holds fewer blocks than that quotient, so the landing kept too many blocks
/// above the caret and the caret's row arrived below the bottom edge — the same "revealed, and
/// still outside" the index was introduced to end.
///
/// `None` when the pixel answer was "no move": the caller then has nothing to travel to, and must
/// not treat this as a settled caret.
#[must_use]
pub(super) fn reveal_landing_offset(
    target_ix: usize,
    delta: f32,
    fully_visible_blocks: usize,
    margin_rows: usize,
) -> Option<ListOffset> {
    if delta.abs() <= 0.5 {
        return None;
    }
    let item_ix = if delta > 0.0 {
        // Downward: the row arrives at the bottom of the window, with the margin below it.
        target_ix.saturating_sub(fully_visible_blocks.saturating_sub(1 + margin_rows))
    } else {
        // Upward: the row arrives at the top, with the margin above it.
        target_ix.saturating_sub(margin_rows)
    };
    Some(ListOffset {
        item_ix,
        offset_in_item: px(0.0),
    })
}

/// How many columns of body text fit in `readable_width` at `ch_advance` pixels per character.
///
/// The one width authority for anything that has to *model* wrapping (iteration 81, item 1): the
/// minimap's row count is `Σ ceil(chars / this)` per source line, so a model computed at a different
/// number describes a different document than the one on screen. `0` means "no answer" — a width or an
/// advance that is not a positive finite number — and every caller falls back rather than dividing by
/// it.
#[must_use]
pub(super) fn editor_wrap_columns(readable_width: f32, ch_advance: f32) -> usize {
    if !readable_width.is_finite() || !ch_advance.is_finite() || ch_advance <= 0.0 {
        return 0;
    }
    let columns = (readable_width / ch_advance).round();
    if !columns.is_finite() || columns < 16.0 {
        // A column narrower than this has no readable text left in it, and a wrap model at two or
        // three columns reports a row count in the millions.
        return if columns > 0.0 { 16 } else { 0 };
    }
    // `u32::MAX` columns is not a wrap width; it is a degenerate metric arriving through a window that
    // has not been laid out.
    (columns as usize).min(u32::MAX as usize)
}

/// The viewport's share of the document, in visual rows.
///
/// This is the whole extent rule: a browser scrollbar's thumb is `clientHeight / scrollHeight`, and
/// this is the same quotient with the document's height expressed in the rows the editor paints.
/// It depends on the viewport and the document, never on which rows are currently visible.
#[must_use]
pub(super) fn scrollbar_visible_rows(total_rows: f32, viewport_rows: f32) -> f32 {
    viewport_rows.clamp(1.0, total_rows.max(1.0))
}

/// Where one block's top offset sits in the document's visual rows.
///
/// `offset` is the list's pixel offset inside the block, `height` its painted height (padding
/// included where the row carries it), and `span` the block's visual-row contribution. The fraction
/// is mapped proportionally, which is what makes the mapping continuous at a block boundary:
/// `offset == height` gives exactly `before + span`, the next block's `before`. Mapping the offset
/// through a source-line span instead made a wrapped paragraph advance the thumb one row per screen
/// while the following short lines advanced it once per line — the speed change the field reported
/// as the scrollbar jumping.
#[must_use]
pub(super) fn visual_row_position(before: f32, span: f32, offset: f32, height: f32) -> f32 {
    let span = span.max(0.0);
    let height = height.max(1.0);
    before + (offset.abs() / height).clamp(0.0, 1.0) * span
}

/// The visual rows a single block contributes at the editor's wrap width.
///
/// Every block contributes at least one row; a longer line contributes
/// `ceil(painted chars / effective columns)`. A code block that does not wrap contributes one row,
/// because its lines are panned horizontally rather than wrapped.
#[must_use]
pub(super) fn block_visual_rows(
    block: &VisualBlock,
    columns: usize,
    code_block_wrap: bool,
) -> usize {
    let columns = columns.max(1);
    if block.code_block.is_some() && !code_block_wrap {
        return 1;
    }
    let effective = crate::minimap::model::effective_columns(block.block_style, columns).max(1);
    let chars = visible_block_chars(block);
    chars.div_ceil(effective).max(1)
}

/// The visual rows every block contributes, in block order, at one wrap width.
///
/// The per-block spans are what make the scrollbar's two directions continuous: a position inside
/// the current block is mapped proportionally through that block's own span, and the next block's
/// prefix is exactly the previous prefix plus this span. A document-wide total alone cannot do
/// that — it can only interpolate across the whole note, which is the source-line defect this
/// replaces.
#[must_use]
pub(super) fn document_visual_row_spans(
    blocks: &[VisualBlock],
    columns: usize,
    code_block_wrap: bool,
) -> Vec<f32> {
    blocks
        .iter()
        .map(|block| block_visual_rows(block, columns, code_block_wrap) as f32)
        .collect()
}

/// Turn per-block spans into `(prefix_rows, total_rows)`.
///
/// `prefix_rows[i]` is the number of visual rows before block `i`, so
/// `prefix_rows.len() == spans.len() + 1` and the last entry is the document total. `total_rows` is
/// floored at one: an empty document still has a viewport, and a zero total would divide by zero in
/// the extent rule.
#[must_use]
pub(super) fn visual_row_prefix(spans: &[f32]) -> (Vec<f32>, f32) {
    let mut prefix = Vec::with_capacity(spans.len().saturating_add(1));
    let mut total = 0.0_f32;
    for span in spans {
        prefix.push(total);
        total += span.max(0.0);
    }
    prefix.push(total);
    (prefix, total.max(1.0))
}

/// The block a visual-row offset falls in, from its prefix table.
///
/// The last block owns every position past its own top, so a target that lands in the editor's
/// bottom padding is still addressed rather than discarded.
#[must_use]
pub(super) fn visual_row_block_index(prefix_rows: &[f32], target: f32) -> usize {
    if prefix_rows.len() < 2 {
        return 0;
    }
    let blocks = prefix_rows.len() - 1;
    prefix_rows
        .partition_point(|start| *start <= target)
        .saturating_sub(1)
        .min(blocks - 1)
}

/// The pixel offset inside a block that names a visual-row position — the inverse of
/// [`visual_row_position`].
///
/// The fraction is taken from the block's own span, not from a document-wide total, which is what
/// makes `progress -> offset -> progress` the identity block by block. The same measured height is
/// the denominator in both directions, so a wrapped block's many rows map linearly onto its many
/// painted pixels and the thumb advances at the same speed through it as through a block of short
/// lines.
#[must_use]
pub(super) fn visual_row_offset(before: f32, span: f32, target: f32, height: f32) -> f32 {
    let span = span.max(f32::EPSILON);
    let height = height.max(1.0);
    ((target - before) / span).clamp(0.0, 1.0) * height
}

/// The number of characters a block actually paints, with hidden syntax excluded.
fn visible_block_chars(block: &VisualBlock) -> usize {
    use inkvault_core::display_map::VisualRun;
    let mut chars = 0usize;
    for run in &block.runs {
        chars = chars.saturating_add(match run {
            VisualRun::Text { text, .. } => text.chars().count(),
            VisualRun::Replacement { label, .. } | VisualRun::Image { label, .. } => {
                label.chars().count()
            }
            VisualRun::Hidden { .. } | VisualRun::HiddenHighlight { .. } => 0,
        });
    }
    chars
}

/// The progress that puts the **thumb's centre** under a press at `click_fraction` of the track.
///
/// The thumb is a slider: a press on the empty track means "put this place in the middle of the
/// viewport". Its centre starts `visible_fraction / 2` below the track's top, and it has
/// `1 - visible_fraction` of the track left to travel, so the answer is
/// `(click - visible / 2) / (1 - visible)`. The division is the part a too-simple
/// `click - visible / 2` omits; on a short document, where the thumb is a large share of the track,
/// that made every press land above the pointer (ADR-0288).
#[must_use]
pub(super) fn scrollbar_track_progress(visible_fraction: f32, click_fraction: f32) -> f32 {
    let visible = visible_fraction.clamp(0.0, 1.0);
    let click = click_fraction.clamp(0.0, 1.0);
    if visible >= 1.0 - f32::EPSILON {
        return 0.0;
    }
    ((click - visible / 2.0) / (1.0 - visible)).clamp(0.0, 1.0)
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

/// The mean painted height of the captured rows belonging to `block_index`, in pixels.
///
/// The editor's list pushes one `EditorPointerRowLayout` per item, and an item is one block, so this
/// is the block's painted height whenever exactly one row was captured for it. Averaging (rather
/// than summing) keeps a block that somehow contributed several rows from being counted twice, and
/// keeps a taller-than-the-band block from being sized by only the part that happened to be on
/// screen.
///
/// `None` when the block contributed no usable row, which is the caller's cue to fall back to the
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

/// The height a visual-row mapping must divide a block by when no frame has painted it yet.
///
/// The visual-row mapping treats its `height` argument as the block's **whole** painted height: the
/// block's pixel offset is divided by it and the result is multiplied by the block's row span, so the
/// denominator is what turns pixels into rows. A block that has never been painted has no measurement,
/// and the honest estimate is therefore `span * one row` — not one row. The one-row fallback made a
/// position inside an unpainted ten-row paragraph report about ten times too far through it, and a
/// click target inside such a block land at the block's top; the next frame, once the block was
/// measured, the thumb snapped back. That one-frame correction is the occasional slow stutter under a
/// fast wheel, and the late settle after a click that named a far row.
#[must_use]
pub(super) fn block_height_or_estimate(measured: Option<f32>, row_height: f32, span: f32) -> f32 {
    measured.unwrap_or_else(|| row_height.max(1.0) * span.max(1.0))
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
/// The forward direction used to map a `ListOffset`'s `offset_in_item` to the units the thumb is
/// placed in. The scrollbar itself is now in visual rows (iteration 121) and no longer calls this;
/// it remains the counterpart of [`stable_offset_within_block`] for the source-unit mappings that
/// still exist (the find reveal), and the round-trip tests pin the pair together.
///
/// The magnitude is taken because the offset is a distance and the reader is on either side of the
/// block's top depending on who wrote it: the app writes a positive one (see
/// [`stable_offset_within_block`]), while GPUI's own autoscroll path can store a negative one
/// (`list.rs:825`, `:851`). Both name the same distance.
#[cfg(test)]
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
/// of it. GPUI assumes exactly that, in five places at once:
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

/// The list offset that puts the row at `row_offset` inside `anchor_block` in the middle of the
/// viewport, measured from the painted rows.
///
/// The unit-space pull-up in [`stable_offset_within_block`] is exact for an *unwrapped* line and
/// approximate for a wrapped one, because it can only address a block's source lines: a single
/// source line wrapped into sixty visual rows is one unit, so half a viewport of that line has no
/// representation there. A hit deeper than half a viewport inside such a line therefore used to be
/// left below the screen — the reported "the find hit never comes into view".
///
/// This answer uses the rows' own geometry instead. The distance between two row tops is a property
/// of the content (the frame's scroll cancels out), so a snapshot taken one frame earlier is still
/// the right authority. `desired_top` is where the viewport's top must land for the hit row to sit
/// in the middle; the row whose top is the last one at or above it names the item, and the remaining
/// distance is the pixel offset into that item. The offset can be past the end of a short item, which
/// is how the list itself represents a distance across several blocks.
///
/// `None` when the rows cannot answer: no anchor row for `anchor_block`, or no rows at all. The
/// caller then keeps the unit-space rule, which is at least bounded and never jumps.
#[must_use]
pub(super) fn centred_offset_from_rows(
    rows: &[EditorPointerRowLayout],
    item_count: usize,
    anchor_block: usize,
    row_offset: Pixels,
    viewport_height: f32,
) -> Option<ListOffset> {
    if item_count == 0 || !viewport_height.is_finite() || viewport_height <= 0.0 {
        return None;
    }
    let anchor = rows
        .iter()
        .find(|row| row.block_index == anchor_block && row.block_index < item_count)?;
    let desired_top =
        f32::from(anchor.bounds.origin.y) + f32::from(row_offset) - viewport_height / 2.0;
    let mut chosen: Option<&EditorPointerRowLayout> = None;
    for row in rows {
        if row.block_index >= item_count {
            continue;
        }
        if f32::from(row.bounds.origin.y) <= desired_top + 0.5 {
            chosen = Some(row);
        } else {
            break;
        }
    }
    // A hit near the start of the document asks for a top that does not exist above it. The
    // painted window's first row is as far as the list can go, which keeps the hit visible instead
    // of refusing the scroll.
    let chosen = chosen.or_else(|| rows.iter().find(|row| row.block_index < item_count))?;
    Some(ListOffset {
        item_ix: chosen.block_index,
        offset_in_item: px((desired_top - f32::from(chosen.bounds.origin.y)).max(0.0)),
    })
}

/// The sub-block scroll offset of a viewport's top edge, as whole logical pixels for the session.
///
/// A negative or non-finite offset is not a place in a document; it is a list that has not been laid
/// out, and it is recorded as `0` so a restore falls back to the block's own top rather than to a
/// number that would push the view the wrong way.
#[must_use]
pub(super) fn rounded_scroll_offset_px(offset: Pixels) -> u32 {
    let value = f32::from(offset);
    if !value.is_finite() || value <= 0.0 {
        return 0;
    }
    value.round().clamp(0.0, u32::MAX as f32) as u32
}

pub(super) fn center_fixed_row_list_item(list: &ListState, index: usize, row_height: f32) {
    let viewport_height = f32::from(list.viewport_bounds().size.height).max(row_height.max(1.0));
    let visible_rows = (viewport_height / row_height.max(1.0)).floor().max(1.0) as usize;
    list.scroll_to(ListOffset {
        item_ix: index.saturating_sub(visible_rows / 2),
        offset_in_item: px(0.0),
    });
}

/// Whether a row's last painted rect lies inside the list's viewport.
///
/// The geometry alone, so the rule can be tested without a window: half a pixel of slack, because
/// the row's bounds come from the layout and the viewport from the element, and a row that exactly
/// fills the viewport must not read as clipped.
pub(super) fn row_rect_is_visible(row: Bounds<Pixels>, viewport: Bounds<Pixels>) -> bool {
    let slack = px(0.5);
    row.top() >= viewport.top() - slack && row.bottom() <= viewport.bottom() + slack
}

/// Whether the row is fully inside the list's viewport as it was last painted.
///
/// `bounds_for_item` answers for the layout the list last produced and is `None` for a row outside
/// the materialised window — which is exactly the row that has to be brought in. Reading it during
/// a render is what the centring path above already does with `viewport_bounds`, and the answer is
/// one frame old, which is the right age for a decision about where the list already is.
pub(super) fn fixed_row_list_item_is_visible(list: &ListState, index: usize) -> bool {
    let Some(bounds) = list.bounds_for_item(index) else {
        return false;
    };
    row_rect_is_visible(bounds, list.viewport_bounds())
}

/// Bring a fixed-height row into view the way the queued reveal asked for.
///
/// Following the active file passes [`RevealStrategy::CentreIfOffscreen`]: a row the reader can
/// already see must not move, because they are looking at it, and only an off-screen row is
/// centred. A row the app just created passes [`RevealStrategy::Centre`] — the gesture's point is
/// to show that it exists.
pub(super) fn reveal_fixed_row_list_item(
    list: &ListState,
    index: usize,
    row_height: f32,
    strategy: RevealStrategy,
) {
    match strategy {
        RevealStrategy::Centre => center_fixed_row_list_item(list, index, row_height),
        RevealStrategy::CentreIfOffscreen => {
            if !fixed_row_list_item_is_visible(list, index) {
                center_fixed_row_list_item(list, index, row_height);
            }
        }
    }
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
