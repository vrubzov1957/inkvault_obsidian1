# ADR-0268: a code block pans as one measured block

**Status:** accepted
**Date:** 2026-11-26
**Iteration:** 117 (item 4)

## Context

Iteration 116 gave a fenced code block one horizontal offset when wrapping is off, and every row
paints its content at `-clamp_table_scroll(offset, row_overflow)`. The offset is shared, but the clamp
is not: each row clamps against **its own** natural width. A short line therefore stays at zero while
the long line above it pans, and the block shears at the row boundary. The wheel was installed only on
rows whose own overflow was positive, so a gesture over a short line did nothing. Selecting lines of
different lengths made the same defect obvious: the short selected row refused to move at all.

The report describes exactly that: "lines scroll separately, not as a batch", and "with mixed-length
lines there is no horizontal scrolling at all".

## Decision

**Measure the block, not the row.** `WorkspaceWindow::code_block_overflow` is a shared
`Rc<RefCell<HashMap<(DocumentId, opening fence), CodeBlockOverflow>>>`. Each rendered row measures its
own shaped width and folds it into the block's extent with
`max(known, row_overflow)`; every row then clamps the shared offset against that one number. A short
row uses the block's extent and moves with the long one instead of collapsing back to zero.

The entry carries the document revision and the editor surface's typography generation. A mismatch
resets the entry to the row being measured now: an edit can change the longest line, and a font, zoom
or reading-mode change can change every glyph's advance. Within one identity the extent only grows, so
a row that has already pan further sets the ceiling for the rows painted after it in the same frame.

**The wheel is installed over every row of a wrap-off block.** The handler no longer captures the
row's overflow; it asks `code_block_pan_overflow(key)` at event time, which reads the shared entry for
the current revision. A gesture over a short line therefore pans the block as far as the widest line
allows, and a row that currently has nothing to overflow still claims the gesture once the block does.

## Alternatives

- **Shape every row of the block on first sight to get the exact maximum.** Rejected: a thousand-line
  fence would shape a thousand lines in one frame to answer a horizontal gesture. The visible rows are
  enough, and the extent only grows within a revision.
- **Keep per-row clamping and require the pointer over the longest line.** Rejected: that is the
  reported behaviour.
- **Give each row a `ScrollHandle`.** Rejected for the same reason iteration 116 rejected it: a handle
  is per element, so every row would keep its own offset and the block would shear again.

## Consequences

- Every line of a wrap-off fenced block slides by the same amount, and the wheel works from any line.
- The pan range is the widest row that has been painted for the current revision and typography. A
  block whose widest line has never been on screen offers the range of the widest line seen so far; the
  gesture over the visible rows is correct, and the range only grows.
- A font or zoom change resets the measurement through the typography generation; an edit resets it
  through the revision.
- Regression test: `a_code_blocks_pan_extent_only_grows_within_a_measurement`.
