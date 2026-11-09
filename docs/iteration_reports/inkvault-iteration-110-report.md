# InkVault iteration 110 report

## Status

**Status: SUCCESS**

- Date: 2026-11-09
- Items: two reader-reported defects and one reference document (plus the gap tests the document named)
- ADRs: [0251](../adr/0251-iteration-110-a-path-has-one-owner.md),
  [0252](../adr/0252-iteration-110-a-picture-is-one-object.md)
- Worklog: `docs/working/inkvault-iteration-110-worklog.md`
- Reference: `docs/architecture/inkvault-git-lifecycle-edge-cases-v1.md`

## Summary

Two defects, both reported from the reader's real vault, both a state the app could enter and never
leave.

**A picture was one glyph on screen and one byte for `Backspace`.** With the source collapsed, one
keystroke removed a single character of `![alt](photo.png)`, the line stopped being an image, and — for
a `data:` payload — a 1.9 MB base64 line became a 1.9 MB word that cannot wrap, which is why the editor
then crawled. The projection already carried the whole construct's source span; the keyboard simply
never asked for it. The rule is now the table's own rule, one construct at a time, for `Backspace`,
`Delete` and the arrow keys, with a selection growing to cover a picture it intersects and **not**
growing to cover one it merely ends at.

**A note deleted in Finder left a phantom that owned its path.** The rescue into `.inkvault/trash/` is
by design and was confirmed as such by the reader. What was missing was the end of the `Missing` state:
the document kept the path, so the next new note was given it and opened showing the deleted note's
buffer, and the row could be neither renamed nor trashed ("File operation blocked by unresolved note
state"). The path now has one owner — the naming rule consults live documents as well as the disk, a
file operation drops a tombstone instead of being refused by it, a dirty buffer goes into the trash
before the drop, and a file that appears at a tombstone's path loads as its own document. The refusal
decision is a pure function now, which is what let the `Conflict`/`Missing` split be tested at all.

**The Git case book** lists ten invariants and 37 numbered cases across six groups, each with its
disk/index/`HEAD`/trash/document outcome and the test that proves it. Writing it exposed three
untested claims; all three are now tests, and two more are recorded as decisions instead of gaps.

## What changed

1. **Atomic pictures** (`ADR-0252`)
   - `crates/app/src/ui/window/atomic_inline.rs` — the pure rule (`image_delete_span`,
     `image_step_target`) plus the window half (`image_atomic_delete`, `image_atomic_step`), 13 tests
     over real `DisplayMap`s.
   - `crates/app/src/ui/window/mod.rs` — the two arms wired into the `!control && !alt && !platform`
     block **ahead of** the table rule and the generic grapheme arms.
   - Two properties are load-bearing and each has a test: the block lookup asks **two** blocks in a
     direction-dependent order (a caret at a line's end belongs to the next block), and the selection
     rule is strict on both sides.

2. **One owner per path** (`ADR-0251`)
   - `crates/core/src/vault/storage/operations.rs` — `create_note_in_storage` takes `reserved` and skips
     it before the filesystem is asked (6 tests).
   - `crates/app/src/models/vault_model.rs` — `unreferenced_tombstones` (a `Missing` document no tab
     shows) and `tabs_after_file_removal` (a trashed note closes its tab even when pinned; 5 tests).
   - `crates/app/src/ui/window/file_gate.rs` — `file_operation_gate`, the pure refusal decision (11
     tests).
   - `crates/app/src/ui/window/mod.rs` — `drop_tombstone`, the `Created`/`Changed` delta split, the
     `ExternalObserved` guard, the reserved set for the create gesture.
   - `crates/app/src/git/trash.rs` — `write_buffer_into_trash` (2 tests).

3. **The Git case book** — `docs/architecture/inkvault-git-lifecycle-edge-cases-v1.md`: 10 invariants
   (I1–I10), 37 cases (A1–A10, B1–B9, C1–C7, D1–D2, E1–E4, F1–F5), a case index with a status per case,
   and a case→test map. §4 records what is still untested and why.

4. **Gap tests closed** — A6 (five pure tests), A8 (a real repository with a failing `pre-commit`, so
   the trash rollback is proven: the note is back, the trash is empty, the index is clean, `HEAD` has not
   moved), C5 (an empty repository: the rename goes through Git and its first two commits are the
   rename's own).

5. **Guards** — three new audit guards (1025 checks total) and eleven probe cases proving each non-vacuous.

## Findings

- **`RenameHistory::NoCommits` is unreachable from the rename preflight.** `git status --porcelain=v2`
  reports a staged file in an empty repository as `1 A. …`, so `status.changed` answers first and the
  preflight returns `Dirty`. That is the right order — "commit it first" is actionable, "Git has no
  commit that holds it" is not — so the arm stays as a defensive branch and the test pins both the
  actual behaviour and the arm's own sentence.
- **An empty repository's rename creates two commits.** `Dirty` is history-preserving, so the note is
  committed and then moved; in an empty repository those are the repository's first two commits. Pinned
  by `an_empty_repository_renames_through_git_and_its_first_commits_are_the_rename`.
- **A latent data-loss bug in `ExternalObserved`.** A file reappearing at a *dirty* tombstone's path was
  reloaded, discarding a buffer that existed nowhere else. Fixed in the same change as the tombstone
  work.
- **The `Missing` state had no end.** That is the single sentence behind all three symptoms.

## Changed files

- `crates/app/src/ui/window/atomic_inline.rs` (new), `crates/app/src/ui/window/file_gate.rs` (new) —
  the two pure rules and their tests.
- `crates/app/src/ui/window/mod.rs` — the key arms, the gate call, `drop_tombstone`, the delta split,
  the reserved set, the refusal notices.
- `crates/app/src/models/vault_model.rs`, `crates/app/src/models/mod.rs` — `unreferenced_tombstones`,
  `tabs_after_file_removal`, five tests.
- `crates/core/src/vault/storage/operations.rs` — the second naming authority.
- `crates/app/src/git/trash.rs`, `crates/app/src/git/mod.rs` — `write_buffer_into_trash`, the A8 test.
- `crates/app/src/git/command.rs` — the C5 test.
- `crates/app/assets/locales/ru.json` — one new message id.
- `scripts/source-audit.sh`, `dist/cases.iteration-110.json` — two guards, nine probe cases.
- `docs/adr/0251-*`, `docs/adr/0252-*`, `docs/adr/README.md`,
  `docs/architecture/inkvault-git-lifecycle-edge-cases-v1.md`,
  `docs/working/inkvault-iteration-110-worklog.md`, `CHANGELOG.md`, this report.

## Checks

| Gate | Command | Result |
|---|---|---|
| Audit | `bash scripts/source-audit.sh` | **PASS=1025 FAIL=0** |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | **clean** |
| Format | `cargo fmt --all --check` | **clean** |
| Tests | `cargo test --workspace` | **875 app + 264 core + integration suites, 0 failed** |
| i18n | `i18n_catalog.py --check` / `--coverage` | **805 ids, 1 catalog, fully covered** |
| Probe | `guard_probe.py scripts/source-audit.sh dist/cases.iteration-110.json` | **non-vacuous 11/11** |
| `cargo deny` | — | **not run** (not installed on this host) |

The plugin crates (`plugins/read-aloud`, `plugins/markdown-cleanup`) are outside the workspace and were
not touched this iteration; their gates were not re-run.

## Limitations and what is not verified

- **No live verification.** The debug bridge refuses `click` and `screencapture` fails on this host, so
  pointer behaviour is argued from geometry, never observed. Both defects were reproduced from the
  reader's vault state (read only) and from code, not by replaying their keystrokes.
- **Two cases stay manual by decision**: A9 (a trash in a vault with no repository — the only test would
  litter the reader's own `~/.Trash`) and A10 (a Cryptomator vault, which needs a fixture vault).
- **A7 (trash while a save is in flight)** and the **watcher half of F3** need a `WorkspaceWindow`
  harness. The gate they exercise is covered; the call site is not.
- **B1's rescue rollback** (`discard_rescued_copies`) is still untested — the same `core.hooksPath`
  trick would cover it, and it is the cheapest remaining win.
- **A folder named exactly like a tombstone's path** is out of scope: a document is a file, so no
  tombstone exists for folders and the reservation does not apply to `create_folder_in_storage`.
- **Editing a picture's Markdown still requires source mode** (ADR-0249's recorded limitation), now with
  a second reason to keep it that way: source mode is the one place a construct is *not* atomic.
