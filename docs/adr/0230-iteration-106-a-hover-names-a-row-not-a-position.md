# ADR-0230: A hover names the row it is on, not the position the row occupied

- Status: Accepted
- Date: 2026-10-31
- Scope: iteration 106, item 1 — the reader's Git sidebar hover report

## Context

> "Странное поведение в гит сайдбаре - при наведении мышки то появляются плюс добавить у элемента или
> группы изменений - то нет - какие-то конфликты. Нужно грамотный учет ховер поведения доделать"

The `+`, `−` and revert controls on a change row are hover-only: they are drawn while the pointer is
on the row, and the row is a file name otherwise. The reader saw them appear and disappear under a
pointer that had not moved.

The state behind them was `git_hovered_row: Option<usize>` — an **index into the rendered list**. That
list is a pure function of `git.changes` and the filter, and `git.changes` is replaced on every
status refresh (every 2 s) and after every stage, unstage, revert and commit. Staging one file moves
it from Changes to Staged, which shifts every row below it. The remembered index was then re-read
against the new list and named a different row — so the controls appeared on a file the pointer was
not over. Nothing re-fires `on_hover` in that case, because the pointer never moved: the element the
pointer is on has the same index it always had, and the *state* now points elsewhere.

Two smaller rules were already in place and stay: a leave only clears the row it belongs to (hover
events arrive in no guaranteed order when the pointer crosses a row boundary, so an unconditional
clear races the next row's enter), and an enter always wins.

## Decision

**The hovered row is named by its identity: its section and the file's path, or the section for a
header. Never by its index.**

1. `GitHoverTarget` is `Section(GitSection)` or `File { section, path }`. `GitChangeRow::hover_target`
   derives it from the row and the snapshot it was built from; a row whose change index no longer
   resolves names nothing.
2. `next_git_hover(current, target, hovered)` is the whole transition, and it is pure: an enter claims
   the target, a leave clears only a target equal to the current one, and anything else is a no-op.
3. The row closure compares the identity it would draw controls for with the identity the app
   remembers. A rebuilt list therefore keeps the controls on the file, not on the slot.
4. A row that leaves the list drops its hover. The pointer never leaves it — the row is simply gone —
   so nothing else would ever clear it, and the `+` would outlive the file it belongs to.

## Consequences

- A status refresh, a filter keystroke, a stage, an unstage, a revert or a commit cannot move the
  controls to another file. The worst case is that they disappear until the pointer moves a pixel,
  which is what "the row they belonged to no longer exists" should look like.
- A file that moves from Changes to Staged is a different identity (`section` is part of it), so its
  controls do not follow it across the boundary: the pointer is over the old row's position, and the
  new section's row may be elsewhere. Hover state never claims a row the pointer is not on.
- Three unit tests carry the rule: a stale leave cannot clear another row, staging a file moves its
  row but not its identity, and a row whose change is gone has no identity.
- The index is still what addresses the change in the snapshot and what the element ids use; only the
  *hover* changed its key. Nothing else about the list's construction moved.

## Alternatives rejected

- **Remember the hovered path only.** A section header has no path, so the header's bulk control would
  need a second field and a second rule — the two readers of one hover could then disagree, which is
  the defect being fixed.
- **Clear the hover on every snapshot replacement.** Correct but heavier: every status refresh (twice
  a second) would blink the controls off a row the pointer is still on. Identity comparison is the
  same safety with none of the blink.
- **Re-fire hover on every rebuild.** There is no such event in GPUI, and synthesising one would make
  the panel depend on a pointer position nobody asked it to remember.
