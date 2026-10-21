# ADR-0143: Iteration 89 third — a reveal leaves room, and a scrollbar only describes what scrolls

- Status: Accepted
- Date: 2026-10-21
- Related: ADR-0104

## Context

Two reader reports about the editor viewport, and both are about the *age* of the geometry a frame
is built from.

**The caret sometimes stays off screen.** Iteration 87's `unpainted_row_reveal_delta` revealed a
row the projection had just created in one idempotent step, but sized it by the global estimate
(`29 px × zoom`) and by the row's bottom edge exactly meeting the viewport's. On a wrapped paragraph
the real block is several rows tall, so the estimate undershot — and the precise pass, which would
have corrected it, had a four-frame budget that expired before the row had ever been laid out. The
reader saw a paste land with the caret below the fold.

**A short document flashes a scrollbar.** Pressing Enter in a document shorter than the viewport
made the bar appear for a frame and vanish. `visible_units` is summed over the rows the previous
prepaint painted; `total_units` is this frame's line count. An edit that creates a row therefore
reports `visible = total - 1` for exactly one frame — a scrollable document by the arithmetic and a
document that fits by every pixel on screen. The stable estimate never has the glitch (it clamps
`visible` to `total`), which is why the flash came and went with the measurement.

## Decision

**A reveal leaves room beyond the caret, and a scrollbar is only drawn where the list itself says
there is scrollable distance.**

1. `CARET_REVEAL_MARGIN_ROWS = 2` rows of room beyond the caret's own row, capped at half a viewport.
   Idempotence is stated against the **visible row window**, not against pixels: once the target index
   is one of the rows the viewport covers the answer is zero however much slack the margin left.
   An upward reveal may never become a downward one.
2. The row's height is the caret's **own painted block** when a frame has painted it, falling back to
   the global estimate — a wrapped paragraph is then sized by its wrapped rows.
3. The precise-reveal budget went four frames → eight, so a multi-line paste is not abandoned before
   its row exists.
4. `editor_scrollbar_frame_content_fits` reconciles the units against the list's own
   `max_offset_for_scrollbar()`: when that measured maximum is zero, every measured row fits, and the
   frame answers `visible = total`. That is a measurement from the same prepaint seen from the other
   side, not a second estimate — a document that genuinely scrolls is untouched.

## Consequences

- A ten-line paste below the fold is revealed in one step, two rows short of the edge, and the next
  call from the state it produced moves nothing.
- A document shorter than its viewport has no editor scrollbar at all, on Enter, paste or any other
  edit; the bar appears in one step when the content really exceeds the viewport.
- The minimap's band and the drag target read the same reconciled frame, so the three indicators
  cannot disagree about whether the track exists.
- Pinned by `an_unpainted_row_is_revealed_in_one_idempotent_step` (including the margin's idempotence
  and the no-downward-scroll rule) and by `a_document_that_fits_its_viewport_never_flashes_a_scrollbar`.
