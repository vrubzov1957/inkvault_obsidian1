# ADR-0104 — Iteration 81: the scrollbar and the minimap describe the surface that was painted

**Status:** accepted

**Supersedes:** three clauses, quoted.

1. ADR-0084 §3, the wrap-aware extent:

   > "`wrap_aware_visible_units(total_units, viewport_visual_rows, total_visual_rows)` scales the
   > viewport's row count by the document's own wrap ratio, `total_units / total_visual_rows`. Both
   > numbers come from one per-revision source: the minimap snapshot's `source_line_count` and
   > `visual_row_count`. … The ratio is document-wide, so the extent does not move while the reader
   > scrolls — the constraint the superseded clause existed to protect."

   What stands: the extent is one number per frame and the two mapping directions share it. What is
   superseded is *where the number comes from*: a wrap ratio derived from the minimap's row model is a
   statement about a different width, delivered by a worker, and it may not size the thumb.

2. ADR-0076, closing its Decision:

   > "The extent stays on the settings estimate, exactly as ADR-0039 and ADR-0065 require."

   The extent is now the measured capture, and the settings estimate is only the answer for a frame
   that has painted nothing.

3. ADR-0039's extent rule and ADR-0065's "the extent must keep the settings-only metric", as narrowed
   by the two clauses above: a per-frame *measurement* is now the authority, and the constraint they
   existed to protect — that the thumb cannot resize because a row was re-shaped — is met by measuring
   a **source line**, whose painted height does not change when it is re-shaped.

---

## Context

Four reports, one shape. The reader said:

> "при переключении сайдбара/миникарты/счётчика строк текст переформатируется, а миникарта,
> скроллбар и счётчик отстают примерно на полсекунды"
> "скроллбар доезжает до низа, хотя до конца ещё почти страница; и под равномерным скроллом дёргается"
> "редактирую длинную перенесённую строку — вид прыгает на полсекунды на каждое нажатие"

Three quantities were answering "how tall is this document, and where am I in it":

* **The width.** `minimap_effective_max_columns()` returned `settings.minimap_max_columns` — a
  presentation knob for the overview strip, 83 after the readable cap — and the minimap worker wrapped
  the document at *that* column count to produce `visual_row_count`. So the row model described a wrap
  the glyphs did not have, and a toggle changed the text at once while the model changed when the
  worker came back, `MINIMAP_UPDATE_DELAY` (400 ms) later. That is the half second.
* **The extent.** `editor_scrollbar_units` scaled the viewport's row count by that model's ratio. A
  wrong ratio makes `(total − visible)` wrong, and `(total − visible)` is what a progress is divided
  by: the thumb reached the end of the track while a page of text remained, and moved unevenly because
  the error was not constant along the document.
* **The position, and the reveal.** `editor_scrollbar_observed_units` multiplied a captured row's
  hidden fraction by its **block's** source-line span. A paragraph of ten lines therefore reported the
  viewport as starting up to ten lines below where it did — a lurch per paragraph under uniform
  scrolling. `reveal_active_caret`'s coarse pass made the same mistake from the other end: it looked up
  the *first* captured row of the caret's block, so inside a long paragraph `row_top < viewport_top`
  held on every keystroke, the view was pulled to the paragraph's first line, and the shaped pass pulled
  it back a frame later. That round trip is the reported jump, and running it twice is the visible
  two-step of a multi-line paste.

## Decision

**D1 — one width authority, published by the row builder.** `WorkspaceWindow::editor_wrap_columns` is
an `Rc<Cell<usize>>` that the editor's own render sets, from the `readable_width` and `ch_advance` it is
about to shape every row with (`editor_wrap_columns(readable_width, ch_advance)`). It is the only number
anything may model wrapping at. `minimap_effective_max_columns()` reads it, so the worker's row model is
computed at the width the text has, and a snapshot whose `max_columns` no longer matches is rejected in
the frame the width changed rather than used for 400 ms. `settings.minimap_max_columns` survives as the
answer for the frames before the editor has laid itself out once — it has no UI, and it is no longer a
claim about the reader's window.

**D2 — the extent is measured, and it is measured per line.** A capture row is one **source line** of
its block (`EditorPointerRowLayout::line_index`), and its painted height already contains every wrapped
row that line occupies. So:

* `observed_line_contribution(row_top, row_height, viewport_top, viewport_bottom, line_source)` returns
  `(visible fraction, line_source + hidden_above)`. The top is the line, plus the part of *that line*
  hidden above the viewport; no block span appears anywhere in it.
* `editor_scrollbar_observed_units` sums the visible fractions — one per line — instead of multiplying a
  block's span by its first line's overlap.

**D3 — one resolver, three callers.** `editor_scrollbar_frame(viewport_height, item_count)` is the only
place the stable estimate and the measured capture are reconciled. The render (`scrollbar_metrics`), the
drag/click target (`editor_scrollbar_target_offset`) and the minimap band (`minimap_viewport_rows`) all
call it, so `progress -> offset -> progress` divides by the extent the other direction used. Reconciling
per call site is how the forward direction ended up dividing by a number the backward direction never
used.

**D4 — the extent is the capture's, in both position authorities.** `editor_scrollbar_frame_units` takes
`observed_visible_units` and keeps the estimate only when there is no capture at all. ADR-0076's
`EditorPositionAuthority::Stable` still governs the *position* while a hand drags, because a drag moves
the list a screenful per frame and a one-frame-old capture is a screenful out. It does not govern the
extent: a thumb whose length changes mid-drag cannot round-trip.

**D5 — the reveal asks for the caret's own row.** The coarse pass resolves
`(block_index, line_index)` for the caret's source line and uses that row's bounds. When the row is not
in the capture it keeps the existing one-row nudge, and never `scroll_to` the whole item.

**D6 — the settings estimate stops being described as the authority.** `editor_scrollbar_units` is now
explicitly the *fallback* — "the answer for a frame that has painted nothing yet" — and
`wrap_aware_visible_units` is deleted. Its reasoning did not disappear: it moved into the capture, which
measures the same ratio instead of modelling it.

## Consequences

* A sidebar, minimap or line-counter toggle re-wraps the text and re-measures the thumb in the same
  frame, because both read the width the rows were shaped at. The minimap *picture* is still rebuilt
  400 ms later — it is a raster of a whole document, and that delay is the worker's, not a readout's.
* `progress = 1` now means the last line is on screen, and uniform scrolling moves the thumb uniformly
  on a document whose lines are the same height.
* Guards: `scrollbar extent is measured one line at a time and no wrap model sizes it` and
  `the wrap model reads the width the editor shaped at` replace the ADR-0084 guard
  `scrollbar uses stable thumb extent plus fractional current-item position`. Both are mutation-probed
  in the iteration report.
* Tests: `the_scrollbar_extent_and_top_are_measured_one_line_at_a_time`,
  `the_wrap_model_reads_the_width_the_glyphs_have`,
  `editor_scrollbar_frame_units_never_alternate_authorities_during_a_wheel_gesture` (assertion
  restated: the captured extent, not the estimated one).
* Not covered: the minimap band's *drift* still maps through the snapshot's line table, so for 400 ms
  after a width change the atlas can be translated by an old row count. Its size and position come from
  the scrollbar's own progress and the viewport's pitch, which are synchronous.

## References

* `docs/adr/0039-…`, `0065-…`, `0074-…`, `0076-…`, `0084-…` — the chain this narrows.
* `docs/adr/0072-…` — the band and the thumb are one statement about one viewport.
* `crates/app/src/ui/window/editor_scroll.rs`, `crates/app/src/ui/window/mod.rs`.
