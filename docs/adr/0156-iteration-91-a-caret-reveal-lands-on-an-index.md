# ADR-0156: Iteration 91 — a caret reveal lands on an index, and it travels with the tween

- Status: Accepted
- Date: 2026-10-21
- Supplements: ADR-0104 (a pull-up is resolved by index, never by `scroll_by`), ADR-0143 (a reveal
  leaves room), ADR-0149 (a deferred reveal is a target with a deadline)

## Context

The reader: after about eight new lines typed with Enter, the editor shifts up **without the app's
own animation** and the caret still ends up outside the viewport.

Both halves are one defect. `reveal_active_caret`'s coarse and unpainted paths moved the viewport
with `ListState::scroll_by(px(delta))`, and `editor_page_math.rs` had already documented why that call
is wrong here (ADR-0104): `scroll_by` adds its distance to the current item and seeks the item that
contains the result, i.e. it resolves the distance through the list's measured-height summary. The
editor list is virtual and measures only what it paints, so every block between the document start
and a far target is counted as zero height — the summary is a **lower bound**, and a move resolved
against it lands *short*, above the row it was asked to reveal. That is "the caret is still outside".

The other half is that `scroll_by` is applied immediately. Every other viewport move in this app goes
through `request_editor_scroll_tween` (nine frames, eased); a raw jump next to them reads as a
different application.

## Decision

**A reveal that has to move more than a few pixels lands on a `ListOffset`, and it travels there.**

- `reveal_landing_offset(target_ix, delta, row_height, viewport_height, margin_rows)` converts the
  pixel passes' answer — *whether* and *which way* — into the top index that reveals the row: the row
  arrives at the bottom of the window with `margin_rows` rows below it when moving down, and at the
  top with `margin_rows` above it when moving up. The two pixel functions keep their cut-row,
  inside and outside logic; the landing is theirs to state and this function's to name.
- The move is issued as `request_animated_editor_scroll_to_offset(target, None)` through
  `request_animated_editor_reveal`, which refuses to queue a landing that is already queued — the
  reveal is re-asked every frame until the caret settles, and an unguarded request would cancel and
  restart the same animation on each of those frames.
- The **shaped** pass keeps its `scroll_by`, and that is deliberate: it only runs when the caret's
  own block has a *current* shaped layout, which means the block is painted and therefore measured,
  so a distance that stays inside it resolves correctly — and it is a sub-row correction, where
  animating a few pixels would be a flicker rather than a scroll.

## Consequences

- The landing is exact however little of the document has been measured, because an index names the
  row and `scroll_to` sets the top index directly.
- The reveal converges rather than jumping: the tween runs, and the request stays alive until the
  caret is settled or `CARET_REVEAL_BUDGET` passes (ADR-0149). If the intervening rows are taller than
  the estimate the caret's row is still below the fold and the next frame corrects — downward, never
  past the row.
- Pinned by `a_reveal_lands_on_the_row_index_rather_than_on_a_measured_distance`, which also states
  that "no move" and "no measurement" are both `None` and neither may be read as a settled caret.
- Not pinned at runtime: this session cannot drive a macOS window, so the eight-Enter sequence is
  reported as reasoned-and-tested rather than reproduced.
