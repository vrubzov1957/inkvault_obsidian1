# ADR-0239: `.gitignore` is edited from the tree, and it outranks every rename branch

- Status: Accepted, corrected by ADR-0244
- Date: 2026-11-09
- Scope: iteration 109, item 5

## Context

The sidebar's context menu could rename and delete, but not say "this file is not mine" — the reader
had to open `.gitignore` in another editor while the sidebar watched the file change. The same gap
had a second effect: renaming an ignored file still went through `git mv` and a commit, because the
rename preflight asked "is this path tracked?" and Git tracks files that were tracked before the rule
was added.

Two questions had to be answered together:

1. **Where does the rule go?** A pattern for `notes/draft.md` may be written as `/notes/draft.md`,
   `notes/draft.md`, or `draft.md`; the last one also hides every other `draft.md`.
2. **When is it read?** Running `git check-ignore` for each menu render would put a process on the
   path of opening a context menu.

## Decision

> **Correction (ADR-0244):** the menu now offers exactly one row, chosen from a loaded snapshot of
> the explicit paths in `.gitignore`. The paragraphs below describe the first implementation.

Two menu rows — **Add to .gitignore** and **Remove from .gitignore** — are offered for every file
while the vault has a repository. Both are shown without an async state check, and both are
idempotent: adding a rule that exists changes nothing and says "Already in .gitignore"; removing one
that does not says "Not in .gitignore".

- The written pattern is root-anchored: `/notes/draft.md`. It names exactly the path that was
  right-clicked and cannot accidentally hide a same-named file elsewhere.
- `set_path_ignored` edits `.gitignore` as text: it removes an existing exact line or appends the
  anchored pattern, preserving the file's other lines and its trailing newline convention.
- The edit and the status refresh run on the existing Git worker (`GitRequest::SetIgnored`), so the
  frame that opens the menu never waits for Git.
- `rename_history` asks `git check-ignore` **first**. An ignored path returns
  `RenameHistory::Ignored` / `PlainRenameReason::Ignored` and takes the plain filesystem rename: no
  `git mv`, no commit, no restore prompt. This is the case the old preflight got wrong.

## Consequences

- An ignored file is a file Git does not see, everywhere in the app, not only in `git status`.
- The menu may offer "Add" for a path already ignored. That is a deliberate trade: the alternative is
  a blocking Git call before the menu paints, and the answer is the same either way.
- A pattern the reader wrote by hand in another form (e.g. `draft.md`) is not recognised by the
  exact-line removal. Removing it would require interpreting the whole ignore grammar; the row
  removes the rule InkVault writes, and the reader can still edit the file.

## Alternatives considered

- **Ask `git check-ignore` when the menu opens and show one row.** Correct, but adds a process to a
  right-click and a frame of latency to a menu that must feel immediate.
- **Write `draft.md` (unanchored).** Shorter, but hides unrelated files with the same name.
- **Interpret every ignore rule to offer "Remove".** A second implementation of Git's pattern
  grammar; the exact-line edit is small, predictable and reversible.
