# ADR-0129: Iteration 86 second — a table claims a horizontal gesture in the capture phase, and the axis is decided by dominance

- Status: Accepted
- Date: 2026-10-20
- Supersedes: **ADR-0127**, the paragraph

  > - **A wheel with a horizontal delta moves it; a vertical wheel is left alone.** `on_scroll_wheel`
  >   is attached only when `table_overflow > 0.0`, ignores `delta == 0.0` without stopping
  >   propagation, and otherwise calls `stop_propagation` and writes the new offset. Without the early
  >   return a trackpad's vertical gesture over a wide table would be swallowed and the note would
  >   become unscrollable past that table.

  Everything else in ADR-0127 stands: the frame clips, the strip slides, the offset is one number per
  table keyed by `table.group`, and it is clamped on read.

## Context

The reader, testing on a MacBook trackpad:

> странное поведение обработчиков пролистывания — не понятно листаем вниз или в бок — листается
> одновременно и вся страница и блок

Both the note and the table moved on one gesture, so neither direction was predictable. The first cut
of ADR-0127 had exactly the defect the reader describes, for two independent reasons.

**1. The test was "did the delta have an x", not "which way is the gesture going".** A trackpad gesture
is never one axis: a swipe meant to go down carries a few pixels of horizontal wobble. `delta.x != 0`
is true for almost every event, so the table took gestures that were plainly vertical, and the note
scrolled at the same time because nothing had stopped it from doing so.

**2. A `stop_propagation` from inside a `List` cannot stop the list.** This is the part that makes the
first part unfixable by tuning: the ordering is structural.

`List::paint` in gpui 0.2.2 does two things in this order:

```rust
// list.rs:1059 — paint()
window.with_content_mask(Some(ContentMask { bounds }), |window| {
    for item in &mut prepaint.layout.item_layouts {
        item.element.paint(window, cx);          // ← the rows register their listeners here
    }
});
…
window.on_mouse_event(move |event: &ScrollWheelEvent, phase, window, cx| {   // ← and the list here
    if phase == DispatchPhase::Bubble && hitbox_id.should_handle_scroll(window) {
        list_state.0.borrow_mut().scroll(&scroll_top, height, pixel_delta, …)
    }
});
```

and `Window::dispatch_mouse_event` runs the bubble phase in **reverse** registration order:

```rust
for listener in mouse_listeners.iter_mut().rev() {
    listener(event, DispatchPhase::Bubble, self, cx);
    if !cx.propagate_event { break; }
}
```

So the list's listener — registered *after* every row it contains — runs *before* every row. A row's
`on_scroll_wheel` is invoked after the note has already moved, and its `stop_propagation` can only
stop listeners that were registered later still. **No amount of delta arithmetic in a row handler can
prevent the list from scrolling.**

## Decision

**The table claims the gesture in the capture phase, and it claims it only when the horizontal
component dominates and the table can still move that way.**

- **Capture, not bubble.** `Window::dispatch_mouse_event` runs the capture phase **forwards**, before
  the bubble phase, and skips the bubble phase entirely when a capture listener stops propagation.
  Registration order within capture is paint order, so a row's listener comes before the list's. This
  is the only phase in which a list row outranks the list that contains it, and it is the mechanism
  gpui itself documents for `HitboxBehavior::BlockMouse` ("this behaves the same as registering a
  bubble-phase handler for every mouse event type … `cx.stop_propagation()`").
  The listener is registered from a `canvas` paint closure, which is the app-level way to get a
  `&mut Window` at paint time; `Canvas` inserts no hitbox, so it cannot block clicks or selection in
  the cells underneath.

- **The axis is decided by dominance, and a tie goes to the page.** `|dx| <= |dy|` means the gesture
  is vertical — the table leaves the event untouched. This is the same rule gpui applies inside its own
  scroll containers (`Style::allow_concurrent_scroll` is off by default and picks the dominant axis of
  a diagonal gesture), so a table behaves like any other gpui scrollable rather than inventing a rule.

- **A gesture the table cannot obey is handed back.** At the left edge a further leftward gesture
  would move nothing, so it is not claimed and the note scrolls. Swallowing it would leave the reader
  unable to scroll the note while the pointer is over a wide table.

- **The claimed offset is clamped before it is written**, by the same `clamp_table_scroll` ADR-0127
  put on read — so a fast swipe cannot park the row past its last column.

- **A line-based delta is converted with the window line height.** The first cut passed `px(0.0)` to
  `ScrollDelta::pixel_delta`, which multiplies a `Lines` delta by zero: a tilting mouse wheel produced
  no movement at all. gpui's own listener passes `window.line_height()`, and so does this one.

All of it is one pure function, [`table_wheel_claim`](../../crates/app/src/ui/window/table_layout.rs),
which answers `Take(offset)` or `Leave` — so "does the table want this event" is testable without a
window, and "did the table take it" is the single condition under which the app calls
`stop_propagation`.

## Consequences

- **One gesture, one scroller.** A sideways swipe moves the table and the note stays still; a downward
  swipe moves the note and the table stays still. The reader can tell which way they are scrolling
  before the gesture ends, which was the whole report.
- **The table is reachable and so is the note.** At the horizontal edges the gesture falls through, so
  a note with a wide table can still be scrolled with the pointer over that table.
- **The claim is per event, not latched per gesture.** A gesture that starts vertical and becomes
  horizontal changes owner mid-swipe. That is deliberate — it matches gpui's own per-event dominance
  rule, and latching would need state that outlives the frame for a behaviour nobody has asked to be
  sticky.
- **A diagonal swipe moves less than it used to.** Half of its travel is now discarded instead of
  being applied to both axes. That is the point: the previous behaviour applied it to both and looked
  like two scrollers fighting.
- **The handler is registered only while the table overflows.** A table that fits has no strip
  listener at all, so it costs nothing and cannot interfere with anything.

## Verification

- `a_vertical_gesture_with_horizontal_noise_belongs_to_the_page` — the reader's gesture in its
  smallest form: 2 px of x with 40 px of y is the page's; 40 px of x with 2 px of y is the table's.
- `a_table_leaves_the_gesture_alone_when_it_has_nowhere_to_go` — the tie rule, both edges, a table
  that does not overflow, and a pure vertical wheel.
- `a_claimed_gesture_is_clamped_to_the_travel_that_is_left` — including NaN and infinite deltas, which
  must not produce a `Take`.
- The audit guard *Iteration 86 a table claims a horizontal gesture in the capture phase* pins the
  capture phase, the absence of a bubble handler in `editor_render.rs`, the dominance and tie
  comparisons, the edge hand-back, and that `stop_propagation` is inside `if claimed`.
- Probed by mutation: `<=` → `<` in the dominance test, and `DispatchPhase::Capture` →
  `DispatchPhase::Bubble`, each turn that guard red.
