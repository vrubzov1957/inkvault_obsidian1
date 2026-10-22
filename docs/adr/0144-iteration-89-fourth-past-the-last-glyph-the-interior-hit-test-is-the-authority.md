# ADR-0144: Iteration 89 fourth — past the glyphs, the interior hit test is the authority

- Status: Accepted
- Date: 2026-10-21
- Supplements: ADR-0137, ADR-0140

## Context

ADR-0137 classified the pointer against the painted glyph band, and ADR-0140 moved the end target to
the last glyph's midpoint so the closing `**` of `**Proxy**` could be reached. The reader could then
put the caret *left* of the hidden stars, but still not **at the very end of the row**: a click in
the empty space right of the word stayed `Within`.

The cause is in the composition, not in either rule. The band classifier answers `Within` for a
pointer that is inside the row but short of the band's right edge — the layout's own row width, which
on a last row is the *block's* width, not the word's. The interior hit test, asked the same point,
clamps to the layout's length, and that index is not a byte of the visible text at all: it is where
the hidden run begins.

## Decision

**When the interior hit test clamps to the layout's length, the pointer is past the glyphs, and past
the glyphs is `PointerEdge::After` — the block's end.**

`pointer_edge_beyond_glyphs(edge, interior_local, layout_len)` is the whole decision: it widens
`Within` to `After` exactly when the interior answer is at or past the end. It runs for
`PointerScope::WholeRow` only. A rendered table cell is measured as a segment, and a pointer past a
cell's text is still between the row's glyphs — the next cell is painted beside it — so widening it
would move a divider click into the wrong column.

## Consequences

- A click anywhere in the empty space to the right of `**Proxy**`, and one on the right half of the
  last glyph (ADR-0140), both reach `block.source.end`. The left half still resolves before the
  hidden run, so both positions remain reachable from the visible text.
- A table divider keeps its column: the call site's scope narrows the rule, and the test says so.
- Pinned by `a_pointer_past_the_visible_glyphs_reaches_the_block_end`,
  `a_segment_keeps_its_own_edge_rule` and `the_left_half_of_the_last_glyph_stays_before_the_hidden_run`.
