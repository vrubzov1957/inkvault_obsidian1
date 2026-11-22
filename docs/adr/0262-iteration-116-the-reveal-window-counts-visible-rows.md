# ADR-0262: the reveal window counts visible rows, not painted overdraw

**Status:** accepted
**Date:** 2026-11-22
**Iteration:** 116

## Context

Arrow-key caret movement calls `reveal_active_caret` after every move. The precise pass measures the
caret's shaped row and scrolls by a pixel delta; when it cannot speak, the coarse pass measures the
row's captured window bounds; when even that is unavailable, `unpainted_row_landing` resolves a
landing from the **painted window** — the run of blocks the last prepaint produced.

The reader reported that `↓` did not always scroll at the first line that left the viewport: the note
moved only after a second or third press, and the first off-screen line was never brought in.

The painted window was built from every captured row, including the virtual list's overdraw band past
the fold. A row in that band has bounds and often a shaped layout, so the precise pass could answer
with a delta, and `unpainted_row_landing` answered `None` ("already visible") for the same row. Both
answers are wrong for a row the reader cannot see.

## Decision

`EditorPaintedWindow::first_ix` / `last_ix` name the **visible** run: blocks whose captured bounds
overlap the viewport. A frame that painted nothing inside the viewport (a resize in progress) falls
back to the painted range rather than claiming the caret is on screen.

`reveal_active_caret` additionally asks whether the caret's own captured row is entirely outside the
viewport. If it is, the precise delta is discarded and the index-based coarse pass runs, even when a
shaped layout exists. That pass requests `unpainted_row_landing`, which now treats a row in the
overdraw band as off screen and lands it with the measured number of visible blocks above it.

## Alternatives

- **Trust the shaped delta for an overdraw row.** Rejected: the delta is resolved through the list's
  measured-height summary, which for rows past the fold is short, and a stale layout on the first
  press answers zero.
- **Remove the list's overdraw.** Rejected: overdraw is what keeps a scroll from showing blank rows;
  the fix is to stop equating "painted" with "visible".
- **Scroll by a constant line height when the shaped pass is uncertain.** Rejected: a wrapped row is
  several lines, and the constant repeats the same defect one level down.

## Consequences

- The first `↓` past the fold now lands by index, with the caret's row inside the viewport and the
  same margin a find reveal uses.
- A row that merely overlaps the viewport edge still goes through the precise pass; the coarse path
  is reserved for rows that are wholly outside it.
- The landing keeps `fully_visible - 1 - margin` blocks above the caret, so the new position is a
  measured one rather than an estimate of how many rows fit.
