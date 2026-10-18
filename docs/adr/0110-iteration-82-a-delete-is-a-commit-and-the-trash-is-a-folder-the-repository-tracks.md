# ADR-0110 — Iteration 82: a delete is a commit, and the trash is a folder the repository tracks

**Status:** accepted

**Supersedes:** the implicit rule that a delete hands the file to the operating system's Trash, which
the app can neither list nor restore from.

---

## Context

Deleting a note from a vault with a Git repository destroyed information the repository was already
paying to keep: the note's history stayed in `.git` while the file itself went to a folder the app
cannot read, cannot list and cannot restore from, and which macOS empties on a schedule the reader
answers once and forgets.

The reader asked for a delete that keeps history: `git mv` into a hidden `.inkvault/trash/` with
commit trailers, a flat list reachable only through a special mode, a 250 MB trash cap, and a
Settings warning when `.git` grows beyond 500 MB and more than twice the live text — recommending
re-initialisation, never doing it.

## Decision

**D1 — deleting into the trash is one commit.** `trash_paths_with_commit` moves every file of the
gesture and commits once with `--only` on exactly the moved paths, so the trash commit cannot absorb
an unrelated edit the reader has staged. Each file carries its own `InkVault-Trash` / `-At` / `-Name`
trailer, so `git log` names what happened to it. A failed commit rolls the move back.

**D2 — the name is the authority, and it is injective.** The trash is `read_dir` of
`.inkvault/trash/`, not a query over a log. The original path is carried by the file's own name, so
the list is answerable in one syscall and cannot disagree with the repository. The flattening is a
single pass escaping exactly three characters (`%`→`%25`, `/`→`%2F`, `\`→`%5C`); three sequential
`replace` calls are *not* reversible and collapsed `a/b.md` and `a\b.md` onto one name, which was a
delete that overwrote an earlier delete.

**D3 — untracked notes are trashed too, and staged.** `git mv` refuses a file that is not under
version control, and a note written this morning is exactly that. Such a file is moved with
`fs::rename` and staged with `git add -f`: an untracked copy left in the trash would appear in the
reader's Git panel as an untracked row and could be destroyed by `git clean`.

**D4 — restore never overwrites; purge always records.** Restore refuses an occupied original path,
recreates the parent directories, and rolls back if its commit fails. Purge removes and commits,
skipping the commit when nothing is staged — "nothing to commit" is not an error a reader should see
for a copy the repository never tracked. The cap purges oldest-first, whole files only.

**D5 — the Settings warning advises and never acts.** When `.git` exceeds 500 MB *and* more than
twice the tracked text, Settings states the numbers, the ratio and the re-init advice. There is no
control: re-initialising throws away the history the vault was paying to keep, and a settings row is
one mis-click away from doing it.

**D6 — the trash is not a pinnable surface.** `SidebarPanelMode::Trash` maps to `FilesTree` for the
shell policy, because the trash is a place to visit when something was deleted by mistake, not a
place to work; a profile that could pin it could leave a reader looking at deleted notes with no
file list behind them.
