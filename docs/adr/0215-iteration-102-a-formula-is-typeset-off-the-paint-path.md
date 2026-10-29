# ADR-0215: A formula is typeset off the paint path and cached by its inputs

- Status: Accepted
- Date: 2026-10-29
- Scope: iteration 102, item 9

## Context

Iteration 98 gave `$…$` its structural half: the dollars are hidden while the caret is away and the
body carries `TextStyleId::Math`. It deliberately did not typeset, because a math engine in the
paint path would parse LaTeX once per visible frame, and every keystroke in a formula would re-shape
it.

`latex-rust 3.0.1` is now available (MSRV 1.99, which this iteration's toolchain bump provides). It
is pure Rust, emits PNG bytes through `tiny-skia` (already in the image stack), and loads its STIX
face from bytes compiled into the crate. It returns `Err` for a construct it cannot render — there
is no silent substitute.

The editor already has exactly the machinery a raster needs: `InlineImageSource` resolves a
content-keyed request, one worker typesets/decodes off the UI thread, `InlineImageCache` holds the
texture, and the result drain splices the rows that were waiting.

## Decision

**The projection names the formula; it never typesets it.** A line that is *only* `$x$` / `$$x$$`
carries `VisualBlock::formula: Option<VisualFormula>`. The field exists only while the source is
collapsed: a caret on the line, or the global `show_markdown_source` mode, turns it back into
ordinary revealed Markdown so the LaTeX can be edited with its delimiters.

**The worker typesets it.** `InlineImageSource::Formula { latex, font_px, display, color }` is a
source like any other: the worker parses, lays out and rasterizes to PNG, then the existing decoder
turns those bytes into the cache's `Ready` frame. The UI thread performs no LaTeX parsing; a
formula that is still pending draws its plain text row, so nothing disappears while it renders.

**The cache key names every input that changes a pixel:** the LaTeX, display vs text style, the
raster font size and the theme's body colour. The key is built on the UI thread from a short
identity string; the multi-kilobyte PNG never travels through it. The font is loaded once per
process, not per formula.

**Presentation is derived, not stored.** The row is centred at a fixed 96/144 of its raster size
(144 dpi for a 96-dpi pixel), never enlarged, and shrunk to the readable column. `</>` on its scrim
pins the source strip exactly as it does on an image. A failed parse says
`FORMULA · this formula cannot be rendered` and keeps the LaTeX visible; it never draws a guess.

## Consequences

- Scrolling past a cached formula is a texture draw; editing another line does not re-typeset it.
- A theme change or an editor-size change produces a new key and one new raster, which is the
  correct cost: the old picture would have the wrong colour or the wrong size.
- Reading mode uses the same field when a paragraph's whole source is one formula. A paragraph that
  merely *contains* a formula stays prose (its body starts or ends with whitespace, which
  `lone_formula` rejects).
- The toolchain is pinned at 1.99 and `latex-rust` at `=3.0.1`; both are load-bearing for this
  feature and are named in the workspace manifest.
- Pinned by `lone_formula`/golden tests (the one- and two-dollar forms, prices and two formulas
  staying prose, a caret revealing the source), the worker's PNG smoke test (including a rejected
  construct), and the cache-key test (LaTeX, size, style and colour all change it).
