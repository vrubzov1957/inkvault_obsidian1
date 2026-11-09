# InkVault iteration 109 report

## Status

- **Status: SUCCESS**, with one named limitation (item 10's root cause was not reproduced).
- Date: 2026-11-09
- Worklog: `docs/working/inkvault-iteration-109-worklog.md`
- Task: ten items — four repairs, four features, one research question, one failing test — plus four
  follow-up items from the reader's test run (preview, caret edges, projection budget, ignore
  visibility), all in the same iteration.
- Scope note: all ten items are implemented. Item 10's symptom is repaired and its mechanism is
  named, but the external kill itself could not be reproduced; this is stated in "Not done and
  limitations", not hidden.

## What was done

| # | Item | Outcome |
|---|---|---|
| 1 | Sidebar rename double/triple click | fixed — one pure selection helper in both the tree and the flat list |
| 2 | Two untranslated notices | fixed — `tr_args` in both places, both catalogues complete |
| 3 | Git Cancel under read-only | fixed — `close_git_history` closes the popup, never toggles reading mode |
| 4 | Media auto-commit default | changed to **off**; "On by default" copy corrected |
| 5 | `.gitignore` from the sidebar; ignored renames | added — anchored write/remove, and `Ignored` outranks tracking |
| 6 | `Cmd/Ctrl+K` chord | added — window state, not a keymap binding; one undoable transform |
| 7 | Pasted images | added — centred four-choice modal on the existing paste path |
| 8 | Dock menu | added — three recent vaults + Vault Manager |
| 9 | Undo research | answered below; no code change |
| 10 | Flaky restore test | repaired — re-check + one retry for a signal-killed commit |

### 1. Rename gestures

`apply_rename_pointer_press` existed but both call sites only placed the caret. The click-count
decision is now the pure `apply_rename_pointer_selection(edit, cursor, click_count, shift)`:
a second press selects `rename_word_range`, a third selects `0..len`, and a plain press moves the
caret. The press handler calls it, so the tree and the flat list cannot drift apart.
Evidence: `a_second_press_selects_a_word_and_a_third_selects_the_whole_name`.

### 2. i18n

The Git restore notice is built with `tr_args` (`Restored Git version from {commit}; not committed`),
and the plugin warning uses `tr_args("{label} · one Undo step", …)`. `ru.json` has both entries.
Evidence: `python3 -S scripts/i18n_catalog.py --check` (797 ids) and `--coverage` (797/797) pass.

### 3. Git Cancel

`close_git_history` is the one exit used by both the Cancel button and the close cross. It closes
the popup, clears the preview only when one is shown, and leaves `reading_mode` alone. The old
handler toggled reading mode whenever the editor was read-only.
Evidence: both call sites in `ui/window/git.rs` call `close_git_history`; no `reading_mode` write is
reachable from it. This path is covered by inspection rather than a new UI test.

### 4. Media auto-commit is opt-in

`git_auto_commit_media` defaults to `false` (`AppSettings::default`). A file that already says
`true` keeps it, and a file that omits the field reads `false`. Both settings copies now say
"Off by default"; the source-audit guard pins `git_auto_commit_media: false,`.
Evidence: `media_auto_commit_defaults_off_and_on_survives_a_round_trip`. ADR-0238.

### 5. Ignore rules

- Two context-menu rows, **Add to .gitignore** / **Remove from .gitignore**, while the vault has a
  repository. Both are idempotent and say which state they found.
- The written rule is root-anchored (`/notes/draft.md`) and removal deletes that exact line, keeping
  neighbours and the trailing newline.
- The write runs on the Git worker (`GitRequest::SetIgnored`), so the menu never waits for Git.
- `rename_history` asks `git check-ignore --no-index` **first**. `--no-index` is the load-bearing
  flag: without it Git answers "not ignored" for a path it tracks, which is exactly the case where a
  reader added a rule after committing. The result is `RenameHistory::Ignored` →
  `PlainRenameReason::Ignored` → a plain filesystem rename, with no `git mv`, commit or restore
  prompt.
Evidence: `a_gitignore_rule_is_root_anchored_and_removed_without_touching_its_neighbours`,
`an_ignored_note_is_never_renamed_through_git`. ADR-0239.

### 6. `Cmd/Ctrl+K`

`pending_chord` lives in the window, checked after every text surface has declined the key.

- `Cmd/Ctrl+K` with no Alt/Shift sets the bit and does nothing else.
- The next chord is `Cmd/Ctrl+L` (lowercase) or `Cmd/Ctrl+U` (uppercase), with no Alt/Shift.
- Escape clears the bit; anything else clears it and **runs normally**, so typing is never swallowed.
- The transform is one `apply_batch_as_transaction` and one `platform_edit_applied`; one Undo
  restores the case. No selection means no change.
Evidence: `chord_case_transform` / `is_chord_prefix` unit tests; `a_case_transform_is_one_transaction`
is exercised through the batch-edit path. ADR-0240.

### 7. Pasted images

`paste_editor_clipboard_inner` now reads the clipboard item once and takes the image entries before
the text branch — the existing paste route, not a second mechanism. One centred, occluding card asks
once per paste and applies the answer to every image:

1. **Copy into `media/` and insert a link** — written through `VaultStorage` (encrypted vaults
   included), named `pasted-<stamp>-<index>.<ext>`, linked relative to the note.
2. **Embed as base64** — a `data:` URI built by a small local encoder (no new dependency).
3. **Link to the original file** — enabled only when the clipboard also named an existing image
   file; the row says the link points outside the vault. A bitmap with no path disables it with the
   reason.
4. **Insert only the file name.**

Only PNG/JPEG/WebP/GIF are accepted; formats the inline-image decoder cannot draw are refused at the
prompt instead of inserted as a broken preview. The note's revision is checked before insertion, and
the card takes every key and cancels on Escape.
Evidence: `base64_matches_the_standard_test_vectors`, `a_local_path_becomes_a_url_that_survives_a_space`,
`names_are_unique_per_image_and_per_paste`. ADR-0241.

### 8. Dock menu

`install_dock_menu` builds three recent vaults plus a separator plus **Vault Manager…** from
`AppSettings::recent_vaults`, at launch and after a vault is remembered. Each recent row is a unit
action (`OpenRecentVault1..3`) dispatching to one handler, which switches the current window through
`request_vault_switch` — the vault switcher's own path, including the busy lock, the encrypted-vault
prompt and unsaved-note handling. A GPUI payload action was avoided because it would require
`Deserialize`/`JsonSchema`/`build` for a value that is never serialized.
Evidence: `dock_labels_are_the_last_component_and_missing_slots_stay_empty`; the macOS backend's
`set_dock_menu` builds an `NSMenu` (`gpui-0.2.2/src/platform/mac/platform.rs:930`). ADR-0242.

### 9. Undo research: should it be time-coalesced?

**Current model.** `EditorAdapter::replace_impl` pushes `(rope.clone(), cursor.clone())` before every
edit that records undo, caps the stack at 256 entries, and clears redo. `insert`, `backspace`,
`delete` and every key all go through that one path, so **one keystroke is one undo step**. Two
operations already group deliberately: an IME composition keeps a `composition_undo` snapshot and
pushes once when the composition finishes, and a batch/transaction (paste, plugin transform, case
change, image insertion) pushes one entry. A full-text undo is therefore already correct for
multi-character operations; the granularity problem is only ordinary typing.

**What coalescing would buy.** `Cmd+Z` after typing a sentence currently removes one character; the
reader almost always means the run of typing. Coalescing consecutive typing within a short window
(~750 ms) or until a word/line boundary would make Undo match that intent and keep the 256-entry
stack useful for much longer. It would also reduce how often the cap evicts older, genuinely
different edits.

**What it would cost.** The stack currently stores whole-rope snapshots. `ropey` clones share their
structure, so the memory cost is not 256 full copies, but each entry still pins the chunks it
differs from; grouping reduces the number of pinned versions. The harder cost is correctness:
coalescing has to break on IME composition, multi-cursor edits, table operations, paste/transform
transactions, selections that move between edits, and a save or external reload. A time-only rule
would merge a typed character with a character typed after a click elsewhere, which is wrong. The
merge key has to be `(document, edit kind, adjacency, time)`, and the host must be able to say
"this edit is a hard boundary" — knowledge that today lives at each call site, not in the adapter.

**Recommendation.** Yes, but as a host-owned grouping pass, not a timer inside `replace_impl`:
tag edits with a kind and a boundary flag at the call sites that already know (IME finish, paste,
transform, table, find-replace), merge only adjacent same-kind typing runs, and keep time as the
secondary limit. Store deltas rather than snapshots only if the grouped stack still shows memory
pressure. This was research only; no code changed in this iteration, because the boundary list above
is larger than the feature and needs its own tests.

### 10. The failing restore test

The failure was `Git exited with status signal: 9 (SIGKILL)` at the commit inside
`restore_from_trash`. `run()` kills a child only on its own 30-second timeout and then returns
`Err("Git command timed out…")`, so a status line carrying signal 9 means the process was ended
**from outside** `run()` — not by the app's timeout. The test passes in isolation and in the full
run; the kill could not be reproduced on demand.

The repair is narrow: when the commit status has no exit code (a signal), the restore re-checks
whether the index still has the staged rename — the commit may have landed before the process died —
and retries the commit exactly once. A second signal still rolls the note back to the trash and
reports the original error. The test's assertions are unchanged.

## Verification

| Check | Result |
|---|---|
| `cargo check -p inkvault-app --all-targets --locked` | pass |
| `cargo clippy -p inkvault-app --all-targets --locked -- -D warnings` | pass |
| `cargo fmt --all -- --check` | pass |
| `cargo test --workspace --locked` | **pass** — 30 test binaries, 0 failed; app 823, core 254 |
| `python3 -S scripts/i18n_catalog.py --check` | pass — 804 ids |
| `python3 -S scripts/i18n_catalog.py --coverage` | pass — 804/804 |
| `scripts/source-audit.sh` | pass — 1016 guards, 0 failed |
| focused `git::command::tests::` | pass — 37/37 after the `check-ignore` fixes |

Three audit guards were updated, not weakened: two searched only 35–45 lines into
`paste_editor_clipboard`, and the image branch made the function longer; the unsafe guard allowed one
pasteboard expression and now pins **two** exact AppKit reads (`propertyListForType(NSFilenamesPboardType)`
and `NSPasteboardTypeFileURL`), so a third or a moved allowance still fails. The first two still
assert the same invariant (`normalize_editor_paste_text`, `document.editor.insert`,
`platform_edit_applied`).

### Second-pass verification

| Check | Result |
|---|---|
| `cargo check -p inkvault-app --all-targets --locked` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | pass |
| `cargo fmt --all -- --check` | pass |
| `cargo test --workspace --locked` | **pass** — 1341 tests, 0 failed; app 838, core 257 (+1 ignored budget test), golden 60 |
| `cargo test -p inkvault-core --release -- --ignored data_image_reveal_tests` | pass — 2 MB projection under one frame |
| `python3 -S scripts/i18n_catalog.py --check` / `--coverage` | pass — 804 ids, 804/804 |
| `python3 -u guard_probe.py … dist/cases.iteration-109.json` | pass — 20/20 non-vacuous |
| `scripts/source-audit.sh` | **pass** — 1021 guards, 0 failed |
| `cargo deny` | **not run** — the binary is not installed on this host (see below) |

Three audit guards were touched in this pass, and none was weakened:

- **Iteration 85** (`auto_commit_keeps`): the always-committed branch was folded into one `if` and
  the junk test moved into `is_os_junk_path`, so the guard's `OS_JUNK_FILES.contains` anchor moved
  with it. The new form asserts the same ordering, adds that the branch must *name* the control
  files, and still pins exactly two early `return true;` and one `return false;`.
- **Iteration 15** (leftovers): it forbade `PreparedImage` from carrying `pub source:`, which
  ADR-0246 now requires. It now asserts the field exists **and** that the renderer reads it
  (`image.source.start.0..image.source.end.0`), so a field nobody reads still fails.
- **Iteration 97** (the image ceiling): unchanged; the row still reads one `image_scale`, and a probe
  case proves the guard fails when the row stops multiplying by it.

## Not done and limitations

- **Item 10's root cause is not proven.** The test is green in the full suite and the retry repairs
  the observed failure mode, but the external SIGKILL was not reproduced, so "the OS killed Git
  under load" is the only supported explanation, not a demonstrated one.
- **No interactive UI pass.** The image card, the chord, the ignore rows and the Dock menu were
  compiled and their pure helpers tested; they were not clicked through in a running window, and the
  Dock menu's macOS rendering was not visually inspected.
- **Item 3 has no new UI test.** It is verified by the single `close_git_history` exit and by
  inspection of both call sites.
- **Broad ignore patterns are not removed.** "Remove from .gitignore" deletes the exact
  root-anchored line InkVault writes and the equivalent bare/folder spellings (`draft.md`,
  `notes/`), but a pattern such as `*.png` is left alone and the menu does not claim it as this
  path's state.
- **The scrollbar still counts source lines.** A long base64 image is one source line that wraps
  into many screen rows, so the thumb's extent and the drag mapping are wrong for that block.
  Fixing it requires an effective-span change on both sides of the mapping, not a local clamp.
- **Finder paste was not driven end to end.** The pasteboard read compiles and the Swift check
  confirmed `NSFilenamesPboardType` returns the real path, but the four-choice card was not clicked
  in a running window. `public.file-url` returned a file-reference URL (`file:///.file/id=…`), which
  is why the deprecated file list is the primary source.
- **Binary attachments are not implemented.** Only the per-file provenance is groundwork.
- **The preview is generated on the paste thread.** A paste is a one-shot action and the decode is
  bounded by the inline-image ceilings, so it is not a frame-budget risk; it is still synchronous,
  and a 12-megapixel photograph costs its decode time before the card closes.
- **A repository that already existed gets the junk block lazily.** `ensure_os_junk_ignored` runs
  when a repository is created, not on every status pass (rewriting a curated file during a read is a
  surprise). The panel is clean either way, because `status_all` filters; the file itself gains the
  block the first time the reader ignores something through the sidebar.
- **A `.DS_Store` that was already committed stays tracked.** The panel hides the row and the file
  remains in history; untracking it would rewrite the reader's history, which is a different decision.
- **`cargo deny` was not run.** The subcommand is not installed on this host, so the dependency gate
  is reported as `not-run`, not as passing.
- **An image's Markdown is edited in source mode, not in live preview.** Since ADR-0249 the caret
  never turns a picture into its source, and the `</>` strip is a read-only quotation truncated at
  8 KB. So `![alt](target)` is editable only with the document read as source. This is the price of
  never shaping a payload and it is stated rather than worked around; making the strip editable would
  be a second editable projection of a line the projection already projects.

## Correction pass — the reader's test run

Eight corrections came out of testing the first build. They are part of iteration 109, not a new
iteration, and two earlier ADRs are corrected rather than rewritten.

### A file copied in Finder now reaches the card (ADR-0243)

GPUI's `read_from_clipboard` returns the first string flavour it finds, and Finder publishes the file
**name** as `public.utf8-plain-text`. The TIFF/PNG flavours are never read, and `ClipboardEntry::Image`
is therefore absent. The macOS pasteboard's `NSFilenamesPboardType` list is now read in
`rich_clipboard::clipboard_file_paths` (the module that already owns the app's one AppKit pasteboard
exception). Each path is read within the 64 MiB storage ceiling and its format is sniffed from magic
bytes. When both a file list and an image flavour exist, the file list wins because it carries the
original name and path.

This is verified by compilation and by the pure format/name tests; the live pasteboard call was not
driven from a test, because the system clipboard is not deterministic.

### Names and same-name deduplication (ADR-0243)

A media copy keeps the source's own stem (`My Photo: final?.PNG` → `My-Photo-final.png`). A bitmap
with no file name uses `pasted-<stamp>-<index>-<blake3-prefix>.<ext>`. If the exact target exists and
its bytes equal the pasted bytes, the existing file is reused and a notice says so; if the bytes
differ, the next `-2`, `-3`, … name is tried. There is no folder-wide scan: the request's own
justification is that one paste must not get slower as the media folder grows.

`media/` is now created only when the tree snapshot does not already contain it, and `Collision` from
`create_folder` is treated as success. This was the reported "could not create the media folder" on a
vault that already had one; it also covers an encrypted backend, whose `create_folder` reports an
existing directory as a generic I/O error.

The batch case is covered too: a name written earlier in the same paste is read back and compared,
so two identical files pasted together reuse one media file instead of producing `-2`. The base64 row
is disabled (and the authority refuses) when any image exceeds 2 MB; the first build offered it
unconditionally.

### The `</>` control survives expansion

The revealed-source picture was built with `picture(false)`, so pinning the strip removed the only
control that could unpin it. Both picture shapes now carry the control.

The vertical scrollbar did **not** get a new model in this pass. The editor's scrollbar is counted in
source lines (`source_line_count`), and a single source line that wraps into a screenful — exactly one
expanded base64 link — still contributes one unit. Changing that arithmetic means changing the
forward and backward scrollbar mapping together; it is recorded as the first next-iteration item
rather than patched locally.

### The case transform keeps its selection

`apply_batch_as_transaction` maps a selection that covers the replaced range to the replacement's
end, which collapses it. The window now selects `start..start + replacement.len()` after the
transaction, matching Sublime's behaviour.

### Keyboard layouts

There is no general multilingual shortcut table. GPUI names a keystroke by the character macOS
derives for the physical key, and the keymap matches that (`key_char` is a fallback). The only
layout-specific entry is ADR-0062's empty-key binding for the Russian `ё` code-block chord. The
chord therefore still requires the layout that produces `k`, `l` and `u`; no new layer was added.

### One `.gitignore` action and a media switch (ADR-0244)

The explicit paths in `.gitignore` are loaded into `GitUiState::ignored_paths` when the repository is
ready, when the Git panel opens, and after an edit. The context menu asks that set and offers exactly
one row. The Git changes panel gains a default-on **Show media** switch; off keeps only `.md` and
`.json`. The pure row projection has a test for the switch.

### Binary files

Not implemented in this pass. The clipboard reader and the `PastedImage` value now carry per-item
bytes, name and path, so an attachment path does not need a second pasteboard read; the modal and the
four actions are still image-shaped. The report records this as groundwork, not as a delivered
feature.

## Second pass — the reader's follow-up (items 11–14)

Four items came out of testing the corrected build. They are still iteration 109, and the four ADRs
below are new rather than edits to the earlier ones.

### 11. A pasted picture is embedded as a preview (ADR-0245)

A `data:` URI lives inside the note, so a two-megabyte photograph became 2.7 MB of base64 in a
Markdown file and every projection, save and diff afterwards paid for pixels the editor throws away
at paint time. `image_preview::preview_for_embedding` now answers the bytes that actually go into the
note:

| Picture | Result |
|---|---|
| long side ≤ 960 px | its own bytes, `reencoded: false` — no generation loss, and an animated GIF stays animated |
| has alpha, larger | lossless WebP (VP8L), PNG as the encoder's fallback |
| opaque, larger | JPEG at quality 82 |
| any failure | `None`, and the caller keeps the original bytes — a preview never fails a paste |

The decode runs under the inline-image worker's own ceilings (`MAX_IMAGE_DIMENSION`,
`MAX_DECODED_IMAGE_BYTES`), so a crafted payload cannot ask for an unbounded bitmap on the paste
thread. The 2 MB embed ceiling is now measured on the **preview** — which is why the modal row no
longer has a disabled state — and a conversion is said out loud: "Embedded a 960 px preview (38.2 KB)".

**Amended in the third pass (ADR-0250):** the ceiling was 480 px when this item was built and is
**960** now, so the numbers above read 960 and the test is
`a_large_photo_becomes_a_960_pixel_jpeg`. At 2× scale the readable column is about a thousand
physical pixels, so a 480 px preview was being enlarged by the painter on the displays this app runs
on. The ladder, the 2 MB ceiling and both messages are unchanged; both messages read the constant.

Lossy WebP would be smaller than JPEG, but `image` 0.25's encoder is lossless-only and `libwebp` is a
new dependency for one call site. A GIF above the ceiling becomes a still, which is what the editor
draws anyway: `RenderImage` is one RGBA buffer.

Evidence: `a_large_photo_becomes_a_960_pixel_jpeg`, `a_transparent_image_keeps_its_transparency`,
`an_image_that_already_fits_is_left_untouched`, `an_undecodable_payload_answers_nothing`,
`a_tall_picture_is_capped_by_its_long_side`.

### 12. The caret after a picture (ADR-0246)

The reader could not place the caret after a pasted picture when nothing followed it, and a click to
the right of a picture put the caret before it. Three defects, one cause — a picture row is not a
text row:

1. `ImageSubject` carried no source span, so no code could compute where the construct ended.
2. `PreparedBlock::caret_byte` mapped an interior caret to the label's **start**, so there was no
   position that painted a caret past the picture.
3. The picture row registered no pointer geometry at prepaint, so every press resolved to the
   construct's start.

`image_caret_side` answers `Before`/`After` from the construct's own span with an **inclusive** end,
`image_caret_bar` paints a one-pixel bar at that edge, and the row registers
`EditorPointerImageLayout { source, left, width }` whose middle divides the two answers — the same
rule `visible_byte_to_source` applies to every other collapsed run. `image_display_size` is computed
once per row and read by both the painter and the pointer layout, so the drawn rect and the hit rect
cannot disagree.

An interior caret (inside the base64) is drawn at the start: a payload column is not a place the
reader can meaningfully put a caret.

Evidence: `a_picture_has_exactly_two_caret_edges`, `a_press_on_a_picture_names_the_edge_it_aimed_at`.

### 13. The 2 fps projection (ADR-0247)

`INKVAULT_PROJECTION_TRACE=1` put `project_line` at ~40 ms per call. The render path was already
content-keyed, so the cost was the projection itself:

- `project_line` had the target slice in hand and then ran `find` **again** over the two-megabyte
  line to locate the start after leading whitespace (35 ms of the 40).
- `split_table_cells` scanned a line byte by byte to answer "no table", for the header and separator
  of every adjacent line pair (~2 ms per call on a 2 MB line).

Both are arithmetic now: the whitespace's length is measured, and a line without `|` is answered in
one pass. Measured on this host in release: 21–25 ms before, well under 16 ms after. The budget is a
test — `projecting_a_two_megabyte_payload_stays_within_one_frame`, the minimum of five runs, ignored
by default because the debug profile is an order of magnitude slower.

One golden test encoded the **old** reveal rule (`data_image_collapses_until_caret_enters_its_exact_
source_range`) and failed against the new one. It was corrected rather than deleted: a `data:` payload
now stays one picture even with the caret inside its source range, and the test asserts that plus
"the payload never reaches the row's text". A file image still reveals under the caret and reading as
source still shows the bytes — both asserted in `builder.rs`, which is what keeps this an exception
rather than a rule about images.

### 14. `.gitignore` is committed, OS junk is not a row (ADR-0248)

The reader saw `.gitignore` in the panel and it never left: the timer commits notes, the vault config
and the trash, and a control file is none of those. `.DS_Store` was beside it, because `git status`
reports it as untracked and the panel listed what status reported.

- `is_repository_control_path` is the one predicate for `.gitignore`/`.gitattributes`. `is_media_path`
  asks it (never through LFS — a pointer file in `.gitignore` breaks a clone before it can read the
  rule), `auto_commit_keeps` asks it (committed with the notes), and the panel asks it (shown with
  the note-shaped half even when "Show media" is off).
- `status_all` drops OS-junk rows after parsing, in any folder. One filter, so the list, the timed
  commit, the trash rescue and the rename preflight agree; a display-only filter would let "Commit
  all" record a file the reader cannot see. The row is **hidden, not deleted**.
- `ensure_os_junk_ignored` writes a managed block into `.gitignore` when a repository is created,
  built from `OS_JUNK_FILES` — the same list the filter uses. Idempotent, preserves the reader's
  lines, rewritten as a whole when it differs, and a block that lost its close marker stops at the
  first line the app did not write.

Evidence: `os_junk_is_never_a_change_row`, `auto_commit_never_records_the_finders_own_files` (now
also asserting the row never reaches `status_all`), `the_managed_gitignore_is_committed_with_the_notes`,
`the_junk_rule_is_written_once_and_keeps_the_readers_lines`, `a_junk_rule_deleted_by_hand_returns`,
`a_truncated_block_never_eats_the_readers_rules`, `hidden_media_keeps_the_repository_control_files`.

### Second-pass guards

Four new guards (PY109A–PY109D) pin the preview ladder, the two caret edges, the projection
arithmetic and the junk/control-file rules. PY85E was corrected rather than weakened: the
always-committed branch now names the vault config, the control files and the trash together, and the
junk test moved into `is_os_junk_path`; it still requires exactly two early `return true;` answers and
one unconditional `return false;`. `dist/cases.iteration-109.json` carries 20 mutations and
`guard_probe.py` reports `non-vacuous=20 total=20 failures=0`.

## Third pass — the frame rate on the reader's 2 MB note (item 15, ADR-0249)

The reader reported that the editor drops **below 10 fps** on
`/Users/user/Desktop/1212/Без названия 2.md` (2 180 395 bytes, 8 lines, image lines of 200 479,
17 976 and 1 961 863 bytes) — but only while the caret is on the picture's line or on the blank line
next to it, and never one row away.

### 15. A picture is caret-independent (ADR-0249)

The cost was not the projection. `inline_reveal_spans_at` is the **projection cache key**: it runs on
every frame, *before* the cache is consulted, and it stepped one character at a time along the
caret's line, calling `construct_end_at` at every byte. On a 1.9 MB base64 line that is ~2 000 000
calls per frame, each of which can scan the rest of the line. Measured on this host in release,
minimum of several runs, on the reader's own file (2 180 396 bytes, worst line **1 961 864** bytes,
the caret in the middle of that line):

| Version | Key cost, the reader's worst line |
|---|---|
| per-byte scan (before) | **50.4 ms** |
| opener-jump + opaque-body break (after) | **0.19–0.33 ms** |

50.4 ms is a 19.8 fps ceiling for the key alone, before a single glyph is shaped, which is exactly
the "under 10 fps" the reader saw. The same comparison on a synthetic 2 MiB image line: 54.7 ms →
219.75 µs. A caret on the note's first line — the state the reader called "fine" — costs 21 µs.

Two things were wrong, and only one was about speed:

1. **The scan was per byte.** It is now bounded by the line's *markup*: `next_construct_opener`
   jumps to the next of nine opener bytes (the base64 alphabet contains none of them but `=`), and
   `construct_body_is_opaque` ends the scan for a caret inside a body the projection emits as one run
   (a link target, an image payload, a code span, a wikilink, a formula, an escape). Measured the
   same way: **219.75 µs**, a 249× improvement and 1.3 % of a 60 Hz frame.
2. **The key contained images at all.** Because the projection revealed an image under the caret,
   one arrow-key press onto a picture row invalidated the whole `DisplayMap` and reprojected the
   payload as text. Since ADR-0249 a picture is **caret-independent**: the projection collapses
   *every* image to one `VisualRun::Image` in live preview, `construct_is_caret_independent` keeps
   images out of the key, and the projection is therefore not invalidated by the caret crossing a
   picture.

The reader's rule, restated and implemented: images do not reveal themselves when the caret
approaches; the source (link, base64) is revealed only by pressing the code icon on the picture, and
a document read as full source renders no picture at all — only the original code. The retired
machinery is named in the record: `lone_embedded_image`/`LoneEmbeddedImage` (a second answer to "is
this line one picture?"), the `revealed_image` flag, the `picture_below` path, and
`PreparedBlock::caret_here` (a flag whose only reader was the revealed state).

Evidence: `a_data_image_stays_collapsed_while_the_caret_is_on_its_line`,
`a_file_image_never_reveals_its_source_under_the_caret`, `an_image_is_not_part_of_the_reveal_key`,
`a_picture_row_is_identical_whether_or_not_the_caret_is_on_it` (golden: identical runs for caret-on
and caret-away), `reading_the_document_as_source_reveals_the_payload`, and the `#[ignore]`d
`the_reveal_key_of_a_two_megabyte_line_stays_inside_a_frame` (8 ms ceiling, release only).

### 16. The preview ceiling is 960 px (ADR-0250)

The same message asked for the pasted-picture preview to be capped at **960** px on the long side
instead of 480. One constant (`PREVIEW_MAX_EDGE`), one test renamed
(`a_large_photo_becomes_a_960_pixel_jpeg` with `(960, 720)`, `(180, 960)` and an alpha pixel at
`(959, 0)`), and both messages still read the constant. ADR-0250 records it as an amendment rather
than an edit, because ADR-0245 was already committed and pushed.

### Third-pass guards

PY109F pins both halves of ADR-0249 (the collapse rule names no caret, the key jumps instead of
stepping, an image never enters the key, and the retired helpers stay retired). PY97I was rewritten
rather than weakened: it used to require the `lone_embedded_image` re-derivation and `caret_here`,
which the decision deleted, so it now requires their **absence** and the pin as the strip's only
producer. PY109C's keeper list follows the renamed test, PY109A pins the 960 ceiling and its renamed
test, and PY109E's ADR map gained 0249 and 0250.

## Notes for the next iteration

1. Wrapped-block scrollbar units: a block's stable span is its source-line span, so a one-line
   base64 image that paints twenty rows still counts as one unit. Fixing it means changing
   `editor_scrollbar_units`, `editor_offset_for_units` and `stable_block_span` together, with the
   round-trip identity tested.
2. Binary attachments: reuse the new per-file `PastedImage` provenance and add a non-image MIME and
   `[name](...)` link shape; base64 stays capped at 2 MiB for those files.
3. Undo coalescing, as a host-owned grouping pass with explicit hard boundaries (§9).
4. If the Dock menu needs more than three vaults, make the slot count data-driven; a payload action
   becomes worth its schema/parser cost there.
5. `git check-ignore` is now on the rename preflight path. It is one process per rename, not per
   frame; if rename latency ever matters, cache the answer per `.gitignore` mtime.
6. The preview is built on the paste thread. Moving it to a worker would need a placeholder in the
   card and a revision guard on the document; worth it only if a reader reports a stall on a very
   large photograph.
7. `status_all` now filters junk, so the trash rescue no longer sees a deleted `.DS_Store`. If a
   future feature needs the raw list, it should call `parse_status_changes` directly rather than
   re-adding a junk row to the panel.
