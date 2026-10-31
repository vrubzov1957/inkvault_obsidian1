# ADR-0231: A rename is staged as a pair, and both stage controls use the same rule

- Status: Accepted
- Date: 2026-10-31
- Scope: iteration 106, item 2 — the manual commit after a rename or move
- Amends: **ADR-0087/iteration 87's external-rename rule** in `git/trash.rs` — that rule stays as it
  is and is now also the staging rule, instead of living only in the rescue.

## Context

> "Проверить что ручной коммит (из сайдбара гит) верно отработает - если было переименование/перемещение
> файлов внутри репо - важно сохранив историю"

A move made outside Git — in Finder, in Explorer, or by an in-app rename that refused a
history-preserving rename — reaches `git status` as **two** rows: `D old.md` and `?? folder/new.md`.
Rename detection pairs an index entry with a working-tree entry, and an untracked file is neither, so
Git does not name the pair until both halves are in the index. The pair is recognised at that point
(`R100`), and `git log --follow` walks from the new name through the old one.

The auto-commit (`commit_all`) already did the right thing: it stages the whole snapshot with one
`git add -A`, and the trash rescue deliberately skips a deletion whose bytes survive as an untracked
file. A test in this iteration pins that claim instead of trusting it.

The sidebar's controls did not. `set_staged` (the per-file `+`) expanded a change Git had *already*
detected (`renamed_from`), which covers a `git mv` but not a filesystem move. `set_all_staged` (the
section header's `+`) did not even do that. So the reader's ordinary gesture — move a note, press `+`,
press Commit — recorded the destination as an addition and left the deletion in the working tree:
the history stopped at the move, and a later commit recorded the loss separately.

## Decision

**Staging one half of a move stages the other half, by the same rule the rescue already uses: bytes
equal to `HEAD`.**

1. `rename_partner(root, changes, path)` answers the other half of a move Git did not report as one.
   For an untracked path it looks for a deletion whose `HEAD` blob is byte-identical; for a deletion
   it looks for an untracked file holding those bytes. Size is compared before content, so a vault of
   fresh notes opens no file unless a deletion's size matches.
2. It is symmetric on purpose: the reader may click either row. Staging the deletion without the new
   file also breaks the trail.
3. `set_staged` and `set_all_staged` both expand every path through it, in the same `git add` they
   already run — the one-invocation rule from iteration 73 stands.
4. `renamed_from` is still honoured first: when Git already named the pair, the two paths are used
   directly and no blob is read.

## Consequences

- The manual path now produces exactly the commit the auto-commit produces: `R100 old → new`,
  `git log --follow` reaching the commit before the move, and a clean working tree afterwards. Three
  tests pin it — the auto-commit, the bulk stage + Commit, and staging only the deleted half.
- A new file is never mistaken for a move: its bytes are not the deleted blob's bytes. A *copy* is:
  `old.md` still on disk plus an identical new file does not match the deletion test at all, because
  the deletion candidate must be gone from the disk.
- Unstaging (`staged = false`) uses the same list, so a rename leaves the index as one pair rather
  than as a half-staged move.
- The cost is one `cat-file blob` per deleted path whose size matches an untracked file — bounded by
  the number of deletions in the snapshot, and paid when the reader stages, not per frame.

## Alternatives rejected

- **Leave the bulk control alone and document "stage both rows".** The reader's report is that the
  gesture does not work, and a manual commit is the ordinary way to record a move; a rule the app
  knows and does not apply is a defect, not a limitation.
- **Repair the rename at commit time from the staged blob.** It would fix the index after the fact,
  but the index is where a path enters a commit: repairing there means committing something the
  reader did not stage, and the commit would then disagree with the panel.
- **Ask Git to detect renames with `git add --renormalize` or a status flag.** No flag makes `status`
  pair a deleted tracked file with an untracked one; the pairing is a property of the index, and
  staging both halves is what creates it.
