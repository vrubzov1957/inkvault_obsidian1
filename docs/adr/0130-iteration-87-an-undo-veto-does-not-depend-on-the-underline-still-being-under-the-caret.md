# ADR-0130: Iteration 87 — an undo veto does not depend on the underline still being under the caret

- Status: Accepted
- Date: 2026-10-20
- Supersedes: **ADR-0093**, the part of the veto path that could only be reached while the
  correction's mark was still the live one

  > A record of the applied correction is kept; when the text under the record no longer spells the
  > correction, the correction is gone — `cmd+z` above all — and its words join the suppression set.

  That sentence stays true. What changes is **where the record is read from**: until iteration 87 it
  was read only from the live mark, and `popup_state::on_caret` drops the live mark once the caret
  leaves the correction's window — deliberately, because *leaving* a correction is not a veto.

## Context

The reader: `cmd+z` after an autocorrection undoes it, but the correction re-applies within a second.

The veto (`veto_taken_back_correction`) already did the right thing when it could see the record: the
undo restores the original, the record's guard notices the text no longer spells the correction, the
words join the suppression set, and the pass already in flight lands nothing. But the record it read
was the **mark** — and `on_caret` clears the mark when the caret moves more than
`CARET_SLACK_BYTES` past the correction, so by the time the reader had moved the caret a few words
along (as readers do before pressing undo), `cmd+z` found no record, nothing was suppressed, and the
pass in flight re-applied the correction. The second `cmd+z` then stuck, because no pass was left in
flight — which is why the defect read as "sometimes the undo holds".

## Decision

**The veto reads the applied record from two places: the mark the reader can still see, and the
departed memory the caret has left.** `popup_state::correction_for_veto` answers the newer of the
two; the departed memory is the whole point of the fix, because `cmd+z` does not require the
underline to be under the caret.

- **A departed record is still a record.** Moving the caret away retires the *mark* (the visible
  underline must not follow the reader forever), but the applied correction itself is remembered
  until it is vetoed, re-applied, or superseded. The veto path consults it exactly as it consulted
  the mark.
- **A veto never depends on geometry again.** The guard is textual — does the text under the record
  still spell the correction? — and that is the only condition. Nothing about the caret's position
  can make a veto impossible.
- **`on_caret` keeps not suppressing.** Leaving a correction is not a veto (ADR-0093 D1); the veto is
  the undo. The split is what makes both true at once: the mark retires on departure, the record
  survives it.

Test: the veto succeeds with the caret parked outside the correction's window, and the suppressed
words are the same set the mark path produces.
