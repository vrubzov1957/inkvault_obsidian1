# ADR-0292: Iteration 124 — caret reveal distinguishes an adjacent crossing from a far landing, and Spotlight pointer servicing is window-level

- Status: Accepted
- Date: 2026-12-21
- **Refines:** ADR-0290 D7 (one caret reveal rule for edits and arrows) without changing its single
  minimal-travel rule. Restores the index landing for far edits that ADR-0156 introduced and
  iteration 123 accidentally bypassed for unpainted targets.

## Context

Iteration 123 unified edit-driven caret reveal with arrow-key reveal. The unified rule is right: a
measured caret row is brought in by the exact minimal animated travel with no margin. But it routed
every **unpainted** target through `editor_unpainted_reveal_travel`, which estimates one visible row
height in the direction of travel. That estimate is honest only when the target is the next row
outside the viewport — an arrow crossing one block. For a paste or a markdown-cleanup apply that
lands many rows away, the first one-row travel completes, the target is still unpainted, the next
frame starts another one-row travel, and the cycle repeats until the reveal deadline expires. The
reader saw several micro-corrections and sometimes a caret still outside the viewport.

Two smaller freshness problems lived in the same pass. A captured row set from a previous scroll
offset could start a new correction while a travel or landing was already moving, and an in-flight
landing tween could be re-measured and retargeted/cancelled by intermediate frames. The
`unpainted_row_landing` index landing was still present but only reached after the estimate declined.

Separately, mouse drag selection in the Cmd+P Spotlight input did not extend the selection. The
Spotlight card uses `.occlude()` (GPUI `HitboxBehavior::BlockMouse`), so GPUI's hit test stops at the
card and the root div's `on_mouse_move` / `on_mouse_up` handlers never see events over it. The input
div only had `on_mouse_down`; the sidebar global search worked because the root handlers saw its
events. Click, double/triple click, Shift-click, arrow keys and clipboard routing were otherwise in
place, but a drag could not extend the selection.

## Decision

**Keep one reveal rule; choose the estimate only for an adjacent unpainted row and wait for stale
or in-flight geometry. Service search-field pointer input at window level.**

- **D1 — adjacency separates estimate from landing.** `unpainted_row_is_adjacent(target_ix, window)`
  is true only when the target is the next block below `window.last_ix` or above `window.first_ix`
  of the visible painted window. The one-row `editor_unpainted_reveal_travel` estimate is used only
  for that case (arrow crossing one row) and remains a first step corrected by the next frame's
  measurement. A farther unpainted target takes `unpainted_row_landing` against the fully visible
  window and `request_animated_editor_reveal` once, exactly as ADR-0156 intended.
- **D2 — never decide from stale or in-flight geometry.** The non-tall reveal path checks
  `editor_pointer_rows_are_current()` before using a measured row or starting an estimate; a stale
  capture waits a frame (`Moved` while a travel for this line is in flight, otherwise
  `Unresolved`). `editor_reveal_landing_in_flight()` detects a queued or running landing tween and
  answers `Moved` without re-measuring or retargeting it, so a far jump stays one animation.
- **D3 — the measured rule is unchanged.** A painted row with a current capture still uses
  `minimal_reveal_scroll_delta` and `request_animated_editor_reveal_delta`; a travel on the same line
  is retargeted by fresh measurement, a travel on another line adds its distance, and a zero
  measurement settles it. Tall blocks keep the shaped sub-row pass.
- **D4 — search-field pointer servicing is a window listener.** `install_search_input_pointer_events`
  registers `MouseMoveEvent` and `MouseUpEvent` listeners with `window.on_mouse_event` from the
  search input canvas paint closure. The listeners see every mouse event regardless of which hitbox
  is hovered, call the same `update_search_input_drag` / `end_search_input_drag` used before, and
  are no-ops unless a search-field press set the drag anchor. Both the sidebar global search and the
  Spotlight input install the same listener, so one rule services both surfaces. The root handlers
  remain as a safety net.
- **D5 — the debug bridge can drive paste and drag.** `paste {text}` calls
  `paste_editor_clipboard` with a temporary clipboard item and restores the previous item;
  `drag {from_x, from_y, to_x, to_y}` dispatches mouse move, press, moves with the left button held
  and release. `state.spotlight` reports `selection {start, end, reversed}`, `caret`, `drag_anchor`
  and `input_bounds` in UTF-16 units / painted logical positions. The closed wire vocabulary and
  parse tests cover the new fields and refusals.

## Alternatives considered

- **Revert to the pre-123 edit path entirely (margin rows + coarse pass).** Rejected: it restores
  the split between typing and arrow reveal that iteration 123 removed and that the reader asked
  to unify; the defect was the far-target estimate, not the shared rule.
- **Use the one-row estimate for every unpainted target and stop when the deadline expires.**
  Rejected: it keeps the micro-jerks and can finish with the caret off screen.
- **Always land by index for unpainted targets, including adjacent rows.** Rejected: an adjacent
  arrow crossing would snap a whole block or tween through source lines instead of the one-row
  correction that matches the reader's key step.
- **Add `.on_mouse_move` to the Spotlight input div instead of a window listener.** Rejected:
  element move listeners require the pointer to stay over the element's hitbox; dragging past the
  field edge would stop extending the selection. The window listener also works for both search
  fields with one helper.
- **Put Spotlight input handling behind a dedicated modal dispatch tree.** Out of scope and much
  larger; the debug bridge still uses the same window dispatch path.

## Consequences

- A far paste or cleanup apply starts **one** animated index landing and settles on the caret row;
  a local crossing still travels one row and corrects itself on the next measured frame. No path
  moves the viewport more than once per reveal decision.
- Drag selection in Spotlight extends forward and backward, clamps at the field ends, and releases
  cleanly; click, double/triple click, Shift-click, arrows, Home/End and Cmd+C/V/X/A keep their
  existing routing. Sidebar search drag benefits from the same listener.
- `tests.rs` pins `an_unpainted_row_uses_the_one_row_estimate_only_when_it_is_adjacent`; the live
  debug bridge verified a 120-line paste as one landing tween (0 → 54 → 85 → 98 → 102, ~117 ms) with
  the caret row 558–587 inside the 36–673 viewport, and a Spotlight drag as `selection 1..9 reversed`
  with the caret at 1.
- Source-audit guard `PY124A` pins the adjacency helper, the in-flight/stale gates, the window
  pointer listener and the new bridge/probe commands.
