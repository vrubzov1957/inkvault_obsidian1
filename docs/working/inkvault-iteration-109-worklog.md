# Working document: iteration 109 — sidebar rename, i18n, Git preview, ignore rules, chords and pasted images

> Document status: complete
> Started: 2026-11-09 · Last updated: 2026-11-09
> This is the iteration's memory. It describes the real state of the working tree, not intentions.

## 1. Task

Ten numbered items from the reader, in the reader's order.

| # | Task item | Acceptance criterion | State |
|---|---|---|---|
| 1 | Double/triple click in the sidebar rename lane selects the word / the whole name | A second press selects `rename_word_range`; a third selects `0..len`; a plain press places the caret. Both the tree and the flat list use one helper. | done |
| 2 | The two untranslated strings are translated | `Restored Git version from …; not committed` and the plugin notice's `one Undo step` go through `tr`/`tr_args`, and `ru.json` holds both entries. | done |
| 3 | Cancel in the Git popup under read-only closes the popup, and only cancels a preview when one is shown | Cancel never toggles reading mode; it closes the popup and calls `close_git_preview` only when a historical preview exists. | done |
| 4 | Media auto-commit is off by default | `AppSettings::default().git_auto_commit_media == false`; a settings file omitting the field reads false; a file holding `true` keeps it on. Docs/guards updated. | done |
| 5 | Right-click a file to add it to / remove it from `.gitignore`, and a rename of an ignored file never enters the Git commit+`mv` branch | Both rows exist; the rule is root-anchored and removed by exact line; `RenameHistory` answers `Ignored` before tracking and the rename is a plain move. | done |
| 6 | `Cmd/Ctrl+K` arms a chord, then `Cmd/Ctrl+L` lowercases / `Cmd/Ctrl+U` uppercases; any other chord still runs | A pending chord never swallows typing; the transform is one undoable transaction. | done |
| 7 | `Cmd/Ctrl+V` with image data asks what to do, in a centred blocking dialog | One modal with four choices applies to every image; media copy writes under `media/`; base64 embeds a data URI; `file://` and bare-name are honest. | done |
| 8 | The OS Dock/taskbar menu lists up to three recent vaults plus a way to open another vault | Installed from `AppSettings::recent_vaults`; choosing one switches the window; Vault Manager opens from the last row. | done |
| 9 | Research only: should undo be time-coalesced? | Written analysis and recommendation; no code change. | done (report §9) |
| 10 | `just test`'s trash test failure is fixed without weakening it | Signal-killed commit retried once after re-checking the index; root cause identified as an external kill, not reproduced. | done with a named limitation |

## 2. Initial repository state

- Branch `main` at `a7802b7` (iteration 108), working tree clean, no stash.
- Pinned toolchain `1.99.1`; every gate runs through `scripts/cargo_toolchain.sh` via `just`.
- The failing test: `crates/app/src/git/trash.rs`, second `restore_from_trash` call,
  `Git exited with status signal: 9 (SIGKILL)`.

## 3. Code map

| Area | Files | What changed |
|---|---|---|
| Sidebar rename | `crates/app/src/ui/window/mod.rs`, `rename_helpers.rs` | Both mouse handlers call the pure `apply_rename_pointer_selection`; a test covers caret/word/name. |
| i18n | `ui/window/git.rs`, `plugins.rs`, `assets/locales/ru.json` | Two `format!` notices became `tr_args`; two catalog entries added. |
| Git popup | `ui/window/git.rs` | `close_git_history` is the single exit used by Cancel and the close cross. |
| Settings default | `crates/core/src/session.rs`, `ui/window/settings.rs`, `ui/window/mod.rs`, `scripts/source-audit.sh` | Default `false`, test renamed, both settings copies say "Off by default", guard updated. |
| Git ignore | `git/command.rs`, `git/worker.rs`, `ui/window/git.rs`, `ui/window/overlays.rs`, `assets/locales/ru.json` | `check-ignore`, anchored pattern write/remove, `SetIgnored`/`Ignored`, two menu rows, `RenameHistory::Ignored` first. |
| Chord | `ui/window/mod.rs` (`on_key_down`), new `ui/window/chord.rs`, `commands.rs` | `pending_chord` state, `is_chord_prefix`, `chord_case_transform`, one-transaction transform. |
| Image paste | `ui/window/mod.rs` (`on_paste`), new `ui/window/image_paste.rs` | Image branch before text, centred modal, four actions, media/base64/file URL/name. |
| Dock menu | `bootstrap.rs`, `commands.rs`, `ui/window/mod.rs` | Three unit actions, `install_dock_menu`, handler through `request_vault_switch`. |
| Undo research | `core/src/document/editor_adapter.rs` | Read only; report §9. |
| Failing test | `git/trash.rs` | One re-check + retry for a signal-killed commit. |

## 4. Hypotheses and checks

| # | Hypothesis | Result |
|---|---|---|
| H1 | The rename lane ignored `click_count` | confirmed and fixed |
| H2 | The two named strings were the only untranslated notices | confirmed; both now `tr_args`, catalog is complete |
| H3 | Git Cancel toggled reading mode | confirmed; `close_git_history` no longer touches it |
| H4 | The SIGKILL came from `run()`'s timeout | **rejected**: `run()` returns `Err("timed out")`; the status line came from Git's own exit status, so the process was killed externally |
| H5 | The media default was on in more than one place | confirmed: `session.rs` default, settings copy in two files, and the audit guard |
| H6 | GPUI exposes clipboard images and a macOS Dock menu | confirmed: `ClipboardEntry::Image`, `App::set_dock_menu` with the macOS `NSMenu` backend |

## 5. Work plan

- [x] Step 1 — worklog
- [x] Step 2 — item 10: reproduce and repair the failing restore test
- [x] Step 3 — items 1–4
- [x] Step 4 — item 5
- [x] Step 5 — item 6
- [x] Step 6 — item 7
- [x] Step 7 — item 8
- [x] Step 8 — item 9
- [x] Step 9 — ADRs, CHANGELOG, guards, gates
- [x] Step 10 — report

## 6. Decisions and risks

- The image-paste card is centred and occluding; the network-image prompt stays a per-note row.
- `file://` is enabled only when the clipboard names an existing file; images are decoded by the
  existing inline-image path and never executed.
- Git ignore asks `check-ignore` before tracking; the menu offers both idempotent rows rather than
  blocking on a Git call.
- The `Cmd/Ctrl+K` prefix is window state, not a keymap binding; a non-continuation clears it and
  runs normally.
- Dock rows are three unit actions, not a payload action, because nothing about them is serialized.
- Restore retries **only** a status with no exit code, and only once.

## 7. Verification log

| Command | Result |
|---|---|
| `cargo check -p inkvault-app --all-targets --locked` | pass |
| `cargo clippy -p inkvault-app --all-targets --locked -- -D warnings` | pass |
| `cargo fmt --all` | pass |
| `python3 -S scripts/i18n_catalog.py --check` | pass (804 ids) |
| `python3 -S scripts/i18n_catalog.py --coverage` | pass (804/804) |
| `cargo test --workspace --locked` | pass: 30 test binaries, 0 failed; app bin 823, core 254 |
| `scripts/source-audit.sh` | pass: 1016 guards, 0 failed (24 s) |
| focused `git::command::tests::` after the `check-ignore` fixes | pass: 37/37; ignored-rename case added and passing |

## 8. Step log

- 2026-11-09 — read the repository, iteration-108 report, Git module, sidebar render, i18n layer,
  GPUI clipboard/menu APIs and settings model.
- 2026-11-09 — items 1–4 repaired; ignore read/write and chord helper added; `cargo check` green.
- 2026-11-09 — ignore menu and worker result wired; chord integrated into `on_key_down`; image-paste
  modal and four actions added; Dock menu added; restore retry added.
- 2026-11-09 — formatting, clippy, i18n checks, then the full suite and source audit.

## 9. Correction pass after the reader's test run

- Finder copy: `rich_clipboard::clipboard_file_paths` reads `NSFilenamesPboardType` and falls back to
  `public.file-url`; `paste_editor_clipboard_inner` prefers that list over the image flavour.
- `PastedImage` carries `source_name`/`source_path`; `from_file` sniffs magic bytes under the 64 MiB
  ceiling. Media naming keeps the original stem, reuses same-name identical bytes, and suffixes
  `-2`, `-3` for different bytes.
- `ensure_media_folder` asks the tree first and treats `Collision`/`AlreadyExists` as success.
- A name already written by the same paste is read back and compared, so identical batch items
  reuse one file. Base64 is capped at 2 MB in both the disabled row and the authority check.
- `picture_below` uses `picture(true)` so the pinned source can be collapsed again.
- `transform_selection_case` reselects the replacement range after `apply_batch_as_transaction`.
- `.gitignore` explicit paths are loaded on the Git worker; the context menu has one row. The Git
  changes panel has a default-on `Show media` switch.
- Keyboard layouts: inspected `keymap.rs`, `Keystroke::key_char` and ADR-0062; there is no general
  layout translation layer, so none was invented.
- Scrollbar: the expanded one-line base64 row still counts one source unit; the model change is
  recorded as the first next-iteration item instead of a local patch.
- Binary attachments: not implemented; per-file provenance is in place for the next pass.

## 10. Second pass — preview, caret edges, projection budget, ignore visibility

The reader's follow-up after testing the corrected build, still inside iteration 109: four items,
three of them about the pasted-image path and one about what the Git panel shows.

| # | Task item | Acceptance criterion | State |
|---|---|---|---|
| 11 | A pasted picture is embedded as a **preview**, at most 480 px on the long side | `preview_for_embedding` returns the picture untouched when it already fits, lossless WebP when it has alpha (PNG fallback), JPEG otherwise; the 2 MB ceiling is measured on the preview; the reader is told a preview was embedded. | done (ADR-0245) |
| 12 | The caret can be placed **after** a picture, and a click past it lands there | `ImageSubject` carries its source span; `image_caret_side` answers the two edges with an inclusive end; the picture row registers `EditorPointerImageLayout` at prepaint and answers the middle; a bar is painted at the edge. | done (ADR-0246) |
| 13 | A note with a 2 MB base64 image must render in ≤ 16 ms | Projection measures the leading whitespace instead of searching the payload again and answers "no table" in one pass; a release-only test pins the budget. | done (ADR-0247) |
| 14 | `.gitignore` is committed like `md`/`json`; `.DS_Store` and junk never appear in the Git list | One predicate marks the repository control files (committed, not LFS, shown with the note-shaped half); `status_all` drops junk rows; a fresh repository writes the managed block. | done (ADR-0248) |

### 10.1 Preview

`crates/app/src/image_preview.rs` is new. The ladder is decided by the picture, and the decode runs
under the inline-image worker's own ceilings so a crafted payload cannot ask for an unbounded bitmap
on the paste thread. `image_paste.rs` now builds the `embedded` list from
`preview_for_embedding(&image.bytes, image.format)`, applies `MAX_BASE64_EMBED_BYTES` (renamed from
`MAX_BASE64_SOURCE_BYTES`) to the preview, and the modal row always says "Embed a 480 px preview as
base64" — the disabled state is gone because the preview is what the ceiling now measures.

Decided format, per the reader's permission to choose: untouched when it fits; **lossless WebP** for
alpha (PNG fallback); **JPEG q82** otherwise. Lossy WebP is not reachable: `image` 0.25's encoder is
VP8L only, and `libwebp` would be a new dependency for one call site.

### 10.2 Caret edges

Three separate defects, one cause — a picture row is not a text row:

1. `ImageSubject` had no source span, so the edge could not be computed at all.
2. `PreparedBlock::caret_byte` mapped an interior caret to the label's start, so the caret could
   never be placed after the construct.
3. The picture row registered no pointer geometry, so every press resolved to the construct's start.

All three are repaired. `image_display_size` is computed once per row and read by both the painter
and the pointer layout, so the drawn rect and the hit rect are one arithmetic. The bar is gated on
`caret_visible` while the edge comes from `caret_source`, so a hidden caret does not make the bar
jump between edges.

### 10.3 Projection budget

`INKVAULT_PROJECTION_TRACE=1` showed `project_line` at ~40 ms. Two lines were responsible: a second
`find` of the target over the payload it had already located (35 ms of the 40), and a byte-at-a-time
table scan per adjacent line pair (~2 ms per call on a 2 MB line). Both are arithmetic now.
Measured before/after on this host, release: 21–25 ms → well under 16 ms; the budget is
`projecting_a_two_megabyte_payload_stays_within_one_frame`, `#[ignore]`d because debug is an order of
magnitude slower.

The golden test `data_image_collapses_until_caret_enters_its_exact_source_range` encoded the old
reveal rule and was **corrected**, not deleted: a `data:` payload now stays one picture even with the
caret inside its source range, and the test asserts that plus "the payload never reaches the row's
text". The two paths that keep it an exception are covered in `builder.rs` itself (a file image still
reveals; reading as source shows the bytes).

### 10.4 `.gitignore` and OS junk

- `is_repository_control_path` is the single predicate for `.gitignore`/`.gitattributes`; it is asked
  by `is_media_path`, `auto_commit_keeps` and the Git panel's note-shaped filter.
- `status_all` drops OS-junk rows after parsing, so the list, the timed commit, the trash rescue and
  the rename preflight all see the same repository. The row is hidden, not deleted.
- `ensure_os_junk_ignored` writes a managed block into `.gitignore` when a repository is created
  (the worker's `InitRepo`), built from `OS_JUNK_FILES` — the same list the filter uses.
- The panel keeps the control files visible with "Show media" off.

### 10.5 Guards and probe

Four new guards (PY109A–PY109D) and a corrected PY85E, whose `auto_commit_keeps` shape changed: the
always-committed branch now names the vault config, the control files and the trash together, and the
junk test moved into `is_os_junk_path`. `dist/cases.iteration-109.json` holds 20 mutations;
`guard_probe.py` reports `non-vacuous=20 total=20 failures=0`.

### 10.6 Second-pass verification

| Command | Result |
|---|---|
| `cargo check -p inkvault-app --all-targets --locked` | pass |
| `cargo fmt --all -- --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | pass |
| `cargo test --workspace --locked` | pass: 838 app, 257 core (+1 ignored budget test), 60 golden, 0 failed |
| `cargo test -p inkvault-core --release -- --ignored data_image_reveal_tests` | pass (budget under one frame) |
| `python3 -S scripts/i18n_catalog.py --check` / `--coverage` | pass (804 ids, 804/804) |
| `python3 -u guard_probe.py … dist/cases.iteration-109.json` | 20/20 non-vacuous |
| `scripts/source-audit.sh` | pass: 1021 guards, 0 failed (34 s) |

## 11. Third pass — the frame rate with the caret next to a base64 picture

### 11.1 The measurement that named the culprit

The reader: below 10 fps on `/Users/user/Desktop/1212/Без названия 2.md`, but **only** while the
caret is on the picture's line (or the blank line beside it), and fine one row away. A cost that
depends on the caret's *row* and not on the document points at the projection cache key, not at the
projection: `inline_reveal_spans_at` runs every frame, before the cache is consulted.

The note is 2 180 395 bytes in 8 lines; three of them are pictures of 200 479, 17 976 and 1 961 863
bytes. The old key stepped one character at a time and asked `construct_end_at` at every byte.

Measured on this host (release, minimum of several runs, temporary probe removed after the
measurement) — the reader's own file, worst line 1 961 864 bytes, caret in the middle of it:

| Version | Key cost |
|---|---|
| per-byte scan (before) | **50.4 ms** on the reader's line (54.7 ms on a synthetic 2 MiB line) |
| opener-jump + opaque-body break (after) | **0.19–0.33 ms** (219.75 µs synthetic) |
| caret on the note's first line, both versions | 21 µs |

50.4 ms is a 19.8 fps ceiling for the key alone, before a glyph is shaped — the reader's report.

### 11.2 What changed

- `inline_reveal_spans_at` now jumps (`next_construct_opener`, nine opener bytes) instead of
  stepping, and stops inside an opaque body (`construct_body_is_opaque`: `![`, `[`, a backtick, `$`,
  `%%`, `\`). Emphasis, highlight and comments are still walked, because their bodies are Markdown.
- Images never enter the key (`construct_is_caret_independent`), which required the projection to
  stop revealing them: `if image && reveal.images == ImageReveal::Collapsed` replaces the old
  `(!reveal_markers || (data_image && …))` — the rule is **every** picture, not only a base64 one.
  `ImageReveal` (was `DataImageReveal`) now means live preview vs. source mode, and `RevealMode`'s
  `data_images` field is `images`.
- `lone_embedded_image` and `LoneEmbeddedImage` are deleted: they existed to re-derive the picture
  when the projection had dropped its run, and there is no such state any more. `PreparedBlock::
  caret_here` goes with them (its only reader was the revealed state), and the renderer loses
  `revealed_image` and the `picture_below` path. The `</>` strip is drawn in flow above the picture,
  as ADR-0190 asked, and is now the only producer of the source.
- `show_source` is untouched: `project_line_as_source` still reveals the image construct as text, so
  that mode renders no picture at all.

### 11.3 Docs and guards

ADR-0249 records the decision and names ADR-0190's rule it supersedes; ADR-0250 records the preview
ceiling 480 → 960 as an amendment to ADR-0245, which is already committed, so the number could not be
edited in place. PY109F is new; PY97I was rewritten (it pinned the retired re-derivation, so it now
pins its absence); PY109A's ceiling and test name, PY109C's keeper list and PY109E's ADR map all
follow.

### 11.4 Third-pass verification

| Command | Result |
|---|---|
| `cargo check --workspace --all-targets --locked` | pass |
| `cargo fmt --all -- --check` | pass |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | pass |
| `cargo test --workspace --locked` | pass: 838 app, 258 core (+2 ignored budgets), 60 golden, 0 failed |
| `cargo test -p inkvault-core --release --lib -- --ignored` | pass: both wall-clock budgets |
| `scripts/source-audit.sh` | see below |
