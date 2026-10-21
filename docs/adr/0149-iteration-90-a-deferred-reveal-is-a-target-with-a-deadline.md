# ADR-0149: Iteration 90 — a deferred reveal is a target with a deadline, not a frame countdown

- Status: Accepted
- Date: 2026-10-21
- Supersedes: the frame-budget half of ADR-0143
- Supplements: ADR-0092, ADR-0109

## Context

The reader reported that the caret does not come back into view when it leaves the viewport: after
several `Enter` presses below the fold the view stays put, and the correction arrives roughly **five
line breaks** late.

The reveal is deferred because the frame an edit lands has no layout for the block the edit created.
The deferred request was a **countdown**:

```text
if pending_caret_reveal_precise > 0 {
    if reveal_active_caret(/* after edit */ true) { cancel } else { decrement; … }
}
```

with `CARET_REVEAL_PRECISE_FRAMES = 8`. Iteration 89 had already raised it from four, and its own
comment records the reason ("the budget used to expire before the row had ever been laid out") —
raising the number was the signal that the unit was wrong.

Three defects follow from the shape:

1. `reveal_active_caret` answered a `bool` that meant *"the shaped pass ran"*, not *"the caret is
   visible"*. A frame in which the shaped layout described the previous revision and the painted-row
   capture was at the previous scroll offset returned the same `false` as a frame that genuinely had
   nothing to do, and spent one of the eight.
2. When the count ran out the request was **cancelled**. The next keystroke re-armed it, spent eight
   frames, and gave up again — so the viewport was corrected several keystrokes after the caret had
   left the screen. That is the reported delay in keystrokes, not in pixels.
3. `EDITOR_LIST_OVERDRAW_PX` is 96 px, about five rows: the row the caret sits in is painted well
   before it is visible, so a pass that trusts painted rows can believe it has answered when the
   caret is still below the fold.

## Decision

**The request lives until the caret is settled or a deadline passes, and every frame says honestly
which of the two it is.**

- `pending_caret_reveal_until: Option<Instant>`, set to `now + CARET_REVEAL_BUDGET` (750 ms) when an
  edit queues the reveal.
- `reveal_active_caret` answers `CaretReveal::{Settled, Moved, Unresolved}`:
  - `Settled` — the caret is inside the viewport (a zero delta from the shaped pass, or an unpainted
    row already inside the visible row window);
  - `Moved` — a scroll was issued for this frame;
  - `Unresolved` — no pass could answer: no current shaped layout, no current painted-row capture,
    or a row whose edges say nothing about the caret (a cut row, or one taller than the viewport).
    Previously each of these ended the reveal as though it had succeeded.
- `caret_reveal_keeps_running(answer, waited)` is the rule: a settled caret ends the request
  immediately, a move or an unresolved frame keeps it alive until the deadline.

## Consequences

- The viewport follows the caret on the keystroke that crosses the edge, however many frames the
  layout needs, and it stops the frame after the caret is settled.
- A cut row no longer ends the reveal: it is handed to the shaped pass, which is the only pass that
  knows where inside the row the caret sits, and the request survives long enough to receive that
  answer.
- A document that can never produce the layout stops requesting frames at the deadline instead of
  forever.
- Pinned by `the_deferred_caret_reveal_runs_until_the_caret_is_settled_or_the_deadline_passes`,
  which asserts that an unanswered frame at 150 ms (past the old eight-frame budget) still runs.
