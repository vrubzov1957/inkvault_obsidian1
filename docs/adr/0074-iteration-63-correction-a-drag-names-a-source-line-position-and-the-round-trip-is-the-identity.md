# ADR-0074 — Iteration 63 correction: a drag names a source-line position, and the round trip must be the identity

**Status:** accepted

**Supersedes:** one rule in ADR-0073, quoted below. The rest of ADR-0073 stands — §2–§7 (the reveal
before the jump, the session-liveness rule, and the whole table-selection change) are untouched and still
correct.

> "`WorkspaceWindow::set_editor_scroll_from_drag_progress(progress, cx)` is the new drag setter. It names the
> position as a fraction of the list's **frozen pixel travel** and hands it to GPUI:
>
> ```rust
> let max = f32::from(self.editor_list.max_offset_for_scrollbar().height);
> let offset = -max * progress.clamp(0.0, 1.0);
> self.editor_list.set_offset_from_scrollbar(Point { x: px(0.0), y: px(offset) });
> ```
>
> `max_offset_for_scrollbar` is frozen by `scrollbar_drag_started`, so the pair is stable for the whole
> gesture and the mapping cannot move under the hand as overdraw rows are measured." (ADR-0073, Decision §1)

The pixel domain is abandoned. A drag names a position through the editor's source-line units, as it did
before ADR-0073, and the *jerk* that ADR-0073 was written to remove is removed by a different change:
the in-block offset is no longer taken from GPUI's measured row bounds.

## Context

The reader, on the build that shipped ADR-0073:

> "в итерации 63 поломал движение минимапы, а точнее drag скролл бара и указателя минимапы, стало хуже чем
> в 61-62 итерациях было. мы двигаем скролл бар и на самый верх страницы передвигаем, а редактор сдвигается
> всего на несколько пикселей. а также не можем до самого низа по минимапе пролистать (в то время как в 62й
> итерации в целом работало, только рывки были при drag)"

Two symptoms, both absolute rather than relative: dragging the thumb across its **entire** travel moved the
note by a few pixels, and the **end of the note could not be reached at all** by dragging. Iterations 61–62
had neither.

## The measurement

`ListState::max_offset_for_scrollbar()` is

```rust
let height = state.scrollbar_drag_start_height.unwrap_or_else(|| state.items.summary().height);
Size::new(Pixels::ZERO, Pixels::ZERO.max(height - bounds.size.height))
```

and `scrollbar_drag_started()` freezes `state.items.summary().height`. So the whole rule reduces to what
`items.summary().height` is. In `impl sum_tree::Item for ListItem`:

```rust
ListItem::Unmeasured { focus_handle } => ListItemSummary {
    count: 1,
    rendered_count: 0,
    unrendered_count: 1,
    height: px(0.),          // <-- an unmeasured row has no height
    has_focus_handles: focus_handle.is_some(),
},
ListItem::Measured { size, .. } => ListItemSummary { height: size.height, .. },
```

**An unmeasured row contributes zero height.** `splice` inserts every new row as `ListItem::Unmeasured`, and
GPUI measures a row only when it lays it out — the viewport plus `overdraw` either side. So
`summary().height` is the height of the **rows laid out so far**, not the height of the document:

```
summary().height          ≈ viewport_height + 2 * EDITOR_LIST_OVERDRAW_PX
max_offset_for_scrollbar  ≈ 2 * EDITOR_LIST_OVERDRAW_PX
                          = 2 * 96.0 = 192 px          // EDITOR_LIST_OVERDRAW_PX = 96.0
```

`set_offset_from_scrollbar` uses the same `summary().height` for its `scroll_max`, so it clamps to the same
192 px. That is the entire reported behaviour:

* dragging the thumb over its whole travel scrolls the note by at most 192 px — "the editor moves only a few
  pixels";
* the deepest scroll any drag can reach is 192 px below the top — "we cannot scroll to the bottom".

**Why ADR-0073's own proof did not catch it.** The record argued that `drag_offset` cancels and that
`progress -> point.y -> progress` is exact, and that argument is *correct* — the round trip is exact. It was
measuring the round trip against a range that is wrong in absolute terms. A self-consistent proof about a
quantity whose *definition* was misread proves only the self-consistency. The lesson is not "the algebra was
wrong"; it is that the algebra was never asked what `summary().height` is.

**Why the pixel domain cannot be repaired with `measure_all()`.** `ListState::measure_all()` exists for
exactly this, and it is not an option here: `docs/architecture/inkvault-minimap-research-v1.md` records that
the minimap cannot be built through it, and the editor cannot either — it would lay out every row of the
document on every splice, and the editor re-splices as the reader types. The editor deliberately uses a
stable source-line estimate instead (`editor_scrollbar_units`, and the guard
`editor scrollbar avoids measure_all and uses the stable source-unit path that supersedes measured
visible-row bounds`). A drag expressed in GPUI's pixel domain is only meaningful for a list that measures
its items, so the drag must not be expressed there.

## Decision

### 1. A drag names a source-line position again

`update_scrollbar_drag` routes every kind through `apply_scrollbar_progress`, and `update_minimap_drag` does
the same for the editor, exactly as in iterations 61–62. `editor_drag_owns_scroll`,
`editor_drag_pixel_progress` and `set_editor_scroll_from_drag_progress` are deleted, and
`scrollbar_metrics` no longer prefers a pixel-domain progress. The three list scrollbars are unaffected —
they always kept this path.

The end of the note is reached the way it always was: `editor_scrollbar_target_offset` returns the
**past-the-end** `ListOffset { item_ix: item_count, offset_in_item: 0 }` at `progress >= 0.999`, which lets
`ListState` lay out from there, find nothing below, and walk upward until the viewport is full.

### 2. The in-block offset is a stable estimate, never a measured row

This is the change that removes the jerk ADR-0073 was written for. The offset used to be

```rust
let offset_in_item = map.source_line_range_for_block(item_ix).and_then(|range| {
    let span = range.end.saturating_sub(range.start).max(1) as f32;
    let fraction = ((target_units - range.start as f32) / span).clamp(0.0, 0.999);
    self.editor_list
        .bounds_for_item(item_ix)
        .map(|bounds| px(-f32::from(bounds.size.height).max(1.0) * fraction))
})
.unwrap_or(px(0.0));
```

`bounds_for_item` answers `None` for any row that has not been laid out, and a drag aims past the rendered
band **immediately** — the band is the viewport plus `EDITOR_LIST_OVERDRAW_PX` either side. So
`offset_in_item` collapsed to `px(0.0)` on the common path, and the position snapped to the **top of each
block in turn**: the note advanced in steps one block tall, and the sub-block part of the pointer's travel
was discarded. That is the jerk.

The offset is now named in the same stable space the forward direction divides by:

```rust
let offset_in_item = map.source_line_range_for_block(item_ix)
    .map(|range| {
        let span = stable_block_span(&range);
        stable_offset_within_block(target_units, range.start, self.editor_scrollbar_row_height(), span)
    })
    .unwrap_or(px(0.0));
```

Three helpers, and one definition of a block's height:

```rust
fn stable_block_span(range: &Range<usize>) -> usize { range.end.saturating_sub(range.start).max(1) }
fn stable_block_height(estimated_row: f32, span: usize) -> f32 { (estimated_row * span as f32).max(estimated_row) }
fn stable_fraction_within_block(offset_in_item: Pixels, estimated_row: f32, span: usize) -> f32 {
    (f32::from(offset_in_item).abs() / stable_block_height(estimated_row, span)).clamp(0.0, 0.999)
}
fn stable_offset_within_block(target_units: f32, block_start: usize, estimated_row: f32, span: usize) -> Pixels {
    let fraction = ((target_units - block_start as f32) / span as f32).clamp(0.0, 0.999);
    px(-stable_block_height(estimated_row, span) * fraction)
}
```

`editor_scrollbar_row_height()` is factored out of `editor_scrollbar_units` so the two directions share one
metric; two copies would be two chances for the round trip to stop being the identity.

**The round trip is now the identity.** For `target_units = block_start + fraction * span` the inverse
returns `-stable_block_height * fraction`, and the forward direction divides that by `stable_block_height`
and gets `fraction` back — the same clamp on both sides included. That is what makes the mapping
**continuous**: as the pointer crosses a block boundary the rendered position moves from
`real_start(k) - est_h(k)` to `real_start(k+1) = real_start(k) + real_h(k)`, i.e. by `real_h(k) - est_h(k)`
instead of by the whole block `real_h(k)`.

### 3. The residual, stated rather than hidden

The mapping is continuous but not exact: a block whose real height differs from `estimated_row * span` lands
slightly off *inside* that block. The error is bounded by the block's own estimate error and varies smoothly
with the pointer, so it reads as a slight lead or lag, not a jump. The alternative was landing on the
block's first line every time, which is what the collapse did.

Using the **measured** height when the block happens to be laid out was considered and rejected: the forward
direction must keep the stable estimate, because letting measured row bounds into the thumb's geometry made
the scrollbar flicker and resize during a selection drag (ADR-0039 / ADR-0065, and
`editor_scrollbar_units`'s own doc comment). A round trip needs both directions in one space, so the
estimate wins in both.

## Consequences

* Dragging the editor thumb or the minimap band moves the note through its whole length again, and the end of
  the note is reachable by dragging.
* A drag no longer advances in steps one block tall; the sub-block part of the pointer's travel is kept.
* The thumb's progress and a drag's target are the two directions of one mapping, with one row metric and one
  block height, and the round trip is a unit test rather than a comment.
* The pixel-domain scrollbar protocol (`max_offset_for_scrollbar`, `scroll_px_offset_for_scrollbar`,
  `set_offset_from_scrollbar`) is unused again, and the pre-existing guard that forbids it is restored
  rather than narrowed.
* `scrollbar_drag_started` / `scrollbar_drag_ended` are still called, because they keep the list's own
  reporting stable during a gesture. Nothing reads the frozen pixel pair.

## Verification

* `scripts/source-audit.sh` guard **`Iteration 63 an editor drag names a source-line position and its round
  trip is the identity`** (rewritten from the ADR-0073 guard of the same iteration, which never shipped):
  both drags route to `apply_scrollbar_progress` and neither mentions the pixel pair;
  `editor_scrollbar_target_offset` is checked for the **absence of `bounds_for_item`** in its code (comments
  are stripped first, so the doc comment that names it cannot defeat the guard) and for the presence of
  `stable_offset_within_block` with the shared row metric; the forward direction uses
  `stable_fraction_within_block`; the three helpers carry their exact formulas; the past-the-end request is
  present; and the two unit tests exist.
* Guard **`editor scrollbar position and drag use whole-document source authority`** is **restored to its
  original form** — `! gq -q "\.max_offset_for_scrollbar()"` and the same for
  `scroll_px_offset_for_scrollbar` — which ADR-0073 had narrowed and this record puts back.
* Guard **`Iteration 62 a click travels through the editor tween and a drag stays a direct move`** is
  **restored** to asserting that both drag bodies call `self.apply_scrollbar_progress(`.
* `cargo test -p inkvault-app` — new
  `a_scrollbar_unit_survives_the_round_trip_through_a_block_offset` (the identity, over four row heights,
  four block spans, three block starts and five points inside the block, stated against the fraction the
  `f32` units actually encode) and new `a_stable_block_height_is_at_least_one_row` (a block that spans no
  source line still has a row's worth of height, so nothing divides by zero).
* **The runtime proof is still the reader's hand.** No automated test in this repo can press a scrollbar.
  What is asserted here is the structure and the arithmetic the report named.

## Related

* `docs/adr/0073-…` — the iteration-63 record this corrects (§1 only).
* `docs/adr/0068-…` — the minimap drag travels, and shares one function with the scrollbar drag.
* `docs/adr/0067-…` — a drag is never smoothed.
* `docs/adr/0022-…` — content-addressed minimap atlas and scroll hot path (the origin of the "incrementally
  materialized `ListState::bounds_for_item` values are not geometry authority" rule).
* `docs/architecture/inkvault-minimap-research-v1.md` — why `measure_all()` is not available.
* `docs/working/inkvault-iteration-63-worklog.md` — the reconnaissance, and §8 for this correction.
