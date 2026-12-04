# ADR-0275: the inline-formula cover bleeds past the measured run

**Status:** accepted
**Date:** 2026-12-04
**Iteration:** 118 (item 3)

## Context

An inline formula is painted over its source, and the source is hidden by a quad built from
`range_row_rects`. Those rectangles come from glyph **advances**. The ink of the first and last glyph,
and the spell-check wave under the word, can sit a pixel or two outside the advance span. The reader
saw a corner of the source `\` at the top-left and a corner of the red underline at the bottom around
a typeset `$\rightarrow$`.

## Decision

**Expand the cover horizontally by a line-scaled, bounded bleed.** `inline_formula_mask_bleed` is
`line_height * 0.125` clamped to 1–3 px; the quad's x and width grow by that amount on both sides.
The vertical band is unchanged: the row already spans one full line box, and growing it would paint
the mask over the neighbouring row's descenders.

The bleed scales with the line and therefore with the editor zoom, so a larger formula does not get a
fixed device-pixel fringe.

## Consequences

- The source glyph and the spell wave no longer poke out at the sides of a typeset formula.
- At most 3 px of the cover can overlap an adjacent glyph's side bearing; ordinary body type keeps more
  bearing than that, and the alternative is the reported visible fringe.
- Pinned by `the_formula_cover_bleeds_past_the_measured_run_without_growing_vertically`.
