# ADR-0210: A dirty note commits before it moves

- Status: Accepted
- Date: 2026-10-28
- Scope: iteration 101

## Context

The rename preflight classifies a path as `Preserved`, `Dirty`, `Untracked`, `Ignored` or
`NotRepository`, and `RenameHistory::preserves_history()` used to accept only `Preserved`. A note
with uncommitted changes therefore skipped the prompt entirely and was renamed on disk — which is
backwards: the dirty note is the one rename that has work worth carrying, and it was the one rename
Git never got to carry.

The reason it was excluded is real: `git mv` refuses a path whose working tree or index has changes.
The move cannot simply be attempted.

## Decision

`preserves_history()` accepts `Preserved | Dirty`. A new predicate, `commits_before_move()`, is true
only for `Dirty`.

`rename_file_with_commit` asks it and, for a dirty path, commits the note's **current content** first
(`commit_file`, message `InkVault: commit uncommitted changes to <from> before renaming to <to>`),
then runs `git mv` and the rename commit exactly as it does for a clean path. The result is one
rename commit whose parent holds the reader's paragraph.

If the commit fails — no identity configured, a hook, a held lock — the rename still happens on disk
and reports `RenameOutcome::Plain { reason: GitFailed }`. A refused rename is worse than a lost
trail (ADR-0117), so the fallback direction does not change.

The prompt says what the move will do: `PendingGitRenameDecision::commits_first` is carried from the
preflight, the title becomes *This note has uncommitted Git changes*, and the body adds a sentence
saying the current content is committed first because Git will not move a file with uncommitted
changes. The reader is told before they press the button, not after they read their history.

## Consequences

A dirty note now gets the same choice as a clean one, and choosing the Git path leaves a trail that
contains the work that was uncommitted — which is the case the reader reported.

A reader who does not want a commit can still pick the on-disk rename, which is the same button it
always was.

`git mv` is never attempted on a dirty path, so the preflight cannot produce a `GitFailed` outcome
for the reason the old classification was avoiding.

Pinned by the audit guard *Iteration 101 a note with uncommitted changes is offered the Git rename
and the commit comes first*, and by the tests
`a_dirty_note_is_committed_before_it_is_renamed_through_git` and
`an_untracked_note_still_renames_on_disk_with_a_reason`.
