# ADR-0226: A table's keys belong to the cell, and the scroll offset is a position on both axes

- Status: Accepted
- Date: 2026-10-30
- Scope: iteration 105, item 2 and the reader's horizontal-scroll follow-up
- Supersedes: the direction rule of **ADR-0127** (iteration 86) — "**A wheel with a horizontal delta
  moves it**; a vertical wheel is left alone." — which the audit guard pinned as
  `clamp_table_scroll(offset + delta_x, overflow)`. The dominance rule, the tie rule, the clamp and
  the edge rule in that ADR all stand; only the sign changes, and only because the reader asked for
  the direction every other editor uses.
- Amends: iteration 102's table reveal rule (ADR-0214 "a table row is never revealed by the caret") —
  the *reveal* rule stands; what changes is which key does what once the caret is in a cell

## Context

The reader's report, in their words: pressing `Enter` inside a table cell shifted the columns and
moved the caret to the next row — "полная двойная запутанность". `Enter` was being handled as an
ordinary Markdown newline, which in a pipe table *is* a structural edit: it ends the row, so every
cell after the caret moves down a line and the table's shape changes under the pointer. The key meant
"new line" and the reader meant "next cell".

The gestures the reader asked for are Obsidian's, and they are one family:

| Key | Result |
|---|---|
| `Enter` | the cell directly **below**, whole cell selected; a row is added when there is none |
| `Tab` | the next cell **right**, wrapping to the first cell of the next row; a row is added at the end |
| `Shift+Tab` | the previous cell, wrapping to the last cell of the previous row; a row is added above the first |
| `Shift+Enter` | a line break **inside** the cell |
| `Up` / `Down` | the cell above / below in the same column, keeping the place inside the cell |

Separately, the reader reported that horizontal scrolling worked but in the wrong direction: moving
right moved the table right, where Obsidian and every other editor move the table left.

## Decision

**The gesture is resolved against the rendered table, in a pure module, and the window only applies
the result.**

1. `ui/window/table_keys.rs` is the model. `table_geometry_at` locates the caret's block in the
   **projection on screen**, walks outwards over the blocks that share the table's `group` id, and
   resolves the column by the last cell that starts at or before the caret — an insertion at the end
   of a cell leaves the caret one byte past its last character, not inside the next cell. A second
   pipe splitter here could disagree with the one that drew the table, so there is not one.
2. `table_key_plan` answers one `TablePlan` per key: a cell to select, a row to add (with the header's
   column count and the future cell's byte range computed from the row's own text), a string to
   insert, or `Pass` when the gesture is not the table's.
3. `ui/window/table_edit.rs` applies it: selection, caret, `mark_edited()`, and the undo record. The
   dispatch sits at the top of `on_key_down` and checks the key **before** the geometry, because that
   function runs for every keystroke in the window and most of them are letters.
4. `Shift+Enter` writes `<br>`. A pipe-table row *is* a line, so a literal newline would end the row
   and the table with it; `<br>` is the only spelling of "line break inside this cell" a Markdown
   table can hold, and it is what Obsidian writes.
5. **The delimiter row is not a destination.** `neighbour_row` skips it in both directions, so `Enter`
   from the header reaches the first body row and `Up` from the first body row reaches the header.
   Without this the caret landed in `---`, and the first character typed there turned the rule into a
   body row.
6. **A padded cell keeps the column.** The projection pads a row with fewer cells than the header with
   an empty cell whose range sits one byte *past* the closing pipe. That offset is not a place the
   reader can type — an insertion there produces `| c |x`, which ends the table — so
   `cell_caret_range` pulls a zero-width cell's caret back inside the pipe. Sliding to the row's last
   *real* cell instead would be the "caret jumps to a neighbouring column" complaint the reader
   reported, so the padding is honoured rather than clamped away.
7. **The horizontal scroll offset is a position, so both axes subtract.** `table_wheel_claim` computes
   `clamp_table_scroll(offset - delta_x, overflow)`. macOS passes `NSEvent.scrollingDeltaX` straight
   through, and GPUI's own `List` advances with `scroll_top - delta.y`, so a table that added its delta
   would be the only surface in the application — and in the framework — that disagreed about which
   way is forward. The dominance rule (the larger axis wins), the tie-break and the edge behaviour are
   unchanged.

## Consequences

- The two bugs found by the pure module's tests (the delimiter row and the padded cell) were found by
  tests, not by the reader, because the geometry is a value that can be built and inspected without a
  window.
- Sixteen unit tests cover caret-in-cell, caret-in-chrome, the delimiter, prose, `Enter`/`Tab`/
  `Shift+Tab` wrap and row-add, `Up`/`Down` column and edge, the short row, and `<br>`.
- A table row is still never revealed by the caret (ADR-0214): the keys act on the rendered row, and
  the source stays one explicit switch away.
- The new row is written by the same shape `add_row_edits` writes (`|  |  |`), so the projection keeps
  one column model and the new row is a row of the same table.

## Alternatives rejected

- **Move the caret to the next row by inserting a newline.** That is what `Enter` did, and it is the
  bug: in a pipe table a newline is a structural edit.
- **Reveal the table into source mode while the caret is in a cell.** Iteration 102 rejected it: every
  cell edit became a source edit and the row moved under the pointer.
- **Keep the horizontal sign and document it as a preference.** The reader asked for the popular
  behaviour, and the rest of the application already follows it; a table with its own sign would be a
  second answer to "which way is forward".
