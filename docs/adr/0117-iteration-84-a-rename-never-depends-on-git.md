# ADR-0117 — Iteration 84: a rename never depends on Git

**Status:** accepted

**Supersedes:** `git/command.rs::rename_file_with_commit`'s refusal on a dirty working tree, and the
`has_history` probe that stood in for the preflight.

---

## Context

The reader:

> renaming a file with uncommitted changes fails with `Git rename failed: The file has uncommitted
> Git changes. Commit /discard them first, or choose rename without Git history.` and breaks the
> rename.

Three separate faults, in one sentence:

1. The refusal arrives **after** the reader has already chosen "rename with Git history" — the
   preflight only asked `has_history` (a `git log --follow` probe), which says nothing about the
   working tree.
2. The failure is reported as `Git rename failed`, and the UI reconciles — so the rename is simply
   lost. The reader has to do it again.
3. The only correct path (plain rename) is a second, manual choice the reader was not offered.

The underlying policy was wrong, not just its ordering: **whether Git can carry a rename is a fact
about the repository, and the reader's intent is to rename the file.** Git is how history is
preserved, not whether the file moves.

## Decision

**D1 — the preflight answers a four-way question, as an enum.** `RenameHistory` is
`Preserved | Dirty | Untracked | NoCommits`. It is a return type, not a boolean pair, so a `match` on
it in the UI cannot silently ignore a state: a new variant is a compile error at every site that
decides. The probe is `status_file` plus `git log --follow`, both already paid for elsewhere.

**D2 — a rename that Git cannot carry happens anyway, and says so.** `Preserved` keeps the existing
prompt (both choices are valid). `Dirty`, `Untracked` and `NoCommits` skip the prompt and perform a
plain move, with a notice naming the reason: "it has uncommitted Git changes", "it is not committed
to Git yet", "Git has no commit that holds it".

**D3 — the outcome is typed, so the UI cannot flatten it.** `RenameOutcome` is
`Committed | Plain { reason, detail }`. The success message is composed from the outcome, not from
whether an error happened to be returned: "Renamed to X without Git history: <reason>". A plain
rename is a success, and reporting it as anything else is what made the reader think it broke.

**D4 — a Git failure after the move began still ends in a rename.** If `git mv` fails (a race, an
index lock), the tree is rolled back and the plain move is performed, returning
`RenameOutcome::Plain { reason: GitFailed, … }`. If the commit fails after a successful `git mv`, the
move is rolled back and then performed plainly. The rename never depends on Git succeeding.

**D5 — the plain move refuses an existing target.** `plain_rename` checks the destination first, so
the fallback cannot silently overwrite a note.

## Alternatives considered

* **Prompt the reader with three options** (rename with history / rename without / cancel). Rejected:
  it asks the reader to answer a question about Git internals to do a file operation, and the reader's
  report is that they already answered one and it did not help.
* **Auto-commit before renaming.** Rejected: committing the reader's in-progress edits as a side
  effect of a rename is a much bigger surprise than losing the rename's history link, and it can
  commit half-typed work.
* **Keep the refusal and improve the message.** Rejected: the message was already accurate. The
  behaviour was wrong.
* **`git mv -f` / `--ignore-errors`.** Rejected: it does not help a dirty path (the index refuses
  regardless) and `-f` would overwrite.

## Consequences

* Renaming a file with uncommitted changes works, and the reader is told why history was not
  preserved.
* `Git rename failed` is now reserved for a case where the file did not move.
* The compile-time shape makes "forgot a state" a build error, which is the part the compiler can
  hold for this class.
