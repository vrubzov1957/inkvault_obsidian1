# ADR-0168: Iteration 92 — a request retires the correction, so one undo reverts it

- Status: Accepted
- Date: 2026-10-22
- Related: ADR-0093 (the reader's veto), ADR-0162 (the departed-correction stack)

## Context

After an autocorrection landed, typing the first letter of the next word opened a proposal request
for that next word. `begin_request` replaced `shown`/`pending` but left `applied` in place. The next
boundary keystroke then retired `applied` into `departed` without the veto ever having seen the
record the undo had reached. The result was the reported "`Cmd+Z` needs a second press": the first
press reverted the text, but nothing suppressed the correction, so the pass in flight landed it
again.

The correction memory is shared by two paths: the caret leaving a correction, and a new request
retiring it. They must agree about record identity (range plus corrected text) or the same
correction is remembered twice.

## Decision

**Opening a request retires the applied correction into the departed memory immediately.**

- `begin_request` calls `retire_applied`, which takes `applied` and pushes it through
  `remember_departed`.
- `remember_departed` de-duplicates by `(range, corrected)`, pushes newest-first, and truncates at
  `DEPARTED_CAPACITY` (32). `on_caret` uses the same helper.
- `veto_taken_back_correction` keeps its two-sided guard: the correction no longer stands **and** the
  original text has been restored. A record that fails the guard is left for the next undo, not
  consumed.
- The regression test `opening_a_request_for_the_next_word_keeps_the_previous_correction_vetoable`
  drives the exact order: correction accepted, next word started (request opens), undo reaches the
  correction, and the record is in `departed`/`suppressed`.

## Consequences

- One `Cmd+Z` at the correction reverts it, and the next boundary does not land it again.
- An older correction survives a newer request and a newer correction; it stays reachable by the
  undo stack.
- The caret-leaving path and the request path can no longer disagree about the record's identity.
