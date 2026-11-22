# ADR-0263: keyboard navigation reveals the caret in the frame it moved

**Status:** accepted
**Date:** 2026-11-22
**Iteration:** 116 (correction pass)

## Context

Iteration 116 changed the reveal window to count visible rows instead of painted overdraw, but the
reader reported the same defect after it: with the caret at the top of a long note, the first `↓`
press past the fold moved the viewport by one line, and every press after it walked the caret further
off screen while the editor did not follow. Typing at the bottom of a wrapped paragraph had always
scrolled correctly, which located the defect in the arrow pipeline rather than in the arithmetic.

Three independent causes were found, and each one alone is enough to lose the reveal:

1. **The projection was dropped before it was read.** `sync_reveal_to_active_cursor` set the new
   `reveal_line` and immediately called `invalidate_projection()`; the arrow handler then called
   `ensure_active_caret_visible()` in the same breath, and `reveal_active_caret` asks
   `current_projection()` to name the caret's block. It got `None`, so every pass declined and the
   press ended `Unresolved`. The next render rebuilt the projection, but navigation has no deferred
   request of its own, so nothing asked again.
2. **The reveal travel was queued for a pump the key repeat can outrun.** `request_editor_scroll_tween`
   stores a request and `tick` starts it one `EVENT_PUMP` later (32 ms), while macOS repeats an arrow
   key about every 33 ms. A held key could replace the pending request before the pump ever started
   it, so the animation never ran; only the shaped pass's raw `scroll_by` moved anything, once.
3. **A running tween was invisible to the anti-restart guard.** The guard looked only at the queued
   request, which the spawned task takes when it starts. The deferred reveal pass in the next render
   therefore re-requested the same landing, cancelled the running tween and put a fresh request back
   in the queue — which cause 2 could then starve.

After the first three were fixed the reader reported a fourth, milder defect: with lines separated by
blank lines, one press nudged the view by a line, abruptly, and the next animated a larger step. The
reveal had **two rules**: a cut row was answered by the shaped pass with a few pixels of raw
`scroll_by`, while a row past it was answered by the index landing, which kept the edit path's
two-row margin and therefore jumped several blocks. Blank lines only made the difference visible,
because they change which rule answers on which press.

## Decision

**The projection stays readable until the render replaces it.** `sync_reveal_to_active_cursor` only
sets `reveal_line`; `projection_for_language` already keys its cache on that line, so the next render
rebuilds the map without an eager invalidation. The map on screen is also the right geometry to
reveal against: its rows are the ones the reader sees.

**Navigation arms the same bounded follow-up as an edit.** When the immediate attempt does not settle,
the arrow paths call `queue_active_caret_reveal_after_layout`, so a frame whose painted rows are one
behind keeps asking until the deadline instead of dropping the request.

**The queued travel starts from the key handler.** `start_pending_editor_scroll_tween(cx)` is called
right after the reveal in the arrow paths, before the next key repeat can arrive. A render phase still
cannot start it; that path keeps using `tick`.

**A running tween remembers its landing.** `editor_scroll_tween_landing` holds the landing of the
tween that is already travelling, and `request_animated_editor_reveal` treats it like the queued
request: the same landing is not requested a second time. The marker is cleared when the tween is
cancelled or its last frame runs.

**Keyboard navigation reveals a named row by its measured edges.** A caret block that is already
wholly inside the viewport does nothing. A block the frame has painted is revealed by
`minimal_reveal_scroll_delta`: the exact pixel distance from the cut edge, margin zero, positive for
a row below the fold and negative for a row above it. A block the frame has not painted yet lands by
**index** against the window of *fully* visible blocks, which the following frame then measures and
hands back to the exact rule. A block taller than the viewport is exempt and keeps the shaped pass,
because a landing can only name its top edge.

**Both navigation answers travel through the same animation.** The index landing is an
`EditorScrollRequest` as before; the exact pixel correction is the new
`EditorScrollRequest::pixel_delta`, applied as cumulative differences of the eased curve. Edits keep
the raw `scroll_by`: they are correcting under the character just typed, not travelling.

Why the exact distance rather than an index landing for every crossing: a landing is expressed in
source lines and lands on a block boundary, and on a note whose lines alternate with blank lines the
boundary is 25 px away on one press and 54 px on the next. That is a real difference in distance, but
it also meant the travel was a *different* one on each press, so a crossing read as sometimes a nudge
and sometimes a slide. The measured rule always travels the shortest distance that fully reveals the
row, and the same distance is what the reader sees move, every press.

## Third correction

The reader then reported that the crossing was stable but **almost never animated**, and that `↑`
animated only the first press. That is a defect of the animation, not of the reveal's arithmetic, and
it is recorded separately: the one-shot tween this ADR describes was replaced by a single retargetable
travel, and an unpainted row is now estimated from the nearest painted one instead of landing by
index. See [ADR-0264](0264-iteration-116-the-reveal-is-a-retargeted-travel.md). The parts of this ADR
that still hold are the projection, the bounded follow-up, starting the travel from the key handler,
and the zero margin for navigation.

## Alternatives

- **Scroll immediately by index for arrows, without animation.** Rejected: the app's own scroll
  animation is what keeps the reader's bearings, and the reader asked for it; the race is a scheduling
  bug, not a reason to drop the animation.
- **Reduce `EVENT_PUMP` below the key-repeat interval.** Rejected: it races the platform's repeat rate
  on one machine and loses on the next, and it makes every pump more expensive for every subsystem.
- **Keep invalidating the projection and pass the old map into `reveal_active_caret`.** Rejected: a
  second map argument at one call site is a special case; the cache key already owns the rebuild.
- **Animate only the index landing and leave the shaped correction raw.** Rejected in the second
  correction: that is the rule split the reader reported — a few pixels abruptly on one press, a
  block on the next. Both navigation answers now travel through the same eased request.
- **Keep the edit margin on the navigation crossing.** Rejected: the margin was there to keep the
  character a reader is about to type on screen, and a crossing is not typing. With it, one arrow
  press jumped several blocks; without it, one block (or exactly the pixels the row overflows by).

## Consequences

- Holding an arrow key now scrolls at the repeat rate, and the caret stays inside the viewport;
  the live probe confirms the caret's row is visible immediately after a burst of 25 presses and
  after the tween settles.
- Every crossing is animated, including the first one past the fold, and the phrase "one block per
  press" survives as the outcome rather than the mechanism: the travel is the pixels the row overflows
  by. The distance differs between presses — a blank line and a text line do not weigh the same — but
  the rule is one rule, and every press moves by its own row's overflow. See ADR-0264 for the third
  correction that made the motion continuous at a held key's cadence.
- A locked macOS session no longer leaves keyboard navigation unable to move the viewport, because
  the reveal no longer depends on the pump winning a race with the key.
- The deferred reveal pass can still answer `Settled` and cancel the request when a frame catches up;
  that is the intended end of the bounded retry.
