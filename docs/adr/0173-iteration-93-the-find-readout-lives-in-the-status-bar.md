# ADR-0173: Iteration 93 — the find readout lives in the status bar, and `Find` means "next below me"

- Status: Accepted
- Date: 2026-10-22
- Retires: the `#find-count` block of the find panel (iteration 54, kept by iteration 80's bottom
  panel) and the cross-fade that block needed.

## Context

Two things were wrong with the find bar's readout and with its `Find` control.

1. The counter sat in a block beside the fields, inside the panel. That block cost a column of the
   panel's width for a number, and the panel is where the fields live — the reader asked for the
   counter to move down into the status bar, where every other readout in this shell already sits,
   and only while the find bar is open.
2. `Find` (the button) only *revealed* the match the counter named and never moved the index. After
   scrolling, that match was often above the screen, so pressing it appeared to do nothing or jumped
   backwards. The reader asked for it to mean "go to the next match below where I am looking", which
   is what a search button does everywhere else.

The cross-fade existed only because the old block stacked the counter and the message on one surface.
With the readout in the status bar there is no second layer to fade against, so the fade was a
mechanism with nothing to animate.

## Decision

**The find readout is a status-bar line, and the `Find` control is the coarse "next below" gesture.**

- `find.rs::find_status_readout()` answers the counter, the pending word, or the bar's own transient
  message, and `None` when the bar is closed; `render_status` paints it as `#status-find-count`,
  outside the `readouts` gate because it is not a document statistic.
- `find.rs::reveal_find_match` asks the pure, tested `find_next_below(lines, top_line, active_index,
  active_on_screen)` for the first match below the top visible line, and wraps to the first match
  with `FIND_WRAPPED_NOTICE` on the readout when there is nothing below. The steppers keep their own
  meaning: one match each, no wrapping.
- The cross-fade state (`event_fade`, `FIND_EVENT_FADE`) is gone. The message holds the slot for
  `FIND_EVENT_TTL` and the frame pump clears it; a second message replaces the first in place.

## Consequences

- The find panel is the two rows and their controls again; its width is the fields' width.
- One number lives in one place: the counter is in the status bar or it is nowhere.
- A reader who presses `Find` at the end of the note gets the first match and a message saying so,
  instead of silence. The steppers still never wrap, so a "step" gesture remains predictable.
- Pinned by the audit guards `Iteration 93 the find counter reads as a sentence in the status bar`,
  `Iteration 54 the steppers clamp` (re-pinned to the new `Find`) and `Iteration 93 a find message
  holds the status readout for three seconds and then clears itself`.
