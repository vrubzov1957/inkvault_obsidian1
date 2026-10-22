# ADR-0162: Iteration 91 — the veto reads a stack of departed corrections, and answers the one the undo restored

- Status: Accepted
- Date: 2026-10-21
- Supersedes: the one-slot clause of ADR-0157 (the veto is recorded where the record is consumed) —
  "one slot, newest wins, for the same reason `applied` has one"
- Supplements: ADR-0093 (an undo that takes a correction back out is the reader's veto), ADR-0092
  (the deferred apply), ADR-0096 (a reverted word is selected)

## Context

The reader, with a reproduction: a correction is accepted silently, a **different** word is typed
(so the checker starts working on it), and midway into that word `cmd+z` is pressed several times.
When the undo finally reaches the correction, it reverts — and immediately re-applies. Only the
next press sticks.

The veto recognizes a correction by a record of it. The record lives in two places: the mark the
reader can still see, and `departed` — the memory of one whose caret has left. `departed` was **one
slot**, newest wins, on the argument that undo is last-in-first-out and the correction an undo can
reach is the most recent one. The argument is wrong exactly where the reproduction points: a
*second* correction lands while the first is still in the undo stack, the caret leaves the second
one, `on_caret` replaces the slot — and the first correction becomes unrecognisable. The undo that
reaches it then suppresses nothing, ADR-0092's deferred apply lands the correction again (which is
the "immediately re-applies"), and the fresh record that re-apply creates is what the *next* press
successfully vetoes — "editable only from the second press".

The same shape had been fixed twice before by widening *where* the record is read from (iteration
87's `departed`, iteration 90's plan clearing). Both left the record a single slot.

## Decision

**The departed memory is a bounded stack, and the veto answers the record the undo actually
restored.**

- `SpellingState::departed` is a `VecDeque<AppliedCorrection>`, newest first, capped at
  `DEPARTED_CAPACITY` (32). The cap is a bound on a session's records, not a promise about the undo
  stack; past it the old behaviour returns, which is a re-apply, not a corruption.
- `corrections_for_veto` offers the mark first and the memory newest first — the order the undo
  reaches them in.
- `veto_taken_back_correction` answers the **first candidate whose window no longer spells its own
  `corrected` while spelling its own `original`**. That is "this undo put this record's text back",
  which is strictly stronger than the previous "no longer spells the correction": a record whose
  range had drifted past the reader's edits used to qualify for a veto it was not owed.
- `on_edit` suppresses and removes every departed record the edit rewrote, not just the newest;
  `reset` clears the stack.

## Consequences

- Two corrections in the undo stack are now both vetoable, in the order the undo reaches them.
- Pinned by `a_second_correction_does_not_evict_the_first_from_the_memory` and
  `the_veto_offers_the_mark_then_the_departed_memory_and_only_its_own_document`; the edit side by
  `an_edit_inside_a_departed_record_vetoes_and_clears_only_that_record`.
- Not reproduced end to end in this session — the sequence needs a live macOS window and the
  platform checker's timing. It is reasoned, state-tested, and reported as such.
