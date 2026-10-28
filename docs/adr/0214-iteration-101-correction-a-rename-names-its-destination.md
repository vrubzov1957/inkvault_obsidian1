# ADR-0214: A rename names its destination, and the prompt says it in one line

- Status: Accepted
- Date: 2026-10-28
- Scope: iteration 101 amendment

## Context

Two surfaces of the Git rename said more than the reader needed.

The commit subject was `Rename {from} to {to}`. The history list paints one subject per row, and the
row is the width of the Source Control panel; naming both paths made the destination — the thing the
reader is looking for — the last words in a clipped line. The old path is already the parent of the
rename commit, so repeating it adds no information the trail does not carry.

The dirty-note prompt carried two paragraphs: one about filesystem renames and history, one about
why Git cannot move an uncommitted file and what the follow-up commit contains. The reader reported
that the text ran past five lines. Both paragraphs explained the implementation to someone who only
has to choose between two buttons that already say *Rename with Git* and *Rename without Git
history*.

## Decision

**The rename commit is `Rename > {to}`.** The destination is the subject; the source stays in the
parent commit and in Git's own rename detection. `from` still names the two paths of `git commit
--only`; it is no longer copied into the message.

**The prompt is one short line, chosen by the same `commits_first` flag.**

| Case | Title | Body |
|---|---|---|
| clean | *This file has Git history* | *Git records the rename in the file history.* |
| dirty | *This note has uncommitted changes* | *Changes are saved first, then Git records the rename.* |

The dirty line says the one consequence the reader cannot infer from the buttons: their uncommitted
work is committed before the move. It does not explain `git mv`, the index or the order of commits.

## Consequences

- A history row fits its most useful words, and every rename row in a list has the same shape.
- The dirty prompt is under five lines at the dialog's width, including the title and the
  `from → to` row.
- The translated strings are two short sentences instead of two paragraphs; the catalog still has
  730 message ids because the two long ids were replaced, not supplemented.
- The pre-move content commit keeps its own explicit subject. It is not a rename row and names what
  it saved on purpose.
- Pinned by the iteration 101 dirty-rename guard (the subject format, both short message ids, and
  the absence of the old copy) and by the command tests that read the rename subject back from the
  trail. ADR-0210 now points here for the presentation.
