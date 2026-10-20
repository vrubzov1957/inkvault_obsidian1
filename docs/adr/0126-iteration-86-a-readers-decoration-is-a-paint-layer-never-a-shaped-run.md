# ADR-0126: Iteration 86 — a reader's decoration is a paint layer, never a shaped run

- Status: Accepted
- Date: 2026-10-20
- Supersedes: nothing. It is a stronger form of a rule ADR-0055 §17 stated as a *placement* rule —

  > **And that layout is read at *paint* time, never while the row is being built.** … The only
  > decision the overlay may take without the layout is whether there is anything to draw at all; the
  > span, the clamp and the row rectangles belong inside the paint closure.

  ADR-0055 was about *when* an overlay reads the layout. This ADR says overlays must not be **in** the
  layout at all, which is why the same paint-time rule can now be applied to every reader decoration
  instead of only to the find outlines.

## Context

The reader reports:

> Selecting text changes the line width by a couple of pixels, alternating as the selection grows.
> Reproduction: `...или удостоверятся что по таймеру исчезают они. Или как компромисс - но`, PT Sans.
> Also: a spell-check wave at the start of a line shifts the whole line.

A selection is not a layout property. It is a rectangle behind some glyphs. Yet the line moved — by
one or two pixels, alternating with the selection's length. That alternation is the fingerprint of a
**run split**, and measuring it confirmed the mechanism.

`gpui`'s `text_system::layout_line` inserts a zero-width non-joiner (`U+200C`) between two consecutive
runs that share a font, so that CoreText cannot form a ligature across a run boundary. The ZWNJ is
zero *width* but it is a character in the string handed to the shaper, and it changes the advance of
the **space before it**. Measured with CoreText on the reader's own sentence at PT Sans 17 px:

| shape | x of the space before `но` |
| --- | --- |
| the whole string, one run | 494.547 |
| split before `но`, ZWNJ inserted | **495.907** |
| split before `но`, no ZWNJ | 494.547 (byte-identical) |

+1.36 px, and the sign of the error depends on which side of a space the boundary falls — which is why
it alternated as the selection grew: each byte added to the selection either put a run boundary after a
space (shifting right) or before one (shifting back).

The run set was reader-dependent because every decoration was a `HighlightStyle`:

- `EditorBlock::highlights` carried the code-span chip, the Markdown highlight, search matches, the
  active match, the selection, misspellings and corrections as byte ranges;
- `shape_text` splits font runs on any **decoration** change (`decoration_changed`) while
  `layout_line` deliberately ignores background colour — so the painted and the measured paths could
  disagree about where the runs were;
- therefore adding a selection changed the shaped run set, and the shaped run set decides where the
  glyphs are.

A line that moves when you select it is a line whose layout depends on the reader's cursor. That is
the defect; the two pixels are the symptom.

## Decision

**Every decoration the reader causes is a paint layer over a fixed layout. The shaped run set depends
only on the document and the syntax.**

- `PreparedBlock` grows `paint: Vec<(Range<usize>, DecorationKind)>` — documented as *in the order they
  must be painted* — and `highlights` is re-documented as **runs only**: syntax spans, nothing else.
  `push_composed_highlights` is replaced by `push_syntax_highlights`, which pushes syntax spans and
  knows nothing about the reader.
- `DecorationKind` is a closed set — `CodeSpan`, `MarkdownHighlight`, `SearchMatch`,
  `ActiveSearchMatch`, `Selection`, `Misspelling`, `Correction` — with `is_background()` naming which
  of them fill a rectangle and which draw a line. The layers are pushed in layering order, so the
  ranking that used to be two `Hsla` lookups inside one composition helper is now the **order of the
  vector**:

  ```
  CodeSpan → MarkdownHighlight → SearchMatch → ActiveSearchMatch → Selection → Misspelling → Correction
  ```

- `decoration_background(kind)` and `decoration_underline(kind)` hold the palette decisions, so a
  colour question is answered in one place and a layering question in another. Neither can be changed
  by accident while editing the other.
- The app paints them in two passes, `DecorationLayer::Behind` and `DecorationLayer::Front`, through
  `decoration_paint_overlay`. `Behind` is filled rectangles, `Front` is underlines — a wave is a line
  *under* the glyphs, so it must be painted after the band and before the find outlines, and the
  render site says so in a comment.
- **The underline line is reproduced exactly.** A painted wave must land where a link's own
  `HighlightStyle` underline lands, or a waved link would show two lines a pixel apart. The geometry
  gpui uses is `padding_top + ascent + descent * 0.618` with
  `padding_top = (line_height - ascent - descent) / 2`, and `EditorTextLayout::underline_offset()`
  computes precisely that from whichever layout it holds.
- `decoration_paint_overlay` **clamps its ranges to the layout's byte span inside the paint closure**.
  A range computed from the document can outlive the row's visible text by one revision, and the
  layout is the only authority on what it can address.

## Consequences

- **The layout is a function of the text.** `decorations_do_not_change_the_shaped_run_set` asserts
  `decorated.highlights == bare.highlights` for a block with a selection, a wave, a search match and a
  code span — so the claim is checked, not assumed. A selection can no longer move a glyph, and a wave
  at the start of a line can no longer shift the line.
- **One less reason for the shaped and painted paths to disagree.** The chip behind an inline code
  span used to be a run background on the shaped path and was therefore *inside* the run set; it is
  now painted like everything else, so `shape_text` and `layout_line` see the same runs by
  construction rather than by two matching `decoration_changed` rules.
- **A selection now paints over a code chip**, which is the visible improvement that motivated the
  first split: the text element paints its own run backgrounds after any sibling placed behind it, so a
  chip left in the run set was a hole in every selection that crossed it.
- **Cost: one quad per decoration per row.** A row with a selection and three waves paints five
  quads instead of splitting its run set once. Painting is cheaper than shaping, and the shaped result
  is now cacheable across selection changes — which is the larger win.
- **The wave is drawn by the app, not by `HighlightStyle`.** A future change to gpui's underline
  geometry has to be mirrored in `underline_offset`. That is the price of the invariant, and it is one
  function with the formula and the reason written beside it.

## Verification

- `decorations_do_not_change_the_shaped_run_set` — the regression this ADR exists for.
- `a_wave_and_a_selection_are_separate_layers`, `a_search_match_and_a_selection_are_both_painted_in_that_order`,
  `the_active_match_outranks_the_match_colour_and_the_selection_outranks_that` — the layering order,
  asserted as order rather than as membership.
- `a_decoration_that_splits_a_character_is_snapped_to_it` — the boundary snap, which a painted range
  needs for the same reason a run range did: half a Cyrillic letter has no x.
- `the_correction_underline_stops_at_the_word_it_changed`,
  `a_link_keeps_its_underline_and_is_never_waved_as_a_misspelling`,
  `syntax_highlights_form_a_non_overlapping_partition`,
  `markdown_highlight_markers_paint_background_without_destroying_nested_bold`.
- Probed by mutation: rewriting `decorated.highlights, bare.highlights` so both sides name the
  decorated block turns the audit guard *reader decorations never change the shaped run set* red.
- Measured: the table above, taken with CoreText directly on the reader's sentence, is what turned
  "a couple of pixels" into +1.36 px and a named cause.
