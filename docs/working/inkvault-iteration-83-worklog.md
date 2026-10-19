# Iteration 83 — worklog

Two reader asks: the git-trash design intention («даже если пользователь удалял из фс… механизм
коммита-автокоммита должен был видеть удалённый файл и извлекает его… у нас так?») turned out to be
half-built, so the missing half was built; and four TTS player corrections reported against
`tts10.png` (duplicates in the row, a seek target too small to hit).

Baseline: clean tree at `9a1ec5b` (iteration 82). The audit was baselined in a scratch worktree:
FAIL=14, all inherited.

## 1. The rescue (git trash for external deletions)

Audit first, code second. The three facts: `handle_external_deltas` only marks the document
`Missing`; the auto-commit's `commit_all` was `git add -A` + commit, recording a plain deletion;
`trash_paths_with_commit` needs the file to still exist.

New `rescue_deleted_into_trash` in `git/trash.rs`, called at the top of `commit_all`:

* one `git ls-tree -r -z --name-only HEAD` for the whole gesture; candidates are status rows whose
  file is absent from disk, is not a detected rename, and is in HEAD;
* per file `git cat-file blob HEAD:<path>` → `trash_name(original, now + index)` inside
  `.inkvault/trash/` → `git add -f`;
* one `git commit --only` over the deletions and the copies with the standard `InkVault-Trash:`
  trailers; identical content in one commit gives rename detection and `--follow`;
* skipped on purpose: untracked deletions (no version exists), `renamed_from` rows (nothing lost),
  and everything under `.inkvault/` (a deleted trash copy must not resurrect itself every commit);
* a per-file blob/write failure skips the file; a commit failure discards the written copies
  (unstage + remove) so a retry re-rescues once instead of stacking a duplicate per tick.

`commit_all` refreshes `status_all` when the rescue handled anything — the rescue commit invalidates
the status it was handed.

Decisions worth remembering: the guard's first draft asserted `"add", "-f"` and the mutation probe
walked through it (`"-fMUTATED"` still contains the prefix) — pin the whole spelling
(`add", "-f", "--`). The probe and the audit must never run together; the probe's single-guard
script is built from the audit's head plus one block.

## 2. The player corrections

* Preview: `compact_single_line_preview(&segment.text, 400)` → `8` (the helper appends `…`
  itself); the idle placeholder sentence untouched.
* The duplicate: the row had the follow toggle **and** a "go to the spoken position" button, both
  drawn from `TTS_FOLLOW`. `set_read_aloud_follow(true)` already does
  `reveal_spoken_document()` + `ensure_current_read_aloud_visible()`, so the jump button and its
  method `jump_to_current_read_aloud_chunk` are deleted.
* The accent bug: `icons::icon` bakes the colour into the `Svg`, so `.text_color(ACCENT)` on the
  wrapping div never reached the glyph. `icon_button` now takes a `ThemeColorToken`; follow paints
  `ACCENT` while on, `WARNING` on spoken-document mismatch (the warning the jump button carried),
  muted otherwise. The render button's `LINK` highlight moved into the icon colour the same way.
* The render control gets a new `icons/tts-download.svg` (down arrow onto a line), registered in
  `icons::ALL` + `assets.rs`; the speaker stays in the planning panel.
* Seek: strip 18 px tall, cells `h_full` (was 7 px bars in an 18 px strip). Drag-scrub
  deliberately not built. Reader corrections on top, same day:
  - **120 buckets, not 36** — I had squeezed the floating panel's `READ_ALOUD_TIMELINE_BUCKETS`
    120 down and a 1 000-segment note lost most of its sections; restored the count and the
    per-bucket "Chunk X of Y · click to seek" tooltips the row had dropped.
  - **The chip hugs the preview**: name capped at 12 chars (`compact_single_line_preview`), chip
    content-sized (max 96 px, still the row's one shrinkable element), preview fixed 64 px and
    muted — the reader accepted that a different name length moves the scrubber's *start* a
    little, the scrubber's *width* stays row-driven.
  - **Accent = sound being made**: Playing/Preparing red, Paused grey (the old `active` blurred
    them), Idle/Finished/Error keep TEXT. Guard 46 re-pinned; guard 37's `-A320` window widened
    to `-A420` because the function grew.

## 3. Audit

The fold regressed three guards (baseline diff named them exactly): Iteration 36 (pinned the
retired id string), 59 and 63 (pinned the deleted `jump_to_current_read_aloud_chunk`). All three
re-pinned onto the folded shape; 63 now also asserts the retired control stays retired. Final
failure set byte-identical to the baseline: 14, all pre-existing.

## 4. Gates

fmt ✓; clippy `-D warnings` ✓; `cargo test --workspace` ✓ (587 app, +3 keeper tests); audit
887 PASS / 14 FAIL = baseline; `cargo deny` not-run. The new guard's mutation probe: bypass-rescue
FAIL, weaken-staging FAIL (after the pin was strengthened), restore PASS, sources `cmp`-identical
to backups.
