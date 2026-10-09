# ADR-0070 — Iteration 61 fourth correction: the band is the authority, and the minimap fits or drifts

**Status:** accepted

**Supersedes:** one rule in ADR-0069 and one in ADR-0065.

ADR-0069 decided that the panel is fitted unconditionally:

> "The whole note is scaled into the panel, so: a panel fraction names a document row **directly** — no
> window, nothing to read back, no loop"

The *rule* stands and the drag stays as ADR-0069 restored it. What changes is that the fit now has a
**readable floor**: a note that does not fit at that floor is drawn taller than the panel, so the window
drifts again — the way Sublime Text's minimap behaves on a long file. ADR-0069's own §"What is kept from
ADR-0068" (the row-count padding, the bounded top) and its restored drag are untouched.

ADR-0065 decided the band's extent was a composition:

> "`ui::minimap::viewport_marker_visual_span(source_unit_span, visible_visual_rows)` returns … the smaller
> of the two is the honest extent, and on an unwrapped note the two are equal and nothing moves."

The composition is **gone**: the extent is the viewport's own row count, used directly. Both helpers
(`stable_viewport_visual_span`, `viewport_marker_visual_span`) are deleted with their tests.

## Context

The third correction fitted the panel and the field said it was much better, with two remaining faults and one
hypothesis:

1. the visible-region band was **always narrow**;
2. the band did not **reach the bottom**;
3. the drift was missed, and the field asked for it back — with the band as the authority and the drifting
   minimap as the slave, oriented on Sublime Text's UX.

All three have one root: **fitting a long note to the panel makes the band a hairline, and the composition
that was meant to correct the band's height undershoots exactly at the end of the note.**

* On a 10 000-row note fitted to an 800 px panel, one row is 0.08 px, so a 27-row viewport is **2 px** — not
  visible and not grabbable.
* `min(source_span, visible_visual_rows)` undershoots at the end of a note because the visible *source lines*
  run past the document's end and the wrap map clamps: the span shrinks by the bottom padding precisely when
  the reader is at the bottom, which is the "does not reach the bottom" report.

Sublime Text is the reference, and its minimap does both things: it shows the whole buffer when it fits, and
**drifts** when it does not, so the visible-region band keeps a readable height.

## Decision

### 1. One scale rule: fit if it fits, otherwise stop at the readable floor

```
pitch        = max(panel_height_device / virtual_rows, MINIMAP_VISUAL_ROW_PITCH_PX)
panel_rows   = ceil(panel_height_device / pitch)
virtual_rows = visual_row_count + bottom_padding_rows
```

* A note that fits is scaled into the panel, exactly as ADR-0069 decided, and the drag keeps its stable
  mapping.
* A longer note stops at the floor. The atlas is then **taller than the panel**, so `follow_window_start`
  has something to drift over and the band keeps its computed size.

Extracted as `ui::minimap::minimap_row_pitch(panel_height_device, virtual_rows)` so the rule is testable
without a paint closure.

### 2. The band is the authority; the minimap is the slave

The band's extent is the **viewport's own row count** — `viewport_height / editor_page_metric_row_height()`,
the same settings-derived pitch `editor_scrollbar_units` uses — used directly. That is what the field asked
for when it said to work out how many lines fit and use that volume, and it is the honest reading of the
viewport. It is then drawn at whatever scale the atlas is drawn at, so on a long note it is a real height
rather than a hairline.

The window is placed **from the band**, not the band from the window:

* the note fits → `marker_fraction` is `Some(anchor)` and `follow_window_start`'s early return makes it inert;
* the note drifts → `marker_fraction` is `None`, which selects the **margin follow**: the window is placed
  from `viewport_start`/`viewport_end` with its own hysteresis, so it moves only when the band approaches an
  edge. The band's size and position are never derived from the window.

That is the inversion the field asked for: previously the band was fitted to the minimap; now the minimap
follows the band.

### 3. The band has a floor of its own

`MINIMAP_MIN_MARKER_HEIGHT_PX = 18.0` logical px, applied where the band is painted: grown about its own
centre and clamped into the panel. A slider needs a floor — Sublime's visible-region band has one — and this
is the one place the band is deliberately not the exact fraction. Its position is still exact.

## Consequences

* The band is readable and grabbable on any note length, and it reaches the panel's bottom at the bottom of a
  note (the window can run `bottom_padding_rows` past the last line, and the atlas stops that far short).
* A short note behaves exactly as ADR-0069 left it: fitted, no drift, and the drag names a place directly.
* A long note drifts, and the band keeps its computed size — Sublime's behaviour.
* The drag on a drifting note reads the window, which is stable while the band is away from the edges and
  shifts when the margin follow moves the window. That is the one place a drag can shift the mapping, and it
  is the same shift Sublime's minimap makes.
* `stable_viewport_visual_span` and `viewport_marker_visual_span` are deleted; their rule ("the extent is the
  viewport's own row count") is preserved and now applied directly.

## Verification

* `scripts/source-audit.sh`: `Iteration 60 the minimap marker extent is the viewport row count…` (`PY60A`) now
  pins the direct extent and asserts both superseded helpers are gone;
  `Iteration 61 the drifting minimap window carries the editor bottom padding` (`PY61B`) pins the scale rule
  and the band's floor; `Iteration 61 the minimap marker is anchored on the scrollbar thumb centre` (`PY61C`)
  pins that the anchor is offered only while the note fits. The bundling guard also requires this record.
* Unit tests: `ui::minimap::a_note_that_fits_is_scaled_to_the_panel_and_a_long_one_stops_at_the_readable_floor`
  replaces the two tests whose subjects are gone; the `drift_window_*` family still pins the window placement,
  which is unchanged.
* All guards proven able to fail with `guard_probe.py` (`cases.iteration-61.json`). `cargo deny` is not
  installed and was **not run**.
* **The runtime proof is the reader's rebuild.** No automated test here can paint a panel: there is no gpui
  test harness (`TestAppContext` appears nowhere).
