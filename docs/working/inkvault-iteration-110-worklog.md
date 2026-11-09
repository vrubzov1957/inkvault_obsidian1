# InkVault — iteration 110 working document

Status: complete
Started: 2026-11-09
Reader's brief: two defects (atomic image deletion, one owner per note path) plus a Git lifecycle
edge-case reference that the next implementation and its unit tests must follow.

## 1. Task

| # | Item | Acceptance criterion | State |
|---|---|---|---|
| 1 | **Backspace on a collapsed picture deletes the whole construct.** One `Backspace` with the caret after a collapsed `![alt](target)` — file image or a megabyte of `data:` payload — removes the whole construct, not one byte. The same holds when the caret is *inside* the construct and when a mouse selection covers any part of it. | A unit test over a real `DisplayMap` asserts the deleted range equals the whole `VisualRun::Image` span for: caret at the construct end, caret inside the payload, a selection covering half of it, a selection ending exactly at its start (must **not** delete). The window handler is wired ahead of the generic grapheme `Backspace`. | **done** |
| 1b | The half-eaten state must be unreachable. | After the fix, no gesture can leave `![alt](base64…` (a payload that stops being an image and stops wrapping). Verified by the same tests: the deleted range is always a whole construct. | **done** |
| 2 | **A note's path has exactly one owner.** A note deleted in Finder, rescued into `.inkvault/trash` by the auto-commit (by design, confirmed by the reader), leaves a `SaveState::Missing` document in memory. A newly created note must never be given that path, must never show the deleted note's buffer, and the phantom must be removable. | (a) `create_note_in_storage` skips a name a live document owns (folders are out of scope: a document is a file, so no tombstone exists for one — Q3); (b) trashing a path whose document is `Missing` detaches the tombstone instead of refusing with "File operation blocked by unresolved note state"; (c) a dirty tombstone's buffer is written into `.inkvault/trash` before the detach, so nothing is lost; (d) a file that reappears at a dirty tombstone's path is a conflict, never a silent reload. | **done** |
| 3 | **Git lifecycle edge-case reference, ≥ 20 cases.** One document listing every Git-adjacent gesture the app has (trash in-app, trash detected outside, restore from trash, delete a committed note, rename in-app clean/dirty/untracked/ignored, rename and move in Finder, move in-app, conflicts, locks, protected vaults, control files, OS junk, LFS media, timer races), each with its expected disk/index/HEAD/trash/document outcome, the invariant it protects, the code that implements it and the test that proves it. | `docs/architecture/inkvault-git-lifecycle-edge-cases-v1.md` has ≥ 20 numbered cases, each naming a test (existing or added this iteration), and a case→test table. Every case that is not implemented is marked `gap` with the reason. | **done** |

## 2. Initial repository state

- Branch `main`, HEAD `46f394d` (iteration 109, third pass), working tree clean, no stash.
- Toolchain pinned 1.99.1; every cargo invocation through `scripts/cargo_toolchain.sh` or `just`.
- The reader's live vault for reproduction: `/Users/user/Desktop/1212` (read only).

### 2.1 Evidence gathered from the reader's vault (read only)

| Fact | Evidence |
|---|---|
| The note was deleted in Finder and rescued into the trash by design. | `.inkvault/trash/00000001794251731425-Без названия 2.md`, 2 180 396 B, committed by `e8e9b79 Trash (deleted outside InkVault)` at 22:15. |
| The reader then excluded that note from Git by hand. | `.gitignore` is exactly one line, `/Без названия 2.md`, added in `29d5654` at 22:15:32. |
| The re-created note is **not** the rescued note. | `Без названия 2.md` in the vault root is 0 B, 23:24, and is `!!` ignored — a different file from the 2 MB trash entry. |
| A second untitled note exists and is tracked. | `Без названия 3.md`, 0 B, committed by `f24d093`. |
| The app has a second, unowned trash entry from the same session. | `.inkvault/trash/00000001794255934715-Без названия 4.md`, 0 B, 23:25. |

Conclusion: two files with one path — the `Missing` document left by the external delete, and the
new 0 B file the create gesture made. That state is what the refusal and the stale buffer both come
from. The exact keystroke order could not be replayed (no live session; the debug bridge refuses
`click` and `screencapture` fails on this host), so the fix removes the *class* of state rather than
the one event sequence — see §4.

## 3. Code map

| Area | File | Responsibility | What changes |
|---|---|---|---|
| Projection runs | `crates/core/src/display_map/builder.rs` | `VisualRun::Image` carries the whole construct's source span | none (the span is already exact) |
| Atomic table constructs | `crates/app/src/ui/window/table_keys.rs` | `table_atomic_span` — the existing "one glyph, several bytes" rule | read as the pattern, not changed |
| Table key handling | `crates/app/src/ui/window/table_edit.rs` | `table_atomic_delete` / `table_atomic_step` — the window half | read as the pattern, not changed |
| New | `crates/app/src/ui/window/atomic_inline.rs` | pure image construct spans + delete/step targets, tested over a real `DisplayMap` | new |
| Key dispatch | `crates/app/src/ui/window/mod.rs` (~6623) | the `!control && !alt && !platform` block that owns `Backspace`/`Delete`/arrows | call the image handler first |
| Note naming | `crates/core/src/vault/storage/operations.rs` | `create_note_in_storage` / `create_folder_in_storage` | take reserved paths and skip them |
| Create gesture | `crates/app/src/ui/window/mod.rs` (~16175 `spawn_create_with_parent`, ~4082) | builds the name, spawns the create | compute the reserved set from live documents |
| File-operation gate | `crates/app/src/ui/window/mod.rs` (~7855 `begin_file_operation`) | refuses when an affected document is `Conflict`/`Missing` | `Missing` no longer refuses a trash |
| External observation | `crates/app/src/ui/window/mod.rs` (~4479 `ExternalObserved`) | decides reload vs conflict | `Missing { dirty: true }` counts as dirty |
| Trash writer | `crates/app/src/git/trash.rs` | `trash_name`, `ensure_trash_dir`, the rescue | add a buffer-into-trash helper |

## 4. Hypotheses and checks

| # | Hypothesis | Check | Result |
|---|---|---|---|
| H1 | `Backspace` after a collapsed picture deletes one grapheme because the editor adapter has no notion of the projection. | `editor_adapter.rs:311` — `backspace` is `prev_grapheme_offset` over the rope; the window calls it at `mod.rs:6682` with no construct awareness. | **confirmed** |
| H2 | The atomic-construct rule already exists for table cells and can be reused for images. | `table_keys.rs:375 table_atomic_span`, `table_edit.rs:228 table_atomic_delete`, `table_edit.rs:258 table_atomic_step`. | **confirmed** |
| H3 | The new note was given the path of the `Missing` document because the name is chosen against the disk scan only. | `create_note_in_storage` loops on `storage.create_file` (a disk collision); nothing consults `vault.documents`. | **confirmed** |
| H4 | The refusal the reader saw is `begin_file_operation`'s `SaveState::Missing` arm. | `mod.rs:7880-7897` — the notice text is exactly "File operation blocked by unresolved note state". | **confirmed** |
| H5 | The stale buffer is the `Missing` document's own buffer, still attached to the path. | `handle_external_deltas` marks the document `Missing` and keeps it; nothing detaches it while the path is absent. | **confirmed** |
| H6 | A file that reappears at a dirty tombstone's path is silently reloaded, discarding the buffer. | `ExternalObserved` (~4511): the `dirty` predicate lists `Dirty`/`Saving`/`Conflict` but not `Missing`. | **confirmed** (a second, latent data-loss bug) |

## 5. Work plan

- [x] 5.1 `atomic_inline.rs` with the pure rule + tests over a real `DisplayMap`.
- [x] 5.2 Window handlers `image_atomic_delete` / `image_atomic_step`, wired ahead of the generic arms.
- [x] 5.3 `create_*_in_storage` take reserved paths; the create gesture passes live documents.
- [x] 5.4 `begin_file_operation`: a `Missing` document does not block a trash; detach the tombstone
      after writing a dirty buffer into the trash.
- [x] 5.5 `ExternalObserved`: `Missing { dirty: true }` is dirty.
- [x] 5.6 `docs/architecture/inkvault-git-lifecycle-edge-cases-v1.md`, ≥ 20 cases, case→test table.
- [x] 5.7 Tests: core (naming), app (atomic image, tombstone), Git (buffer-into-trash).
- [x] 5.8 Guards: audit entries for the two rules, `dist/cases.iteration-110.json`, probe.
- [x] 5.9 Docs: ADR-0251 (one owner per path), ADR-0252 (an image is atomic), CHANGELOG, worklog,
      report, i18n catalogue.

## 6. Decisions, risks, must-not-break

- **D1 — The atomic rule is per construct, not per byte.** Reuse the table rule's shape (a pure
  function over the projection, a window half that applies it) rather than inventing a second
  mechanism. Images are asked **first**, because an image inside a table cell is an image.
- **D2 — A selection grows to cover an image it touches, but only strictly.** A selection ending
  exactly at the construct's start must not eat it: `Backspace` with a selection before a picture is
  a text deletion.
- **D3 — `Missing` is a tombstone, not a file.** It owns no path: it never blocks a trash, and it is
  never the document a new file at that path resolves to.
- **D4 — A dirty tombstone's buffer goes into the trash before the detach.** The rescue copies
  `HEAD`'s version, not the buffer, so the buffer is the only copy of the unsaved tail.
- **D5 — The naming reservation is by live document, not by `Missing` only.** A clean document that
  is open already collides on disk; reserving all of them is one rule instead of two.
- **Must not break:** the table's atomic delete/step; the rescue's rename pairing; `.gitignore`
  management; the `Trash (deleted outside InkVault)` commit message the reader's history depends on;
  the four gates.

## 7. Open questions

- **Q1 — Should a *rename* of a tombstone resurrect the buffer under the new name?** No: the tree has
  no node for a missing path, so the gesture cannot target it. The reader gets trash (detach) and
  close instead. Acting on the cautious option.
- **Q2 — Should the reserved set include documents in other windows?** The window is the owner of
  `vault.documents`; a second window on the same vault has its own set. Out of scope, noted in the
  report.
- **Q3 — Does the reservation apply to `create_folder_in_storage`?** No. A document is a file, so a
  tombstone only ever names a file path; a folder would have to be called `note.md` to collide. The
  asymmetry is deliberate and recorded in ADR-0251 rather than hidden.
- **Q4 — Is `RenameHistory::NoCommits` reachable?** Not from `rename_history`: `git status` reports a
  staged file in an empty repository as `1 A. …`, so the changes question answers first. The arm stays
  as a defensive branch and C5's test pins both the real behaviour and the arm's own sentence.

## 8. Verification log

| Command | Result | Note |
|---|---|---|
| `cargo test -p inkvault-app --bins file_gate` | 11 passed | the pure gate, after `notice_count` was deleted (see §9) |
| `cargo test -p inkvault-app --bins atomic_inline` | 13 passed | over real `DisplayMap`s |
| `cargo test -p inkvault-core --lib storage::operations` | 6 passed | the second naming authority |
| `cargo test -p inkvault-app --bins vault_model` | 22 passed | five of them A6 |
| `cargo test -p inkvault-app --bins a_failed_trash_commit` | 1 passed | A8, a real `pre-commit` hook |
| `cargo test -p inkvault-app --bins an_empty_repository_renames` | 1 passed | C5, and the `NoCommits` finding |
| `cargo test --workspace` | 875 app + 264 core, 0 failed | after `cargo fmt` |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean | two findings fixed: dead `notice_count`, `then` → `then_some` |
| `cargo fmt --all --check` | clean | |
| `bash scripts/source-audit.sh` | **PASS=1025 FAIL=0** | three new guards: one per item and one for the documents |
| `python3 guard_probe.py … dist/cases.iteration-110.json` | **non-vacuous 11/11** | run with no cargo or audit in flight |
| `i18n_catalog.py --check` / `--coverage` | 805 ids, fully covered | one new message id |
| `cargo deny` | **not run** | not installed on this host |

## 9. Step log

| Time | Step | Next |
|---|---|---|
| 23:38 | Recon of the reader's vault and of the two code paths; H1–H6 confirmed; this document. | Implement 5.1 |
| 23:52 | `atomic_inline.rs` + 13 tests; two of them failed on a single-block lookup, fixed by asking two blocks in a direction-dependent order. | 5.2 |
| 00:05 | Image arms wired ahead of the table rule and the grapheme arms. | 5.3 |
| 00:14 | `create_note_in_storage` takes `reserved`; `unreferenced_tombstones` added; 6 + 4 tests. | 5.4 |
| 00:26 | `drop_tombstone`, the `Created`/`Changed` split, the `ExternalObserved` guard, `write_buffer_into_trash`. | 5.6 |
| 00:41 | The Git case book: 10 invariants, 37 cases, case→test map, §4 gaps. | Close the gaps |
| 01:02 | `file_gate.rs` — the pure refusal decision, 12 tests (11 after one was deleted). | Gap tests |
| 01:14 | A6 (five tests over `tabs_after_file_removal`), A8 (a failing `pre-commit`), C5 (an empty repository — and the `NoCommits` finding). | Docs |
| 01:31 | ADR-0251, ADR-0252, README index, CHANGELOG, this worklog, the iteration report. | Guards |
| 01:44 | Three audit guards + eleven probe cases; clippy found `notice_count` dead and a lazy `then`; both fixed. | Gates |
| 01:52 | All four gates green (audit 1024/0, clippy clean, fmt clean, 875 + 264 tests). | Commit |
