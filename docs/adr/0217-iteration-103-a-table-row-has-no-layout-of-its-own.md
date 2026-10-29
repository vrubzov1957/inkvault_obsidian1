# ADR-0217: A table row has no layout of its own, so the caret and the controls ask a cell

- Status: Accepted
- Date: 2026-10-30
- Scope: iteration 103, items 1a–1d

## Context

Iteration 102 made a rendered table stay rendered under the caret and edit its source through one
guarded edit (ADR-0216). Three defects came back from the reader, and all three are the same
mistake in different clothes: something treated a table row as if it were one text row.

1. A caret in a cell that had just been added by `+` was placed in the **previous** cell, and the
   new cell could not be edited at all.
2. The caret was invisible in every cell, including cells that did edit correctly.
3. The `+` that adds a column was drawn *inside* the row's border box, so it appeared floating in
   the last cell, and nothing said the row's side and bottom edges were clickable.

The row's visible text is its cells concatenated — the projection hides the pipes and the padding
between them — so `PreparedBlock::text` is one string, `caret_byte` is one visible index, and
`render_editor_block` builds one `StyledText` per **cell**. There is no single layout whose
x-coordinates describe the row.

## Decision

**The caret belongs to the cell that owns the caret's source byte, not to the run that happens to
contain its visible byte.** An empty cell has a zero-length visible range, so no run contains its
byte and the run-based search answers the end of the run *before* the cell — the hidden chrome
ahead of it, which is the previous cell. `PreparedBlock::caret_source` (the caret as a source
offset, already filtered to this block) plus `EditorPointerCellLayout::source` make the cell
answerable, and the cell that contains it paints the caret from its own layout. A cell with no
glyphs has no position for the layout to name, so the caret falls back to the cell's content
origin — which is exactly where a caret in an empty cell belongs.

**A click maps through the cell it landed in.** `cell_visible_byte_to_source` clamps the
row-wide mapping into the cell's own source span, and the pointer path uses it whenever the hit
test resolved to a cell. A byte on a cell boundary is ambiguous — the end of one cell and the start
of the next are the same visible offset — and only the cell that was hit can break the tie.

**The controls live outside the border box.** The table is laid out `TABLE_ADD_COLUMN_GUTTER`
narrower than the readable column and the gutter is drawn in that space, revealed on the **row's**
hover so a ten-row table does not light ten pluses. The last row gains an in-flow
`TABLE_ADD_ROW_BAND` strip below its bottom edge. Nothing overlaps a cell, nothing is absolutely
positioned over text, and both controls are chips rather than bare glyphs, because the band is the
clickable surface and a `+` floating in the middle of it says nothing about that.

## Consequences

- An added row or column is editable the moment it exists, which is the whole point of adding it.
- The caret is visible in every cell, including the empty ones, and it is the cell's own caret.
- Every table is `TABLE_ADD_COLUMN_GUTTER` narrower than the prose around it. That is one constant
  away from being undone, and it is the price of a control that cannot overlap content.
- The band and the gutter are in flow, not overlays: the virtualised list's height arithmetic is
  captured at prepaint, so a row that paints outside its own box desynchronises the scrollbar.
- Pinned by `a_click_inside_a_table_cell_names_a_byte_inside_that_cell` (core: every visible byte
  of every cell maps inside that cell, and the plain mapping provably does not),
  `a_caret_in_a_table_cell_lands_in_that_cell` (both empty-cell shapes plus a non-empty one),
  `a_click_in_an_empty_table_cell_puts_the_caret_inside_it` (the app's clamp), and
  `a_table_spends_its_gutter_outside_the_border_box` (the border-box width).
