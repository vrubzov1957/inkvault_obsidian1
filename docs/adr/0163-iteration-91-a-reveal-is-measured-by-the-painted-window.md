# ADR-0163: Iteration 91 — a reveal is measured by the painted window, not by an estimated row

- Status: Accepted
- Date: 2026-10-21
- Supersedes: the row-count clause of ADR-0156 — "`reveal_landing_offset(target_ix, delta,
  row_height, viewport_height, margin_rows)` … the row arrives at the bottom of the window with
  `margin_rows` rows below it"
- Supplements: ADR-0149 (a deferred reveal is a target with a deadline), ADR-0109 (a row the
  viewport cuts is the reader's own place)

## Context

The reader, again: after eight Enters the editor shifts up **without the app's own animation** and
the caret is still outside the viewport — "не понятно почему — или из-за soft-переносов, или ещё
почему-то… как будто ничего не поменялось и ничего ты в этом не делал".

ADR-0156 fixed the *distance* half: the reveal lands on a `ListOffset` and travels with the tween.
It left the *decision* half standing on an estimate. The unpainted pass asked "is the caret's index
within `viewport_height / row_height` rows of the top index?" with `row_height` being one estimated
row, and the coarse pass asked `reveal_landing_offset` to keep `viewport_height / row_height - 1`
rows above the caret with `row_height` being the caret's own painted block. Both are statements
about a document whose every block is one visual row. On a note that soft-wraps, the viewport holds
*fewer* blocks than either quotient:

- the unpainted test answered "already visible" for a caret sitting below the fold — the reveal
  reported `Settled`, the request was cancelled, and no frame ever corrected it. That is "the caret
  is still outside, as if nothing changed";
- the landing kept more blocks above the caret than the viewport can show, so even a reveal that
  ran put the caret's row back below the bottom edge.

## Decision

**The row model is the painted window: what the last completed prepaint actually showed.**

- `editor_painted_window()` reads the captured pointer rows and returns `EditorPaintedWindow {
  first_ix, last_ix, fully_visible }` — the contiguous run of blocks the last frame painted, and
  how many of them sat wholly inside the viewport. Every one of those blocks was laid out at the
  width the glyphs actually have, so the count is a measurement of "how many blocks fit".
- `unpainted_row_landing(target_ix, window, margin_rows)` answers `None` exactly when the caret's
  index is inside the painted run — a row the reader can see even though the current frame
  invalidated it — and otherwise lands by index, keeping `fully_visible - 1 - margin_rows` blocks
  above the caret's own. Those blocks fit once, so the same run fits again with the caret's block
  as the last one, whatever the blocks in between weigh.
- `reveal_landing_offset(target_ix, delta, fully_visible_blocks, margin_rows)` takes the same
  measured count instead of dividing the viewport by a row height. Its pixel decision (whether the
  viewport moves, and which way) stays with `coarse_reveal_scroll_delta`, whose cut-row and
  taller-than-the-viewport refusals are untouched.
- `unpainted_row_reveal_delta` and the `EDITOR_SCROLL_FALLBACK_ROW_HEIGHT` estimate leave this path
  entirely: the estimate remains the scrollbar's fallback, which is the one place a *unit* is
  wanted rather than a fit.

## Consequences

- The failure mode "the reveal declares a settled caret while the caret is below the fold" is gone:
  below the painted run is below the fold by construction.
- A landing can no longer over-keep: the run it keeps above the caret is one that fit.
- Pinned by `an_unpainted_row_lands_by_the_painted_window_and_is_settled_inside_it` and
  `a_reveal_lands_on_the_row_index_rather_than_on_a_measured_distance`.
- Not reproduced end to end in this session — no macOS window can be driven here. Reasoned,
  state-tested, and reported as such.
