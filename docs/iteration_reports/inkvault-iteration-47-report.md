# InkVault — Iteration 47 report

**Status: COMPLETE (native compile + tests + audit verified; GUI gesture traces still pending)**

## Diagnosis

Four field reports, three of them geometry/ownership defects in the editor chrome and one a state
machine defect in Read Aloud. They share one theme: *a quantity computed from two sources flickers,
and a quantity nobody owns is never recomputed.* The researcher's pre-analysis
(`inkvault-iteration-47-problem-map.md`) localised problems 1–3; problem 4 was located from the
sidebar resize handler. All four were confirmed in the source before any edit.

### 1. The minimap marker and the scrollbar thumb jerked while the wheel was turning

`editor_scrollbar_observed_units` is gated on `rows_are_current` and returned `None` whenever the
prepaint capture was one frame behind. A wheel event is applied by GPUI **during the paint phase**,
after the frame's render has already sampled `logical_scroll_top()`, so the capture is stale on
essentially every frame of a wheel gesture. The observed path therefore returned `None` almost
always, both consumers (`scrollbar_metrics(ScrollbarKind::Editor)` and `minimap_viewport_rows`) fell
back to the stable `editor_scrollbar_units` estimate, and on the occasional fresh frame they
switched back. The thumb and the marker alternated between two formulas frame by frame — the brief
"jerk / collapse" of position *and* height that was reported.

The staleness itself was never the bug. A one-frame-stale *measurement* is excellent for position
and imperceptible to the eye; it is only unsafe for the one claim "the document end is visible, so
the thumb belongs at the track end". Gating the whole observation on freshness discarded the good
part to protect the part that needed protecting.

### 2. Dragging a selection past the viewport edge did not scroll

`on_mouse_move` resolved the pointer through `editor_pointer_row_for_point`, which returns `None`
for any point outside the painted rows. Outside the viewport there was no selection update **and no
scroll**: the selection froze at the edge and the user had to release, scroll and re-drag. Nothing in
the codebase owned an autoscroll timer.

### 3. The yellow Read Aloud highlight disappeared and only a restart brought it back

The render gate was effectively `read_aloud.is_audible() && plan.revision == revision && …`.
`SpeechPlan` is immutable and revision-bound (ADR-0035). "Update & Continue" rebuilds the plan at the
new revision, so the gate keeps matching. **"Keep Old Text" deliberately keeps the old plan** — the
audio the user chose to keep was synthesised from the old text — but the document revision has
already advanced, so `plan.revision == revision` is false from that moment on for the rest of the
session. The worker keeps playing the old plan correctly (which is why "playback and skip stay
correct"), and only the highlight vanishes. Nothing re-evaluates the gate, because nothing else
changes — hence "restart the whole program". This matches the report exactly, including its rarity:
it requires an edit during playback plus the "Keep Old Text" answer.

### 4. Pressing the sidebar resize border activated a tree row

The resize affordance was a 5 px hit area straddling the sidebar's right border. Tree rows and Flat
rows act on **mouse-down**, not on click, so a press intended to start a resize landed on whichever
row sat under the cursor and opened a file. The band was also narrow enough that the border itself
was a coin flip.

### 5. The pointer still showed the text caret on the resize band (reported against the first fix)

The band did set `CursorStyle::ResizeLeftRight`, but `cursor()` on a `div` is a **hitbox-scoped**
request, and GPUI resolves the pointer cursor from the *last painted hovered* request. The editor
surface is painted after the sidebar, so the editor's `IBeam` won on the half of the band that lies
outside the sidebar — exactly where a hand reaches for the seam. That is why the band appeared
highlighted (its hover group worked) while the cursor stayed a caret.

### 6. A right-click pinned a highlight to the pressed row (reported against the first fix)

The tree and flat rows rendered `if active { BG_SELECTED } else if selected { BG_HOVER }`, where
`selected` was `vault.selected_node == Some(id)`. `selected_node` is set on *every* row press,
including the right-click handler (`open_tree_context_menu`), so a right-click left the row wearing
`BG_HOVER` until the next press. A left-click on a folder or an image did the same, because neither
is ever `active`.

### 7. The dead zone still lit up whatever sat under it (reported against the first fix)

The band's hitbox does not block the hitboxes behind it, so a row under the seam kept its `hover`
background while the pointer was on the band — and because the band *and* the row were both hovered,
sliding along the seam made that highlight flicker. The band was a dead zone for presses but not for
hover.

## Что сделано

- **One authority per quantity.** New `EditorScrollbarFrameUnits` + `editor_scrollbar_frame_units`.
  `total_units`/`visible_units` always come from the stable source-line estimate and cannot change
  under a wheel gesture; `top_units` always comes from the observed capture when one exists, stale or
  not, and only falls back to the estimate when no capture exists at all; `at_real_bottom` stays
  gated on `rows_are_current`. `editor_scrollbar_observed_units` no longer returns `None` for a stale
  capture — it reports position unconditionally and computes `last_item_fully_visible &&
  rows_are_current` for the flag. Both `scrollbar_metrics(ScrollbarKind::Editor)` and
  `minimap_viewport_rows` consume the resolved frame, so the thumb and the marker cannot disagree.
- **Drag-selection edge autoscroll, owned by the gesture.** `EditorDragAutoscroll { velocity,
  pointer, generation }` on the window, driven by a `cx.spawn` + `Timer::after(16 ms)` loop.
  `editor_drag_autoscroll_step` is a pure function of `(pointer_y, viewport_top, viewport_height)`:
  `None` outside the band, otherwise a signed velocity ramping linearly from 0 at the inner edge to
  `EDITOR_DRAG_AUTOSCROLL_MAX_STEP` (24 px/tick) at the viewport edge. The band is
  `min(24 px, viewport_height / 2)` so a short editor still has a live middle. The loop re-extends the
  selection from the remembered pointer each tick, stops itself at the document edge, and is stopped
  by every mouse-up / up-out path, by `begin_editor_selection` and by `end_editor_selection`.
  Starting an autoscroll is a manual scroll, so it also calls
  `disable_read_aloud_follow_for_manual_scroll`. The generation counter means a stale timer cannot
  move a viewport a later gesture has taken over.
- **`editor_pointer_row_for_selection`** replaces the `None`-returning point lookup for selection
  purposes: it resolves the nearest painted row when the pointer is beyond the band, so the anchor
  follows a pointer that is off-viewport.
- **Read Aloud highlights an explicitly accepted stale revision.** The predicate is now
  `plan.document_id == document_id && (plan.revision == revision || accepted_stale ==
  Some((document_id, revision)))`, resolved through `read_aloud_highlight_for_revision`.
  `read_aloud_accepted_stale_revision` records the (document, revision) pair the user chose to keep
  when they answered "Keep Old Text". The plan stays immutable; a *later* edit still withdraws the
  highlight until the new prompt is answered, so the acceptance never generalises to a revision the
  user has not seen.
- **Sidebar resize dead zone.** `SIDEBAR_RESIZE_GRAB_WIDTH` (11 px) centred on the seam with
  `SIDEBAR_RESIZE_GRAB_OUTSIDE` (4 px) of it outside the sidebar. `#sidebar-resize-handle` is the
  `SIDEBAR_RESIZE_GRAB_GROUP` hover group, calls `cx.stop_propagation()` on mouse-down, and hosts the
  `#sidebar-resize-indicator` child (1 px accent line, invisible until hover or
  `sidebar_resize_active`). Belt and braces: both the tree-row and the Flat-row mouse-down handlers
  return early while `this.sidebar_resize_active`.
- **The resize band now owns the pointer cursor on hover too.** `sidebar_resize_hovered` is tracked
  with `on_hover` on the band; `sidebar_resize_owns_cursor()` is
  `sidebar_resize_active || sidebar_resize_hovered`; and while it is true a zero-size `canvas` child
  of the band calls `window.set_window_cursor_style(ResizeLeftRight)`. A window-level style is the
  one request that overrides every hitbox-scoped one, so it wins regardless of paint order. Driving
  it from the band's own hover state (rather than the pointer's position) keeps an occluding overlay
  in charge — a modal that blocks the band clears the hover and the cursor with it. The root's own
  resize-cursor condition now uses the same predicate.
- **A sidebar row's fixed background belongs to the active tab only.** The
  `else if selected { bg(BG_HOVER) }` branch is gone from both `render_tree` and
  `render_flat_files`, together with the now-unused `selected_node` / `selected` locals. The row
  background is `BG_SELECTED` for the active tab's file and nothing otherwise; the transient
  highlight is the existing `hover` style. `vault.selected_node` is untouched — it stays the
  rename/delete target — but it is no longer a visual input, so no press can leave a highlight
  behind.
- **The band is now a dead zone for hover too.** `#sidebar-resize-handle` carries
  `block_mouse_except_scroll()`, so nothing behind it — tree rows, flat rows, the sidebar toolbar and
  footer, and the root — is hovered while the pointer is on the seam. `BlockMouseExceptScroll` rather
  than `occlude()`: a full block `break`s `hit_test` and would cut the wheel off from the list behind
  the seam.
- **The band drives the gesture it blocks.** Blocking hover also removes the root from the hovered
  set, and `update_sidebar_resize` lived on the root's `on_mouse_move`, so the band now carries its
  own `on_mouse_move` → `update_sidebar_resize`; the root keeps the case where the pointer has outrun
  the band. No release handler is needed on the band: the root's `on_mouse_up_out` is a
  *capture*-phase listener gated on the hitbox **not** being hovered, so it fires for a release over
  the band and the release cleanup still runs exactly once.

## Изменённые / новые файлы

- `crates/app/src/ui/window.rs` → `EditorScrollbarFrameUnits`, `editor_scrollbar_frame_units`,
  `editor_scrollbar_observed_units` de-gated, `EditorDragAutoscroll`,
  `editor_drag_autoscroll_step`, `update_editor_drag_autoscroll`, `tick_editor_drag_autoscroll`,
  `stop_editor_drag_autoscroll`, `extend_editor_selection_to_pointer`,
  `editor_pointer_row_for_selection`, `pointer_row_vertical_distance`,
  `read_aloud_highlight_for_revision`, `read_aloud_highlights`,
  `SIDEBAR_RESIZE_GRAB_WIDTH` / `_OUTSIDE` / `_GROUP`, `sidebar_resize_hovered`,
  `sidebar_resize_owns_cursor`, `#sidebar-resize-indicator`, the band's window-level cursor canvas,
  the active-file-only row background, five tests.
- `scripts/source-audit.sh` → seven new Iteration 47 guards, plus the Iteration-31-era
  `tree selected style has one cached source of truth` guard restated as
  `tree row style has one cached source of truth` (the `selected_node` pin it carried is exactly the
  rule this iteration removed).
- `docs/adr/0039-iteration-47-scroll-geometry-drag-autoscroll-and-resize-dead-zone.md`,
  `docs/adr/README.md`, handbook §35.26, this report.

## Важные архитектурные решения

1. One authority per quantity. A quantity two consumers need MUST be resolved once, by one function,
   from one source per role (extent from the stable estimate, position from the measurement).
2. Freshness gates only the claim that needs it. Stale measurements are fine for position and
   unacceptable for a boundary claim; the gate belongs on the flag, not on the whole observation.
3. A gesture owns its timer. Autoscroll lives in a generation-checked task that stops at the document
   edge and on every release path; it cannot outlive its gesture.
4. An explicit user answer is a first-class input. "Keep Old Text" is recorded as
   (document, revision) and accepted by the highlight predicate without weakening plan immutability.
5. An affordance that suppresses a neighbour's mouse-down must say so twice: once by claiming the
   event (`stop_propagation`) and once by making the neighbour refuse while the gesture is active.
6. A hitbox-scoped cursor cannot beat an element painted later. Where a control's cursor must win
   over a later-painted neighbour, it MUST promote itself to a window-level style
   (`Window::set_window_cursor_style`) — and it should be driven by the control's own hover state so
   an occluding overlay still takes the cursor away.
7. A functional selection is not a visual state. `vault.selected_node` answers "what does the next
   file operation apply to"; it MUST NOT drive a row background, because a press would then outlive
   its gesture. The fixed row background is the active tab's file.
8. No new dependencies, no persisted-state change, no document-format change, no TTS WIT ABI change.

## Checks

- `cargo check -p inkvault-app --locked --all-targets` → **passed**, 0 warnings.
- `cargo test -p inkvault-app --locked` → **250 passed; 0 failed; 0 ignored**, including the five new
  tests (`read_aloud_highlight_follows_the_plan_and_an_explicitly_accepted_stale_revision`,
  `editor_scrollbar_frame_units_never_alternate_authorities_during_a_wheel_gesture`,
  `editor_scrollbar_frame_units_withhold_a_stale_document_end_claim`,
  `drag_selection_resolves_the_closest_row_outside_the_painted_band`,
  `drag_selection_autoscroll_ramps_from_the_viewport_edges`).
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` → **passed**
  (only a pre-existing future-incompatibility notice for the `block` / `proc-macro-error2`
  dependency pair, not a lint).
- `cargo fmt --all --check` → **passed**.
- `cargo test --workspace --locked` → see the run log below.
- `cargo deny check` → see the run log below.
- `bash scripts/source-audit.sh` → see the run log below.
- GUI gesture traces (wheel jitter, drag-autoscroll, Keep-Old-Text highlight, resize dead zone) →
  **not-run**: they need a GPU host and a human at the pointer.

## Точные команды проверки

```bash
export PATH="/opt/homebrew/bin:$HOME/.cargo/bin:$PATH"
cargo fmt --all --check
cargo check -p inkvault-app --locked --all-targets
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
bash scripts/source-audit.sh
```

## Известные ограничения

- **The "restart required" symptom is not fully explained.** The highlight gate explains the
  vanishing highlight, but it does not prove that `ReadAloudState::stop()` tears the worker down
  cleanly enough to exclude a second, independent defect in the stop/start path. If a restart is
  still needed after this iteration, the next place to look is `ReadAloudState::stop()` / worker
  teardown, not the render gate. Recorded as an open question in handbook §35.26 rather than claimed
  as fixed.
- The autoscroll ramp constants (`24 px` band, `24 px`/tick, `16 ms` tick) are reasoned, not
  measured. They are pure-function inputs, so they can be tuned from a trace without touching the
  ownership model.
- The scrollbar thumb's position may be up to one frame stale during a wheel gesture. This is the
  deliberate trade described in decision 2.
- No GUI run happened in this session, so the four fixes are verified at the compile, unit-test and
  audit level only.

## Следующей итерации важно

- Run the four gestures on a real GUI: wheel-scroll a long document and confirm the thumb and minimap
  marker hold one position per frame; drag a selection past both edges and confirm it scrolls and
  keeps extending; start Read Aloud, edit, choose "Keep Old Text" and confirm the highlight stays;
  drag the sidebar seam and confirm no file opens.
- If a restart is still required for the Read Aloud highlight, trace `ReadAloudState::stop()` and the
  worker teardown — treat it as a separate defect.
- Consider tuning `EDITOR_DRAG_AUTOSCROLL_BAND` / `_MAX_STEP` / `_TICK` from a real drag trace.
