# ADR-0155: Iteration 91 — the last commit is Git's answer, and the Settings window asks for it

- Status: Accepted
- Date: 2026-10-21
- Supplements: ADR-0122 (the repository-size row is measured by the window that shows it)

## Context

The reader: where the timed automatic commit is switched on, state **when the last global commit
was** — date and time.

There are three ways to answer, and only one of them is a fact:

1. Remember the instant this app last committed. Wrong the first time the reader commits from a
   terminal, wrong after a pull or a rebase, and lost on restart — a number that is confidently
   wrong is worse than no number.
2. Read the workspace's Git state. The Settings window is a **separate entity with its own event
   loop**; the workspace has no way to tell it that a number arrived, so the row would fill in on the
   reader's next stray mouse move. That is the defect ADR-0122 already named for the repository-size
   row.
3. Ask Git. `git log -1 --format=%cI` is one read-only process, and the answer is the repository's
   own truth.

## Decision

**The row states Git's own answer, and the Settings window asks for it itself.**

- `git::head_commit(root)` runs `git --no-optional-locks log -1 --format=%cI` and answers
  `Ok(None)` for a branch with no commits — "does not have any commits yet" is a fact to state, not
  an error to report, exactly as `history_file` already treats it.
- `SettingsWindow` asks for it in `request_last_commit`, on the background executor, once per visit
  to the section and again after the interval control is clicked — the same shape as
  `request_repo_size`, for the same reason. It is not routed through the workspace's Git worker: that
  worker exists to serialise the commands that *write*, and this takes no index lock.
- The answer is a two-valued type, not an `Option`: `LastCommit::At(..)` and `LastCommit::NoneYet`
  are answers, and the field's outer `None` is "not asked yet". A row that guessed "no commits yet"
  before Git answered would be wrong on every repository that has them.
- The row's clause is painted **only while the timer is on** — the reader asked for this fact where
  the timed commit is enabled — and it is formatted by `git_history_date_label`, the same function
  the Git history popup paints with, so the same commit cannot show two different times in two
  places.

## Consequences

- `2026-10-21T18:42:11+03:00` and `2026-10-21 18:42:11 +0300` both read as `2026-10-21 18:42`;
  pinned by `a_commit_date_reads_the_same_from_strict_iso_and_from_porcelain`.
- The clause appears a frame after the section does. That is the same trade ADR-0122 took for the
  size row, and the same reasoning: an empty row that fills in later is worse than a row that
  arrives later.
- A read that fails leaves the clause out entirely. The row then says what it always said; a date the
  app could not read is not a date it may state.
