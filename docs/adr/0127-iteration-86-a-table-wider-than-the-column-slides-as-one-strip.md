# ADR-0127: Iteration 86 — a table wider than the column slides as one strip, and the offset is a number the workspace owns

- Status: Accepted
- Date: 2026-10-20
- Supersedes: nothing. It completes the width rule that
  [`distribute_table_column_widths`](../../crates/core/src/display_map/table.rs) already implemented:
  the distribution refuses to go below min-content, and until now there was no answer for what
  happens to the surplus.

## Context

The reader reports, with a screenshot:

> Tables do not scroll horizontally when too wide; everything gets squeezed.

The screenshot shows a five-column table whose middle columns are two or three characters wide, every
cell clipped mid-word.

The column widths were *not* being squeezed. `distribute_table_column_widths` implements CSS 2.1's
automatic table layout in three regimes and **refuses to go below min-content** — so a table that does
not fit was already laid out at its min-content width, and was already *wider* than the readable
column. What it did not do was go anywhere: the row was `w_full()` inside a frame with no clipping
rule, so the surplus was simply painted outside the frame's right edge and cut off by the window. The
reader could not see the rest of the table and could not move it, so the visible symptom was
indistinguishable from squeezing.

The real question is where the offset lives. gpui keeps a scroll offset in the **element's own**
state; a `ScrollHandle` mirrors `max_offset` and `bounds` but each element keeps its own position. A
table is one element per row, and every row must move by the same amount — otherwise the columns
shear apart at whichever row boundary the reader is looking at. So a handle per row is wrong by
construction, and a handle on the frame is not possible: the frame is not the thing that is too wide,
the strip inside it is.

## Decision

**The frame clips, the strip slides, and one offset per table lives on the workspace.**

- The row frame gets `overflow_hidden()`. The row's own left and right borders belong to the frame and
  must stay put while the content moves under them; clipping on the frame is what makes that true.
- Inside the frame, the cells live in a `strip` laid out at `max(natural_width, readable_width)` and
  shifted by `left(-offset)`:
  - `table_row_natural_width(box_widths, edge_width)` — the cells' border boxes plus the row's own two
    edges. When the content fits, `table_cell_box_widths` has already made this exactly
    `readable_width`, so the two agree and nothing scrolls.
  - `table_horizontal_overflow(box_widths, readable_width, edge_width)` — the surplus, floored at zero.
    That is how far the row *may* travel.
- The offset is `HashMap<(DocumentId, usize), f32>` on `WorkspaceWindow`, keyed by the document **and
  the projection's table group** — the semantic identity every row of one table shares. One number
  per table, not per row, which is what keeps the columns aligned.
- **A wheel with a horizontal delta moves it; a vertical wheel is left alone.** `on_scroll_wheel` is
  attached only when `table_overflow > 0.0`, ignores `delta == 0.0` without stopping propagation, and
  otherwise calls `stop_propagation` and writes the new offset. Without the early return a trackpad's
  vertical gesture over a wide table would be swallowed and the note would become unscrollable past
  that table.
- **The stored offset is clamped on read, never trusted.** `clamp_table_scroll(offset, overflow)`
  bounds it to what the current layout can show, and answers `0.0` for a non-finite input — because
  `f32::clamp` panics on a NaN bound and a table drawn at NaN is a table drawn nowhere. The offset
  outlives the layout that produced it (the window can grow, the note can be edited), so the clamp has
  to be part of reading it.
- The map is **snapshotted before the row closure** (`let table_scroll_x = workspace.table_scroll_x.clone();`)
  and passed down as `&HashMap<…>`. The rows are built inside a closure that cannot borrow the
  workspace, and a `RefCell` here would be a second source of truth for a value that already has one.

## Consequences

- **A wide table is readable.** It keeps its min-content widths — no column is squeezed below what its
  longest word needs — and the reader travels sideways to see the rest.
- **The columns never shear.** Every row reads the same key, so all of them draw at the same offset in
  the same frame. A per-row offset would look correct until the reader scrolled, then come apart.
- **A table that stops overflowing draws at zero.** Because the clamp is on read, growing the window
  needs no bookkeeping: the overflow shrinks, the stored offset is clamped to it, and the row is drawn
  where the new layout says it belongs.
- **No scrollbar is drawn for a table.** The offset moves under the wheel but there is no thumb, so
  the affordance is "the table is wider than the column" rather than a visible track. This is the
  smaller change; a table-local scrollbar is a separate surface and would need its own geometry.
- **The map grows with the number of tables the reader has scrolled** and is never pruned. It is a
  `f32` per table per document — bounded by the vault, and the entry for a table that no longer
  overflows is written only by a wheel that no longer reaches it.

## Verification

- `table_horizontal_travel_is_exactly_the_surplus_over_the_readable_column` — the overflow is the
  natural width minus the readable column, and zero when the content fits.
- `a_stored_table_offset_is_clamped_to_the_layout_that_reads_it` — including the non-finite inputs.
- `a_table_offset_is_keyed_by_the_table_not_by_the_row` — two rows of one table answer with one
  offset; a row of a different table does not.
- Probed by mutation: the audit's `Iteration 54 a wrapped match is one outline per visual row` and the
  table-layout guards are unchanged, and the three tests above are new in this iteration. (They are
  unit tests over pure functions rather than an audit guard, because the claim is arithmetic — the
  thing a text guard cannot check.)
