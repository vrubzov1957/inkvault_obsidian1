# ADR-0256: the cursor's selection history is bounded, and undo snapshots do not carry it

- Status: accepted
- Date: 2026-11-15
- Iteration: 114
- Related: ADR-0035 (revision identity), ADR-0237 (revision-keyed editor caches)

## Context

The installed 0.1.0-112 process reached a 1041 MB physical footprint while `ps` RSS stayed near
41 MB. `heap -s` found 12 032 674 live 32-byte blocks, `199 × 304 KB`, `60 × 704 KB` and
`196 × 720 KB` buffers. `leaks` accounted for only 16.5 MB; 98.9 % of the nodes were reachable, so
this was retention, not a missing `free`.

`MallocStackLogging` on an isolated build named the owner:

- the push path is `EditorAdapter::replace_impl → Cursor::set_offset → Cursor::set_insert →
  Cursor::set_mode → history_selections.push(selection.clone())`;
- the copy path is `replace_impl → self.undo.push((rope.clone(), cursor.clone())) →
  Vec<Selection>::clone → Vec<SelRegion>::clone`.

`floem_editor_core::Cursor` (pinned `=0.2.0`) has a public `history_selections: Vec<Selection>`.
`set_mode` appends the previous selection on every `set_offset`/`set_insert`, and **no code in the
dependency tree reads the field**. The adapter keeps a bounded undo stack of 256 records, but each
record cloned the whole cursor, so each edit copied the entire growing history into a new snapshot.
The cost is quadratic until the stack fills, then linear with a 256× multiplier: 8 000 typed
characters produced `256 KB × 256` buffers and 2 132 502 live 48-byte blocks in the lab; the
installed process showed the same structure at 12 million blocks.

The full measurements and the reproduction are in
`docs/working/inkvault-iteration-114-memory-leak-report-20261115.md` and
`docs/working/inkvault-iteration-114-memory-leak-intermediate-20261115.md`.

## Decision

Keep the fix in `crates/core/src/document/editor_adapter.rs`; do not fork the pinned dependency.

- `CURSOR_HISTORY_LIMIT = 16` bounds the live cursor's append-only history. A small tail is kept
  for any future caller instead of clearing the field entirely.
- `snapshot_cursor` clones the cursor but clears `history_selections`; every undo, redo and IME
  composition snapshot goes through it. The snapshot still carries the rope, the caret and the
  `Insert(Selection)` mode, which is what undo restores.
- `move_cursor` is the single wrapper for `Cursor::set_offset`; it trims the history after the move.
  `select` trims after `set_insert`. Routing all cursor movement through one function is what stops
  a later call site from reintroducing the growth.

Behaviour is unchanged: the field is write-only in the pinned crate, and the undo contract is the
buffer plus its selection, not the dead history.

## Alternatives

- **Fork or patch `floem-editor-core`.** Rejected: the crate is pinned exactly, the field is public,
  and a fork adds a second editor-core source to maintain for a one-line invariant.
- **Reduce the undo depth.** Rejected: it changes a reader-visible feature and still copies the
  history into every remaining snapshot.
- **Store `(Rope, offset)` instead of `(Rope, Cursor)`.** Rejected for this iteration: it is a larger
  refactor and would lose multi-region selections and IME composition mode; clearing one dead field
  is the smaller change with the same memory result.
- **Clear the live history completely.** Rejected: a 16-entry tail costs almost nothing and leaves
  the field usable if a future caller starts reading it.

## Consequences

- Easier: every undo record now costs one selection instead of a history copy; 256 records per
  document are bounded at roughly 12 KB rather than hundreds of megabytes.
- Harder: the next `floem-editor-core` upgrade must check whether it starts reading
  `history_selections`. If it does, the trim becomes a visible behaviour and this ADR needs a
  successor.
- Must be maintained: `cursor_history_tests::selection_history_is_bounded_and_undo_snapshots_drop_it`
  is the regression test; it fails on the previous tree with `live selection history grew to 800`.
  The iteration-38 source guard now names `move_cursor`, so a future refactor cannot silently drop
  the document-edge movement.
