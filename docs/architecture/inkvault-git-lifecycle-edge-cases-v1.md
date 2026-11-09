# InkVault — Git lifecycle edge cases v1

Status: reference for implementation and unit tests
Date: 2026-11-09
Scope: every gesture in InkVault that touches Git's view of a file — deleting, trashing, restoring,
renaming, moving, committing, and the same gestures performed **outside** the app — with the outcome
each one must produce on disk, in the index and `HEAD`, in `.inkvault/trash/`, and in the open
document set.
Normative baseline: `inkvault-implementation-foundation-handbook-v1.md`,
`inkvault-git-integration-research-v1.md`; the rules themselves are recorded in the ADRs named per
case.

> This document exists because one of these cases produced a reader-visible bug (case **B8**): a note
> deleted in Finder was rescued into the trash by design, and then the next new note was given its
> path, showed the deleted note's buffer, and refused to be renamed or trashed. The cases below are
> written so that the *state*, not the keystroke order, is the subject: each one names what must be
> true afterwards, and the test that proves it.

## 0. How to use this document

1. Before changing anything in `crates/app/src/git/`, find the cases your change touches in §2.
2. Read the invariant in §1 that the case protects. An invariant that two cases state differently is
   a contradiction, and the contradiction is the bug.
3. Keep the case→test map (§5) green. A new case needs a new test; a case with no test is marked
   `gap` in §2 and must be said out loud in the iteration report.
4. Manual cases (the ones that need a window) have numbered steps in their entry. They are `manual`,
   never `passed`.

## 1. The invariants

| Id | Invariant | Why it exists |
|---|---|---|
| **I1** | **One owner per path.** At most one live document and at most one file per vault-relative path. A path is free only when the disk does not hold it **and** no tab shows a document that owns it. | Two owners is how a new note inherited a deleted note's buffer (B8). |
| **I2** | **A delete leaves the content somewhere the app can list and restore** — `.inkvault/trash/` — with a commit that pairs the deletion with the copy. | A loss that only exists in `git log` is a loss the app cannot show. |
| **I3** | **A delete is one commit.** Trashing a file or a folder leaves no half state in the index, and the message names what happened. | A half-staged delete is a row the reader has to tidy up. |
| **I4** | **A rename is recorded as a rename** when Git can carry it, so `git log --follow` walks through the old path. | History that stops at a rename is history the reader cannot use. |
| **I5** | **Git is written only when the reader asked.** A rename Git cannot carry happens on disk and says why; a rename of an ignored path never produces a commit. | An unwanted commit is worse than a lost rename. |
| **I6** | **The repository's control files are content; OS junk is not.** `.gitignore` and `.gitattributes` are committed vault files. `.DS_Store` and its siblings are never a change row and never rescued. | Two wrong answers for one file: an invisible note, or a junk commit every hour. |
| **I7** | **The reader's unsaved text is never silently dropped.** When a buffer exists nowhere else, it is written into the trash before the document is let go. | The rescue copies `HEAD`; the tail after the last commit exists only in memory. |
| **I8** | **An unresolved conflict blocks; a tombstone does not.** A file operation is refused while an affected document is `Conflict`. It is never refused because an affected document is `Missing`. | The refusal must name a state the reader can act on. |
| **I9** | **The repository is never inferred.** Every Git call goes through the one resolver and the one serialized worker; a repository above the vault is inherited, one at the home directory is not. | A second authority is a second answer. |
| **I10** | **A failed operation leaves no trace.** A trash or rename that fails rolls back the copy it wrote and the index rows it staged. | The next attempt must start clean, not stack duplicates. |

## 2. Case index

`covered` = a unit test in this repository asserts the outcome. `manual` = the gesture needs a window;
the expected outcome is stated, the numbered steps are in the entry. `gap` = no test; the reason is
in §4.

| # | Gesture | Invariant | Status |
|---|---|---|---|
| A1 | Trash a clean, committed note (in-app) | I2 I3 I4 | covered |
| A2 | Trash a committed note with unsaved edits (in-app) | I2 I3 I7 | covered |
| A3 | Trash an untracked note (in-app) | I2 I3 | covered |
| A4 | Trash an ignored note (in-app) | I2 I5 | covered |
| A5 | Trash a folder (in-app) | I2 I3 | covered |
| A6 | Trash the note a locked tab shows | I2 I3 | covered (rule) |
| A7 | Trash while a save is in flight | I3 I7 | manual |
| A8 | Trash fails in Git (lock, hook) | I10 | covered |
| A9 | Trash in a vault with no repository | I2 | manual (by decision — see §4) |
| A10 | Trash in a protected (Cryptomator) vault | I2 | manual |
| B1 | Delete a committed note in Finder | I2 I3 I4 | covered |
| B2 | Delete an untracked note in Finder | I2 I3 | covered |
| B3 | Delete a folder in Finder | I2 I3 | covered |
| B4 | Delete in Finder, bytes survive nowhere | I2 | covered |
| B5 | Delete a copy inside `.inkvault/trash` | I2 | covered |
| B6 | Delete `.DS_Store` / OS junk | I6 | covered |
| B7 | Delete `.gitignore` / `.gitattributes` | I6 | covered |
| **B8** | **Delete in Finder, then create a note with the same name** | **I1 I8** | **covered (this iteration)** |
| B9 | Delete in Finder while the app is closed, then open it | I1 I2 | manual |
| C1 | Rename a clean, committed note (in-app, with history) | I4 | covered |
| C2 | Rename a committed note with uncommitted changes | I4 I5 | covered |
| C3 | Rename an untracked note | I5 | covered |
| C4 | Rename an ignored note | I5 | covered |
| C5 | Rename in a repository with no commits | I5 | covered (finding: `Dirty`, not `NoCommits`) |
| C6 | Rename in Finder | I4 | covered |
| C7 | Copy a note and delete the original | I4 | covered |
| D1 | Move a note into a folder (in-app) | I4 | covered |
| D2 | Move a note in Finder | I4 | covered |
| E1 | Restore a trashed note to a free path | I2 | covered |
| E2 | Restore a trashed note onto an occupied path | I1 I2 | covered |
| E3 | Purge one entry | I2 | covered |
| E4 | The trash reaches its cap | I2 | covered |
| F1 | File operation while a document is `Conflict` | I8 | covered (gate) |
| F2 | Trash a path a tombstone owns | I1 I8 | covered (gate) |
| F3 | A file appears at a tombstone's path | I1 I7 | covered (rule + gate) / manual (delta) |
| F4 | A dirty tombstone is let go | I7 | covered |
| F5 | Commit scope: notes, config, media, junk | I6 | covered |

## 3. The cases

### A. Deleting from the app

The in-app delete is `FileOperationKind::Trash` → `trash_paths_with_commit` (a repository) or
`storage.move_to_trash` (no repository). The UI half is `begin_file_operation`, which saves affected
notes first and refuses only an unresolved **conflict** (F1).

**A1 — Trash a clean, committed note.**
*Before:* the note is tracked, clean, and reachable from a commit.
*After:* the file is gone from the working tree; a copy with the original's bytes sits in
`.inkvault/trash/<stamp>-<path>`; one commit records `R100` plus the trailers `InkVault-Trash`,
`InkVault-Trash-At`, `InkVault-Trash-Name`; `git log --follow` from the trash copy reaches the note's
first commit; the tab is closed and the document dropped; the notice says "Moved <name> to the
InkVault trash".
*Code:* `git/trash.rs::trash_paths_with_commit`, `git/command.rs::trash_then_commit`.
*Test:* `trashing_a_tracked_note_commits_a_rename_and_the_history_stays_whole`.

**A2 — Trash a committed note with unsaved edits.**
*Before:* the note has history and the buffer has edits Git has not seen.
*After:* the buffer is saved first (`begin_file_operation` queues the trash behind the save), then A1.
The saved content is what the commit and the trash copy hold; the undo history survives the save.
*Test:* the save gate is `pending_file_operation` (window, `manual` below); the save-then-commit half
is `a_dirty_note_is_committed_before_it_is_renamed_through_git` for the rename twin.

**A3 — Trash an untracked note.**
*After:* the file moves into the trash and the commit records the addition of the copy. No deletion
row is left in the Git panel, and the note does not appear as a change (it is in `.inkvault/`, which
the panel does not list).
*Test:* `deleting_an_untracked_note_reaches_the_trash_and_stays_out_of_the_panel`.

**A4 — Trash an ignored note.**
*Before:* a `.gitignore` rule names the path (the reader excluded it with the context menu).
*After:* the same as A1 for the file and the trash copy, and **the commit still records the copy** —
the trash is content, not bookkeeping, so an ignored note's deletion is not a silent loss.
*Test:* `the_media_rule_exempts_notes_and_the_vault_config_after_the_catch_all` (the trash exemption),
`an_ignored_note_is_never_renamed_through_git` (the rename half).

**A5 — Trash a folder.**
*After:* every file under it moves in one gesture and **one** commit; empty directories are removed
afterwards; no file is left behind, and no empty directory is left in the tree.
*Test:* `deleting_a_folder_is_one_commit_and_leaves_no_empty_directory`.

**A6 — Trash the note a locked tab shows.**
*Before:* the tab showing the note is locked.
*After:* the trash proceeds (the lock is about navigation, not about deleting), and the tab is closed
because its file is gone. A lock means "do not close this because the reader navigated elsewhere"; it
cannot mean "keep showing a file the trash now holds", because that tab would show a dead file **and**
refuse to close — the reader could not dismiss it at all. History entries for the removed file are
dropped from the surviving tabs too, so walking back cannot reopen it.
*Tests:* `trashing_a_note_closes_the_pinned_tab_that_showed_it`,
`trashing_one_note_leaves_a_pinned_tab_on_another_file_alone`,
`a_removed_file_leaves_the_history_of_the_tabs_that_survive`, `an_empty_tab_survives_every_removal`,
`removing_every_open_file_leaves_no_tabs` (all over the pure rule `tabs_after_file_removal`).
*Still manual:* the gesture itself — that the window calls `remove_files_from_navigation` with the
trashed ids. The rule it calls is covered; the call site needs a window.

**A7 — Trash while a save is in flight.** `manual`
*Before:* the affected note is `Dirty` or `Saving`.
*After:* the notice "Saving affected notes before file operation…" appears, the operation waits in
`pending_file_operation`, and it runs only when every affected document is clean. A save that fails
cancels the operation with "File operation cancelled because the save queue is unavailable" — the file
is **not** trashed.
*Steps:* type in a note, immediately trash it from the flat list, confirm one notice, then the trash.

**A8 — Trash fails in Git.**
*Before:* a Git lock is held by another process, or a hook rejects the commit.
*After:* the gesture is **undone** — `trash_paths_with_commit` moves every file back out of the trash
(`rollback_moves`), so the note is where it was, `.inkvault/trash/` holds no copy, the index has no
staged rows and `HEAD` has not moved. The error carries Git's own message plus "The move into the trash
was rolled back because the commit failed." The next attempt therefore starts clean instead of stacking
a second copy beside the first (I10).
*Test:* `a_failed_trash_commit_puts_the_note_back_and_leaves_the_trash_empty` — a real repository with
`core.hooksPath` pointing at a `pre-commit` that exits 1, then the four assertions above.
*Not covered here:* the *rescue* half (an external delete whose commit fails) — see B1's note in §4.

**A9 — Trash in a vault with no repository.** `manual`, and deliberately not unit-tested
*After:* `storage.move_to_trash` hands the file to the operating system's Trash. No `.inkvault/trash`
entry is invented: a hidden folder in a plain folder of Markdown would be a delete the reader cannot
find (the module doc states this).
*Steps:* open a vault that is not a repository, trash a note, confirm it is in the system Trash and
that no `.inkvault/` was created.
*Why no test:* the only way to exercise `PlainFolderStorage::move_to_trash` is `trash::delete`, which
puts a file in the **reader's own** Trash. A test that litters `~/.Trash` on every run is a worse
outcome than an honest `manual`, and a test that skips itself without an environment variable is a
vacuous one. The decision is recorded here rather than left as a gap.

**A10 — Trash in a protected (Cryptomator) vault.** `manual`
*After:* the file goes through `storage.move_to_trash`; Git operations are refused with "Git
operations are disabled for protected vaults" because the storage capability says so.
*Steps:* open a Cryptomator vault, trash a note, confirm the note is gone and the Git panel offers no
repository.

### B. Deleting outside the app

The app learns about an external delete from the watcher (`VaultDelta::Deleted`) and from the timer's
`status_all`. `rescue_deleted_into_trash` runs at the top of every commit, so both the timer and
"commit all" reach it.

**B1 — Delete a committed note in Finder.**
*After:* the next commit rescues `HEAD`'s bytes into `.inkvault/trash/<stamp>-<path>`, pairs the
deletion with the copy (`R100`), and writes the commit message "Trash (deleted outside InkVault)"
plus the same three trailers. `git log --follow` from the copy reaches the note's history. The open
document becomes `SaveState::Missing` and autosave is paused with a notice.
*Test:* `an_externally_deleted_note_is_rescued_by_commit_all`.

**B2 — Delete an untracked note in Finder.**
*After:* no copy is made — there is no version anywhere to extract, and inventing an empty one would
be a lie about what was lost. The deletion still commits. The document becomes `Missing`.
*Test:* `an_untracked_externally_deleted_file_is_skipped_but_a_tracked_one_is_rescued`.

**B3 — Delete a folder in Finder.**
*After:* one commit, one row per file, one trash copy per file. The pairing test is per file, so a
folder of thirty notes is thirty copies and one commit.
*Test:* `deleting_a_folder_is_one_commit_and_leaves_no_empty_directory` (the in-app half) and
`an_externally_deleted_note_is_rescued_by_commit_all` (the rescue half).

**B4 — Delete in Finder where the bytes survive nowhere.**
*Before:* an untracked file exists whose **size** matches the deleted blob but whose bytes differ.
*After:* the file is **not** treated as the other half of an external rename; the deletion is a real
loss and is rescued. The pairing compares contents, not sizes.
*Test:* `a_deletion_whose_bytes_survive_nowhere_is_still_rescued`.

**B5 — Delete a copy inside `.inkvault/trash`.**
*After:* nothing happens. A rescue of the trash folder would grow a new entry on every commit until
the cap purged the lot — the loop `METADATA_DIR` exists to break.
*Test:* `a_copy_deleted_from_the_trash_folder_itself_is_never_rescued_again`.

**B6 — Delete `.DS_Store` (or `Thumbs.db`, `desktop.ini`).**
*After:* it is never a change row (`status_all` filters it), never rescued, and never committed. If
the managed junk block is missing or was deleted by hand, the next repository tick writes it back
without touching the reader's own rules.
*Tests:* `os_junk_is_never_a_change_row`, `the_junk_rule_is_written_once_and_keeps_the_readers_lines`,
`a_junk_rule_deleted_by_hand_returns`, `a_truncated_block_never_eats_the_readers_rules`.

**B7 — Delete `.gitignore` or `.gitattributes`.**
*After:* they are **vault content**, not bookkeeping: the deletion commits like a note's, and the
repository-control files keep their row in the Git panel even when media is hidden. The junk block
returns on the next tick.
*Tests:* `the_managed_gitignore_is_committed_with_the_notes`,
`hidden_media_keeps_the_repository_control_files`.

**B8 — Delete a note in Finder, then create a note with the same name.** *(the reader's case)*
*Before:* `Без названия 2.md` was deleted in Finder and rescued into the trash (B1, by design); the
document stayed open as `Missing`.
*Old behaviour:* `create_note_in_storage` named against the disk only, so the disk being free was
enough; the new file took the tombstone's path, the open tab resolved to the deleted note's document,
and every file operation on the row was refused with "File operation blocked by unresolved note
state".
*After:*
* the naming rule asks **two** authorities — the disk **and** the live document set — so a path a
  visible document owns is skipped exactly like a path the disk holds (I1);
* a tombstone no tab shows is not reserved, and the `Created` delta of the new file drops it first,
  so the new file loads as its own document (I1, I7);
* the tombstone's buffer, if it had unsaved edits, is written into `.inkvault/trash/` before the
  document is dropped (I7);
* a `Missing` document no longer blocks a trash or a rename; only a `Conflict` does (I8).
*Code:* `core/vault/storage/operations.rs::create_note_in_storage`, `VaultModel::unreferenced_tombstones`,
`WorkspaceWindow::drop_tombstone`, `handle_external_deltas` (`Created`/`Changed`),
`begin_file_operation`.
*Tests:* `a_name_a_live_document_owns_is_skipped_even_though_the_disk_is_free`,
`the_suffix_walks_past_a_reserved_gap`, `a_reserved_path_in_a_folder_is_skipped_too`,
`a_missing_document_no_tab_shows_is_a_tombstone`,
`a_missing_document_a_tab_shows_is_not_dropped`,
`a_tombstone_reachable_through_the_history_is_still_referenced`,
`a_buffer_written_into_the_trash_lists_as_that_note`.
*Manual:* F2, F3 below.

**B9 — Delete in Finder while the app is closed, then open it.** `manual`
*After:* the scan finds the path missing; the session's tab for it cannot be restored (there is no
node), so no document is created and no tombstone exists. The timer's first commit rescues the
deletion (B1). The reader sees the trash entry, not a phantom tab.
*Steps:* close the app, delete a committed note in Finder, reopen, wait one timer tick, open the trash
mode, restore the note.

### C. Renaming

`rename_history` decides **before** anything moves: `Ignored` first, then `Untracked`, then `Dirty`,
then `NoCommits`, else `Preserved`.

**C1 — Rename a clean, committed note with history.**
*After:* `git mv` + one commit; `git log --follow` from the new path reaches the old one; no other
staged work is committed.
*Test:* `git_rename_commits_only_the_rename_and_history_follows_old_path`.

**C2 — Rename a committed note with uncommitted changes.**
*After:* the note's current content is committed first, then `git mv` and the rename commit; the
uncommitted work becomes part of the trail instead of being the reason the trail stops.
*Test:* `a_dirty_note_is_committed_before_it_is_renamed_through_git`.

**C3 — Rename an untracked note.**
*After:* the move happens on disk; no commit; the notice says "it is not committed to Git yet".
*Test:* `an_untracked_note_still_renames_on_disk_with_a_reason`.

**C4 — Rename an ignored note.**
*After:* the move happens on disk and **no commit is produced**, even though Git may still track the
path from before the rule was added. The notice says "it is in .gitignore".
*Test:* `an_ignored_note_is_never_renamed_through_git`.

**C5 — Rename in a repository with no commits.**
*After:* **the rename goes through Git**, and the repository's first two commits are the rename's own
— "InkVault: commit uncommitted changes to `from` before renaming to `to`" and "Rename > `to`".
`git log --follow` from the new path reaches the first commit, so the trail is not broken by the
repository being new.

The preflight answers `Dirty`, not `NoCommits`. `git status --porcelain=v2` reports a staged file in an
empty repository as `1 A. …`, and `rename_history` asks about changes before it asks about history on
purpose: "it has uncommitted Git changes" is advice the reader can act on, "Git has no commit that
holds it" is not. `NoCommits` therefore stays a **defensive arm** — reachable from `has_history`
directly, unreachable from this preflight — and its sentence is still pinned so it cannot rot silently.
*Test:* `an_empty_repository_renames_through_git_and_its_first_commits_are_the_rename` (the two
commits, the subjects, the `--follow` walk, and the `NoCommits` arm's own mapping).

**C6 — Rename in Finder.**
*After:* the watcher reports a deletion and an addition; the rescue sees that an untracked file holds
the deleted blob's **bytes** and skips it, so the commit records `R100` and no trash copy is made.
*Test:* `an_external_rename_commits_as_a_rename_and_rescues_nothing`.

**C7 — Copy a note and delete the original.**
*After:* the copy does not inherit the donor's history. The bytes match, so the pairing rule could
mistake it for a rename; the rule is scoped to the same commit and the same gesture, and the
deletion is still rescued.
*Test:* `a_copied_note_does_not_inherit_the_history_of_its_donor`.

### D. Moving

**D1 — Move a note into a folder in-app.**
*After:* the same decision as a rename (C1–C5) with the destination folder; history follows when Git
can carry it; a folder cannot be moved into itself or its descendants.
*Test:* `staging_a_whole_section_commits_a_rename_and_the_history_follows`.

**D2 — Move a note in Finder.**
*After:* C6 — the commit records the rename, and no trash copy is made.
*Test:* `the_auto_commit_records_an_external_move_as_a_rename`,
`staging_only_the_deleted_half_still_records_a_rename`.

### E. Restore and purge

**E1 — Restore a trashed note to a free path.**
*After:* the file is back at the path its name encodes, the restore is committed, and the trash entry
is gone.
*Test:* `restoring_refuses_an_occupied_path_and_otherwise_returns_the_note`.

**E2 — Restore onto an occupied path.**
*After:* refused, with the reason; neither file is touched (I1).
*Test:* the same test, first half.

**E3 — Purge one entry.**
*After:* the copy is deleted and the deletion is committed; the entry is recorded.
*Test:* `purging_removes_the_file_and_records_it`.

**E4 — The trash reaches its cap.**
*After:* the oldest entries are purged until the trash fits; nothing is purged while it fits.
*Test:* `the_cap_purges_nothing_while_the_trash_fits`.

### F. Conflict, tombstone, scope

The refusal decision is `crates/app/src/ui/window/file_gate.rs`: a pure function over
`(kind, mirror, busy, documents)` that answers `Proceed { affected, tombstones }` or
`Refused(reason)`. The window supplies its two ambient facts and performs the effects; it does not
decide. Before iteration 110 this logic lived inline in `begin_file_operation`, which is why the
`Conflict`/`Missing` split could be wrong for a whole release without a test noticing.

**F1 — File operation while an affected document is `Conflict`.**
*After:* refused with "Resolve missing/conflicted affected notes before the file operation" and "File
operation blocked by unresolved note state". The refusal is correct here: two different contents claim
one path and the operation would have to pick a winner. `keep mine` / `take disk` resolves it and the
gesture can then be repeated. A `Conflict` **outside** the affected path blocks nothing.
*Tests:* `a_conflicted_note_under_the_path_refuses_the_gesture`,
`a_conflicted_note_outside_the_path_blocks_nothing`, `each_refusal_names_the_exact_notices_the_reader_sees`
(the two sentences, verbatim, in order).
*Steps (the gesture):* edit a note, change the file outside the app, try to rename it, resolve the
conflict, rename again.

**F2 — Trash a path a tombstone owns.**
*Before:* the file at the path is gone; a `Missing` document still holds the path.
*After:* the operation is **not** refused. The tombstone is dropped (its buffer into the trash first if
it had one) and the gesture proceeds. This is the reader's "does not delete and does not even rename".
*Tests:* `a_missing_note_under_the_path_never_refuses_the_gesture` (the refusal is gone),
`every_tombstone_under_the_path_is_collected_in_id_order` (each one is dropped, in a stable order),
`a_conflict_wins_over_a_tombstone_beside_it` (a conflict under the same path still refuses first — its
resolution may rewrite the file the buffer would have been copied from).
*Steps:* delete a note in Finder, wait for the rescue notice, trash the row (or the note's tab), confirm
one notice and no "blocked by unresolved note state".

**F3 — A file appears at a tombstone's path.** `covered (rule + gate) / manual (delta)`
*Before:* a `Missing` document owns `x.md`; a file `x.md` appears (the create gesture, or Finder).
*After:* the tombstone is dropped — buffer into the trash if dirty — and the file loads as its own
document. The new file never inherits the deleted note's buffer. The **create** gesture is covered
twice: the naming rule refuses the path (so a new note gets a free name) and the gate drops the
tombstone before the gesture starts.
*Tests:* `a_missing_document_no_tab_shows_is_a_tombstone` (the rule), `a_buffer_written_into_the_trash_lists_as_that_note`
(the copy), `a_name_a_live_document_owns_is_skipped_even_though_the_disk_is_free`,
`the_suffix_walks_past_a_reserved_gap` (the naming), `a_missing_note_under_the_path_never_refuses_the_gesture`
(the gate). The **watcher** delta (`Changed`/`Created` dropping a tombstone) is `manual`.

**F4 — A dirty tombstone is let go.** `covered`
*After:* the buffer is written into `.inkvault/trash/<stamp>-<path>` with the same naming scheme as a
rescued file, so it lists and restores like one; the copy is not committed by the write, and the next
timer tick commits it as vault content. Two tombstones dropped in one millisecond never share a name.
*Tests:* `a_buffer_written_into_the_trash_lists_as_that_note`, `two_buffers_of_one_note_never_share_a_name`.

**F5 — Commit scope.**
*After:* a note-only commit does not configure LFS; media is committed only when the reader asked for
it (and only through LFS, which is skipped rather than stored as a blob when LFS is missing); the
vault config travels; an idle tick commits nothing; a file the Finder owns is never committed.
*Tests:* `auto_commit_records_the_vault_config_and_nothing_on_an_idle_tick`,
`auto_commit_leaves_media_alone_until_the_reader_asks_for_it`,
`a_note_only_commit_does_not_configure_lfs`,
`media_without_git_lfs_is_skipped_rather_than_stored_as_a_blob`,
`auto_commit_never_records_the_finders_own_files`.

## 4. Gaps, and what each one needs

After iteration 110 the table is short on purpose: the three gaps that could be closed by a pure test
were closed, and the two that cannot are recorded as decisions rather than left dangling.

| Gap | What is missing | What it needs |
|---|---|---|
| A7 | The save gate (`pending_file_operation`, `advance_pending_file_operation`) | A `WorkspaceWindow` harness, or the same treatment `file_gate` got: extract the "waiting for save" decision into a pure function over `(save_states, in_flight)`. Not done this iteration — the gate is about *timing*, not about a state, and the reader's bug was not here. |
| A9, A10 | No-repository and protected-vault trash | A `PlainFolderStorage` test would call `trash::delete` and litter the reader's own Trash; the Cryptomator half needs a fixture vault. Both stay `manual`, by decision. |
| F3 (delta) | `handle_external_deltas` dropping a tombstone on `Created`/`Changed` | A window harness, or a pure "what should happen to this document when the watcher reports `Created` at its path" function. The rule it calls (`drop_tombstone`) is not pure — it writes a buffer — so the honest split needs a design pass. |
| B1 (rescue rollback) | A failing commit during the *rescue* path | `rescue_deleted_into_trash` uses `discard_rescued_copies` on failure, which is a different rollback from A8's. Testable with the same `core.hooksPath` trick; left as the next cheap win. |

## 5. Case → test map

| Case | Test |
|---|---|
| A1 | `git::trash::tests::trashing_a_tracked_note_commits_a_rename_and_the_history_stays_whole` |
| A3 | `git::trash::tests::deleting_an_untracked_note_reaches_the_trash_and_stays_out_of_the_panel` |
| A4 | `git::command::tests::the_media_rule_exempts_notes_and_the_vault_config_after_the_catch_all`, `git::command::tests::an_ignored_note_is_never_renamed_through_git` |
| A5 | `git::trash::tests::deleting_a_folder_is_one_commit_and_leaves_no_empty_directory` |
| A6 | `models::vault_model::tests::trashing_a_note_closes_the_pinned_tab_that_showed_it`, `…::trashing_one_note_leaves_a_pinned_tab_on_another_file_alone`, `…::a_removed_file_leaves_the_history_of_the_tabs_that_survive`, `…::an_empty_tab_survives_every_removal`, `…::removing_every_open_file_leaves_no_tabs` |
| A8 | `git::trash::tests::a_failed_trash_commit_puts_the_note_back_and_leaves_the_trash_empty` |
| B1 | `git::trash::tests::an_externally_deleted_note_is_rescued_by_commit_all` |
| B2 | `git::trash::tests::an_untracked_externally_deleted_file_is_skipped_but_a_tracked_one_is_rescued` |
| B4 | `git::trash::tests::a_deletion_whose_bytes_survive_nowhere_is_still_rescued` |
| B5 | `git::trash::tests::a_copy_deleted_from_the_trash_folder_itself_is_never_rescued_again` |
| B6 | `git::command::tests::os_junk_is_never_a_change_row`, `…::the_junk_rule_is_written_once_and_keeps_the_readers_lines`, `…::a_junk_rule_deleted_by_hand_returns`, `…::a_truncated_block_never_eats_the_readers_rules` |
| B7 | `git::command::tests::the_managed_gitignore_is_committed_with_the_notes`, `ui::window::git::tests::hidden_media_keeps_the_repository_control_files` |
| B8 | `vault::storage::operations::tests::a_name_a_live_document_owns_is_skipped_even_though_the_disk_is_free`, `…::the_suffix_walks_past_a_reserved_gap`, `…::a_reserved_path_in_a_folder_is_skipped_too`, `models::vault_model::tests::a_missing_document_no_tab_shows_is_a_tombstone`, `…::a_missing_document_a_tab_shows_is_not_dropped`, `…::a_tombstone_reachable_through_the_history_is_still_referenced` |
| C1 | `git::command::tests::git_rename_commits_only_the_rename_and_history_follows_old_path` |
| C2 | `git::command::tests::a_dirty_note_is_committed_before_it_is_renamed_through_git` |
| C3 | `git::command::tests::an_untracked_note_still_renames_on_disk_with_a_reason` |
| C4 | `git::command::tests::an_ignored_note_is_never_renamed_through_git` |
| C5 | `git::command::tests::an_empty_repository_renames_through_git_and_its_first_commits_are_the_rename` |
| C6 | `git::trash::tests::an_external_rename_commits_as_a_rename_and_rescues_nothing` |
| C7 | `git::command::tests::a_copied_note_does_not_inherit_the_history_of_its_donor` |
| D1 | `git::command::tests::staging_a_whole_section_commits_a_rename_and_the_history_follows` |
| D2 | `git::command::tests::the_auto_commit_records_an_external_move_as_a_rename`, `…::staging_only_the_deleted_half_still_records_a_rename` |
| E1, E2 | `git::trash::tests::restoring_refuses_an_occupied_path_and_otherwise_returns_the_note` |
| E3 | `git::trash::tests::purging_removes_the_file_and_records_it` |
| E4 | `git::trash::tests::the_cap_purges_nothing_while_the_trash_fits` |
| F1 | `ui::window::file_gate::tests::a_conflicted_note_under_the_path_refuses_the_gesture`, `…::a_conflicted_note_outside_the_path_blocks_nothing`, `…::each_refusal_names_the_exact_notices_the_reader_sees` |
| F2 | `ui::window::file_gate::tests::a_missing_note_under_the_path_never_refuses_the_gesture`, `…::every_tombstone_under_the_path_is_collected_in_id_order`, `…::a_conflict_wins_over_a_tombstone_beside_it` |
| F3 | `ui::window::file_gate::tests::a_missing_note_under_the_path_never_refuses_the_gesture` (the gate), `vault::storage::operations::tests::a_name_a_live_document_owns_is_skipped_even_though_the_disk_is_free` (the naming) |
| F4 | `git::trash::tests::a_buffer_written_into_the_trash_lists_as_that_note`, `…::two_buffers_of_one_note_never_share_a_name` |
| F5 | `git::command::tests::auto_commit_records_the_vault_config_and_nothing_on_an_idle_tick`, `…::auto_commit_leaves_media_alone_until_the_reader_asks_for_it`, `…::a_note_only_commit_does_not_configure_lfs`, `…::media_without_git_lfs_is_skipped_rather_than_stored_as_a_blob`, `…::auto_commit_never_records_the_finders_own_files` |
| I9 | `git::command::tests::a_project_repository_above_the_vault_is_still_inherited`, `…::a_repository_at_the_home_directory_is_not_the_vault_repository`, `…::every_git_launch_goes_through_the_console_hiding_constructor` |
