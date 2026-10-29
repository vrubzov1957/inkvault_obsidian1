# ADR-0220: An inline formula is painted over its own span and never moves the text

- Status: Accepted
- Date: 2026-10-30
- Scope: iteration 103, item 6

## Context

Iteration 98 gave `$…$` its structural half: the dollars are hidden while the caret is away and the
body carries `TextStyleId::Math`, so a formula reads as one run in the code font. Iteration 102
typeset the *block* form (`$$…$$` on a line of its own, ADR-0215). A formula **inside a sentence** —
`где $\rho \approx 1.2$ кг/м³, $C_d$ — коэффициент` — still showed its LaTeX.

The reader's constraint was explicit and is the whole design: it must fit in the line, a
multi-line formula must be scaled down rather than push the row apart, the source must come back
when the caret touches it, and it must not cost frames or produce artifacts.

The hard part is not typesetting — the worker already does that. It is that a row's geometry is
decided *before* the picture exists. `PreparedBlock::text` is what the row is shaped from, the
caret is a visible byte index into it, and a picture that arrived a frame later cannot be put
inside it without re-shaping the row and moving the caret out from under the reader.

## Decision

**The picture is painted over the span, not put in its place.** The projection's own `Math` run is
the subject: `PreparedBlock::inline_math` records each span's LaTeX, its visible byte range and its
source byte range. The row is still shaped from the same text, so nothing about its layout changes —
not one glyph moves, the row's height is what it was, and the caret's byte means what it meant.

**The fit rule is two caps and no enlargement.** `inline_formula_fit` draws the raster at
`FORMULA_DISPLAY_SCALE` (the same 96/144 the block form uses, so the two read at the same size) and
then shrinks it by whichever binds harder: the **line height** (a two-storey `\frac` is scaled down
instead of pushing the paragraph apart) and the **width of its own source text** (a formula can
never overlap the word after it). It is never enlarged and never clipped, and a box with no room
draws nothing.

**The glyphs underneath are made transparent, by splitting their runs.** A `HighlightStyle` range is
a GPUI `TextRun`, and `compute_runs` requires the set to be sorted, disjoint and contiguous — an
overlapping replacement range panics. So `inline_math_highlights` splits each run at the hidden
span's edges and recolours only the inside. The alternative, painting the row's background over the
span, would punch a hole in a selection; a transparent run cannot, because the selection is a quad
painted *behind* the glyphs.

**The caret reveals the source.** While the caret is within `start - delimiter_len ..= end +
delimiter_len` of the span, no picture is drawn and no run is cleared, so the LaTeX is editable in
place — the contract `**bold**` and `==highlight==` already make with their markers. The delimiter
length is read from the source (`$` or `$$`), because it is the only thing that says how far left
of the content a caret still counts as touching the formula.

**Nothing typesets on the paint path.** The request goes through the existing inline-image worker
and cache with `display: false`, keyed by the same inputs, owned by the row — so a finished raster
splices exactly the row that was waiting. One canvas per row paints every formula in it, and its
only per-frame work is `range_row_rects` and one `paint_image` per span.

**A row that carries a formula skips the shaped-line fast path.** That path is one pre-shaped line
painted as a placeholder, with no per-run geometry at all, so the span a picture has to cover cannot
be found on it. Such rows are re-shaped — which is what the caret and every other dynamic
decoration already cost.

## Consequences

- A row with no formula pays one `is_empty()` test. A row with one pays a re-shape it would have
  paid anyway once the caret entered it.
- A formula that soft-wraps across two visual rows stays as source. Splitting it would clip half of
  it, and `range_row_rects` returning more than one rectangle is exactly that case. Silent, because
  the source is already on screen underneath.
- A typeset formula much narrower than its LaTeX leaves a gap where the source used to be, and a
  formula wider than its source is shrunk rather than allowed to overlap. Both are visible and
  neither is broken; closing the gap means re-flowing the line, which is the one thing this design
  refuses.
- A selection over a rendered formula is covered by the picture. The alternative — leaving the glyphs
  visible under it — is the artifact the reader asked not to have.
- `$$…$$` **inside** a sentence is typeset in text style, not display style: the run does not carry
  its marker's length, and a display-style formula in the middle of a line is not a case worth a
  second field on every run.
- Pinned by `editor_block::tests::a_formula_inside_a_sentence_names_its_own_span` (the reader's own
  sentence: two spans, content without dollars, non-overlapping),
  `a_row_that_is_one_formula_is_not_also_an_inline_span` (the two paths cannot both claim a row),
  and `inline_math::tests` (the two caps, the refusals, the reveal rule from both markers inward,
  the delimiter length, and the run-splitting invariant).
