# ADR-0136: Iteration 87 seventh — a deletion whose bytes survive elsewhere untracked is a rename, not a loss

- Status: Accepted
- Date: 2026-10-20
- Refines: **ADR-0117** (a rename never depends on Git) and **ADR-0122** (the timed auto-commit
  commits content).

## Context

The reader: a file renamed **outside** the app lost its history. The timed auto-commit recorded an
addition of the new path, and `.inkvault/trash/` gained a copy of the old one.

Measured (`git/status`): Git reports an external rename as `D old` + `?? new` — a rename *record*
exists only once the pair is staged, so at auto-commit time the pair is indistinguishable from a
deletion plus an unrelated new file. `commit_all` runs `rescue_deleted_into_trash` **before** the
scope filter, and the rescue treats the deletion as a loss: it extracts the last committed version
into the trash, and the commit that follows stages the deletion and the addition separately. The
history link is gone; the trash gains a file nobody deleted.

The rescue exists for a real failure (a reader who lost work to an external delete), so the fix
cannot be "stop rescuing".

## Decision

**Before rescuing a deletion, the rescue looks for the deleted blob's exact bytes in an untracked
file of the same size, in the same status snapshot. A match means the deletion is one half of an
external rename; the rescue leaves it alone, and the ordinary `git add -A` + commit that follows
records the pair as `R100` — `git mv` semantics, so `git log --follow` reaches the new path.**

- **Content decides, not metadata.** A same-size file with different bytes is still a loss and is
  still rescued — mtime and size are what a rename changes, bytes are what a rename preserves.
- **No forced status refresh.** The pairing works from the snapshot `commit_all` already holds; a
  refresh between the rescue and the commit is exactly how the two could disagree.
- **Nothing is counted that decides nothing.** The pairing is a filter on the rescue's candidates,
  not a state machine; the commit does the rest.
- **An in-app rename after "ignore" on the Git rename prompt lands in the same pair.** The ignore
  leaves the deletion uncommitted, the rename produces the same `D` + `??` shape, and the pairing is
  content-based either way.
- **The rescue keeps its fourth skip**: a deletion that is one half of an external rename is skipped
  the way an ignored file and a paired deletion already were.
