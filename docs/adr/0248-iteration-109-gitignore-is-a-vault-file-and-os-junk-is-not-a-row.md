# ADR-0248: `.gitignore` is a vault file, and OS junk is not a change row

- Status: Accepted
- Date: 2026-11-09
- Scope: iteration 109, items 6 and 7

## Context

Two things were visible in the Git panel that should not have been:

1. **`.gitignore` was never committed.** The reader saw the file in the list — they had written rules
   in it — and it stayed there forever. The timer's scope rule commits notes, the vault config and
   the trash; `.gitignore` is none of those, so under the default `NotesAndConfig` scope it fell to
   the media branch and was left for a deliberate commit that never came. A repository whose own
   ignore rules are never committed is a clone that ignores nothing.
2. **`.DS_Store` was a row.** Finder writes it into every folder it has looked at, `git status`
   reports it as untracked, and the panel listed it. The vault scanner already refused to list it as
   a file, so the tree and the panel disagreed about what the vault contains.

The reader's words: the ignore file "should be committed like the vault's md and json", and "we do
not need to see it [`.DS_Store`] in the Git list, nor junk like it".

## Decision

### One predicate for the repository's control files

`is_repository_control_path(path)` answers for `.gitignore` and `.gitattributes`. Three rules ask
this question and must not disagree, so all three ask the same function:

- `is_media_path` — a control file never travels through LFS, because a pointer file in
  `.gitattributes` or `.gitignore` breaks a clone before it can read the rule that says so.
- `auto_commit_keeps` — the timer commits both with the notes. They are written by the app, and they
  are what makes a clone behave like the vault it came from.
- the Git panel's note-shaped filter — with "Show media" off, the panel keeps notes, JSON and the
  control files. Hiding the one file that decides what the repository holds would be the wrong half.

### OS junk is filtered where the repository is read, not where it is drawn

`status_all` drops rows whose file name is in `OS_JUNK_FILES`, in any folder. That single point is
what makes the list, the timed commit, the trash rescue and the rename preflight agree; a
display-only filter would leave "Commit all" able to record a file the reader cannot see. The row is
**hidden, not deleted**: the file stays on the disk where Finder put it.

`auto_commit_keeps` keeps its own junk check even though no filtered list can contain one. It is also
the scope rule, and a caller that built its own list must get the same answer rather than a second
opinion.

### A fresh repository writes the rule

`ensure_os_junk_ignored` writes a managed block into `.gitignore` when a repository is created:

```
# InkVault: OS junk is never part of the vault
# Finder, Explorer and GNOME leave these next to the notes; they are not notes.
.DS_Store
Thumbs.db
desktop.ini
# InkVault: OS junk is never part of the vault — end
```

The block is built from `OS_JUNK_FILES`, the same list the filter uses, so the file and the filter
cannot drift. It is idempotent, it preserves every line outside the block, and it is rewritten as a
whole when it differs — that is how a rule deleted by hand comes back. A block whose close marker was
deleted by hand stops at the first line the app did not write, so the reader's own rules below it are
moved rather than swallowed.

## Consequences

- `.gitignore` behaves like the vault file it is: listed in the tree, committed by the timer, never
  routed through LFS.
- The panel cannot show OS junk, and the timer cannot commit it, whether or not the file names it.
- A vault whose repository predates this build keeps working and gains the block the first time the
  reader ignores anything through the sidebar; the write is deliberately not attempted on every
  status pass, because rewriting a curated file during a read is a surprise, not a service.
- A `.DS_Store` that was **already committed** stays tracked: the panel hides the row, and the file
  remains in history. Untracking it would be a rewrite of the reader's history, which is a different
  decision.

## Alternatives considered

- **Filter junk in the panel only.** The list would be clean and the commit would still be able to
  record the file — the exact mismatch this ADR exists to prevent.
- **Write `.git/info/exclude` instead of `.gitignore`.** No committed change, and the rule does not
  travel: every clone would see the junk again.
- **Write the block on every status pass.** Idempotent, and it turns every read into a potential
  write of a file the reader may have curated.
- **A second hardcoded junk list in the block writer.** Two lists, one drift, and the day they
  disagree the panel and the file disagree about what junk is.
