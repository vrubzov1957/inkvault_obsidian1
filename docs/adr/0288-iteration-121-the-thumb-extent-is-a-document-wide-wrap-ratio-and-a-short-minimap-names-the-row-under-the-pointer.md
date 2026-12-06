# ADR-0288 — Iteration 121: the thumb is a document-wide visual-row ratio, and a short minimap names the row under the pointer

**Status:** accepted · **Date:** 2026-12-06

**Supersedes:**

1. ADR-0108 **D1**, quoted:

   > "**D1 — the extent is the raw measurement.** No latch, no tolerance, no held value. The thumb's
   > length varies as rows of different heights scroll into view, because the extent is denominated in
   > **source lines** while other editors' content height is a **pixel total** — their viewport's share of
   > it cannot depend on what is on screen. A smooth, small variation is the honest answer; a held value
   > is a step, and a step is the jerk."

   The diagnosis at the end was right and the conclusion was backwards. Other editors' extents do not
   vary because their content height is a **document total**. Iteration 121 supplies that total in the
   unit the editor actually paints — visual rows — and stops reading the screen for either the extent
   or the position.

2. ADR-0104 **D2 and D4**, as they were implemented. The extent is not the capture's, and the position
   is no longer the capture's either: a captured row is one prepaint old, and alternating it with an
   estimate was the flicker. A source **line** is not a visual **row**; counting a wrapped paragraph as
   one unit is what made the thumb crawl through it and leap through the short lines after it.

3. ADR-0107 **D1**, its second sentence. The measured-row conversion is gone with the capture. The
   position is now the list's own logical offset, mapped through the current block's painted height and
   its visual-row span.

4. ADR-0065's consequence that "the scrollbar does not and must not [own an immutable wrap map]" because
   "the snapshot arrives asynchronously". The scrollbar still may not read the minimap's snapshot, but it
   now owns a **synchronous** document-wide visual-row model computed from the projection already in hand.

5. One clause of ADR-0072, narrowly: on a **short** map (`total_rows <= panel_rows`) a press names the
   row under the pointer, not a scrollbar fraction. A clipped map still drifts and a press there still
   names a scrollbar position.

## Context

The reader first reported:

> "скроллбар 'дышит' (невысокий когда в области видимости строка длинная с множеством мягких
> переносов, и высокий когда короткие строки с ручными переносами)"

then, on the first attempt at this iteration:

> "скроллбар дёргается/прыгает во время прокрутки"

That second report is the important one. The first attempt kept **source lines** as the progress
domain and sized the thumb from `viewport_visual_rows * total_source_lines / total_visual_rows`. The
extent stopped breathing, but the position was still interpolated across a block's **source-line**
span. On a document that alternates long soft-wrapped paragraphs with short hard-broken lines, a
wrapped paragraph is a single source line painted many rows tall, so the thumb advanced a fraction of
a row per screen of text inside it and then leapt through the short lines. A live measurement of 120
wheel ticks (40 px each) on the fixture `long-mixed.md` showed progress deltas alternating between
`0.000166` and `0.001162` — an ~8× speed change with no reversals. That is the twitch the reader saw.

Two other reports belong to the same iteration:

> "когда минимапа короткая и жмем на нее то перенос идет не туда куда кликнули на минимапе а туда где
> был бы скролл бар справа (то есть всегда выше чем надо)"

> "когда мы внизу находились то бывало минимап-подсветка и скролл бар моргали при надатии клавиш"

The hint in `tmp/scroll1.md` names the split precisely: a thumb's **extent** must come from a cheap
document-wide estimate of visual height, changing only on an edit, a font change or a width change;
the **position** must be a continuous point in the same unit.

## Decision

**D1 — both quantities are visual rows.** One row is one body-text row at
`editor_scrollbar_row_height()`. The document's total is the sum of every block's visual-row span plus
the editor's top and bottom padding, expressed in rows. The viewport's share is
`scrollbar_visible_rows(total_rows, viewport_rows)` — a browser's `clientHeight / scrollHeight`. The
position is `top_rows / (total_rows - visible_rows)`. Source lines survive only in the source-unit
navigation helpers the find reveal still uses; they are not the scrollbar's unit.

**D2 — the model stores per-block spans, not only a total.**
`EditorVisualRowsModel` holds `block_rows: Vec<f32>`, `prefix_rows: Vec<f32>` (one sentinel past the
last span so the final entry is the total) and `total_rows`. The per-block table is what makes the
mapping continuous: the next block's prefix is exactly the previous prefix plus its span.
`visual_row_position(before, span, offset, height)` maps the list's offset inside the current block
proportionally through that block's own span and its **painted height**;
`visual_row_offset(before, span, target, height)` is its exact inverse;
`visual_row_block_index(prefix_rows, target)` finds the block that owns a target row. A document-wide
total alone cannot do this — it can only interpolate across the whole note, which is the source-line
defect.

**D3 — the model is synchronous, shape-keyed and cheap.** It is built in `sync_editor_visual_rows`
from the projection already in `sync_editor_list`, so it is ready on the first frame and never waits
for the minimap worker. It is rebuilt when the document, block count, source-line count, wrap width,
code-wrap setting, reading mode or markdown-source setting changes, and at most every
`EDITOR_VISUAL_ROWS_REFRESH` (400 ms) while typing inside an unchanged shape. A `0` wrap width (no
frame has published one yet) uses the app's fallback column count instead of leaving the thumb on a
one-row-per-block guess for the first painted frame.

**D4 — every block contributes the rows it paints.** `block_visual_rows` is
`ceil(painted chars / effective_columns)`, at least one row; a code block that does not wrap
contributes one row because its lines pan. The first block adds the top padding and the last block the
bottom padding, in rows, so the document total matches the pixels the list can actually scroll. The
padded height and the padded span are the same fraction in both directions.

**D5 — the position is the list's own offset, never a capture.**
`editor_scrollbar_units` reads `editor_list.logical_scroll_top()`, takes the block's prefix and span
from the model, and maps `offset_in_item` through the block's measured painted **block** height
(`editor_block_height`, the whole-span estimate for a block no frame has reached — D10). The offset is
a magnitude (GPUI stores a negative one on its own autoscroll path). This is one frame fresher than a
prepaint capture, is identical for a wheel and a drag, and cannot alternate authorities.

**D6 — the extent and the end claim are clamped into the same frame.**
`editor_scrollbar_frame_units(total, visible, top)` clamps `visible` into `[1, total]` and `top` into
`[0, total]`, and reports `at_real_bottom` when `top + visible >= total - 1.0`. The one-row tolerance
is deliberate: at the real bottom the settings pitch and the painted bottom-padding rows do not land
on exactly the same fractional row, and a half-row threshold left the thumb a hair short while the
list refused to move further. One row is under a pixel of track. The list's measured maximum offset is
still consulted only as the "does anything scroll at all" reconciliation
(`editor_scrollbar_frame_content_fits`), not as an extent or a position.

**D7 — a track press centres the thumb correctly.** `scrollbar_track_progress` is
`(click - visible / 2) / (1 - visible)`, clamped. The division by the thumb's own travel is missing in
the old `(click - visible / 2)`; on a short document, where the thumb is a large share of the track,
that omission put every press above the pointer. Track presses on every scrollbar and clipped-minimap
presses use this one function.

**D8 — a short minimap names the row under the pointer.** When `total_rows <= panel_rows`, the picture
covers only the top `total_rows / panel_rows` of the panel and there is no drift: the press is converted
from panel fraction to a document fraction, then to a visual row, then through
`MinimapSnapshot::source_units_for_visual_row` to a source position, and back into the editor's visual
rows so the tween and the thumb agree on one document. The viewport is centred in **visual rows**. A
press below the picture is the note's end. A clipped map keeps the scrollbar-position rule.

**D9 — a short minimap drag uses the picture's travel.** The band can travel only over
`min(total_rows, panel_rows) - slider_rows`, not the whole panel below the picture. The drag's screen
travel uses that value; on a clipped map it is the same `1 - slider/panel` as before.

**D10 — a block no frame has painted is estimated by its whole span.** Both directions of the mapping
take the current block's **block** height, not one line's height: `editor_block_height(block_index,
span)` is `measured.unwrap_or(row_height * span)`, and only it is passed to `visual_row_position` and
`visual_row_offset`. The previous fallback was one row, which is right for a per-line metric but wrong
for a height argument that the mapping divides the block's whole span over — on a cold click whose
landing block was still unpainted, it compressed ten source lines into one row of pixels and put the
reader dozens of rows into the target block. The per-line metric survives where it is correct: the
source-unit paths (`centre_editor_list_above`, `editor_offset_for_units`) multiply it by the span
themselves.

**D11 — the thumb is a path painted at a fractional y, not a laid-out box.** GPUI snaps every layout
and every `paint_quad` to a device pixel (`taffy::layout_bounds` and `Window::snap_bounds`), while
`progress` is continuous. A 20 px thumb in a 637 px track therefore moved in 0.5 logical px steps at
2× and read as "5–10 fps" at the slow tail of a trackpad gesture. `scrollbar_capsule_path` builds the
rounded capsule and `Window::paint_path` inserts it, which scales coordinates to device pixels instead
of snapping them. The laid-out box remains only as the hitbox (cursor, drag); the hover colour is
decided in the paint from the pointer's position against the capsule (a drag keeps it, matching
pointer capture), and the box's `on_hover` only requests the frame where that decision can change.
The painted capsule rect is what the debug snapshot reports, so the fraction is observable.

## Consequences

- The thumb's length changes on a document open, an edit that changes the document's shape, a width,
  font, zoom, reading-mode or code-wrap change — and not while scrolling. Measured on
  `long-mixed.md`: `visible_fraction` was `0.013033359` in every one of 120 samples, spread `0.0`.
- The thumb advances at one speed down the whole note. The same 120-tick probe now reports 119
  positive deltas, zero reversals, a median of `0.000698704`, and a maximum of `0.000815155` — the
  residual 7/6 step is the integer row estimate of a block, not the old 8× source-line leap.
- The top of the document is exactly `0.0`, the bottom is exactly `1.0`, and the bottom stays `1.0`
  under further wheel ticks. The extent is constant at both ends.
- The last line's bottom padding is part of the document total, so the bottom of the track is
  reachable without a measured-row snap; typing there no longer blinks the thumb or the band.
- A short minimap click lands where the pointer is; a clipped map keeps the accepted drift rule.
- The estimate ignores measured image/formula heights, which are not in the projection; a
  picture-heavy note may have a slightly longer thumb than a pixel-exact model would, but the length
  is stable. A future per-block height model can refine `block_rows` without changing the resolver.
- A block that no frame has painted is exactly `row_height * span` tall to the mapping, so a cold
  click's intermediate frames are consistent with the extent instead of compressing the target block
  into one row. The final landing progress is unchanged, because it is derived from the block prefix.
- The painted thumb keeps the fraction of `progress`: on the live probe one slow wheel tick moved its
  top by `0.0212` logical px and every sample had a distinct top, where the box could only move in
  0.5 px steps. The cost is one small fill tessellation per painted frame (a capsule of two
  semicircles at the bar's 7 px width), not a per-frame allocation of rows or text.
- The **minimap atlas cannot follow the same fraction**, and that is a renderer limit, not a geometry
  one. It is a retained raster drawn with `Window::paint_image`, which snaps its destination to a
  device pixel, so the picture advances in 1-device-px steps (0.5 logical px at 2×); the viewport band
  is a quad and has the same floor. The drift itself is continuous and monotone (`start - band_top`),
  so only the picture's placement quantises. A sub-pixel atlas would need one of: a second
  alpha-blended copy of the same texture (double the minimap paint, and a permanent half-pixel
  softness whenever the fractional part is non-zero), re-rasterising the atlas per frame (allocations
  and uploads on the scroll path, against the retained-atlas rule), or fractional image placement in
  GPUI. None is worth its cost for a 1-device-px step on a textured picture, so the atlas is left as
  is.

## Verification

- Unit tests: `the_thumb_position_is_a_visual_row_inside_the_current_block`,
  `wrapped_and_short_blocks_advance_the_thumb_at_the_same_speed`,
  `the_visual_row_mapping_round_trips_and_is_continuous_at_block_edges`,
  `the_thumb_extent_is_the_viewport_share_of_the_visual_rows`,
  `the_scrollbar_frame_cannot_change_its_extent_or_reverse_during_a_wheel_gesture`,
  `the_scrollbar_frame_clamps_a_position_from_a_stale_document`,
  `a_track_press_centres_the_thumb_on_the_pointer`,
  `a_short_map_press_names_the_row_under_the_pointer`,
  `a_short_map_band_travels_only_over_its_picture`,
  `an_unpainted_block_is_estimated_as_its_whole_span`,
  `the_editor_scrollbar_thumb_capsule_keeps_its_fractional_position`; the existing fits-the-viewport
  test is restated for the visual-row frame.
- Source guards: the extent guard pins `editor_visual_rows_for(item_count)` and
  `scrollbar_visible_rows(total_units, viewport_rows)`, forbids the minimap snapshot, the captured
  row and the source-line range in that body; the position guard pins `logical_scroll_top()`,
  `visual_row_position` and `editor_block_height`; the continuity guard pins the prefix table
  and the exact inverse, plus that the unpainted estimate scales with `span` and that the editor
  thumb is painted by `scrollbar_capsule_path` + `Window::paint_path`.
- Live measurement: the wheel probe described under Consequences; the raw sample is
  `tmp/iter121-wheel-after-final.json` (120 samples) and the before sample is
  `tmp/iter121-wheel-before.json`. The debug bridge's `wheel` command dispatches a real
  `PlatformInput::ScrollWheel` at the editor list's centre.
- Live pointer measurement (2026-12-06, isolated `HOME`, scratch vault). The bridge's portable
  `click` (mouse move, down, up through `Window::dispatch_event`) jumped a 60 % press on the track to
  `progress = 0.60111` and a 40 % press on the minimap to `0.39889`; both were stable for over a
  second, and a press on the thumb itself changed neither progress nor position. Hovering the thumb
  set and cleared the reported hover flag. The painted thumb top after each jump was fractional
  (`406.0762`, `282.9238`).
- Live smoothness measurement: 120 slow ticks (`dy=-2`) gave 120 distinct painted thumb tops, delta
  `0.02117919921875`–`0.021240234375`, and zero repeated positions. The laid-out box could only move
  in 0.5 logical px steps, about once per two dozen ticks at this pace; its earlier `dy=-8` probe
  showed the same repeated tops and 0.5 px jumps. Raw sample: `tmp/iter121g-live.txt`.

## Alternatives considered

- **A pixel-domain scrollbar read from `max_offset_for_scrollbar`.** Rejected by ADR-0074: GPUI
  measures only the rows it laid out, and an unmeasured `ListItem` contributes zero height, so the
  number describes the overdraw band rather than the document.
- **Keep source lines as the position domain and fix only the extent.** This is the first attempt and
  the reader rejected it: the per-block source span is not proportional to painted rows, so the speed
  changes by the wrap factor.
- **Map within a block through a nominal height (`span * row_height`).** This gives a constant speed
  but introduces a jump at every block boundary equal to the error between the nominal and painted
  height — dozens of pixels at a wrapped paragraph. The measured height keeps the mapping continuous;
  the residual speed variation is the smaller defect.
- **Hold or latch the extent.** A held value re-adopts as a step, and a step in `total - visible` is a
  step in progress. The document-wide model needs no latch.

## References

- MDN, `Element.scrollHeight` and `Element.clientHeight` — the two quantities a browser's own
  scrollbar uses for the content and viewport heights:
  <https://developer.mozilla.org/en-US/docs/Web/API/Element/scrollHeight>,
  <https://developer.mozilla.org/en-US/docs/Web/API/Element/clientHeight>.
- The standard scrollbar emulation used across the web: thumb length is
  `clientHeight / scrollHeight`, and thumb travel is `scrollTop / (scrollHeight - clientHeight)`.
  D1 is exactly that pair with `scrollHeight` expressed in the editor's visual rows.
- GPUI's `ListState` (the editor's virtual list) supplies only `logical_scroll_top` and the measured
  rows it has painted; it has no document-wide pixel height, which is why this iteration computes
  that height from the projection instead of reading it from the list.

