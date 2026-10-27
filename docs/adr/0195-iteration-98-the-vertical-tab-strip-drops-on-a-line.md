# ADR-0195: Iteration 98 — a tab drop is one gap, stored once and committed once

- Status: Accepted
- Date: 2026-10-27

## Context

Item 4 asks that vertical tabs be reorderable the way horizontal ones are, with the reader's stated
behaviour: while dragging, the tabs do not move and a **horizontal line** marks the gap the tab will
land in; the move happens on release.

Three reports, in order, and each one exposed a layer below the last:

1. The vertical list drew the same 1 px **vertical** bar on each row's leading edge that the strip
   draws on each tab's leading edge. In a column of tabs that reads like a text caret inside the row.
2. **A tab could not be dragged to the last position**, and a downward/rightward drag reordered with
   no line to promise it.
3. **A tab moved only on the second attempt**, and while dragging right **two lines appeared one or
   two pixels apart**.

The third report is the one that named the architecture. The drop was modelled as a **(tab, side)
pair** — `after A` or `before B`. N tabs have N+1 gaps, and a pair can name 2N of them, so every
interior gap had **two names for one position**: `after A` and `before B` mean the same index but are
drawn one or two pixels apart, on different rows. As the pointer crossed a boundary the drag
alternated between the two names — the double line. And because the commit re-derived its answer at
release from a row record that is rebuilt every frame, the line and the move could disagree: the line
came from the stored answer, the move from a second question asked of state that had moved on — the
"линия рисуется куда должно вставиться, а перемещения нет" report.

## Decision

**The gesture's answer is one number — the gap, an index in `0..=N` — computed once, when the pointer
moves, and committed once, at release.**

- `tab_gap_for_point` answers the pointer with an insertion index. The nearest row wins and the
  pointer's own half of it decides which side of that row's *index* the gap falls on, so the gap past
  the last tab is `N` and the gap before the first is `0`.
- The gap and the row that paints it (`tab_gap_marker`) are **stored on the drag state** the moment
  they are computed. The renderer reads the marker; the release reads the gap. Neither re-derives
  anything, so the line and the move cannot disagree even if the row record has been rebuilt in
  between.
- The marker's rule is **one row, one side, per gap**: the leading edge of the row whose own index is
  the gap; the gap after the last visible row is the trailing edge of the last visible row. No second
  rule may paint an interior gap — that is the double line, made illegal rather than corrected.
- `TabRowBounds` carries the tab's **index in the vault's list**, not its position in the painted
  slice: the vertical list is filtered, so its rows are a subset.
- The release commits from **anywhere** — the row, the surface, or the window, and the first of them
  wins (gpui runs `on_mouse_up` deepest-first and only for a hovered hitbox, so a release outside both
  surfaces used to reach only the window, which *cancelled* and left the line's promise unfulfilled).
  A gap that is the tab's own place still swallows the release, so a drag cannot also activate the tab
  under the pointer.
- **There is one order, and it is the vault's list.** Both surfaces build their rows from
  `self.vault.tabs`, and both gestures end in the same `finish_tab_drag`. Nothing has to be
  invalidated, because nothing else holds a copy. The move is `move_tab_in`, one free function.

## Consequences

- Every gap of N+1 is reachable, in both orientations, including the two ends.
- An interior gap is painted at exactly one position, so the double line cannot recur without
  reintroducing a second naming rule — which the audit refuses (`every_gap_is_painted_once…` in
  `ui/tab_bar.rs`, plus its probe case).
- A release commits what the line showed, wherever it lands. That is a deliberate exchange: a drop out
  of the strip is no longer a cancel, because a cancel is what made the first attempt look broken.
- The gap is one frame stale, like every pointer decision in the editor: the line and the move read
  the same stale value, which is why they still agree.
- A second order would be a silent divergence, so the audit refuses one: both renderers must iterate
  the vault's list, `self.vault.move_tab(` may appear exactly once in the window, and
  `set_tab_drag_hover` / a release-time row lookup must not come back.
- Guards that pinned the earlier shapes (iteration 87's list of operations the vertical list calls)
  were re-pinned on the new names.
