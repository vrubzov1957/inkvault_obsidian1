# ADR-0119 — Iteration 84: the auto-commit ladder starts at five minutes and ends at a day, named once

**Status:** accepted

**Supersedes:** the cycle `0 → 15 → 30 → 60 → 120 → 360 → 0` and the label "Every 24 hours".

---

## Context

The reader asked for two periods: **five minutes** and **once a day**. The ladder started at a
quarter of an hour — coarser than a writer who wants their notes committed while they work — and
stopped at six hours, finer than a writer who wants one commit a day and is willing to say so.

The label for the last step was also arithmetic ("Every 24 hours") rather than the habit it
describes ("Once a day"), and the step and its label were written as two separate literals in two
files — which is exactly how a step and its name drift apart.

## Decision

**D1 — the ladder is `0 → 5 → 15 → 30 → 60 → 120 → 360 → 1440 → 0`.** Five minutes first (after
"off"), one day last.

**D2 — the step is one constant, and the label matches on it.** `AUTO_COMMIT_ONCE_A_DAY_MINUTES` is
defined once in `chrome_helpers` and used both as the ladder's last rung and as the pattern in
`git_auto_commit_interval_label`. The label cannot outlive the step it names, and a future change to
the period is one edit.

**D3 — "Once a day", not "Every 24 hours".** The reader named a habit, and the menu should say the
thing they said.

## Alternatives considered

* **A free-text minutes field.** Rejected: the cycle is a single click, and a text field is a
  validation surface for a setting with eight sane values.
* **Two literals, `1440` in the label.** Rejected for the reason above; it is also why the first
  attempt at this failed to compile — `24 * 60` is an expression and not a pattern, which is the
  compiler saying the same thing.

## Consequences

* Both periods the reader asked for are one or two clicks away.
* The step and its name cannot disagree.
