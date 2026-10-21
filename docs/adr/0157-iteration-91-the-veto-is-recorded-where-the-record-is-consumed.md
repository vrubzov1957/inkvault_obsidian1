# ADR-0157: Iteration 91 — the veto is recorded where the record is consumed

- Status: Accepted
- Date: 2026-10-21
- **Supersedes:** the rule that a refused revert drops the applied record, which iteration 90 pinned
  as `a_locked_editor_refuses_the_revert_and_drops_the_record` on the reasoning quoted below.

> a popup that survives its own failed gesture is a popup that lies

The *popup* is `SpellingState::shown`, and it is still hidden on every refusal. What is replaced is
the extension of that rule to `SpellingState::applied` — the undo memory — which is not a popup.

## Context

The reader's oldest open defect: `Cmd+Z` sometimes needs two presses, because the undo reverts the
correction and then the correction re-applies within a second. ADR-0148 closed one route to it (a
stale shown plan). Two remain, and both are the same mistake in different places: **the record that
names the vetoed words is consumed before anything records the veto.**

- `SpellingState::revert` — the `escape` path, "take the correction back out" — `take`s `applied` and
  drops it. The words in `suppressed_words` go with it. The post-edit pipeline then runs `on_edit`,
  which is where every other route records the veto, and finds `applied` already gone: nothing is
  suppressed, so the next boundary keystroke re-derives the same correction and lands it.
- `revert` also took the record *before* asking whether it could act, so a refusal — an open IME
  composition, a read-only lock, another document — left the reader with no record at all. No
  `escape`, no `cmd+z` veto, and nothing suppressed: the correction could be landed again, and the
  reader had lost the only handle on it.

## Decision

**A route that consumes the record records the veto itself; a refusal is not a rejection.**

- `revert` inserts every word of `applied.suppressed_words` into the suppression set **when the
  revert succeeds** — the one moment the record is consumed and the words are known.
- `revert` puts the record back on the two refusals that leave it meaningful (`Policy`, `Document`).
  `Stale` still drops it: the text no longer spells the correction, so the record describes nothing.
  `NoOp` (the transaction moved nothing) also puts it back.
- The suppression is per document, as every other suppression is (`is_suppressed(document_id, word)`).

## Consequences

- Every route that can take a correction back out now ends with the words suppressed: `on_edit` for
  an edit that overwrites the correction, `veto_taken_back_correction` for an undo, and `revert`
  itself for the explicit gesture. A re-derived correction cannot land again through any of them.
- A refused `escape` leaves the reader exactly where they were: the correction still applied, the
  mark still there, the record still able to answer the next gesture. That is the difference between
  "the gesture failed" and "the gesture silently succeeded at something else".
- Pinned by `a_reverted_correction_suppresses_its_word_and_a_refusal_keeps_the_record` and
  `a_locked_editor_refuses_the_revert_and_keeps_the_record` (the renamed supersede).
- The runtime half — a macOS `Cmd+Z` needing two presses — still cannot be reproduced on this
  session's host. What is now true is that no state route leaves the vetoed word unsuppressed; the
  runtime path is reported honestly in the iteration report.
