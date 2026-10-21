# ADR-0148: Iteration 90 — an undo forgets the plan that names the text it restored

- Status: Accepted
- Date: 2026-10-21
- Supplements: ADR-0092, ADR-0130

## Context

The reader reported that `Cmd+Z` sometimes needed two presses before an autocorrection was taken
back. ADR-0092's model has two authorities that can land a correction: the **shown plan** (what the
popup or the deferred apply will insert) and the **suppression set** (words the reader vetoed).
The undo path only ever spoke to the second one.

An undo restores `original` into the corrected window. The shown plan was computed from exactly that
text, and its guard is **textual** — "the bytes under this window are still what I derived the
correction from". After the undo they are, so the guard passes and the next boundary keystroke lands
the correction again. The reader experiences that as an undo that did not take, or one that took
twice.

## Decision

**An undo that touches a plan's window forgets that plan.**

`popup_state::forget_plan_overlapping(state, range)` clears `shown` when the applied undo range
overlaps the proposal's window. It cannot use `on_edit`: an undo does not run through the ordinary
edit pipeline, and `on_edit` is keyed on edits that do. The spelling pipeline calls it in
`veto_taken_back_correction` next to `take_correction`, where the applied range is already known.

The plan is only dropped, never re-derived: the correct next step after an undo is that the word is
misspelled again on the next pass, and a plan re-derived from the restored text at that point is a
new decision with a new window.

## Consequences

- A vetoed correction cannot come back through a plan that outlived the undo.
- The suppression behaviour of ADR-0092 is unchanged; this closes the second route to the same word,
  which is why only one of the two routes was enough to reproduce the report.
- Pinned by `an_undo_forgets_a_plan_that_names_the_text_it_restored`, which also asserts that a plan
  for a different window is untouched.
- The runtime half (a macOS `Cmd+Z` needing two presses) could not be reproduced on this session's
  host; the state rule is pinned, the runtime path is reported honestly in the iteration report.
