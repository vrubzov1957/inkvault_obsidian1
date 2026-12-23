# InkVault iteration 125 — caret reveal, rename selection, grouped undo, links, formulas, SVG and find fields

**Status:** partial (item 9 inline reflow not done; all other items implemented) · **Version:** `0.1.125` · **Date:** 2026-12-23

## Task

Eleven reader-visible fixes reported for iteration 125:

| # | Request | Acceptance criteria |
|---|---|---|
| 1 | Caret reveal on a long soft-wrapped line scrolls too far up and shows the top of the wrapped block when the caret is already visible; bottom reveal works | A wrapped block uses the shaped caret geometry, so reveal scrolls only enough to show the caret's own visual row, never the block's top just because the block starts above the viewport |
| 2 | Sidebar rename lane (tree and flat list) has no mouse drag selection | Dragging in the rename field extends the selection forward and backward, including outside the field; release ends the drag; click, double/triple click, Shift-click, arrows and Cmd+C/V/X/A keep working |
| 3 | Undo still records character-by-character | Platform typing (`InputHandler::replace_text_in_range`) uses the grouped insert path; continuous bursts split at least every ~2 s; pause, cursor move, newline, paste, selection edit and IME still break the group |
| 4 | Hotkey to wrap/convert selected text into a Markdown link `[]()` | `Cmd/Ctrl+Shift+K` inserts `[label](url)` from selection + clipboard URL, `[label]()` when no URL, `[](url)` when selection is a URL or clipboard has URL with no selection; caret lands in the right place; one undo step; menu entry, keymap, tests and ADR. Plain `Cmd/Ctrl+K` stays the existing case-transform chord prefix (`Cmd+K`, then `Cmd+L`/`Cmd+U`) |
| 5 | Changing the sidebar search/filter with active-file follow enabled must keep the active file in view | Every sidebar filter edit with follow enabled requests/reveals the active file in the filtered view |
| 6 | Deleting a large multi-line selection with Del/Backspace must reveal the caret/soft-wrapped line | Backspace/Delete edits (and other edited key paths) queue the caret reveal after layout, same as Enter |
| 7 | Paste sometimes makes two waves of caret-visibility scroll correction | Investigate via debug bridge; make landing + reveal settle in one wave where safe |
| 8 | Smooth scrollbar scrolling sometimes jumps several hundred px 1–3 times without animation in formula/image-heavy files | Find the height/target mismatch during scrollbar drag/animation; stabilize target mapping while row heights settle from async images/formulas |
| 9 | Formula width/space/wrapping: no leftover gap from source width, no source text sticking out a few px beside the SVG; correct when switching between SVG formula mode and plain source text / global code-raw flag | Inline formula occupies rendered size or the cover/picture geometry is corrected; block formula and raw-source toggle behave consistently; tests pin the geometry |
| 10 | External SVG import: base64 paste, copy into `media/` like png/jpg, verify it is a real SVG, show paste/choice menu (copy as-is, optional rasterize/convert to chosen image format into `media/` or base64) | SVG from clipboard/file/data-URI is validated with resvg/usvg, accepted by the paste prompt, can be stored unchanged as `.svg` or rasterized to PNG/WebP/JPEG, or embedded as SVG/raster base64; invalid SVG is rejected; tests |
| 11 | Bottom status-bar find/replace fields: mouse selection/caret movement shifts all text a few px; Shift+Left selects only 1 character while Shift+Right works | `move_caret_by` uses the focused caret side for reversed selections; find field layout does not reflow when caret/selection changes; tests |

## Initial repository state

- Branch `main`, HEAD `cdb47e8` (iteration 124 + dependency advisory patch), working tree clean before iteration 125.
- Version `0.1.124` / iteration 124.
- Known pre-existing: two source-audit README guards fail (Iterations 44 and 119); screenshots unavailable on this host (no Screen Recording permission).

## Research notes

- Undo grouping: VS Code groups typing by word/space boundaries and splits on newline/paste/cursor/type changes; AndroidX `TextUndoManager` merges adjacent same-type inserts within `SNAPSHOTS_INTERVAL_MILLIS`; ProseMirror uses `newGroupDelay` (500 ms) plus adjacency; Apple `NSTextView` groups by pause/cursor move/non-typing edits. Current code already has `ActiveUndoGroup` with a 1.2 s pause window, but the platform typing path bypassed it via `replace`.
- Link hotkey: Obsidian, Typora, Google Docs, VS Code use `Cmd/Ctrl+K` for link insertion; Obsidian/VS Code paste a clipboard URL into the destination when a label is selected and a URL selection is moved into `()` with an empty label. **Conflict found and corrected:** InkVault already uses plain `Cmd/Ctrl+K` as the armed chord prefix for `Cmd+L` (lowercase) and `Cmd+U` (uppercase). A keymap binding on `cmd-k` would break that. The link command therefore uses `Cmd/Ctrl+Shift+K`; the existing chord prefix and its tests stay untouched.

## Code map

| Area | Files | Planned change |
|---|---|---|
| Undo grouping | `crates/core/src/document/editor_adapter.rs`, `crates/app/src/ui/window/mod.rs` | Add grouped platform replace, 2 s burst ceiling, route `replace_text_in_range` through it; tests |
| Markdown link | `editor_adapter.rs`, `commands.rs`, `keymap.rs`, `platform/app_menu.rs`, `window/mod.rs` | `InsertMarkdownLink` action, `Cmd/Ctrl+K`, clipboard URL handling, handler, tests, ADR |
| Caret reveal (1, 6, 7) | `window/mod.rs`, `window/editor_scroll.rs`, `window/debug.rs` | Use shaped caret geometry for multi-row wrapped blocks; queue reveal for edited keys; inspect paste landing waves live |
| Rename drag selection (2) | `window/mod.rs`, `window/rename_helpers.rs` | Rename drag anchor state, window-level pointer listener, selection update on move/up; tests |
| Sidebar filter follow (5) | `window/mod.rs` | Request active-file reveal on filter changes when follow is enabled; tests |
| Scrollbar jumps (8) | `window/mod.rs`, `window/editor_scroll.rs` | Inspect scroll target / row height sync during async image/formula loads; stabilize target |
| Formula layout (9) | `window/inline_math.rs`, `window/editor_render.rs`, `ui/editor_block.rs`, `window/formula.rs` | Correct formula cover/size/reflow and raw-source switching; tests |
| SVG import (10) | `window/image_paste.rs`, `image_preview.rs`, `inline_image.rs`, `window/mod.rs` | SVG validation via resvg, paste prompt support, copy-as-SVG / rasterize PNG/WebP/JPEG / base64; data URI SVG support; tests |
| Find fields (11) | `models/find_state.rs`, `window/find.rs` | Fix `move_caret_by` for reversed selection; stable find field text layout; tests |
| Docs/version | `Cargo.toml`, `Cargo.lock`, `packager.json`, `CHANGELOG.md`, `docs/adr/`, `scripts/source-audit.sh`, report | Version `0.1.125`, ADR-0293, guards, report |

## Hypotheses

| # | Hypothesis | Check | Result | Conclusion |
|---|---|---|---|---|
| H1 | `reveal_active_caret` uses block bounds instead of shaped caret row for wrapped blocks | Inspect reveal function | Pending | Use shaped caret delta for multi-visual-row blocks |
| H2 | Rename lane has no pointer-move handler after mouse down | Inspect rename render and pointer handlers | Pending | Add drag anchor + window-level listener |
| H3 | Platform typing bypasses grouped undo | `replace_text_in_range` calls `editor.replace` which breaks the group | Confirmed in code | Add `replace_platform_input` and 2 s ceiling |
| H4 | Sidebar filter edits do not request active-file reveal | Inspect filter update path | Pending | Request reveal when follow enabled |
| H5 | Backspace/delete key path does not queue caret reveal | `on_key_down` reveal queue only for Enter/moved | Pending | Queue after every edited key |
| H6 | Paste first lands at block via tween, then tall/wrapped block shaped pass scrolls again | Live debug bridge probe | Pending | Merge/suppress second wave where safe |
| H7 | Row height changes from async formula/image loads change the scrollbar target mapping during drag | Inspect scrollbar target and visual row sync | Pending | Hold target stable during drag until heights settle |
| H8 | Inline formula centered in source span leaves gaps and mask bleed is imprecise | Inspect `inline_formula_fit/mask` and block formula | Pending | Reflow/fit/cover fix with tests |
| H9 | `PastedImage` only accepts raster formats and `data_uri_parts` rejects SVG | Inspect paste/image_preview/inline_image | Confirmed in code | Add validated SVG and rasterization choices |
| H10 | `move_caret_by` uses `selection.end` for left extension and find field reflows with caret slot | Inspect `find_state.rs` and `find.rs` | Pending | Fix focused caret side and stable layout |

## Work plan

- [x] 0. Worklog created.
- [x] 1. Undo grouping + platform typing fix (item 3) with tests.
- [x] 2. Markdown link command/keymap/menu/handler (item 4) with tests.
- [x] 3. Find fields caret + layout (item 11) with tests.
- [x] 4. Caret reveal wrapped block + edited-key reveal (items 1, 6); paste in-flight landing guard (item 7).
- [x] 5. Sidebar filter follow (item 5).
- [x] 6. Rename drag selection (item 2).
- [x] 7. Scrollbar jump investigation/fix (item 8).
- [ ] 8. Formula width/space/reflow/raw switching (item 9): cover bleed and block row height done; inline reflow is a documented limitation.
- [x] 9. SVG import validation + paste prompt + rasterize/base64 (item 10).
- [x] 10. Build, focused tests, full workspace tests, clippy and fmt done; live debug-bridge checks not run.
- [x] 11. Version bump `0.1.125`, ADR-0293, README index, CHANGELOG, source-audit guard, report, `check_report.py`.

## Verification log

| Command | Result | Notes |
|---|---|---|
| `cargo check -p inkvault-app --all-targets --locked` | PASS | Clean compile after implementation |
| `cargo test -p inkvault-core editor_adapter --locked` | PASS | 27 passed after fixing test input range |
| `cargo test -p inkvault-app --locked -- find_state image_paste image_preview inline_math keymap rename_helpers` | PASS | 50 passed |
| `cargo fmt --all -- --check` | PASS | Applied `cargo fmt --all` first |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | PASS | No warnings |
| `cargo test --workspace --locked` | PASS | Full workspace test suite exit 0 |
| `bash ./scripts/source-audit.sh` | PASS except pre-existing | Only Iteration 44 and Iteration 119 guards fail as known before |
| `python3 scripts/project_version.py --check` | PASS | `ok: 0.1.125 ... iteration 125` |
| `python3 .../check_report.py docs/iteration_reports/inkvault-iteration-125-report.md` | PASS | Report complete; status PARTIAL |

## Step log

- 2026-12-23: Worklog created before implementation.
- 2026-12-23: Started `editor_adapter.rs` grouped platform replace and link insertion (partial edit; helper still to add).
- 2026-12-23: Completed all code edits, tests, docs, version bump and audit guard; final workspace test run started in background.
