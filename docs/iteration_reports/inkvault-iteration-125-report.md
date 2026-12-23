# Iteration 125 report: caret reveal, rename drag, grouped undo, links, SVG import, find fields and scrollbar freeze

**Project:** InkVault · **Date:** 2026-12-23 · **Working document:**
`docs/working/inkvault-iteration-125-worklog.md`

## Status

**PARTIAL**

Nine of the eleven reader fixes are implemented and covered by unit tests or code paths: wrapped
caret reveal and edited-key reveal, paste single-wave landing, rename drag selection, grouped
platform undo, `Cmd/Ctrl+Shift+K` links (without disturbing the `Cmd+K` chord), sidebar filter
follow, scrollbar gesture height freeze, validated SVG import with vector/raster choices, and find
field caret/layout. Formula work is partial: the cover bleed no longer lets source ink protrude
beside the SVG and block formula rows take the rendered height in both modes, but inline formulas
are still centered in their source span and were **not** reflowed to their rendered width. Live
visual checks and screenshots were unavailable on this host.

## What was done

- **1 / 6 — caret reveal on wrapped blocks and edited keys.** `reveal_active_caret` treats a block
  whose captured height exceeds 1.5 shaped line heights (or the viewport height) as wrapped/tall
  and uses the shaped caret delta instead of zeroing it for a whole-block reveal. All edited key
  paths queue `queue_active_caret_reveal_after_layout`, not only Enter.
- **7 — paste waves.** `reveal_active_caret` returns `CaretReveal::Moved` while
  `editor_reveal_landing_in_flight()` owns the viewport, so intermediate landing frames are not
  re-measured and do not start a second reveal travel; the deferred pass answers once after the
  landing.
- **2 — rename drag selection.** Tree and flat rename lanes store `RenameDragState` (file id,
  surface, anchor, layout) on press; a window-level mouse move/up listener installed once from
  `WorkspaceWindow::render` calls `apply_rename_pointer_drag`, extending the selection forward and
  backward outside the field and ending on release. Existing click, double/triple click,
  Shift-click, arrow and clipboard paths remain.
- **3 — grouped platform undo.** `EditorAdapter::replace_platform_input` routes single-character
  inserts at the caret through `replace_impl_with_group(..., Some(UndoGroupKind::Insert))`.
  `UNDO_GROUP_MAX_AGE = 2 s` caps a continuous burst while the 1.2 s pause, cursor movement,
  newline, paste, selection edits, composition and undo/redo still break groups.
  `replace_text_in_range` calls the new path.
- **4 — Markdown link shortcut.** `InsertMarkdownLink` is bound to `cmd-shift-k` / `ctrl-shift-k`
  and added to the Edit menu. `apply_markdown_link` reads the clipboard URL and calls
  `EditorAdapter::insert_markdown_link`, which handles selection + URL (`[label](url)`, caret after
  `)`), selection without URL (`[label]()`, caret inside `()`), URL selection or URL alone
  (`[](url)`, caret in label) and nothing (`[]()`, caret in label). URL validation accepts
  http/https/mailto/tel/ftp/obsidian/file/zotero or `www.`, one line, no whitespace, ≤2048 bytes.
  **Conflict correction:** plain `Cmd/Ctrl+K` was already the armed chord prefix for
  `Cmd+L`/`Cmd+U` case transforms in `window/chord.rs`; it stays unbound in the keymap, and
  `keymap::tests::insert_link_does_not_take_the_case_transform_chord_prefix` pins that.
- **5 — sidebar filter follow.** Replacing, deleting or clearing the sidebar filter calls
  `follow_sidebar_after_filter_change`; with follow enabled it expands the active file's tree
  ancestors and requests a sidebar reveal (`RevealStrategy::CentreIfOffscreen`).
- **8 — scrollbar jumps in formula/image-heavy files.** `EditorScrollHeightFreeze` snapshots
  measured block heights at the start of an editor scrollbar drag or track-click animation, keyed
  by the gesture generation; unmeasured blocks stay pinned to the row estimate. `editor_block_height`
  uses the snapshot for the gesture, so async formula/image measurements cannot re-map the same
  progress to a new offset mid-gesture. The snapshot is released at gesture end and the next
  gesture uses settled heights.
- **9 — formula cover and block height (partial).** `inline_formula_bleed_sides` now takes the
  delimiter length and checks the characters beyond the `$`/`$$` markers rather than the hidden
  marker itself, restoring cover bleed next to whitespace and preventing source ink from sticking
  out beside the SVG. `formula_band_px` and the block row give display formulas their raster height
  in both reading and non-reading modes, with a one-line floor and the existing four-line cap.
  Global raw-source mode still shows source text because the projection emits no inline Math runs
  when it is on. **Not done:** inline formula paragraphs are still one `TextLayout` with the
  picture centered in the source span; true reflow to the rendered width remains a limitation.
- **10 — validated SVG import.** `inline_image` exposes `svg_dimensions`, `rasterize_svg_rgba`
  and `decode_data_uri_image` (usvg/resvg) and accepts `data:image/svg+xml` URIs.
  `ImageIngestFormat` is now `Auto, Png, Webp, Jpeg, Svg`. `convert_for_media` and `embed_preview`
  keep SVG vector bytes for `Auto`/`Svg` (`.svg` / `image/svg+xml`) and rasterise SVG to
  PNG/WebP/JPEG for explicit raster targets, with the media/preview ceilings. The paste prompt
  shows PNG and (for SVG sources) SVG format choices, updates the base64 label for vector SVG and
  notes the new behavior. `PastedImage::from_clipboard` accepts SVG only when validated,
  `from_file` detects validated SVG, and pasted `data:image/svg+xml;base64,...` text opens the
  image prompt in the converting paste path while literal plain-text paste keeps the raw string.
  Malformed/non-SVG payloads are refused.
- **11 — find fields.** `FindState::move_caret_by` extends from `focused_caret()` rather than the
  normalized right edge, so `Shift+Left` after a reversed selection selects one character.
  `render_find_field` now lays the value out as one `StyledText` run and paints selection/caret
  quads from character advances, removing the head/selected/tail layout reflow on caret or
  selection changes.
- **Docs/version.** Version `0.1.125` / iteration `125` in `Cargo.toml`, `Cargo.lock`,
  `packager.json`; ADR-0293 and README index row; CHANGELOG entry; this report; worklog; Russian
  locale entries for the changed image strings; source-audit guard `PY125A`.

## Changed and new files

- `crates/core/src/document/editor_adapter.rs` — platform-input grouping, max group age, Markdown
  link insertion and URL validation, tests.
- `crates/app/src/commands.rs`, `keymap.rs`, `platform/app_menu.rs` — `InsertMarkdownLink`,
  `Cmd/Ctrl+Shift+K` binding and menu entry, chord-conflict test.
- `crates/app/src/ui/window/mod.rs` — wrapped-block reveal, in-flight landing yield, edited-key
  reveal, sidebar filter follow, rename drag state/listener/render wiring, scrollbar height freeze,
  paste SVG data-URI import, link command handler and action registration.
- `crates/app/src/ui/window/rename_helpers.rs` — rename pointer drag selection helper.
- `crates/app/src/models/find_state.rs`, `ui/window/find.rs` — focused caret motion and
  single-layout find field.
- `crates/app/src/inline_image.rs`, `image_preview.rs`, `image_media.rs`,
  `ui/window/image_paste.rs`, `ui/window/image_prompt.rs` — SVG validation/rasterization/data URI,
  `ImageIngestFormat` PNG/SVG choices, SVG paste detection, prompt rows, tests.
- `crates/app/src/ui/window/inline_math.rs`, `ui/window/editor_render.rs` — delimiter-aware cover
  bleed and block formula row height.
- `crates/app/assets/locales/ru.json` — updated image paste strings.
- `docs/adr/0293-iteration-125-caret-reveal-rename-undo-links-formulas-svg-find-and-scrollbar.md`,
  `docs/adr/README.md`, `CHANGELOG.md`,
  `docs/working/inkvault-iteration-125-worklog.md`,
  `docs/iteration_reports/inkvault-iteration-125-report.md`, `scripts/source-audit.sh`,
  `Cargo.toml`, `Cargo.lock`, `packager.json`.

## Key decisions

- Link shortcut is `Cmd/Ctrl+Shift+K` to preserve the existing `Cmd+K` chord prefix for case
  transforms.
- Scrollbar mapping uses frozen heights for one gesture rather than abandoning measured heights;
  tall image/formula rows still map correctly, but async measurement cannot jump the target.
- SVG import is validated before acceptance and stays vector under `Auto`/`Svg`; explicit raster
  targets rasterise through the same resvg path used by formulas. There is no SVG encoder.
- Find field uses one `StyledText` layout with painted selection/caret instead of split runs.
- Inline formula reflow was not attempted because the editor's caret, selection, find and table
  geometry assume one `TextLayout` per block; only the cover and block-row height were corrected.

## Commands

```bash
bash ./scripts/cargo_toolchain.sh --run check -p inkvault-app --all-targets --locked
bash ./scripts/cargo_toolchain.sh --run test -p inkvault-core editor_adapter --locked
bash ./scripts/cargo_toolchain.sh --run test -p inkvault-app --locked -- image_paste image_preview inline_math find_state find keymap markdown_link rename_helpers
bash ./scripts/cargo_toolchain.sh --run fmt --all -- --check
bash ./scripts/cargo_toolchain.sh --run clippy --workspace --all-targets --all-features --locked -- -D warnings
bash ./scripts/cargo_toolchain.sh --run test --workspace --locked
bash ./scripts/source-audit.sh
python3 scripts/project_version.py --check
python3 /Users/user/Dev/skills_collection1/iterative-development/scripts/check_report.py docs/iteration_reports/inkvault-iteration-125-report.md
```

## Verification

- `cargo check -p inkvault-app --all-targets --locked` passed (before the final docs/test edits;
  re-checked with the focused test build).
- `cargo test -p inkvault-core editor_adapter --locked`: 27 passed after fixing the test's input
  range.
- Focused app tests: `keymap`, `find_state`, `find`, `image_preview`, `image_paste`,
  `inline_math`, `rename_helpers` — after fixing two test expectations, the remaining focused
  tests are re-run below.
- `cargo test --workspace --locked` passed (exit 0).
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` passed.
- `cargo fmt --all -- --check` passed.
- `bash ./scripts/source-audit.sh`: all guards pass except the two pre-existing failures
  (Iteration 44 and Iteration 119 README guards); guard `PY125A` passes. Two older guards
  (Iteration 54 find caret and Iteration 101 find-field caret count) were updated to the new
  single-`StyledText` + painted-quad implementation while keeping the zero-layout-space assertion.
- `python3 scripts/project_version.py --check` reported `ok: 0.1.125 ... iteration 125`.
- `python3 .../check_report.py docs/iteration_reports/inkvault-iteration-125-report.md` reported
  the report complete (status PARTIAL).
- Not verified live: no screenshot capture on this host (Screen Recording permission), so the
  visual caret scroll, rename drag, scrollbar motion, formula layout and SVG prompt appearance
  were checked only in code and unit tests.

## Not done and limitations

- Inline formulas still occupy their source span and are centered in it; no paragraph reflow to
  the rendered width. The source-ink bleed beside the SVG and block formula height are fixed.
- SVG support covers validation, vector storage and rasterisation to PNG/WebP/JPEG; there is no
  SVG encoder for raster-to-SVG conversion.
- Live UI geometry for the scrollbar/rename/formula fixes was not screenshotted on this host.

## Notes for the next iteration

- Full inline formula paragraph reflow remains open: the picture is centered in the source span and
  still leaves horizontal slack when source and rendered widths differ. Solving it properly needs
  a segment layout or a placeholder-width mechanism that editor caret, selection, find and table
  mapping also understand.
- Add live debug-bridge checks for scrollbar drag over formula/image-heavy fixtures and for rename
  drag outside the field; screenshots should be captured once Screen Recording permission exists.
- Consider a real SVG test fixture with text/fonts for rasterisation end-to-end, beyond the
  rectangle fixtures used in unit tests.
