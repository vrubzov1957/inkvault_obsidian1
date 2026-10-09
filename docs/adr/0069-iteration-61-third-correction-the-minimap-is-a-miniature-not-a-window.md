# ADR-0069 — Iteration 61 third correction: the minimap is a miniature, not a window

**Status:** accepted

**Supersedes:** one rule in ADR-0068 and one in ADR-0044.

ADR-0068 decided:

> "The drag now advances the editor by the pointer's **travel**: `step_rows = Δpanel_fraction × panel_rows`"

That is **reverted**. It was right that a drag must not read a value the drag itself produces, and wrong about
what to do instead: it kept the window and tried to move through it, so one drag across the panel moved the
note by one window-ful — a few percent of a long document — which is why the bottom became unreachable and
the panel appeared to lag the cursor. The drag names a place again.

ADR-0044 decided the minimap's **drift regime**:

> "`Some(fraction)` — the editor scrollbar is on screen. The window is placed at
> `viewport_start - fraction * visible_rows`, clamped to `total_rows - visible_rows`."

The drift regime is **gone**. The panel is not a window onto the note; it is a miniature of it. Everything
else in ADR-0044 stands, including `follow_window_start` — which stays in the source and is simply inert now,
because a fitted note always satisfies its `total_rows <= visible_rows` early return.

## Context

The second correction shipped and the field reported it as worse, not better:

1. dragging the minimap **still jumped**;
2. the bottom became **unreachable**;
3. the minimap movement **lagged the cursor**.

Three symptoms, one cause — and it was never the drag. The panel was not a miniature at all. It was painted at
a **fixed pitch of one row per logical pixel** (`MINIMAP_VISUAL_ROW_PITCH_PX = 2` device px = 1 logical px at
2×), so a note taller than the panel could not fit: the panel showed a *sliding window* of `height / pitch`
rows — about 800 rows of a 10 000-row note — and the whole drift machinery existed to choose where that window
sat.

A window cannot be dragged:

* **The jump.** A panel fraction can only be turned into a document row by reading `window_start_visual_row`,
  which the painter writes every frame from the position the drag produces. The position chased its own tail.
* **The lag.** The marker is pinned by the drift lock — it always lands at the thumb's fraction of the panel —
  so however the note moved, the marker stayed put and the *content* slid under it. Moving the pointer moved
  the content, not the marker.
* **The unreachable bottom.** One drag across the panel covers one window-ful. On a 10 000-row note that is
  about 8 % of the document, so the bottom was a dozen drags away.

## Decision

### The panel fits the note

```
virtual_rows = visual_row_count + bottom_padding_rows
pitch        = panel_height_device / virtual_rows
```

The whole note is scaled into the panel, so:

* a panel fraction names a document row **directly** — no window, nothing to read back, no loop;
* the marker's height is `visible rows / total rows` of the panel, as a thumb should be;
* `visible_visual_rows == virtual_rows`, so `is_drifting` is false on every document and
  `follow_window_start` returns `0`. The window machinery stays in the source, inert, and still tested.

The note's own bottom padding is part of the fitted height, while the atlas is still only
`visual_row_count` rows tall — so at the bottom of a note the atlas stops that far above the panel's own bottom
edge. That is the free space the editor shows, painted in the panel.

### The drag names a place

`update_minimap_drag` is restored to what it was before ADR-0068: the grab point stays under the pointer, the
marker top is clamped to the track, and the end of the travel is `scroll_editor_to_bottom` — the documented
past-the-end request, because the end of the document is past the last block. It is stable now, because the
mapping no longer depends on anything the drag produces.

`MinimapPointerGesture` is back to `marker_height_fraction` / `grab_offset_fraction`; `last_pointer_ratio` and
`MinimapTextureCache::visible_row_capacity` are gone.

### What is kept from ADR-0068

Two things were right and stay:

* the bottom padding is a **row count** (`EDITOR_BOTTOM_PADDING / editor_page_metric_row_height()`), not a
  pixel count — the panel-pixel version was about twenty-nine times too large;
* the marker's top is **bounded** by the deepest scroll (`clamp(0, total - visible + padding)`), not snapped —
  the snap was gated on `rows_are_current`, which is false on most frames of a wheel or a drag, so it flipped
  several times a second.

## Consequences

* A drag on the minimap moves the marker to where the hand put it, and one drag spans the whole note.
* The bottom is reachable by dragging to the bottom (and by the scrollbar, and by the jump-to-bottom control).
* The panel no longer lags or jumps: the mapping is a pure function of the pointer and the note.
* The minimap is now a genuine miniature vertically (previously 1:1 in rows horizontally shrunk, vertically
  only one window at a time). On a very long note the atlas — bounded to 4096 sampled rows — is squeezed into
  the panel, which is what a miniature looks like.
* `is_drifting()` is false everywhere, so `begin_minimap_gesture`'s track click always takes the exact-jump
  branch; the page-up/page-down branch stays in the source for the predicate that would re-enable it.

## Verification

* `scripts/source-audit.sh`: `Iteration 61 a scrollbar track press pages the surface and a drag is never
  smoothed` (`PY61A`) re-pins the restored drag and asserts `last_pointer_ratio` is gone from the file;
  `Iteration 61 the drifting minimap window carries the editor bottom padding` (`PY61B`) pins the fit
  (`virtual_rows`, `pitch = height / virtual_rows`, `visible_visual_rows = virtual_rows`) and asserts no
  `MINIMAP_VISUAL_ROW_PITCH_PX` survives in the painter. The bundling guard also requires this record.
* The `drift_window_*` and `short_minimap_never_scrolls_into_blank_panel_space` unit tests still pin
  `follow_window_start` itself, which is unchanged.
* All guards proven able to fail with `guard_probe.py` (`cases.iteration-61.json`). `cargo deny` is not
  installed and was **not run**.
* **The runtime proof is the reader's rebuild.** No automated test here can drag a marker or paint a panel:
  there is no gpui test harness (`TestAppContext` appears nowhere).
