# ADR-0267: the cleanup diff's scrollbar measures the list it belongs to

**Status:** accepted
**Date:** 2026-11-26
**Iteration:** 117 (item 3)

## Context

The plugin transform preview shows the complete-file before/after diff as a `list()` of rows inside a
container that clips with `overflow_hidden`. The list scrolls with the wheel, but no scrollbar is
drawn, so the reader has no handle, no position and no indication that content continues below the
panel. The transform dialog is the only large scrolling surface in the app without one.

Every other scrolling list in the app draws `render_scrollbar` from a `ScrollbarKind`, but those kinds
are fixed-pitch lists: the arithmetic is `row_height × count`. Diff rows are text lines produced by
`StyledText`, and a long line can wrap inside the panel, so a fixed pitch would be wrong as soon as
one row is two lines tall.

## Decision

**Add `ScrollbarKind::TransformDiff` and ask the list for its measured extent.** GPUI's `ListState`
already exposes the numbers its own scrollbar uses: `max_offset_for_scrollbar()` and
`scroll_px_offset_for_scrollbar()` for the thumb, and `set_offset_from_scrollbar(point)` for a drag or
a track press. The new kind maps those into the same `(origin_y, viewport_height, visible_fraction,
progress)` tuple every other scrollbar already consumes, and writes back in the same pixels it
reported. `scrollbar_drag_started`/`ended` freeze the height for the duration of a drag, as they do
for the other list kinds.

The thumb is drawn inside the diff container, which gains `relative()` so the shared scrollbar's
absolute track is positioned against the list rather than the dialog.

## Alternatives

- **A fixed row pitch.** Rejected: wrapped diff lines make the true extent variable, and the thumb
  would stop short or run past the end exactly on the files that produced the preview.
- **Put the diff inside a plain `overflow_y_scroll` div and drop the virtual list.** Rejected: the
  preview is a complete file and must stay virtualized; a large note would build every row.
- **Reuse `GitChanges`.** Rejected: that kind is a fixed 30 px row list, so it is the same wrong
  arithmetic under another name.

## Consequences

- The preview has a thumb, a draggable thumb and a clickable track, matching the editor, the tree and
  the Git panel.
- The bar appears only while the measured content overflows, so a short diff is unchanged.
- The extent is the list's own measurement, so the thumb cannot disagree with where the rows actually
  are; the cost is reading one summary per frame, which is the same cost the other scrollbars pay.
