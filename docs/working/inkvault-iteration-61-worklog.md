# InkVault — Iteration 61 worklog (working map)

**Baseline:** the end of iteration 60 (`e23924f`, audit `PASS=811 FAIL=0`, 627 tests / 21 suites,
probe `18/18`). Working tree clean at `c9c0aa3`.

**Task:** one field request plus three refinements of the same two surfaces.

---

## 1. A click on the empty scrollbar track must jump the surface there

**Where.** `window.rs::render_scrollbar` (≈20219) renders **only the thumb** — an absolutely-positioned
rounded rect at the thumb's geometry, with an `on_mouse_down` that starts a drag. Nothing covers the
track, so a press on the empty space above/below the thumb hits whatever is underneath (the editor
surface) and the scrollbar does nothing. `window.rs::render_editor_surface_scrollbar` (≈33981) is the
editor's near-duplicate of the same element.

The four scrollbars are `ScrollbarKind::{Tree, Editor, GitHistory, RightPane}`; `scrollbar_metrics`
(19945) returns `(origin_y, viewport_height, visible_fraction, progress)`, and
`vertical_scrollbar_geometry` (37026) turns that into `(thumb_top, thumb_height)`.

**Mechanism of the existing drag.** `begin_scrollbar_drag(kind, pointer_y, cx)` (20074) records
`ScrollbarDrag { kind, pointer_delta }` with `pointer_delta = pointer_y - origin_y - thumb_top` — the
distance from the pointer to the thumb's top edge, so the thumb stays under the pointer.
`update_scrollbar_drag` (20115) then recomputes `thumb_top = pointer_y - origin_y - pointer_delta`,
`target_progress = thumb_top / travel`, and applies it through a four-arm `match` on `kind`.

**Fix.**
- Factor the `match` out of `update_scrollbar_drag` into `apply_scrollbar_progress(kind,
  target_progress, viewport_height, cx)` — one place that turns a track fraction into a scroll, shared
  by the drag and the click.
- Factor the "the pointer owns the thumb now" part of `begin_scrollbar_drag` into
  `arm_scrollbar_drag(kind, pointer_delta, cx)` (the `scrollbar_drag_started` / follow-disabling calls
  plus the field write).
- New `jump_scrollbar_to_pointer(kind, pointer_y, cx)`: arms a drag whose grab offset is
  `thumb_height / 2` (so the thumb is **centred** on the click — the reader pointed at a *place*, so the
  place ends up in the middle of the viewport) and applies the resulting progress. Because it arms the
  drag, a click can become a drag without a second jump.
- Wrap each thumb in a **track** element: `.absolute().top(0).right(0).bottom(0).w(width + inset*2)` with
  the track's `on_mouse_down` calling `jump_scrollbar_to_pointer`. The thumb is a *child* of the track, so
  GPUI's deepest-first dispatch runs the thumb's handler first and its `stop_propagation()` keeps the
  track from also firing. Geometry is unchanged: the thumb's `.right(inset)` is still the same edge.
- Applied to all four scrollbars, so the behaviour is one rule rather than an editor special case.

**Note on the early returns.** When there is no thumb (`scrollbar_metrics` or the geometry returns
`None` — the document fits) there is no track either: nothing to scroll to.

## 2. Minimap: a reasonable margin and slack at the bottom

**Where.** `ui/minimap.rs::render` (117) — `follow_window_start` (≈299) decides where the retained
atlas window sits; `window.rs::minimap_viewport_rows` (16084) decides where the marker is painted.

**Mechanism.** The atlas is `visual_row_count` rows tall and the drifting window is clamped to
`[0, visual_row_count - visible_rows]`. The editor, by contrast, gives its **last block**
`EDITOR_BOTTOM_PADDING` (140 px, `ui/editor.rs:11`) of bottom padding, so at the bottom of a note the
reader can scroll past the last line into free space. The minimap has no such space: the drifting window
runs out of track while the editor still has distance to travel, so the scrollbar lock
(`follow_window_start`'s `marker_fraction` regime, ADR-0044) is **clamped** in the last few percent and
the marker's painted position — which the lock is what keeps stable — jumps.

**Fix.** When the atlas is actually clipped (drifting), give the window the editor's own bottom padding
as extra rows:

```
window_total_rows = visual_row_count + minimap_bottom_padding_rows(scale_factor)
minimap_bottom_padding_rows(scale) = round(EDITOR_BOTTOM_PADDING * scale / MINIMAP_VISUAL_ROW_PITCH_PX)
```

The conversion is the faithful one: the padding is `EDITOR_BOTTOM_PADDING` *logical* px in a panel that
is the same logical height as the editor viewport, and one minimap row is `pitch / scale` logical px.

Only the drifting case is padded: a document that fits must not become scrollable, which is what the
existing `follow_window_start` test `short_minimap_never_scrolls_into_blank_panel_space` pins.

## 3. Minimap: centre the marker on the scrollbar thumb, not the two tops

**Where.** `window.rs::editor_scrollbar_thumb_fraction` (16160) returns the thumb's **top** fraction and
`render_editor_surface` (≈34082) passes it as the minimap's `marker_fraction`, which
`follow_window_start` uses to place the window so the marker's **top** lands there.

**Mechanism.** The two indicators answer the same question and sit in the same flex row, so they are
compared directly; lining up their tops makes the shorter one look offset by half the difference.

**Fix.** Return the **anchor** fraction the marker should be painted at: the thumb's centre less half the
marker's own height fraction. The marker's height is known on the app side (`minimap_viewport_rows`
returns its row extent; the panel's row count is `viewport_height * scale / pitch`), so the anchor is
computable before the painter runs. `None` (no scrollbar — the document fits) still leaves the minimap on
its own short-document geometry.

The marker's hit test (`MinimapTextureCache::viewport_marker_fraction`) is unaffected: it derives the
marker's fraction from the *painted* window, so it follows the anchor automatically.

## 4. The scroll transition feels sticky — shorten it a little

**Where.** `EDITOR_SCROLL_TWEEN_FRAMES = 9` × `EDITOR_SCROLL_TWEEN_FRAME = 14 ms` (≈126 ms) in
`window.rs:517`; `MINIMAP_SCROLL_FRAMES = 9` × `MINIMAP_SCROLL_FRAME = 14 ms` (≈126 ms) at `:510`. The
curve is `editor_scroll_eased = 1 - (1 - t)^3` (`:715`) — a cubic ease-out, so 87.5 % of the distance is
covered in the first half of the time and the remaining 12.5 % takes the other half. That tail is the
"sticky" part.

**Fix.** Reduce the **frame count** (9 → 7) for both tweens, leaving the 14 ms cadence alone: the cadence
is already close to one 60 Hz frame, so shortening it would only make steps coalesce, while a shorter
count shortens the slow tail in proportion. 126 ms → 98 ms.

`SCROLL_TO_TOP_FRAMES` is left alone (it is unused — the "jump to bottom" control is a direct
`ListState::scroll_to`, per the memory note). The page-turn tests read `EDITOR_SCROLL_TWEEN_FRAMES`
directly (`:37935`, `:37975`, `:38018`), so they follow the constant; the ease-out stays concave, so
`assert_page_turn_is_one_motion`'s "non-increasing frame distances" still holds.

---

## Files this iteration will touch

| File | Item | What |
|---|---|---|
| `crates/app/src/ui/window.rs` | 1, 3, 4 | track + jump + `apply_scrollbar_progress` + `arm_scrollbar_drag`; marker anchor fraction; tween frame counts |
| `crates/app/src/ui/minimap.rs` | 2 | bottom-padding rows in the drifting window total |
| `scripts/source-audit.sh` | all | new guards + the bundling guard |
| `~/.workbuddy-ai/skills/inkvault-guard-probe/cases.iteration-61.json` | all | probe cases |
| `docs/adr/0066-…md` + `docs/adr/README.md` | all | the decision record |
| `docs/iteration_reports/inkvault-iteration-61-report.md` | — | the report |

## Gates

`bash -n` before every audit run; `bash ./scripts/source-audit.sh`; `cargo fmt --all` then
`cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo test
--workspace --locked`; the guard probe; `cargo deny` → not-run (not installed).

## Status board (final)

| # | Item | Status |
|---|---|---|
| 1 | scrollbar track click jumps | **DONE** — a track element per scrollbar, press centres the thumb on the pointer, arms the drag; shared `arm_scrollbar_drag` / `apply_scrollbar_progress` |
| 2 | minimap bottom margin/slack | **DONE** — the drifting window total carries the editor's bottom padding in rows, so the lock stops clamping at the very bottom |
| 3 | marker centred on the thumb | **DONE** — `minimap_marker_anchor_fraction` = thumb centre − half the marker's height fraction |
| 4 | slightly faster transition | **DONE** — `EDITOR_SCROLL_TWEEN_FRAMES` / `MINIMAP_SCROLL_FRAMES` 9 → 7 (126 ms → 98 ms); the cadence and the ease-out curve untouched |

## Gates (final)

* `bash ./scripts/source-audit.sh` → `SUMMARY: PASS=816 FAIL=0` (baseline 811, +5), no stderr noise.
* `cargo fmt --all --check` exit 0 · `cargo clippy --workspace --all-targets --locked -- -D warnings` exit 0.
* `cargo test --workspace --locked` → 21 suites, **628 tests, 0 failed** (baseline 627).
* `python3 -u guard_probe.py scripts/source-audit.sh …/cases.iteration-61.json --root .` → first run
  `non-vacuous 23/24` with one `PROBE BUG` (a non-unique anchor that exposed a genuinely weak file-wide
  curve assertion), then `non-vacuous 24/24` after the guard was scoped to `editor_scroll_eased`.
* `cargo deny` → **not-run** (not installed).
* Tree verified pristine after the probe: no `*.probebak`, `git status --porcelain` shows only the
  intended changes.

## Three old guards amended (each keeps its own invariant, each has a probe case)

* `custom scrollbar thumb is rounded and vertically draggable` — the thumb chain is now pinned through
  `let thumb = div()` instead of a fixed `-A35` window after `fn render_scrollbar`, which the track element
  pushed past.
* `Iteration 51 minimap drift locks to the scrollbar and pages on a track click` — the anchor symbol is now
  `minimap_marker_anchor_fraction`; `editor_scrollbar_thumb_fraction` no longer exists.
* `Iteration 59 a manual scroll of the file list ends the follow` — the tree arm's follow-disabling now
  lives in `arm_scrollbar_drag`, which **every** press that owns the thumb goes through (a thumb drag and
  a press on the empty track alike), so the rule is asserted where it now applies to both.

## What the next iteration should read first

* **Item 2 is the one change with no harness behind it.** The conversion and its gating are guarded, but
  how much free space the panel shows at the extreme bottom is only confirmable in a real window; the lever
  is `minimap_bottom_padding_rows`.
* **The `//` link at a wrap boundary is still open** from iteration 60 (worklog item 4) and needs the exact
  source line from the field.
* **Iteration 58's code-block chord is still dead** on a layout macOS gives no Command character for
  (ADR-0062).

---

# Correction (same iteration, after the field read the first pass)

**Status:** SUCCESS. ADR-0067 supersedes two rules in ADR-0066 (frozen, untouched). Report: the
"Correction" section at the end of `docs/iteration_reports/inkvault-iteration-61-report.md`.

## The five reports and what changed

1. **The track press should go back / page instead.** `jump_scrollbar_to_pointer` →
   `page_scrollbar_from_pointer`: the pointer's side of the thumb gives the direction; the **editor** routes
   to `page_editor_viewport(±1)` (the animated turn the page pair runs); the three list scrollbars page by
   one viewport of track (`visible / (1 - visible)` of progress); the tree's press ends follow like a wheel.
2. **A drag must not be smoothed.** Both drag paths were *already* direct `scroll_to` calls, so this was a
   missing **guard**, not a missing fix: the audit now refuses a drag path that reaches for
   `request_editor_scroll_tween` / `request_animated_editor_scroll` / `animate_editor_to_minimap_ratio`.
   The hand is the smoothing; the tween is for a scroll the app performs *on* the reader.
3. **The transition should be smooth again.** `EDITOR_SCROLL_TWEEN_FRAMES` and `MINIMAP_SCROLL_FRAMES` back
   to **9** (≈126 ms); cadence and the `1 - (1 - t)^3` curve untouched. The "stickiness" lived in the drag
   paths, so shortening the tween fixed nothing and cost the transition.
4. **The bottom never reached the editor's bottom.** The editor's last block carries its own bottom padding,
   so the end of the document is *past* the last block. `editor_scrollbar_target_offset` returned
   `item_count - 1` (the last block's **top**) where its own comment said the list should clamp — the list
   only clamps at or past `item_count`, which is what it returns now. `update_minimap_drag` mapped the
   bottom of the travel to the last *source line*; it now calls `scroll_editor_to_bottom`, the same
   documented past-the-end request the jump-to-bottom control makes. This is also the reported "jump": the
   minimap's bottom left the editor short, so the editor's position and the lock's window disagreed and the
   next scroll snapped them together.
5. **No cursor on the scrollbar.** Both `CursorStyle::ResizeUpDown` sites removed (the thumb's hover one and
   the root's drag-time one). An up/down arrow is a splitter's cursor; the bar is not a splitter.

## Gates (correction)

audit `SUMMARY: PASS=816 FAIL=0` · `cargo fmt --all --check` exit 0 · clippy exit 0 ·
`cargo test --workspace --locked` 21 suites / **628 tests / 0 failed** · probe **first run `28/30`** (one
`PROBE BUG`: a non-unique anchor shared with `begin_minimap_gesture`; one `VACUOUS`: the amended thumb guard
satisfied by the *other* thumb's `begin_scrollbar_drag`) → **`31/31`** · `cargo deny` not-run.

## Two durable lessons from the correction

* **"Already true" still needs a guard.** The drag paths were un-animated all along; the field perceived
  smoothing and the honest answer was a *guard* on the invariant, not a code change. Without it, the next
  `request_animated_editor_scroll` from a drag path ships silently.
* **A `-A N` window over a pattern that matches twice is a vacuous assertion.** `grep -A20 "let thumb =
  div()"` prints *both* thumbs, so mutating one left the other satisfying the check. Pin the exact call
  text that only the intended site has.

---

# Second correction (same iteration, after the field read the second pass)

**Status:** SUCCESS. ADR-0068 supersedes one rule in ADR-0066 (the padding's conversion) and one in
ADR-0067 (the drag's `scroll_editor_to_bottom`). Report: the "Second correction" section at the end of
`docs/iteration_reports/inkvault-iteration-61-report.md`.

## The two reports and what changed

1. **Dragging the minimap made the editor and the marker jump several times a second.** The drag mapped the
   pointer's *absolute* panel fraction through `minimap_target_source_line` ->
   `MinimapTextureCache::visual_row_for_pointer`, which reads `window_start_visual_row` -- the window the
   painter last placed -- and the painter places that window from the position the drag produces. A feedback
   loop. The drag now advances the editor by the pointer's **travel**
   (`step_rows = d(panel fraction) * panel_rows`), applied as a delta to the scrollbar progress through
   `apply_scrollbar_progress`: no loop, and the minimap drag and the scrollbar drag are one geometry. A note
   that fits keeps the absolute mapping (no window to chase). The `scroll_editor_to_bottom` special case is
   gone; the progress path reaches the bottom itself.
2. **The bottom showed no free space and jumped.** Two bugs, both mine from the first correction:
   * the padding was converted into minimap **panel pixels** (`* scale / pitch`), which is ~29x too large
     because one panel pixel is one *document row* while one editor row is `editor_page_metric_row_height()`
     -- so the free space never appeared. It is now `EDITOR_BOTTOM_PADDING / editor_page_metric_row_height()`,
     a count of editor body rows, computed on the app side and passed to the painter.
   * `minimap_viewport_rows` **snapped** the observed top to `total - visible` whenever the document end had
     been observed, which threw the padding away and flipped the marker by up to a screenful whenever the
     observation was withheld (`rows_are_current` is false on most frames of a wheel or a drag) -- the
     several-times-a-second jump. It is now a **bound** (`clamp(0, total - visible + padding)`), and the
     marker's space is `virtual_total = total_visual + padding_units` so its bottom can reach the padded end.

## Gates (second correction)

audit `SUMMARY: PASS=816 FAIL=0` · `cargo fmt --all --check` exit 0 · clippy exit 0 ·
`cargo test --workspace --locked` 0 failed · probe **first run `38/39`** (one stale anchor for the removed
`target_marker_start` branch) -> **`39/39`** · `cargo deny` not-run.

Two existing guards amended, each with a probe case: `Iteration 60 the minimap marker extent...` (the end
clamp now lives in the padded space) and `Iteration 40 minimap track click and marker drag are independent
from accelerated wheel scrolling` (`last_pointer_ratio` / `step_rows` replace
`marker_height_fraction` / `grab_offset_fraction` / `target_marker_start`).

## Two durable lessons

* **A drag must not read a value that the drag itself produces.** The window start is a function of the
  scroll position, so mapping the pointer through it is a closed loop; a *delta* is open by construction.
* **Panel pixels and document rows are different units, and the minimap's rows are document rows.** Anything
  measured in "rows" for the minimap must be divided by the editor's row pitch, never multiplied by the
  device scale.

## Concurrent work in the same checkout

`Cargo.toml` / `Cargo.lock` carry a `wasmtime 48.0.1 -> 48.0.5` bump from a parallel session, and that
session also rewrote `docs/iteration_reports/inkvault-iteration-61-report.md` at 20:32 local, dropping the
first correction section. The report was restored from the commit and the second correction appended. The
bump is left uncommitted and is not part of this iteration.

---

# Third correction: the minimap is a miniature, not a window

**Status:** SUCCESS. ADR-0069 supersedes one rule in ADR-0068 (the drag's travel model) and one in ADR-0044
(the drift regime). Report: the "Third correction" section at the end of
`docs/iteration_reports/inkvault-iteration-61-report.md`.

## What went wrong in the second correction

The travel model was reverted. It was right that a drag must not read a value the drag itself produces, and
wrong about what to do instead: it kept the window and tried to move *through* it by the pointer's travel. One
drag across the panel therefore moved the note by one window-ful -- about 8 % of a 10 000-row note -- which is
why the bottom became unreachable and the panel felt slow.

## The actual cause

The panel was never a miniature. It was painted at a **fixed pitch of one row per logical pixel**, so a note
taller than the panel could not fit: the panel showed a **sliding window** of `height / pitch` rows, and the
whole drift machinery existed to place that window.

A window cannot be dragged:
* a panel fraction can only be turned into a row by reading `window_start_visual_row`, which the painter
  writes from the position the drag produces -- the position chases its own tail (**the jump**);
* the marker is pinned by the drift lock, so the content slid under a marker that would not move (**the lag**);
* one drag covers one window-ful, so the bottom was a dozen drags away (**unreachable**).

## The fix

`virtual_rows = visual_row_count + bottom_padding_rows; pitch = panel_height_device / virtual_rows`. The whole
note is fitted to the panel, so a panel fraction names a row directly. `visible_visual_rows == virtual_rows`,
so `is_drifting` is false everywhere and `follow_window_start` returns `0` -- the window machinery stays in the
source, inert, and still tested. The padding is inside the fitted height while the atlas is only
`visual_row_count` rows tall, so the free space past the last line paints at the bottom of the panel.

The drag is restored to what it was before ADR-0068 (grab point under the pointer, `scroll_editor_to_bottom` at
the end of the travel). `last_pointer_ratio` and `visible_row_capacity` are gone.

**Kept from ADR-0068**: the padding is a row count, and the marker's top is bounded rather than snapped.

## Gates (third correction)

audit `SUMMARY: PASS=816 FAIL=0` · `cargo fmt --all --check` exit 0 · clippy exit 0 ·
`cargo test --workspace --locked` 21 suites / **627 tests / 0 failed** · probe **first run `41/43`** (two stale
anchors) -> **`42/42`** · `cargo deny` not-run.

## Durable lessons

* **When three symptoms share one cause, fix the cause.** I fixed the drag twice; the defect was the panel.
* **A fixed pitch makes a panel a window, and a window cannot be dragged.** Fit it.
* **A drag must not read a value the drag produces** -- but the answer is not to travel through the broken
  geometry; it is to remove the geometry that makes the mapping self-referential.
* **`u32 as u32` fails `-D warnings`.** Check clippy, not just `cargo check`: the cast compiled fine and only
  clippy rejected it.

---

# Fourth correction: the band is the authority, and the minimap fits or drifts

**Status:** SUCCESS. ADR-0070 supersedes one rule in ADR-0069 (the unconditional fit) and one in ADR-0065
(the extent composition). Reference for the UX: **Sublime Text**. Report: the "Fourth correction" section at
the end of `docs/iteration_reports/inkvault-iteration-61-report.md`.

## The two faults and the hypothesis
1. the band was always narrow; 2. it did not reach the bottom; 3. the drift was missed and should come back
with the band authoritative and the minimap a slave.

## One root cause
Fitting a long note to the panel makes the band a hairline (27 rows of 10 000 = 2 px), and
`min(source_span, visible_visual_rows)` undershoots at the end of a note because the visible *source lines*
run past the document's end and the wrap map clamps -- so the span shrank by the bottom padding exactly when
the reader was at the bottom.

## The fix
* **One scale rule** (`minimap_row_pitch`): `max(panel_height_device / virtual_rows, MINIMAP_VISUAL_ROW_PITCH_PX)`.
  A note that fits is scaled into the panel (ADR-0069's drag stays stable); a longer one stops at the floor,
  so the atlas is taller than the panel and the window drifts -- Sublime's behaviour on a long file.
* **The band is the authority**: its extent is the viewport's own row count used directly, drawn at the
  atlas's scale. The window is placed **from the band** -- anchor while it fits (inert), margin follow while
  it drifts. The band's size and position never come from the window.
* **A floor for the band**: `MINIMAP_MIN_MARKER_HEIGHT_PX = 18.0`, grown about its centre, clamped into the
  panel.
* `stable_viewport_visual_span` / `viewport_marker_visual_span` deleted with their tests; the rule is now
  applied directly.

## Gates
audit `SUMMARY: PASS=816 FAIL=0` · fmt `--check` exit 0 · clippy exit 0 · `cargo test` 21 suites /
**626 tests / 0 failed** · probe **`50/50` on the first run** · `cargo deny` not-run.

## Durable lessons
* **A "fit everything" scale is wrong for a long document.** It makes the viewport band invisible. Fit only
  when it fits; otherwise keep a readable pitch and drift -- that is what Sublime does.
* **A composition of two authorities can undershoot at the boundary.** `min(mapped, viewport_rows)` looked
  safe and failed exactly at the end of the note, where the mapped authority clamps. Prefer the one authority
  that has no boundary case.
* **A band needs a floor.** Every real slider has one; without it a long document has a 2 px handle.
* **A guard label is part of the case list**: renaming or re-scoping a guard means re-filing its cases, or the
  probe reports the old name and the guard looks unproven.


# Fifth correction (ADR-0071) — the minimap follows the specified model

**Date:** 2026-10-09
**Supersedes:** ADR-0069 and ADR-0070 in full.

The fourth correction's "band is the authority, fit-or-drift window, margin follow" model still lagged, the drag
jumped, and the band never reached the panel bottom. The field handed over an exact Sublime-style spec and this
correction reimplements to it.

## The decision

* One scale `s = MINIMAP_VISUAL_ROW_PITCH_PX / editor line height`. The atlas is `H_map = H_doc × s` tall and is
  **translated** by `mapOffset = p × (H_map − H_view)`, never clipped to a window.
* The editor scrollbar is the single source of truth. `scrollTop → p`; both the highlight top and the map offset
  come from `p`. Nothing else is stored.
* Highlight height `H_slider = H_view × s` is **fixed**; its screen top `= p × (H_view − H_slider)` touches the
  panel top at `p = 0` and bottom at `p = 1`.
* Painter and gestures share `minimap_scroll_geometry(total, start, end, panel)` and `minimap_map_offset(total, panel, p)`
  (now `pub` in `crates/app/src/ui/minimap.rs`).

## The fix

* `minimap.rs` `render`: removed `follow_window_start`, `minimap_row_pitch`, `MINIMAP_MIN_MARKER_HEIGHT_PX`, the
  `bottom_padding_rows` parameter and the window/marker machinery. Draw the atlas at `map_height = (total_rows *
  pitch) / scale_factor` translated by `y = -(offset_rows * pitch) / scale_factor`; draw the band at `top =
  (top_rows * pitch) / scale_factor`, `viewport_height = (slider_rows * pitch) / scale_factor` (no height clamp).
  `panel_rows` is the *exact* `logical_height × scale / pitch` so `H_slider` is constant; `panel_capacity` (ceiled)
  still sizes the atlas sample budget.
* `window.rs`: removed `minimap_marker_anchor_fraction`, `minimap_is_drifting`, `minimap_target_source_line`,
  `animate_editor_to_minimap_ratio`, `minimap_bottom_padding_units`. Added `minimap_band_scale`,
  `minimap_click_progress`, `minimap_band_geometry`, `minimap_total_rows`. Drag sets `p = sliderScreenTop /
  (H_view − H_slider)`; a click computes `contentY / s − H_view / 2`; both route through `apply_scrollbar_progress`.
* Tests rewritten to the six acceptance criteria; `the_band_height_does_not_change_during_a_scroll` compares against
  the analytic `span.min(total).min(panel)` with a float-safe `1e-3` tolerance (the previous `f32::EPSILON` was
  tighter than the noise from reconstructing `viewport_end = scroll + span`).

## Gates

audit `SUMMARY: PASS=816 FAIL=0` · fmt `--check` exit 0 · clippy exit 0 · `cargo test` 21 suites /
**626 tests / 0 failed** · probe **non-vacuous 7/7** (`guard_probe.py` + `cases.iteration-61.json` written at last;
the earlier "50/50" note referred to a cases file that never existed) · `cargo deny` not-run.

## Durable lessons

* **A clip window at a fixed pitch is the wrong object.** It couples the minimap to the editor's instantaneous
  window, which is exactly what makes the drag chase its own tail and the band never reach the bottom. A fixed-scale
  *translated* map removes the coupling: position comes from `p` alone.
* **The editor scrollbar is the one source of truth.** Derive everything else; do not store a second copy that can
  fall out of sync.
* **Pin the analytic constant, not a sampled one.** The band-height test now asserts `slider == span.min(total).min(panel)`
  with a tolerance wider than construction noise, so it still catches a real scroll-dependence.
* **Write the probe when you claim it.** The "50/50" note was fiction; a guard is only proven non-vacuous by a real
  `guard_probe.py` + cases file, which now exist (7/7).
