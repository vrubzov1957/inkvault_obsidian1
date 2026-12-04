# ADR-0283 — iteration 119 correction: the formula cover bleeds only into whitespace

**Status:** accepted · **Date:** 2026-12-04

## Context

Iteration 118 grew the inline-formula source cover by a line-scaled 1–3 px on both horizontal sides
to hide a corner of the source `\` and of the spell-check wave (ADR-0275). That fixed the fringe but
introduced the opposite defect, reported with `($\sum |I + iQ|^2$)`:

```
ей (  Σ|I + iQ|²  ), увидим
```

The bleed reaches past the formula's advance on both sides, and a parenthesis written flush against
`$…$` has its own ink in exactly those pixels. The cover is painted after the text, so it clipped the
brackets.

## Decision

The bleed is asymmetric and conditional, not a constant pad:

- A side takes the bleed only when the character outside the whole `$…$` span is whitespace or the
  line edge.
- When the formula is flush against `(`, `)`, a comma or any other glyph, that side's cover stops on
  the measured advance.
- The vertical band and the picture fit are unchanged.

`inline_formula_bleed_sides(source, span)` makes the decision from the source the projection already
has, next to the code that builds the picture, so the cover and the picture cannot disagree.

## Consequences

- `($…$)` and `text, $…$` keep every neighbour glyph; the 1–3 px fringe can appear at a flush edge,
  which is a much smaller artifact than a cut bracket and is bounded by the glyph's own ink.
- A formula surrounded by spaces keeps the iteration-118 fix: the source `\` corner and the red wave
  are still covered.
- The choice is unit-tested with both the reported string and a spaced formula; the mask-bounds test
  now covers left-only, right-only and no-bleed geometry.
