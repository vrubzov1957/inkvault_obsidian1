# ADR-0266: decoration caches follow undo and redo by their text difference

**Status:** accepted
**Date:** 2026-11-26
**Iteration:** 117 (item 1, with item 2 sharing the rule)

## Context

The spell-check underline and the find outline are both painted from a cached list of source byte
ranges, and both are gated on a revision: `spellcheck_revision == document revision`,
`find.revision == Some(document revision)`. Ordinary typing keeps that gate true because the edit
pipeline rebases the ranges through the `EditOutcome` before the next frame.

`Cmd+Z` and `Shift+Cmd+Z` do not go through that pipeline. `edit_history` calls
`document.editor.undo()`/`redo()`, which restore a rope snapshot and advance the revision, then
invalidates the projection. The cached ranges still describe the previous revision, so every
decoration disappears until the next asynchronous pass (spell check) or find result lands. That empty
window is the reported blink.

Typing while the find bar is open has the same defect for the find set: the document revision moves on
every keystroke, but only the spell cache was rebased, so the outlined hits vanished and returned.

## Decision

**A history move rebases the live decoration caches by the text difference.** Before the move the
window reads the current revision's source through the revision-addressed snapshot the render already
filled; after the move it reads the restored revision's source and calls `rebase_ranges_by_text`. The
rule is the one already used for a late spell-check answer: a range wholly before the difference keeps
its bytes, a range after it shifts by the length change, and a range the difference intersects is
dropped because the text it named no longer exists. The cache's revision becomes the restored one, so
the existing paint gate keeps painting.

**Every ordinary edit rebases the find set too.** `rebase_find_cache_after_edit` is called from
`platform_edit_applied` and from the command edit path, next to the spell-check rebase. It uses the
same `rebase_source_ranges_after_edit` rule as typing. The active hit follows the surviving match
whose start is at or after the old one; an emptied set names index zero.

**Suggestions stay.** Spell-check corrections are keyed by word, not offset, and the rebase has
already dropped every range it cannot vouch for. A right-click menu on a word the undo did not touch
therefore keeps its suggestions.

`EditOutcome` was not extended with an undo variant. A history move can span several edits, so there
is no single old/new range to describe it; the text difference is the honest description, and undo is
one whole-document snapshot copy per gesture rather than one per keystroke. The copy is skipped
entirely when neither cache is live for the document.

## Alternatives

- **Add `undo() -> Option<EditOutcome>` in core.** Rejected for this change: a multi-edit history
  move has no one `old_range`/`new_range`, and every existing caller would have to change for a value
  only two decoration caches read.
- **Clear both caches on undo and accept the blink.** Rejected: that is the defect.
- **Keep the old ranges until the new pass arrives without rebasing.** Rejected: the offsets would
  name different words after a length change, which is how an underline lands on the wrong syllable.

## Consequences

- Undo, redo and typing while the find bar is open keep their decorations on the frame immediately
  after the change. A range the change intersects is the only thing that disappears, which is the
  same one-frame honesty the typing path already had.
- The active find index can point at a different match ordinal in the same frame. It always names a
  surviving match, never an offset into a text that no longer exists.
- The next spell-check or find pass remains the authority: the rebased set is a statement about the
  moved bytes, not a substitute for the pass.
- Regression tests: `a_rebased_find_set_keeps_naming_the_same_match`, plus the existing
  `rebase_source_ranges_after_edit` and `rebase_ranges_by_text` suites.
