# ADR-0068 — Iteration 61 second correction: the minimap drag travels, the padding is a row count, and the marker is bounded instead of snapped

**Status:** accepted

**Supersedes:** one rule in ADR-0066 and one in ADR-0067.

ADR-0066 decided how the editor's bottom padding was converted into minimap rows:

> "`minimap_bottom_padding_rows(scale) = round(EDITOR_BOTTOM_PADDING * scale / MINIMAP_VISUAL_ROW_PITCH_PX)`"

That conversion is **wrong by about a factor of twenty-nine** and is replaced below. The rest of ADR-0066 §2
stands — the padding exists, it is gated on the drifting regime, and a document that fits is never padded.

ADR-0067 decided how the minimap's drag reached the bottom:

> "At the end of the travel it now calls `scroll_editor_to_bottom`, the same documented past-the-end request
> the jump-to-bottom control makes."

That special case is gone: the drag reaches the bottom through the same progress path the scrollbar uses,
which needs no special case. The rest of ADR-0067 §4 stands — `editor_scrollbar_target_offset` returns
`item_count` at the end of the track, and the end of the document is past the last block.

## Context

A third round of field reports, again on the minimap and the scrollbar:

1. dragging along the minimap made **both the editor and the marker jump several times a second** — "something
   conflicts in the position calculation";
2. scrolling to the bottom with the minimap showed the position wrongly: no free space like the editor's,
   and it **jumped** at the bottom — sometimes no margin, more often "as if the whole text is visible".

## Decision

### 1. The drag travels; it does not map an absolute panel fraction

The old drag turned the pointer's *absolute* panel fraction into a document position through
`minimap_target_source_line` → `MinimapTextureCache::visual_row_for_pointer`, which reads
`window_start_visual_row` — the window the **painter** last placed. But the painter places that window from
the position the drag itself produces. That is a feedback loop: the position chases its own tail, and both
the editor and the marker jump against each other every frame the pointer moves.

The drag now advances the editor by the pointer's **travel**: `step_rows = Δpanel_fraction × panel_rows`,
one panel row of pointer to one row of note, applied as a delta to the scrollbar progress and executed
through `apply_scrollbar_progress`. Three things fall out of that:

* no loop — a delta does not read the window at all;
* the minimap drag and the scrollbar drag land on the *same* geometry, sub-row offsets included, because
  they share the one function;
* the bottom of the note is reachable for free, so the `scroll_editor_to_bottom` special case is gone.

A note that **fits** the panel keeps the absolute mapping: there is no window to chase, so the reader is
pointing at a place and the mapping is stable. That is also the mapping the click animation uses.

The panel's row capacity comes from the cache (`visible_row_capacity`), the same number the window is
measured in, rather than a second estimate made from the panel's pixel height.

### 2. The padding is a row count, not a pixel count

`minimap_bottom_padding_rows(scale) = round(EDITOR_BOTTOM_PADDING * scale / MINIMAP_VISUAL_ROW_PITCH_PX)`
converted the padding into **minimap panel pixels**. But one panel pixel is one **document row** (the atlas
is 1:1 in rows, and the pitch is 2 device px = 1 logical px at 2×), while one editor row is
`editor_page_metric_row_height()` — about 29 px. So the number was ~29× too large and the free space never
appeared where it was asked for.

The padding is now `minimap_bottom_padding_units() = EDITOR_BOTTOM_PADDING /
editor_page_metric_row_height()`: a count of **editor body rows**, which is the unit every other quantity in
this geometry uses (`visible_units`, `total_units`, the marker's row extent). It is computed on the app side,
where the editor's metrics live, and passed to the painter as `bottom_padding_rows` — one number with one
owner.

### 3. The marker is bounded, never snapped

`minimap_viewport_rows` used to replace the observed top with `total - visible` whenever the document end had
been observed on screen (`frame.at_real_bottom`). Two problems, and they are the reported ones:

* it threw the bottom padding away — `total - visible` is not the deepest scroll the editor has;
* it **flipped** the marker by up to a whole screenful whenever that observation was withheld for a frame,
  and `rows_are_current` is false on most frames of a wheel or a drag — so the flip happened several times a
  second, which is the "jumps when we are at the bottom" report.

The observed top is now **bounded** by the deepest scroll that exists:
`frame.top_units.clamp(0, total - visible + padding)`. A bound cannot flip; it only pulls a saturated top
back to a position that is real. `frame.at_real_bottom` is no longer read here at all (the scrollbar's own
progress still uses it).

The marker's space also gains the padding: `virtual_total = total_visual + padding_units`, so at the bottom
the marker's bottom reaches the padded end and the atlas — which is still only `visual_row_count` rows tall —
stops short of it. That is the free space the editor shows, painted in the panel, and it is why the marker
stops looking like it covers the whole note.

## Consequences

* A drag on the minimap is monotone and loop-free: the pointer moves a row, the note moves a row, and the
  marker follows the position through the lock.
* The minimap drag and the scrollbar drag are one behaviour on one geometry.
* The free space past the last line is visible in the panel at the bottom of a note. It is small on screen —
  the minimap is a 1:29 miniature vertically, so the editor's 140 px is about five panel rows — but it is
  present and it is proportional to what the editor shows. The lever for its size is
  `minimap_bottom_padding_units`, and inflating it would make the minimap show *more* free space than the
  editor does.
* The marker no longer jumps at the bottom, because there is no snap left to withhold.
* `MinimapPointerGesture` loses `marker_height_fraction` / `grab_offset_fraction` (the drag no longer needs
  them) and gains `last_pointer_ratio`.

## Verification

* `scripts/source-audit.sh`: `Iteration 61 a scrollbar track press pages the surface and a drag is never
  smoothed` (`PY61A`) now pins the travel model, the shared progress path, the absence of
  `target_marker_start` and of `scroll_editor_to_bottom` in the drag, and the fitting-note fallback;
  `Iteration 61 the drifting minimap window carries the editor bottom padding` (`PY61B`) pins the row-based
  conversion, the `max_top_units` bound, the absence of `frame.at_real_bottom` from `minimap_viewport_rows`,
  the painter's `bottom_padding_rows`, and the one owner of the panel row capacity. The bundling guard also
  requires this record.
* `ui::minimap` unit tests: the removed panel-pixel conversion's test went with it; the remaining
  `drift_window_*` and `short_minimap_never_scrolls_into_blank_panel_space` tests still pin the window
  placement.
* All guards proven able to fail with `guard_probe.py` (`cases.iteration-61.json`). `cargo deny` is not
  installed and was **not run**.
* **The runtime proof is the reader's rebuild.** No automated test here can drag a marker: there is no gpui
  test harness (`TestAppContext` appears nowhere).
