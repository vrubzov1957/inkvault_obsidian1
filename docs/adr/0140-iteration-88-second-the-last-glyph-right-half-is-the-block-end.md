# ADR-0140: Iteration 88 second — the last glyph's right half is the block end

- Status: Accepted
- Date: 2026-10-20
- Supplements: ADR-0137

## Context

ADR-0137 made the pointer's relation to a block's glyph band a decision: before the first glyph maps
to `block.source.start`, past the last glyph maps to `block.source.end`, and anywhere between is the
interior hit test's answer. It solved the leading hidden markers — a click left of `**Proxy**` now
reaches source 0 — but the reader still could not reach the **end** after the closing `**`.

The implementation compared the pointer with the band's right edge using a strict `>`:

```rust
} else if row == rows - 1 && x > right {
```

There are two reasons the end stayed unreachable:

1. **The exact edge was excluded.** `x > right` means the boundary pixel is `Within`.
2. **The visible end is the only target.** The closing `**` is a hidden run with zero width, so there
   is no painted glyph or margin *inside the word* that can name the source end. A reader aims at the
   last letter, not at the empty space past it. The empty margin worked only if they overshot the
   word entirely.

For plain text this was invisible: the interior hit test already answers the end at the last glyph's
right half, and `visible_byte_to_source(end)` is `block.source.end`. The defect is specific to a
visible run followed by a hidden one.

## Decision

**The last row's end target begins at the midpoint of its final glyph, and the comparison is
inclusive.**

`pointer_edge_in_band(x, left, after_from, row, rows)` is a pure function:

- `Before` when `row == 0 && x < left`;
- `After` when `row == rows - 1 && x >= after_from`;
- `Within` otherwise.

Both layout branches compute `after_from` from the **last glyph** of the row:

- a shaped layout reads the last glyph's byte index from its runs and its x from `x_for_index`;
- a rich/wrapped layout rebases the last glyph's x by the row start, the same convention
  `range_row_rects` uses for a wrapped match.

The midpoint, rather than the whole glyph, is the line between "aimed at the word" and "aimed past
it": the left half still resolves through the interior hit test to the byte before the hidden run,
and the right half answers the block's end. A continuation row's margin remains `Within`, because it
is a row edge, not a block edge.

## Consequences

- A click on the right half of the last letter of `**Proxy**` reaches the source end after the closing
  stars. The reader no longer has to overshoot into the margin.
- A click on the left half still places the caret before the hidden run, so the two positions are both
  reachable from the visible text.
- Plain text is behaviourally unchanged; the rule is observable only when the visible end and the
  block end differ.
- The decision is testable without a text system
  (`a_click_on_the_last_glyph_s_right_half_reaches_the_block_end`).
- ADR-0137's band classification and `PointerScope` rules are unchanged.
