# ADR-0071 — Iteration 61 fifth correction: the minimap follows the specified model

**Status:** accepted

**Supersedes:** ADR-0069 and ADR-0070 in full — both decided the panel's *scale*, and the specification this
record implements decides it for us:

> "The panel is a **miniature**, the way Sublime Text's is, with one scale rule: * if the whole note fits at a
> readable row pitch, the note is **fitted** to the panel… * if it does not — a long note — the pitch stops at
> `MINIMAP_VISUAL_ROW_PITCH_PX` and the atlas becomes **taller than the panel**, so the window drifts…" (ADR-0069)

The scale is now simply **fixed**. ADR-0069's *restored drag* and ADR-0070's *bounded top* and *row-count
padding* stand.

## The specification

> **1. Source of truth: the editor's scrollbar.** The highlight's position and the map's offset are not
> independent state; they are computed from `scrollTop` on every change.
> **2. The drift.** `mapOffset = 0` if `H_map <= H_view`, else `mapOffset = p × (H_map − H_view)`. The map
> moves on any non-zero scroll, not only at the edges: at `H_map = 1.5 × H_view`, 10 % of scroll is 5 % of
> `H_view`, and at 100 % the map's bottom is the panel's bottom.
> **3. The highlight.** Height `H_slider = H_view × s`, fixed; screen top `scrollTop × s − mapOffset`, which
> equals `p × (H_view − H_slider)`. At `p = 1` it must touch the panel's bottom and cover the last lines.
> **4. Interaction.** Drag: `p = sliderScreenTop / (H_view − H_slider)`. Click:
> `scrollTop = clamp(contentY / s − H_view / 2, 0, H_doc − H_view)` with `contentY = clickY + mapOffset`.
> Wheel over the map scrolls the editor.

## Decision

The minimap is a **fixed-scale miniature that is translated**, not clipped:

```
pitch        = MINIMAP_VISUAL_ROW_PITCH_PX            // s, device px per document row
panel_rows   = ceil(panel_height_device / pitch)
total_rows   = visual_row_count
p            = clamp(viewport_start_row / (total_rows - span), 0, 1)      // span = the viewport's rows
slider_rows  = min(span, total_rows, panel_rows)                         // H_slider / pitch, fixed while scrolling
top_rows     = p * (panel_rows - slider_rows)                            // scrollTop * s - mapOffset
offset_rows  = p * (total_rows - panel_rows)                             // mapOffset / pitch, 0 when it fits
```

Both functions (`minimap_scroll_geometry`, `minimap_map_offset`) are `pub` and are the **only** authority: the
painter uses them, and so do the pointer gestures. There is no window, no retained
`window_start_visual_row`, and no fit rule — those are what made the band's position a function of the state
the drag produced, i.e. the loop, and what made it a hairline.

Consequences of removing the window: `follow_window_start`,
`MinimapTextureCache::window_start_visual_row`, `visual_row_for_pointer`,
`source_line_for_visual_row` (now `#[cfg(test)]`), `minimap_is_drifting`,
`minimap_marker_anchor_fraction`, `minimap_target_source_line` and
`animate_editor_to_minimap_ratio` are all gone, with `MINIMAP_SCROLL_FRAMES`/`_FRAME`.

## What each gesture does now

* **Drag the band**: the band's new screen top keeps the grab point under the hand,
  `top = pointer - grab`, and `p = top / (1 − s)`. The scroll position is the only thing set; the map's offset
  and the band's position are recomputed from it on the next frame. No drift, no lag, no loop.
* **Click the map**: the clicked row is centred — `scrollTop = clamp(contentY / s − H_view / 2, 0, H_doc − H_view)`
  — which is Sublime's gesture. The paging and the click-animation tween are gone.
* **Wheel over the map**: scrolls the editor, unchanged.

`apply_scrollbar_progress` is the one path all three gestures use, so a minimap drag, a minimap click and a
scrollbar drag cannot disagree about what a progress means.

## Consequences

* Criterion 1 and 2 hold: `p = 0` puts the band at the panel's top, `p = 1` puts `top + height` at the panel's
  bottom, so the last line of the document is always covered.
* Criterion 3 is the spec's worked example, and it is now a unit test.
* Criteria 4, 5 and 6 are unit tests too: the drift is monotone, the band's height is fixed during a scroll,
  and the band never leaves the panel.
* `H_slider = H_view × s` is the *honest* viewport height in minimap rows, so the band is a real height on a
  long note — the hairline came from fitting, which is gone.
* On a drifting note the drag still reads `scrollTop` only, so nothing shifts when the map reaches an edge.

## Verification

* `scripts/source-audit.sh`: `Iteration 60 the minimap marker extent…` (`PY60A`) pins the direct extent, the
  one geometry and the absence of the window/fit machinery;
  `Iteration 61 the minimap is a fixed-scale map translated by the scroll progress` (`PY61B`, renamed) pins the
  fixed scale, the translation and the band's fixed height;
  `Iteration 61 the minimap marker is anchored on the scrollbar thumb centre` (`PY61C`, renamed) pins that the
  thumb anchor is gone and that the gestures share the painter's geometry; `Iteration 51`, `Iteration 40` and
  `Iteration 38` are amended for the gestures. The bundling guard also requires this record.
* Unit tests: `the_band_touches_the_panel_top_at_the_start_and_its_bottom_at_the_end`,
  `the_map_drifts_by_the_documented_fraction_of_the_panel`, `the_map_drifts_monotonically_with_the_scroll`,
  `the_band_height_does_not_change_during_a_scroll`, `the_band_never_leaves_the_panel`,
  `a_note_that_fits_the_viewport_never_drifts`, `the_band_fraction_matches_the_painted_band` — the acceptance
  criteria, as tests.
* All guards proven able to fail with `guard_probe.py` (`cases.iteration-61.json`). `cargo deny` is not
  installed and was **not run**.
* **The runtime proof is the reader's rebuild.** No automated test here can drag a band or paint a panel:
  there is no gpui test harness (`TestAppContext` appears nowhere).
