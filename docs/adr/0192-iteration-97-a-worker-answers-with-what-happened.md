# ADR-0192: Iteration 97 — a worker answers with what happened, and the window puts it into words

- Status: Accepted
- Date: 2026-10-26
- Amends: [ADR-0186](0186-iteration-96-a-created-items-name-arrives-from-the-caller.md) (the same
  rule, one layer further down)

## Context

The reader's report: the toast the timed auto-commit raises is untranslated, and so is the `git
available` label in the top bar.

The label was an easy miss — one bare literal in a render method — but the toast was structural.
`CommitOutcome::notice()` in `git/command.rs` built the sentence itself:

```rust
pub fn notice(&self) -> Option<String> {
    self.committed.then(|| "Committed all Git changes".to_owned())
}
```

`git/command.rs` has no interface: it runs git and parses its output. It nonetheless owned a
user-visible sentence, which then travelled to the window on `GitResult::Changes { notice }` and was
shown **verbatim**. That is why the one string the reader saw in English was a string `tr()` had never
been asked about: no catalogue lookup existed to miss, and `--coverage` could not see it, because
`--coverage` reads `tr(...)` call sites.

ADR-0186 had already established the rule for the core ("a created note or folder is named by its
caller, because the core holds `Language` but no interface text"). The same reasoning applies one
layer down: a git worker holds neither the language nor the surface.

## Decision

**The value that crosses the channel names what happened. The window turns it into a sentence.**

- `GitNotice` is the payload: `Text(String)` for a notice the command genuinely received as text (a
  passthrough from git itself), and `AutoCommit { media_via_lfs: bool }` for the one the command
  *composes*. `From<String>` and `From<&str>` keep the passthrough sites unchanged.
- `CommitOutcome::notice()` returns `Option<GitNotice>`, never a sentence.
- `WorkspaceWindow::git_notice_sentence` is the only place the auto-commit sentence exists, and it is
  built from `tr(...)` arm by arm — including the LFS variant, which is a different statement and gets
  its own message id rather than a suffix glued onto the first.

## Consequences

- The timed auto-commit's toast is translated like every other notice, and `--coverage` now sees the
  ids because they exist as `tr(...)` call sites.
- The worker can no longer change what the reader is told. A future notice has to be added to the
  enum and answered by the window, which is the point: the compile error is the reminder.
- `GitNotice::Text` keeps the escape hatch for text that really did come from git, so the change did
  not turn into a rewrite of the passthrough path.
- The `git available` label is the same defect with no structure behind it, fixed the same way as any
  other label: `tr("git available")`, with the id in the catalogue.
