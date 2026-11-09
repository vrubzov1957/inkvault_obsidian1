# ADR-0251: A path has one owner, and a tombstone owns nothing

- Status: Accepted
- Date: 2026-11-09
- Scope: iteration 110, item 2 (a note deleted outside the app left a phantom document)
- Related: ADR-0117 (a rename Git cannot carry still happens), ADR-0248 (`.gitignore` is a vault file),
  `docs/architecture/inkvault-git-lifecycle-edge-cases-v1.md` cases **B8**, **F1–F4**

## Context

The reader deleted a note in Finder. The auto-commit rescued its last committed version into
`.inkvault/trash/` — which is the designed behaviour and the behaviour they want: *"Без имени 2 был
удален в finder, а механизм автокомита-восстановления восстановил-создал его в корзину и связав
историю — так и должно по замыслу ux было"*. The document in memory was then marked
`SaveState::Missing`: the file is gone, the buffer is still here, and **the document still owns the
path**.

Three separate answers then went wrong, and each one alone is enough to lose the reader's work or
block them:

1. **The name was chosen against the disk alone.** `create_note_in_storage` looped until
   `storage.create_file` returned something other than `StorageError::Collision`. The disk did not hold
   `Без названия 2.md` any more, so the next new note was given exactly that path — and resolved to the
   `Missing` document that still owned it. The new note opened showing the **deleted** note's buffer.
2. **`Missing` refused file operations.** `begin_file_operation` refused every gesture when an affected
   document was `Conflict` *or* `Missing`, with "File operation blocked by unresolved note state". For a
   `Conflict` that is right — two contents claim one path and the operation would have to pick a winner.
   For a `Missing` document it is wrong: there is nothing on disk to rename or trash, the state cannot
   be "resolved" because the file is gone, and the reader was told to resolve something they had
   already deleted. That is the report: *"не удаляется и даже не переименовывается"*.
3. **A dirty tombstone could be silently replaced.** `ExternalObserved` counted `Dirty`, `Saving` and
   `Conflict` as "the reader has work here" but not `Missing`. When a file reappeared at a dirty
   tombstone's path, the document was reloaded from it and the buffer — the only copy of the tail after
   the last commit — was discarded without a word.

The root cause is one sentence: **nothing ever ended the `Missing` state.** The rescue copies `HEAD`,
the editor marks the document `Missing` so it will not write over a file somebody else removed, and
then the state simply persisted — owning a path no file occupied, for the rest of the session.

## Decision

**A vault-relative path has at most one owner: at most one live document, and at most one file. A
`Missing` document is a tombstone — it holds a buffer and a history, and it owns no path at all.**

- **Naming consults two authorities.** `create_note_in_storage` takes the set of paths live documents
  own and skips a name that is reserved exactly as it skips a disk collision. The window builds that set
  from `vault.documents`, minus the tombstones no tab shows — so a note the reader has open is never
  duplicated even when the disk is free, and a note they deleted does not keep its name reserved
  forever.
- **A tombstone is dropped, not resolved.** `begin_file_operation` collects `Missing` documents under
  the source path and drops them before the gesture runs. The refusal now names only `Conflict`.
- **Dropping a tombstone can cost a copy.** A dirty buffer is written into `.inkvault/trash/` under the
  same `<stamp>-<path>` name a rescued file gets, so it lists and restores like one; the write does not
  commit (the timer already commits `.inkvault/trash`). Without a repository there is nowhere to put it
  and the tombstone is **kept** — a buffer is not something this app throws away.
- **A tombstone is never reloaded and never silently replaced.** `ExternalObserved` returns early for a
  `Missing` document, and the watcher's `Created`/`Changed` deltas drop the tombstone before the file is
  loaded as its own document. A file that appears at a tombstone's path becomes a *new* document, never
  the old one with new contents.
- **The decision is a pure function.** `ui/window/file_gate.rs::file_operation_gate` answers
  `Proceed { affected, tombstones }` or `Refused(reason)` from `(kind, mirror, busy, documents)`. The
  window supplies its two ambient facts and performs the effects. It does not decide — which is what
  made the `Conflict`/`Missing` split untestable for a whole release.

## Consequences

- The reader's reproduction now behaves: a new note gets a free name, the phantom is gone from the tab
  list and the file list, and the row can be renamed and trashed.
- The `Missing` state has an end. It lasts as long as a tab shows the document, and no longer.
- `unreferenced_tombstones` is the rule that defines "reachable": `current_file`, `back` and `forward`
  count, because a document the reader can walk back to is still on screen in the only sense that
  matters.
- A dirty tombstone leaves a copy in the trash **without** a commit, so for one timer tick the trash
  folder holds an uncommitted file. That is deliberate: the alternative is blocking the reader's
  gesture on a commit, and the copy is already on disk either way.
- The gate's order is now a stated fact rather than an accident: mirror refusal, busy window, conflict,
  tombstones. Ambient refusals come first because they are about the gesture; a conflict beats a
  tombstone beside it because the conflict's resolution may rewrite the very file the buffer would have
  been copied from.
- **Not covered:** a folder named exactly like a tombstone's path (a directory called `note.md`). A
  document is a file, so no tombstone exists for folders and the reservation does not apply to
  `create_folder_in_storage`. Recorded as Q3 in the iteration worklog.

## Alternatives considered

- **Make `Missing` resolvable instead of dropping it** (a "restore from trash" button in the conflict
  banner). It answers a question the reader did not ask, and leaves the phantom in the document table
  until they answer it — the state that caused the bug, now with a prompt.
- **Reserve names from the disk *and* the trash folder.** It would forbid every name the reader has ever
  deleted, which is the opposite of what a trash is for.
- **Sync `sidebar_panel_mode` / keep the tombstone's path in a side table.** The same mistake ADR-0094
  and ADR-0098 record in another area: a second authority for one fact. The path is owned by the
  document or by nobody.
- **Write the dirty buffer to a `.inkvault/recovered/` folder.** A second kind of trash with its own
  listing, its own restore and its own retention. `.inkvault/trash/` already has all three, and its
  names already encode the original path.
