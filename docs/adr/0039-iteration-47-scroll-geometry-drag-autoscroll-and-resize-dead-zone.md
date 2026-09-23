# ADR-0039: Iteration 47 scroll geometry, drag-selection autoscroll, Read Aloud highlight continuity and the sidebar resize dead zone

- Status: Accepted
- Date: 2026-09-23

## Context

Four field reports arrived together. Three of them were geometry/ownership defects in the editor
chrome; the fourth was a state-machine defect in Read Aloud. They are recorded in one ADR because
they were diagnosed and repaired as one iteration and they share one theme: **a quantity that two
code paths compute from two different sources will flicker, and a quantity that nobody owns will
never be recomputed at all.**

### 1. The minimap marker and the scrollbar thumb jerked while the wheel was turning

The editor exposes two ways to describe the same scroll position:

- `editor_scrollbar_units` — a *stable* estimate in source-line units, derived from
  `logical_scroll_top()` and a constant `EDITOR_SCROLL_FALLBACK_ROW_HEIGHT`. Always available.
- `editor_scrollbar_observed_units` — the *measured* geometry, derived from the row bounds GPUI
  captured during the previous completed prepaint (`editor_pointer_rows` /
  `editor_pointer_rows_offset`). Available only when the capture is known to describe the current
  scroll offset.

The second one was gated on `rows_are_current`, and returned `None` whenever the capture was one
frame behind. That gate is self-defeating on exactly the gesture it was meant to serve: a wheel
event is applied by GPUI **during the paint phase**, after the frame's render has already sampled
`logical_scroll_top()`. So on essentially every frame of a wheel gesture the capture is one frame
stale, `rows_are_current` is false, and the observed path returns `None`.

Both consumers — `scrollbar_metrics(ScrollbarKind::Editor)` and `minimap_viewport_rows` — then fell
back to the stable estimate. On the next frame the capture happened to match, so they switched back.
The result was a thumb and a minimap marker that alternated between two formulas frame by frame:
the brief "jerk / collapse" of both the position and the height that the report described.

The bug was not that the observed path was stale. It was that a one-frame-stale measurement is
perfectly good for *position* (imperceptible lag, far better than a constant-metric guess) and only
unsafe for one specific claim: "the last row is fully visible, so the thumb belongs at the end of
the track". Gating the whole observation on freshness threw away the good part to protect the one
part that needed protecting.

### 2. Dragging a selection past the viewport edge did not scroll

`on_mouse_move` resolved the pointer to a row with `editor_pointer_row_for_point`, which returns
`None` for any point outside the painted rows. Outside the viewport there was therefore no
selection update *and no scroll*: the selection simply stopped at the edge and the user had to
release, scroll, and re-drag. Nothing in the codebase ever owned an autoscroll timer.

### 3. The yellow Read Aloud highlight disappeared and only a restart brought it back

The render gate for the spoken-segment background was, in effect:

```text
read_aloud.is_audible() && plan.revision == document_revision && ...
```

`SpeechPlan` is immutable and revision-bound (ADR-0035). When the user edits a document that is
being spoken, the host raises the edit-continuity prompt. "Update & Continue" rebuilds the plan at
the new revision, so the gate keeps matching. **"Keep Old Text" deliberately keeps the old plan** —
which is the correct behaviour, because the audio the user chose to keep was synthesised from the
old text. But the document's revision has already advanced, so `plan.revision == revision` is false
from that moment on, for the rest of the session. The worker keeps playing the old plan correctly
(so "playback and skip stay correct", exactly as reported), and only the highlight vanishes. Nothing
re-evaluates the gate, because nothing else changes — hence "restart the whole program".

### 4. Pressing the sidebar resize border activated a tree row

The sidebar resize affordance was a 5 px-wide hit area straddling the sidebar's right border. Tree
rows (and the Flat list rows) act on **mouse-down**, not on click, so a press intended to start a
resize landed on whichever row sat under the cursor and opened a file. The band was also narrow
enough that the border itself was a coin flip.

Two follow-ups were reported against the first fix and are part of the same decision:

- **The pointer still showed the text caret on the band.** The band did set
  `CursorStyle::ResizeLeftRight`, but a `cursor()` on a `div` is a hitbox-scoped request and GPUI
  resolves the pointer cursor from the *last painted hovered* request. The editor surface is painted
  after the sidebar, so its `IBeam` won on the half of the band that lies outside the sidebar — which
  is exactly where a hand reaches for the seam. The band highlighted (its hover group worked) while
  the cursor stayed a caret.
- **A right-click pinned a highlight to the pressed row.** The row background was
  `if active { BG_SELECTED } else if selected { BG_HOVER }`, with
  `selected = vault.selected_node == Some(id)`. `selected_node` is set on *every* row press,
  including the right-click handler, so a right-click left the row wearing `BG_HOVER` until the next
  press — and so did a left-click on a folder or an image, neither of which is ever `active`.

### 5. The sidebar row highlight is not a selection state

`vault.selected_node` is a *functional* selection: `begin_rename_selected` and the context-menu
actions use it as the target of the next file operation. It was also being used as a visual state,
which is what made a press leave a permanent highlight. The two roles are separated here: the fixed
background is the active tab's file and nothing else.

## Decision

### One authority per quantity, and freshness gates only the claim that needs it

Introduce `EditorScrollbarFrameUnits` and resolve every editor scroll-chrome frame through
`editor_scrollbar_frame_units`:

```rust
struct EditorScrollbarFrameUnits {
    total_units: f32,
    visible_units: f32,
    top_units: f32,
    at_real_bottom: bool,
}
```

- **Extent** (`visible_units`) always comes from the stable source-line estimate. It must not
  change under a wheel gesture, and the constant-metric estimate is the only source that cannot.
- **Position** (`top_units`) always comes from the observed capture when one exists, stale or not,
  and only falls back to the stable estimate when no capture exists at all. A one-frame-old
  measurement is one frame of lag; two alternating formulas are a visible flicker.
- **The end-of-document claim** (`at_real_bottom`) remains gated on `rows_are_current`, because a
  stale capture describes where the viewport *was*. Trusting it would snap the thumb to the track
  end while the document still had scrollable distance left.

`editor_scrollbar_observed_units` no longer returns `None` for a stale capture; it reports the
position unconditionally and computes `last_item_fully_visible && rows_are_current` for the flag.
Both `scrollbar_metrics(ScrollbarKind::Editor)` and `minimap_viewport_rows` consume the resolved
frame, so the thumb and the marker cannot disagree about position or height.

### Drag-selection edge autoscroll is owned by the gesture

`EditorDragAutoscroll { velocity, pointer, generation }` is stored on the window and driven by a
`cx.spawn` + `Timer::after(EDITOR_DRAG_AUTOSCROLL_TICK)` loop. `editor_drag_autoscroll_step` is a
pure function of `(pointer_y, viewport_top, viewport_height)`:

- Outside the band: `None` (no scroll).
- Inside a band of `min(EDITOR_DRAG_AUTOSCROLL_BAND, viewport_height / 2)` at either edge: a signed
  velocity ramping linearly from 0 at the inner edge to `EDITOR_DRAG_AUTOSCROLL_MAX_STEP` at the
  viewport edge. The band is clamped to half the viewport so a short editor still has a live middle.

`editor_pointer_row_for_selection` replaces the `None`-returning lookup for selection purposes: it
resolves the nearest painted row when the pointer is outside the band, so the selection anchor
follows the pointer even while the pointer is off-viewport. The loop re-extends the selection from
the remembered pointer each tick, stops itself at the document edge, and is stopped by every
mouse-up / up-out path, by `begin_editor_selection`, and by `end_editor_selection`. Starting an
autoscroll is a manual scroll, so it also calls `disable_read_aloud_follow_for_manual_scroll`.

The gesture owns the timer through `editor_drag_autoscroll_generation`: a new drag increments the
generation, and a tick whose generation no longer matches exits without scrolling. A stale timer
cannot move a viewport that a later gesture has taken over.

### Read Aloud highlights an explicitly accepted stale revision

`read_aloud_highlight_for_revision(plan, accepted_stale, document_id, revision)` is the single
predicate:

```text
plan.document_id == document_id
    && (plan.revision == revision || accepted_stale == Some((document_id, revision)))
```

`read_aloud_accepted_stale_revision` records the (document, revision) pair the user explicitly chose
to keep speaking when they answered "Keep Old Text". Accepting it is not a loosening of the plan's
immutability: the plan still describes the audio that is playing, and the highlight still only
appears for the document and revision the plan actually belongs to. What changes is that a *later*
edit still withdraws the highlight until the user answers the new prompt — a stale acceptance never
generalises to a revision the user has not seen.

### The sidebar resize band owns the pointer cursor, on hover as well as during the drag

`.cursor(CursorStyle::ResizeLeftRight)` on the band is a **hitbox-scoped** request, and GPUI resolves
the pointer cursor from the *last painted hovered* request. The editor surface is painted after the
sidebar, so the editor's `IBeam` wins on the half of the band that lies outside the sidebar — which
is where a user naturally grabs the seam. The band therefore appeared highlighted (its hover group
worked) while the pointer still showed the text caret.

`sidebar_resize_hovered` is tracked with `on_hover` on the band, and
`sidebar_resize_owns_cursor()` is `sidebar_resize_active || sidebar_resize_hovered`. While it is
true, a zero-size `canvas` child of the band calls `window.set_window_cursor_style(ResizeLeftRight)`.
A window-level style is the one request that overrides every hitbox-scoped one, so it wins
regardless of paint order. Driving it from the band's own hover state rather than from the pointer's
position keeps an occluding overlay in charge: a modal that blocks the band clears the hover, and
the cursor with it.

### A sidebar row's fixed background belongs to the active tab only

The tree and flat rows rendered:

```text
if active { BG_SELECTED } else if selected { BG_HOVER }
```

`selected` was `vault.selected_node == Some(id)`, and `selected_node` is set on every row press —
including the right-click handler. A right-click therefore left a row wearing `BG_HOVER` until the
next press, and clicking a folder or an image did the same, because neither is ever `active`.

Both branches are removed. The row background is `BG_SELECTED` for the file of the active tab and
nothing otherwise; the transient highlight is the existing `hover` style. `vault.selected_node` is
untouched and stays what it always functionally was — the target of rename/delete — but it is no
longer a visual input, so it cannot outlive the gesture that set it.

### The sidebar resize band straddles the border and suppresses row presses

`SIDEBAR_RESIZE_GRAB_WIDTH` (11 px) is centred on the border with `SIDEBAR_RESIZE_GRAB_OUTSIDE`
(4 px) of it outside the sidebar, so the band is reachable from both sides of the seam.
`#sidebar-resize-handle` is a named hover group (`SIDEBAR_RESIZE_GRAB_GROUP`) that calls
`cx.stop_propagation()` on mouse-down and contains a `#sidebar-resize-indicator` child: a 1 px
accent line, invisible until the group is hovered or `sidebar_resize_active` is set.

Belt and braces: the tree-row and Flat-row mouse-down handlers both return early while
`this.sidebar_resize_active`, so even a press that reaches a row through some other path cannot
begin a drag-candidate or a rename while a resize is in flight.

### The band is a dead zone for hover, not just for presses

Widening the band left a second-order defect: the band's hitbox does not block the hitboxes behind
it, so a row under the seam kept its `hover` background while the pointer was on the band — and
because the band and the row were both hovered, moving along the seam made that highlight flicker.

The band now carries `block_mouse_except_scroll()`. `Window::hit_test` records
`hover_hitbox_count` at the first hitbox with `HitboxBehavior::BlockMouseExceptScroll`, and
`HitboxId::is_hovered` only consults ids below that count — so nothing behind the band (tree rows,
flat rows, the toolbar, the footer, and the root itself) is hovered while the pointer is on the
seam. `BlockMouseExceptScroll` rather than `occlude()`: a full block `break`s the loop and would cut
the wheel off from the list behind the seam.

Blocking the root has a consequence the band has to absorb: the root's `on_mouse_move` is where
`update_sidebar_resize` used to live, and the root is behind the band. The band therefore carries its
own `on_mouse_move` → `update_sidebar_resize`; the root keeps the case where the pointer has outrun
the band and is no longer over it. No release handler is needed on the band, because the root's
`on_mouse_up_out` is a *capture*-phase listener gated on the hitbox **not** being hovered — it fires
for a release over the band, so the existing release cleanup still runs exactly once.

## Consequences

- **No new dependencies, no persisted-state change, no document-format change.** Every change is
  inside `crates/app/src/ui/window.rs`.
- **The scrollbar and minimap can no longer disagree**, because there is one resolver and both
  consumers call it. A future third consumer must use it too; the audit pins the function's
  existence and its two call sites.
- **The thumb's position may be up to one frame stale during a wheel gesture.** This is the
  deliberate trade: one frame of lag on a continuous gesture is invisible, whereas alternating
  authorities were not. The end-of-track snap is explicitly excluded from that trade.
- **Autoscroll is bounded and self-stopping.** It stops at the document edge, on every mouse-up
  path, and when a new selection begins. It cannot outlive its gesture.
- **A Read Aloud highlight can now survive one edit** — but only the edit the user answered. The
  prompt is not weakened: a second edit re-raises it and the highlight withdraws again.
- **The resize seam is 11 px wide.** That is wider than the visual border, and it is deliberate: the
  affordance is a target, not a decoration. The indicator line only appears on hover or during a
  drag, so the extra width is not visible in the resting UI.
- **The resize cursor is promoted to a window-level style, not applied to a hitbox.** That is the
  only request shape that beats the editor's text cursor wherever the band overlaps it. The promotion
  is driven by the band's own hover state, so an overlay that blocks the band clears it; the cost is
  that a pointer which leaves the window while over the band can keep the resize cursor until the
  next mouse move, exactly as the indicator line already behaves.
- **The band blocks hover, so the gesture it blocks has to move with it.** `update_sidebar_resize` is
  now driven from the band as well as from the root. A future handler that must run while the pointer
  is on the seam belongs on the band, not on the root — the root is not hovered there.
- **Wheel scrolling over the seam still works**, because the block is
  `BlockMouseExceptScroll`. A tree drag released exactly on the seam cancels rather than drops: the
  row's `on_mouse_up` is blocked there, and the root's capture-phase `on_mouse_up_out` clears
  `tree_drag` instead.
- **`vault.selected_node` is no longer a visual input.** It remains the rename/delete target. A
  future row decoration that wants to show "the node the next file operation applies to" has to say
  so explicitly; it cannot ride on the background any more.
- **Known limitation.** The report also said a restart was needed. The highlight gate explains the
  vanishing highlight, but it does not by itself prove that `ReadAloudState::stop()` tears the
  worker down cleanly enough to rule out a second, independent defect in the stop/start path. That
  is recorded as an open question for the next iteration rather than claimed as fixed.

## Verification

- `crates/app/src/ui/window.rs` gains five tests:
  `read_aloud_highlight_follows_the_plan_and_an_explicitly_accepted_stale_revision`,
  `editor_scrollbar_frame_units_never_alternate_authorities_during_a_wheel_gesture`,
  `editor_scrollbar_frame_units_withhold_a_stale_document_end_claim`,
  `drag_selection_resolves_the_closest_row_outside_the_painted_band` and
  `drag_selection_autoscroll_ramps_from_the_viewport_edges`.
- `scripts/source-audit.sh` gains Iteration-47 guards pinning the single-authority resolver, the
  removal of the whole-observation freshness gate, the highlight predicate, the autoscroll ownership,
  the resize dead zone, the window-level cursor promotion, the hover block with its band-side
  `update_sidebar_resize`, and the active-file-only row background. The row-background guard slices
  `render_tree` and `render_flat_files` out of the source and asserts on each that `selected_node` is
  not read, that the `BG_SELECTED` branch survives and that the `BG_HOVER` hover style survives. The
  two guards added after the first report were proved non-vacuous by injecting their regression,
  confirming the guard fails, and restoring the file byte-for-byte
  (`/tmp/it47_guard_probe.py`).
- Manual: wheel-scroll a long document and watch the thumb and the minimap marker hold one position
  per frame; drag a selection past the top and bottom edges and confirm it scrolls and keeps
  extending; start Read Aloud, edit the document, choose "Keep Old Text" and confirm the yellow
  highlight stays on the spoken segment; drag the sidebar seam and confirm no file opens, no sidebar
  row or control lights up while the pointer is on the seam, the resize itself tracks the pointer
  across the seam, and the pointer shows the left-right resize arrows on both sides of it; right-click
  a tree row and a flat-list row and confirm neither keeps a highlight, while the file open in the
  active tab stays highlighted.
