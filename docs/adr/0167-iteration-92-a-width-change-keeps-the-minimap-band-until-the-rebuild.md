# ADR-0167: Iteration 92 — a width change keeps the minimap band until the rebuild

- Status: Accepted
- Date: 2026-10-22
- Supersedes: the clearing clause of ADR-0081 ("a width change re-models the minimap in the same
  frame") that required `self.minimap_snapshot = None;` on a column change.

## Context

The editor's list is remeasured after a width change, but the rows themselves were shaped at the
previous width. The old frame therefore kept the old wrap until an unrelated repaint: measured
reflow latency was 555 ms on widening, 184 ms on narrowing, and about 230 ms on a sidebar toggle.

The minimap snapshot is also built from a wrapped row model. Iteration 81 cleared it on any column
change and dispatched a rebuild. That removed the stale band, but the position indicator disappeared
for one frame on every sidebar toggle, fullscreen transition and window drag. The reader reported
the blink, not the snapshot being briefly one row off.

## Decision

**Reconcile the painted editor width at paint time, and keep the old minimap band until the rebuilt
snapshot arrives.**

- `EditorSurface::render` paints a reconciliation canvas. It compares the width the rows were
  shaped at with the width the surface actually had this frame, and requests exactly one follow-up
  frame on a mismatch. The same comparison covers the list's measured-row wrap width, so the
  scrollbar extent catches up in the same breath.
- The editor scrollbar suppresses its "content fits" answer on the frame that just remeasured for a
  width change: a zero maximum offset on that frame means "not measured yet", not "fits", and
  interpreting it as the latter was what made the thumb vanish.
- On a **document** change the minimap snapshot is cleared. On a **column** change it is kept on
  screen while the rebuilt snapshot is dispatched immediately. The painter clamps the band into the
  snapshot it is given, so an old row model still places the marker honestly for the one frame the
  worker needs.
- The 400 ms debounce remains for typing, where the next keystroke is about to make a snapshot
  obsolete.

## Consequences

- Reflow is correct at the first observable probe sample (about 92 ms round trip) after the width
  changes; the old 180–555 ms stale window is gone.
- The minimap band stays painted through toggles, fullscreen and resizes. A snapshot may be one
  width behind for a frame, which is a lower cost than a band that blinks.
- The audit guard was rewritten to pin the new rule: clear on document change, never clear on a
  column change, dispatch a rebuild immediately on either.
