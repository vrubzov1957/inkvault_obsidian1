# ADR-0272: the cleanup diff's thumb starts at the file's height, not the painted rows'

**Status:** accepted
**Date:** 2026-12-04
**Iteration:** 118 (item 1)

## Context

The transform preview is a `ListState` of complete-file diff rows. GPUI's default measuring mode
measures only the visible rows plus the overdraw band, and `max_offset_for_scrollbar` is derived from
that partial summary. On a full note the first frame therefore described roughly one screen of content:
the thumb started almost full height, then shrank and jumped downwards as every scrolled-in row added
its height. The reader read that as a scrollbar that does not show the real position.

## Decision

**Seed every unmeasured row with the row's own baseline height.** The row already has `min_h(17/16
rem)`, i.e. 17 px at the baseline interface size. `reset_with_uniform_height(count, 17 * ui_zoom)`
gives the list that height for rows it has not painted; measured rows replace the hint with their real
height as they appear. The scrollbar's first frame therefore describes the whole document, and the
remaining convergence is a wrapped row being taller than one line — visible only where wrapping
actually exists, and far smaller than the reported jump.

`measure_all()` was rejected: a complete-file diff may hold tens of thousands of rows, and measuring
every row on the first paint would block the UI for no gain over a height hint.

## Consequences

- The thumb is correct in scale from the first frame and does not race the scroll.
- A wrapped line still contributes its real height once painted; the extent only converges upward.
- The hint is a constant in the window module and scales with `ui_zoom`, the same unit as the row's
  `min_h`.
