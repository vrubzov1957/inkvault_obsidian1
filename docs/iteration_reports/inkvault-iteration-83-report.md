# InkVault — Iteration 83 report

**Status:** **DONE — both reader asks built: the git trash now rescues files deleted outside the
app, and the TTS player row sheds its duplicate, its oversized preview and its undersized seek
target.**

The iteration began as an audit of a design intention: the reader asked whether an external
(filesystem) deletion is rescued into `.inkvault/trash/` by the auto-commit mechanism. It was not —
the trash only caught in-app gestures — and this iteration completes the design. The reader then
added four player corrections (preview length, the duplicate follow icon, the download glyph, the
seek hit area), reported against `tts10.png`.

**Baseline:** clean tree at `9a1ec5b` (iteration 82). The audit was baselined in a scratch worktree
of that commit (`git worktree add /tmp/inkvault-base HEAD`): **FAIL=14**, all inherited.

**After:** fmt, clippy `-D warnings` and the full workspace test suite green (587 app + 208 core +
the rest of the workspace); the audit's failure set is **byte-identical to the baseline** — 14, all
pre-existing. The three guards the player edits had regressed (iterations 36, 59, 63) were re-pinned
to the folded shape and their re-pin is covered by the same guards, so the failure set returned to
exactly the baseline list. `cargo deny` is absent from the machine and is reported as not-run.

---

## 1. The rescue: an external deletion reaches the trash

### 1.1 What the audit found

Three facts, all verified before any code moved:

* `handle_external_deltas` (`ui/window/mod.rs`) answers a watcher `Deleted` with metadata cleanup,
  a `SaveState::Missing` mark on the open document and a notice — nothing more.
* The auto-commit timer (`maybe_auto_commit_git`) sends `GitRequest::CommitAll`, whose
  `command::commit_all` is `git add -A` + commit: an external deletion was recorded as a **plain
  deletion**. The last version survived only inside history, where nothing in the app looks.
* `trash_paths_with_commit` assumes the file still exists — it is the in-app gesture path only.

### 1.2 The fix: `rescue_deleted_into_trash`

`git/trash.rs` gains `rescue_deleted_into_trash(root, changes, now_ms)`, called from the top of
`commit_all` (so both the timer and the manual "commit all" reach it). For every status row that
names a file **absent from disk**, the function extracts the last committed version
(`git ls-tree -r -z HEAD` once for the gesture, then `git cat-file blob HEAD:<path>` per file),
writes it into `.inkvault/trash/` under the reversible `trash_name`, stages it with `add -f`, and
commits the pairing `--only` on the touched paths with the same `InkVault-Trash:` /
`-At:` / `-Name:` trailers the in-app gesture writes. The commit pairs a deletion with an identical
copy, so Git's rename detection links the history and `git log --follow` walks from the trash copy
back through the note's life — the property `git mv` gave the in-app gesture.

Three things are deliberately skipped:

* **Untracked deletions** — nothing was ever committed, so there is no version to extract; the
  deletion still commits. (An in-app delete can trash an untracked file because the file itself
  still exists; an external delete of an untracked file is unrecoverable, honestly.)
* **Renames Git already detected** (`renamed_from`) — nothing was lost; a trash copy would be a
  duplicate.
* **Everything under `.inkvault/`** — a copy the reader deletes *from the trash folder* must not be
  rescued back into the trash on every commit until the cap purges the lot. The whole metadata
  directory is excluded, not only the trash, because nothing under it is vault content.

Failure behaviour: a blob that cannot be read or a copy that cannot be written skips that one file
(the version stays in history, so a hard failure would trade a degradation for an outage); only a
failure of the rescue *commit* is an error, and it rolls the written copies back (unstage + delete)
so the next tick re-rescues once instead of stacking a duplicate per failed commit.

`commit_all` refreshes its status when the rescue handled something, because the rescue commit
changes the index out from under the status it was handed.

### 1.3 Tests and guard

Three keeper tests in `git/trash.rs`:

* `an_externally_deleted_note_is_rescued_by_commit_all` — delete in Finder, `commit_all`, the note
  is in the trash with the committed content, `git log --follow` reaches `baseline`, the trailer
  names the original, the repository is left clean;
* `an_untracked_externally_deleted_file_is_skipped_but_a_tracked_one_is_rescued` — only the tracked
  deletion is rescued, and the untracked one does not invent an empty lie;
* `a_copy_deleted_from_the_trash_folder_itself_is_never_rescued_again` — the metadata exclusion
  breaks the loop.

The audit guard "Iteration 83 an externally deleted tracked note is rescued into the trash before
commit_all records the loss" pins the extraction (`ls-tree` + `cat-file blob`), the reversible name,
the `-f` staging **in full** (`add", "-f", "--` — the first draft pinned a prefix and a mutation
probe walked straight through it), the `--only` commit, the metadata exclusion, the double
rollback discard, the three keeper tests, and that `commit_all` runs the rescue *before* its bulk
`add -A` and refreshes its status afterwards. The mutation probe (rescue call bypassed; staging
weakened) trips the guard; sources were restored byte-identical afterwards (`cmp` against `/tmp`
backups).

## 2. The player corrections

All four in `render_read_aloud_player`:

1. **The preview is at most eight characters.** `compact_single_line_preview(&segment.text, 8)` —
   the helper appends the ellipsis itself when it cuts. The row is a transport, not a transcript;
   the idle placeholder sentence is untouched.
2. **One follow icon.** The row carried two buttons built from the same `TTS_FOLLOW` glyph: the
   follow toggle and a "go to the spoken position" jump. Enabling follow already resolves and
   focuses the spoken note and brings the chunk into view (`set_read_aloud_follow` →
   `reveal_spoken_document` + `ensure_current_read_aloud_visible`), so the jump was a duplicate and
   is retired — its method `jump_to_current_read_aloud_chunk` is deleted. The **accent bug** was
   real: the icon colour is baked into the `Svg` by `icons::icon(path, 15.0, ICON_MUTED)`, so a
   `.text_color(ACCENT)` on the wrapping div was silently ignored. `icon_button` now takes the
   colour as a parameter (`ThemeColorToken`), and the follow button computes it per render:
   `ACCENT` while follow is on, `WARNING` when the spoken document is not the one on screen (the
   mismatch warning the jump button used to carry), muted otherwise.
3. **The render control is a download glyph.** New `icons/tts-download.svg` (down arrow onto a
   line, the browser's shape), registered in `icons::ALL` and the `assets.rs` whitelist; the
   speaker glyph stays in the planning panel where it belongs. The queue-active `LINK` highlight
   moved into the icon's own colour for the same reason the follow fix did.
4. **The seek target is hittable — and still.** The timeline's cells filled 7 px of an 18 px strip —
   a bar the reader's mouse kept missing. The strip is now 18 px tall and the cells fill it
   (`h_full`), bucket count 44 → 36. And it is **stable**: the strip is the row's only growing
   element (`flex_grow` + `flex_basis(168 px)` + `flex_shrink_0`), while every other width on the
   row became a constant — the identity slot (file chip, or the provider while idle, at a fixed
   140 px that is also the row's one shrinkable element on a narrow window), the preview at a fixed
   64 px window onto the ≤8-character text, the counter at a fixed 48 px. So the scrubber's width
   is a function of the row's width alone: reading a different note, a longer name, a cycled
   provider, an advancing counter — none of it moves it; only a resized window or a sidebar does.
   Click-to-seek is per bucket; a drag-scrub is still not built and is the natural next ask.

### 2.5 Correction (same day, after the reader's second look)

* **The 120-bucket scale is back.** The row had squeezed the floating panel's `120` buckets to 36,
  and a 1 000-segment note lost most of its sections; the bucket loop is the pre-81 scheme again —
  120 buckets, per-bucket "Chunk X of Y · click to seek · green/blue = buffered" tooltips (which
  the row had dropped), every bucket a click target. The strip keeps the still-scrubber rules
  below; cells fill the 18 px strip.
* **The chip hugs the preview.** The fixed 140 px identity slot is gone: the file name is capped
  at twelve characters (`compact_single_line_preview(&name, 12)`), the chip is content-sized next
  to the fixed 64 px preview, and the reader reads "name preview" as one phrase. The reader
  accepted that a shorter or longer name moves the scrubber's *start* a little between files; the
  scrubber's *width* is still a function of the row's width alone (fixed preview, fixed 48 px
  counter, `flex_grow` + `flex_shrink_0` + basis on the strip), and the chip remains the row's one
  shrinkable element on a narrow window. The preview is painted in the muted colour — secondary by
  design.
* **Accent means sound is being made.** The transport glyph was red for every `active` state,
  which blurred playing and paused. Now: red while playing, red on the spinner the moment play is
  pressed (the spinner only ever shows on the way into playback), **grey when paused**, and the
  ordinary text colour for idle, finished and failed — those are invitations to press, not states
  to mute. Audit guard 46 re-pinned onto the colour rule; guard 37's `-A320` window grew to
  `-A420` because the function did.

## 3. Audit guards re-pinned (the honest cost of folding a control)

The fold of the "to file" button regressed three guards; the baseline worktree diff named them
exactly (14 → 14 + 3):

* **Iteration 36** pinned the string `read-aloud-player-to-file`; now pins the surviving carrier
  `read-aloud-player-follow`.
* **Iteration 59** pinned `jump_to_current_read_aloud_chunk`; now pins `set_read_aloud_follow`
  (reveal through the one helper, plus `ensure_current_read_aloud_visible`, never a direct
  tab-clobbering navigation).
* **Iteration 63** pinned the same method; the method block is replaced by an assertion that the
  retired control **stays retired** (`read-aloud-player-to-file` must not reappear in the window
  module) — the route it guarded lives on the toggle alone.

## 4. Gates

* `cargo fmt --all --check` — green.
* `cargo clippy -p inkvault-app --all-targets -- -D warnings` — green.
* `cargo test --workspace` — green (587 app; +3 keeper tests).
* `bash scripts/source-audit.sh` — 887 PASS / 14 FAIL, the FAIL set byte-identical to the
  `9a1ec5b` baseline (§3 lists the three that were fixed on the way).
* `cargo deny` — not-run (absent on this machine).
* The single-guard mutation probe was never run concurrently with the full audit.

## 5. Handover

* The trash list shows rescued entries exactly like gesture-trashed ones (the name carries the
  original path reversibly); restore and purge work on them unchanged.
* Manual verification worth doing on a real vault: delete a tracked note in Finder, wait out the
  auto-commit interval (or press "commit all"), open trash mode — the note is there, restore
  returns it with its content.
* A drag-scrub on the timeline (press-move-release seeking) is the one known follow-up on the
  player; click-to-seek works.
