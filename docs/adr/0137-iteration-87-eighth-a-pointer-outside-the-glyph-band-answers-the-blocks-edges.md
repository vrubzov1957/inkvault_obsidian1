# ADR-0137: Iteration 87 eighth — a pointer outside the glyph band answers the block's edges

- Status: Accepted
- Date: 2026-10-20

## Context

The reader: in autopreview, a bolded word (`**Proxy**`) lets the caret be placed only after the
letters — never before the leading stars, never after the trailing ones.

Measured (`editor_pointer.rs`, iteration 87 §0.8): `visible_byte_to_source` is byte-exact in the
interior — for `**Proxy**` projected as `Hidden(0..2) Text(2..7) Hidden(7..9)`, visible bytes 0..5
map to sources 2..7. But `source_offset_for_pointer` asks *where the pointer is* with
`index_for_position`, which **clamps**: a click past the last glyph and a click on the last glyph
resolve to the same visible byte, so the caret could never reach `block.source.end` (source 9, after
the closing `**`); symmetrically, a click in the left margin could never reach source 0.

## Decision

**A pointer before the first glyph maps to the block's start, past the last glyph to the block's
end, and anywhere between to the byte under it.**

- **"Outside the glyphs" is a per-visual-row question** (`EditorTextLayout::block_edge_for_pointer`):
  *Before* is left of every glyph on the block's **first** row, *After* is right of every glyph on
  the **last** row. A margin click beside a *continuation* row of a wrapped paragraph is a row-edge
  click, not a block-edge one — the interior hit test's own clamping (that row's start or end) is
  what a text editor gives there, and it is kept.
- **A wrapped row's band ends where its last glyph ends** — the difference of its two boundary x
  values, the same geometry `range_row_rects` paints outlines with. A container-width guess would
  put the block's end a paragraph width away from the text.
- **The decision is pure and tested without a text system** (`pointer_source_offset`): `Before` →
  `block.source.start`, `After` → `block.source.end`, `Within` → `visible_byte_to_source`. The
  geometry stays gpui-facing; the byte arithmetic does not.
- **A rendered table cell is a segment, not the row** (`PointerScope::Segment`): the edge rule is
  skipped for cells, because a pointer outside a cell's glyphs is still *between* the block's glyphs
  — its neighbours are painted beside it — and a divider click must stay inside the column the
  reader aimed at.
- **The task-marker rule keeps its precedence.** A click left of a task body still reaches the
  checkbox; that rule was requested for exactly that region and predates this one.
