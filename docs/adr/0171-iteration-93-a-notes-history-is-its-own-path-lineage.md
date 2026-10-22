# ADR-0171: Iteration 93 — a note's history is its own path lineage; a copy starts a new one

- Status: Accepted
- Date: 2026-10-22
- Tightens: the `--follow` usage of the Git history popup since that feature was introduced.

## Context

A reader pasted the text of an existing note into a new one, let the auto-commit record it, renamed
the new note — and the new note's history popup listed **the donor's whole trail**: twenty-two rows
going back to 2026-10-14, all of them commits that touched a *different* file. The history that
belonged to the donor had effectively been taken from it in the reader's mind, and the new note had a
past it never had.

The cause is Git's own `--follow`. It follows copies as eagerly as renames: the mechanism forces copy
detection internally, so `-M` alone, `--no-renames` and `diff.renames=false` all still walk into the
source of a `C100` entry (measured on git 2.56, not assumed). There is no knob for "renames only".

That behaviour is *wanted* for renames: the app records an in-app rename, a move to the trash, a
rescue of an externally deleted note and a restore as `R` pairs (see `git/trash.rs`), and every one
of those must carry the trail. It is unwanted for a copy, where the source still exists and the new
file is a different note.

## Decision

**A note's history is its own path lineage. A rename carries the trail; a copy starts a new one.**

- `git/command.rs::history_file` keeps the `--follow` chain and then bounds it with the newest
  **copy** commit: one extra `git log --follow -n1 --diff-filter=C` (the `copy_boundary` probe) names
  the commit in which the followed path came into existence as a copy of another. The chain keeps
  that commit — it created the note — and drops everything older, which belongs to the donor.
- Renames are `R` entries and are deliberately absent from the probe, so every mechanism the app owns
  is unaffected.
- The probe is one extra Git process, only when the history popup asks for a history listing, on the
  Git worker thread. It is not parsed out of the `--numstat -z` stream: adding `--name-status` to that
  call would mean a second, delicate `-z` grammar in `parse_history` for one boundary.
- `has_history` keeps asking the un-bounded question: a copy-created note *does* have its own history
  (the commit that created it), and the rename preflight is right to preserve it.

## Consequences

- A note copied from another note shows its own commits, and the oldest row is the commit that
  created it. The donor keeps its trail unchanged — nothing is stolen, only not adopted.
- A reader who *wants* the donor's commits in the copy gets the diff of the creating commit instead.
  This is the behaviour the reader asked for and it is what the popup now states.
- `git log --follow` alone can still be misleading if someone reads it directly (scripts, other
  surfaces). The rule lives in `history_file`, which is the only path the app uses for a history
  listing.
- Pinned by `a_copied_note_does_not_inherit_the_history_of_its_donor`, which fails on the previous
  code (it listed the donor's two commits) and passes after the cut; the rename test that finds
  `baseline` through `R` proves the trail still carries.
