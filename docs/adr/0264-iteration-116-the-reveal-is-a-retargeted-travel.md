# ADR-0264: the caret reveal is a retargeted travel, not a queue of tweens

**Status:** accepted
**Date:** 2026-11-22
**Iteration:** 116 (third correction pass)

## Context

ADR-0263 made keyboard navigation land on a row index and gave the shaped sub-row correction a
one-shot pixel tween. The reader's next report was precise: the crossing was stable, but **almost
never animated**. Pressing `↓` past the fold mostly jumped; going `↑` animated only the first
crossing and then snapped on every later one.

Two separate mechanics produced that.

**Every press restarted a nine-frame tween.** The pixel correction was a queued
`EditorScrollRequest` started by the pump (or the key handler), and a new press called
`cancel_editor_scroll_tween` first. At a repeat interval under the tween's own 126 ms, each press
cancelled the previous travel after two or three of its nine frames — so the eased curve never ran
past its fastest part, and the next press started a fresh curve from wherever that left the
viewport. That is the "jerk": a few fast frames, a reset, a few fast frames. A guard that dropped a
request when the running distance was within a pixel of it made a press disappear entirely.

**An upward crossing has no painted row to measure.** gpui's list renders items from its logical top
forward and paints an overdraw band only *below*; the leading overdraw is measured but never
rendered. So a block entirely above the viewport has no captured bounds at all —
`target_row` is `None` — and the reveal fell back to an index landing. A landing is a source-line
target, and its first frame resolves to the block boundary, which is the whole distance: the upward
crossing was instantaneous on every press except the one that happened to measure a partially
visible row.

## Decision

**The reveal is one travel that outlives an individual request.** `EditorRevealTravel` holds the line
being revealed, the signed pixels still owed, and its tween generation. A driver loop applies
`reveal_travel_step(remaining)` — 40% of the remainder every 14 ms — and drops the travel once it is
within half a pixel. That is the same ~126 ms the page turn takes, and it converges regardless of how
the distance was arrived at.

**A request retargets rather than replaces.** The caret's line is what tells the two kinds of request
apart, and `retarget_reveal_travel` states the rule:

- the same line — the deferred reveal pass re-asking. Its distance is a fresh measurement of what is
  still owed, so it **replaces** the remainder;
- another line — a new arrow press. That caret is one row further, so its distance **adds** to what
  is left.

A held key therefore produces one continuous motion, at whatever cadence the platform repeats at, and
a press is never dropped for being the same size as the one before it.

**An unpainted row is estimated from the nearest painted one.** When the caret's row has no captured
bounds, the reveal travels one **measured** row of the direction of travel — the top visible row going
up, the bottom visible row going down. That estimate decides the first step only: the frame after the
row is painted measures the exact remainder and replaces it, so an estimate that is off by a few
pixels is corrected rather than accumulated. If nothing was painted at all, the index landing is still
the fallback, because it needs no pixels.

**A frame that cannot measure keeps the collapse going.** When the captured rows belong to an older
scroll offset, the reveal answers `Moved` while a travel for its line is in flight. Answering
`Unresolved` would keep the request alive but let the motion stop between frames.

## Alternatives

- **Lengthen the tween so a press cannot outrun it.** Rejected: it changes the feel of every other
  animated scroll, and a slower key repeat still cuts it.
- **Keep the per-press tween but let it finish before the next one starts (a real queue).** Rejected:
  the viewport would lag a held key by the queue's depth, and the reader explicitly wants the caret
  and the viewport to move together.
- **Make the list render its leading overdraw too.** Rejected from the app: the overdraw setting
  exists to bound shaping, and rendering two extra rows per frame to estimate a one-row travel costs
  more than estimating from a row that is already painted.
- **Always land by index for navigation.** Rejected again: that is the snapping behaviour this ADR
  exists to remove. A landing names a block boundary and has no sub-block frames.

## Consequences

- Every crossing is animated in both directions, at every repeat cadence the probe could produce
  (45–80 ms between presses): the live probe sampled the viewport during a burst and saw the travel's
  remainder fall monotonically (`10.4 → 3.8 → 1.4 → 0.5` px) with the position changing every frame
  and no stall longer than one 14 ms tick. The caret row stayed exactly at the viewport edge
  (`743..772` going down, `72..101` going up).
- Edits keep the raw sub-row `scroll_by`: a character typed under the caret is a correction, not a
  travel, and animating it would flicker.
- The travel is cancelled by the same generation every other animated scroll uses, so a manual
  gesture, a page turn or a mode switch still takes the viewport over immediately.
- The upward estimate can be wrong by the difference between two rows' heights. It is visible only as
  the first step of that crossing, and the exact measurement replaces the remainder on the next
  frame.
