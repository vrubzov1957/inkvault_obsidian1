# ADR-0294: Iteration 126 — inline formulas reflow to their rendered width

- Status: Accepted
- Date: 2026-12-23
- **Refines:** ADR-0220 (an inline formula is painted over its own span), ADR-0293 (formula
  geometry in iteration 125).

## Context

Iteration 125 left inline formulas centred inside their LaTeX source span. Reader screenshots show
the consequence: `$\rightarrow$` leaves eleven characters of space around a ~17 px arrow, long
commands stretch sentences, and a formula whose source wraps across two rows paints one picture on
the wider row while the other row stays empty. The reader asked to finish formulas; the change is
a layout change and is delivered as iteration 126.

The editor's caret, selection, find, pointer, table slices and accessibility all map source bytes
through `VisualBlock`'s visible text with `visible_byte_to_source` and
`source_to_visible_byte`. A placeholder that shortened or lengthened the visible text would need a
second coordinate space in every one of those paths. GPUI 0.3.9 `StyledText` has no public inline
widget API; it wraps text from per-character advances and recognises word characters plus NBSP and
narrow NBSP as unbreakable.

## Decision

- **D1 — formula width lookup at prepare time.** `prepare_editor_row` resolves each inline formula
  through `formula_preview` and computes the drawn width with the existing `inline_formula_fit`
  rule capped by line height and `inline_formula_max_width` (85% of the column, minimum 24 px).
  `WorkspaceWindow.inline_image_generation` is bumped whenever an inline-image result lands and is
  part of `EditorPreparedBlockKey` for formula rows, so a pending formula is prepared again with
  its measured width. `typography_generation` and the rounded column width are also part of the
  key because they affect font-pixel widths and the width cap.
- **D2 — byte-preserving, unbreakable placeholder.** When a formula picture is `Ready` and the
  caret does not touch it, the Math run's text is replaced by a placeholder of exactly the same
  UTF-8 byte length. It is built from GPUI word characters: ASCII fillers (` . i t x o n m W `),
  NBSP, narrow NBSP and the zero-width combining grapheme joiner as padding. It cannot be split by
  GPUI's line wrapper and its width tracks the drawn picture width, so the paragraph wraps around
  the rendered formula. Byte offsets, selection, find, pointer and accessibility remain exact.
- **D3 — reveal and fallback unchanged.** A touched formula, a pending raster and a failed raster
  all keep the LaTeX source text. The old fallback (show the LaTeX when no picture is drawn) is
  preserved.
- **D4 — overlay placement.** `InlineMathPicture` carries `collapsed`. A collapsed picture is
  left-aligned in its span because the span now has the picture's width; legacy non-collapsed
  pictures stay centred. The cover is still painted before the picture over every row segment,
  and the height cap stays one line so formulas never inflate line height.
- **D5 — table cells reflow and columns measure rendered widths.** Table rows are included in
  `block_has_inline_math` and cell Math runs take the same byte-preserving placeholder. Core
  records every cell as plain-text/Math metric parts (`MarkdownTableMetricPart`,
  `MarkdownTableColumn::metric_cells`); `table_column_metrics_px` substitutes the rendered-width
  placeholder when measuring each cell and caches by typography, inline-math generation and editor
  width. Columns therefore follow rendered formulas instead of reserving LaTeX source width.
- **D6 — display formulas stay on their own path.** `block_has_inline_math` excludes
  `block.formula.is_some()`, so a display formula row still draws its whole-row picture and is not
  turned into an inline placeholder; a test pins that display rows keep their presentation while a
  table formula collapses.

## Alternatives considered

- **Custom segment layout for inline formulas.** Would give exact widths and break opportunities,
  but requires replacing GPUI text layout for every paragraph with a formula and reimplementing
  caret, hit-test, selection, find and wrapping. Rejected for this iteration.
- **Plain ASCII spaces as placeholder width.** Rejected: GPUI's wrapper treats ASCII space as a
  wrap point, so a formula could split across rows.
- **Change the visible text length and update all mappings.** Rejected: a second coordinate space
  across pointer, scrolling, accessibility and table slices is much more invasive and error-prone.

## Consequences

- Inline formulas in prose, headings, lists and quotes occupy their rendered width; long LaTeX
  commands no longer create side gaps and formulas do not wrap internally.
- When the caret enters a formula the row temporarily returns to the source width (the LaTeX is
  visible for editing), exactly like the existing reveal rule; leaving restores the rendered width.
- Formula rows re-prepare when an image result lands, typography changes or the column width
  changes; other rows keep their cached preparation.
- Table cells now reflow with rendered-width placeholders and rendered-width column metrics;
  raw-source mode keeps showing source (it emits no inline Math runs).
- Paste caret correction can still show two waves when the block-index landing is inexact for a
  newly wrapped block; the investigation and a candidate future fix are recorded in the iteration
  126 report. Display formula rows keep their whole-row picture path, pinned by a test.
- Source-audit guard `PY126A` pins the placeholder, prepare context, cache invalidation fields,
  left-aligned collapsed placement, tests and iteration-126 docs.
