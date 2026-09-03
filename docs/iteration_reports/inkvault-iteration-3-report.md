# InkVault — Iteration 3 report

**Date:** 2026-09-03  
**Project id:** `inkvault`  
**Baseline:** `inkvault-iteration-2-result.zip` for Iteration 3; follow-up corrections applied on top of the previous `inkvault-iteration-3-result.zip`  
**Architecture constitution:** `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`  
**Research reference:** `docs/architecture/inkvault-foundation-research-v2.md`  
**Visual reference available in the baseline:** `docs/ui/ink-ref.png`  
**Status: PARTIAL**

`PARTIAL` is deliberate. The requested Iteration 3 source changes are implemented and the repository source audit is green (`PASS=105 FAIL=0`), but the execution sandbox does not contain `cargo`, `rustc`, `rustfmt`, `rustup` or `just`. Therefore Rust type-checking, formatting, clippy, tests, build and a real GPUI runtime screenshot are **not-run**, not reported as passed. The handbook Stage 2 requirement for a real GPUI `EntityInputHandler`/IME bridge also remains open.

The user referred to a `current-obs-2-screen`, but that image was not present among the supplied files visible to this iteration. The implementation therefore used the Iteration 2 repository as the factual code baseline and the existing Obsidian reference `docs/ui/ink-ref.png` for the visual direction; no claim of a pixel-by-pixel comparison against the missing new screenshot is made.

### Iteration 3 native-feedback correction pass

After the first Iteration 3 archive, the user compiled the repository on macOS and reported one remaining warning plus several runtime UX issues. The iteration number remains **3**. This correction pass:

- removes the unused `WorkspaceWindow::set_editor_cursor` helper that triggered `dead_code`;
- scopes rename caret ownership to the initiating surface (`Tree` or `Header`) while mirroring the edited value on the other surface;
- removes the blue rename outline and rename-only tree padding/height that shifted the filename;
- commits rename on blur/other navigation and Enter, while Escape still cancels;
- adds an explicit `search-back-to-tree` control in global search;
- makes fenced-code detection permissive to leading spaces/tabs so indented fences remain one code block, while close marker character/width matching remains enforced.

## Что сделано

### 1. Tabs и file-tree selection

- Tab strip now clips its contents and constrains each tab, with the label placed in a `min_w(0) + overflow_hidden + text_ellipsis` container. Long note names no longer intentionally expand through tab boundaries.
- Close controls use a proper embedded line SVG instead of the Unicode `×` placeholder and have a larger centered hit area.
- Switching a tab now also synchronizes `VaultModel.selected_node` to the active document's `FileId`. The tree no longer derives selected styling from both stale `selected_node` **and** active document, which was the root cause of two simultaneously highlighted rows after tab switching.
- Tree selection now has one visual source of truth: `selected_node`.
- Tree left-click dispatch was corrected after a final review: single- and double-click are handled in the same mouse-down route. A Markdown double-click can enter rename without a trailing generic click immediately clearing the rename state.

### 2. Reference-style icons and alignment

- Replaced the placeholder Unicode chrome glyphs in the activity rail, sidebar toolbar, top strip, tabs and editor toolbar with embedded monochrome SVG assets loaded through GPUI `AssetSource`.
- Icons use `currentColor` and inherit centralized theme colors through the GPUI SVG element, instead of depending on platform emoji/glyph font metrics.
- Control boxes use explicit fixed dimensions and `items_center/justify_center`, reducing vertical baseline drift.
- File tree was adjusted toward the supplied Obsidian reference: folder rows use disclosure chevrons; ordinary file rows reserve the same disclosure column but do **not** add a separate file-type icon. This keeps note titles aligned the way the reference explorer does rather than introducing an extra icon column.
- The existing monospace UI policy from Iteration 2 remains intact (`Menlo`).

### 3. Caret: thin, source-positioned, non-mutating

- Removed the previous caret implementation that inserted a hair-space-like glyph into the rendered text and highlighted its background. That approach could distort text metrics and visually produced an oversized/thick caret at an incorrect location.
- `PreparedBlock` now carries an optional UTF-8 `caret_byte`; the visible string itself is not changed to render the caret.
- The renderer asks GPUI `TextLayout::position_for_index` for the shaped glyph position and paints a **1 logical px** quad at that position.
- Empty lines receive the same 1 px caret treatment through a small absolute div.
- Caret blink state remains paint-only and is reset on edit/movement/selection operations.

### 4. Mouse hit-testing and source-backed text selection

- Editor rows now retain GPUI `TextLayout` and use `index_for_position` for pointer hit-testing.
- The resulting visible UTF-8 byte position maps back through `DisplayMap` via the new `visible_byte_to_source` helper instead of assuming rendered text equals source Markdown.
- `VisualRun::Hidden` consumes no visible width; `VisualRun::Replacement` maps clicks to the nearest edge of the replaced source range. Tests cover text, hidden and replacement mapping.
- Left mouse down starts source selection; drag with the left button held extends the selection across visual blocks; mouse-up clears the drag anchor.
- Shift-click extends from the existing editor anchor.
- Selection remains expressed in source offsets, so clipboard operations copy source Markdown rather than reconstructing rendered text.

### 5. Clipboard operations and right-click context menu

- Existing platform key bindings for `Cmd/Ctrl+C`, `Cmd/Ctrl+X`, `Cmd/Ctrl+V`, `Cmd/Ctrl+A` now use explicit source-backed editor helpers.
- Copy reads the currently selected source range.
- Cut writes the same source range to the system clipboard, deletes it through the editor adapter, marks the document dirty and invalidates projection.
- Paste reads the GPUI platform clipboard and inserts through `EditorAdapter`, preserving selection-replacement behavior in the domain editor.
- Select All selects the complete source buffer.
- Added a right-click editor menu with `Cut`, `Copy`, `Paste`, `Select All`.
- Added a right-click tree menu with `New Note`, `New Folder`, `Rename`.
- Clicking outside or pressing Escape closes the custom context menu.

The context menu is intentionally still narrower than handbook §19.4; Move, Move to Trash and Reveal in Finder/Explorer/File Manager remain future work and are listed under limitations.

### 6. Rename state and entry points

- Existing Iteration 2 `RenameEdit` is now reachable from more than `F2`:
  - click the editor title;
  - Markdown file double-click in the tree;
  - tree context menu → Rename;
  - `F2` remains supported.
- Rename field in both tree and editor title paints a 1 px blinking caret instead of a glyph caret.
- Markdown/image rename still edits the stem while preserving the extension on disk; folders edit the full folder name.
- Existing validation and identity-preserving `full_reconcile_after_rename` path from Iteration 2 remain unchanged.
- The final double-click dispatch correction specifically prevents the generic tree click from resetting `rename_edit` immediately after the second click.
- Follow-up: `RenameEdit` now records the initiating surface. The edited value is still mirrored between tree and editor title, but only the initiating surface paints the caret. No rename-only border/background/padding is added, so entering rename no longer shifts the tree label.
- Follow-up: mouse-down outside the active rename field and navigation to another tree item/tab/editor/search commit the current rename; Enter commits; Escape cancels. Invalid names keep rename active and surface the existing validation notice.

### 7. Fenced code parsing and block geometry

- Fenced-code classification was tightened instead of patching only renderer symptoms:
  - opening and closing marker character must match (` or ~);
  - closing fence width must be at least the opening width;
  - closing fence tail must be whitespace only;
  - leading horizontal whitespace (spaces/tabs) is accepted before the fence marker to match the requested Obsidian behavior in indented/nested visual contexts;
  - a backtick opening fence with a backtick in its info string is rejected.
- Blank source lines inside a fence stay `CodeBlockPart::Body`; renderer checks the code branch before generic blank-line rendering, so a double newline no longer tears a blank row out of the code surface.
- Fenced code rows have larger horizontal and endpoint padding plus rounded top/bottom geometry.
- Existing reveal behavior is retained: when the block is in edit context the fences can appear while the body remains a code surface rather than becoming a normal paragraph.
- Regression tests cover blank body lines, matching/long-enough closing markers, indented space/tab fences and invalid backtick-info openers.

### 8. Code-copy feedback

- The existing `COPY` affordance still writes only the fenced body to the clipboard.
- Successful copy now uses the repository's existing transient notice mechanism and displays `Code copied` in the lower-right notice area for about 2.2 seconds.

### 9. Search return navigation

- Global search now has a dedicated back-arrow control (`search-back-to-tree`) in its header. It exits global search, clears a pending jump, restores workspace focus and returns the sidebar content to the file tree.

### 10. Fence language propagation and syntax highlighting

- `VisualBlock` now carries `code_language: Option<String>` propagated from the opening fence info string to the entire fenced block.
- The renderer normalizes common aliases and can show the recognized language next to `COPY`.
- Added lightweight syntax coloring for the following language families/aliases: Rust, JavaScript/JSX, TypeScript/TSX, Python, shell/Bash/Zsh, JSON, YAML, TOML, HTML/XML, CSS and Markdown.
- The implementation deliberately uses the already-pinned workspace `regex` crate. No new dependency version was introduced; only `regex.workspace = true` was added to `inkvault-app` and its existing lockfile package was wired into the app dependency list.
- This choice is intentionally narrow: the current repository includes the Markdown tree-sitter grammar but not Rust/JS/Python/etc. tree-sitter grammars. Adding a suite of new language grammar dependencies solely for this visual pass would violate the minimal-compatible-change rule.
- Syntax, semantic Markdown style and selection backgrounds are composed into sorted, non-overlapping GPUI highlight ranges. Selection background wins for selection; syntax color can still color the selected token.

This exceeds the handbook's raw-code MVP baseline only as a renderer decoration. It does not turn syntax highlighting into a new source-authority layer and does not replace the planned Markdown syntax architecture.

## Изменённые / новые файлы

| Путь | Что и зачем |
|---|---|
| `CHANGELOG.md` | Added Iteration 3 summary and the main behavioral/visual changes. |
| `Cargo.lock` | `inkvault-app` dependency stanza now includes the already-present `regex` package so `--locked` remains coherent. No dependency version was added. |
| `crates/app/Cargo.toml` | Enables existing workspace `regex` for lightweight fenced-code syntax coloring. |
| `crates/app/assets/icons/arrow-left.svg` | Embedded line icon for editor back navigation placeholder. |
| `crates/app/assets/icons/arrow-right.svg` | Embedded line icon for editor forward navigation placeholder. |
| `crates/app/assets/icons/book-open.svg` | Embedded line icon for reading-mode placeholder. |
| `crates/app/assets/icons/bookmark.svg` | Embedded line icon for bookmark controls. |
| `crates/app/assets/icons/chevron-down.svg` | Folder disclosure / chrome chevron. |
| `crates/app/assets/icons/chevron-right.svg` | Collapsed folder disclosure chevron. |
| `crates/app/assets/icons/collapse.svg` | Sidebar collapse-all placeholder icon. |
| `crates/app/assets/icons/edit.svg` | New note/edit icon. |
| `crates/app/assets/icons/folder-plus.svg` | New folder icon. |
| `crates/app/assets/icons/folder.svg` | Vault/folder icon used in chrome. |
| `crates/app/assets/icons/more.svg` | Editor more-actions icon. |
| `crates/app/assets/icons/panel-left.svg` | Sidebar/panel icon. |
| `crates/app/assets/icons/plus.svg` | New tab/note plus icon. |
| `crates/app/assets/icons/search.svg` | Activity-rail search icon. |
| `crates/app/assets/icons/sort.svg` | Sidebar sort placeholder icon. |
| `crates/app/assets/icons/x.svg` | Tab close icon. |
| `crates/app/src/assets.rs` | GPUI `AssetSource` backed by compile-time embedded SVG bytes. |
| `crates/app/src/main.rs` | Installs the asset source with `Application::with_assets`. |
| `crates/app/src/ui/icons.rs` | Central icon paths and sized/colorized SVG helper. |
| `crates/app/src/ui/mod.rs` | Registers new `icons` and `syntax` UI modules. |
| `crates/app/src/ui/shell.rs` | Code base color adjusted and syntax token colors centralized. |
| `crates/app/src/ui/syntax.rs` | Lightweight language normalization/token coloring with non-overlap tests. |
| `crates/app/src/ui/editor_block.rs` | Removes glyph caret mutation; adds caret byte, source selection projection, syntax/selection highlight composition and tests. |
| `crates/app/src/ui/window.rs` | SVG chrome, tab clipping/selection sync, tree click semantics, rename entry points, mouse hit-testing/drag selection, clipboard helpers, context menus, 1 px caret painting, code surface padding/rounding, language badge/copy notice; follow-up removes the dead helper, scopes rename caret to tree/header, commits on blur and adds search back-to-tree. |
| `crates/core/src/display_map/model.rs` | Adds fenced-code language metadata to `VisualBlock`. |
| `crates/core/src/display_map/builder.rs` | Tightens fence marker/close rules, accepts leading spaces/tabs for Obsidian-style indented fences, tracks language per code block and propagates it to visual blocks. |
| `crates/core/src/display_map/hit_test.rs` | Adds visible UTF-8 byte → source offset mapping and unit tests. |
| `crates/core/src/display_map/mod.rs` | Re-exports the hit-test mapping helper. |
| `crates/core/tests/display_map_golden.rs` | Adds blank-line/language, matching-close, indented-fence and invalid-opening-info regressions. |
| `scripts/source-audit.sh` | Extends source contracts for Iteration 3; current result is `PASS=105 FAIL=0`. |
| `docs/iteration_reports/inkvault-iteration-3-report.md` | This report bundled in the repository. |

## Важные архитектурные решения

1. **Caret is visual decoration, not text.** The source string and shaped `StyledText` no longer receive a synthetic caret character. GPUI layout provides the byte-position geometry; a separate 1 px quad paints the caret. This removes a class of layout corruption without changing editor-domain state.
2. **Pointer selection remains source-authoritative.** Mouse coordinates resolve through GPUI shaped layout, then `DisplayMap` converts visible bytes back to source offsets. Clipboard and mutation APIs continue to operate on source Markdown.
3. **Tree selected styling has one owner.** Active-tab synchronization updates `selected_node`; render does not combine two independently stale selection sources.
4. **Single/double-click is a single dispatch decision.** Markdown double-click rename is not layered on top of a second generic click callback. This fixes a concrete state-lifetime bug rather than adding a delay/timer workaround.
5. **SVG assets stay inside the app binary.** No runtime icon filesystem/network dependency was added. Asset loading uses GPUI's native `AssetSource` contract.
6. **Code-fence correctness belongs in DisplayMap classification.** Matching marker/width and requested permissive leading-indent rules are handled once in the projection layer; renderer consumes `CodeBlockPart` metadata. Blank lines are code body, not a separate visual-paragraph special case.
7. **Syntax highlighting is intentionally lightweight and non-authoritative.** Existing `regex` is used because the repository does not already carry language-specific tree-sitter grammars. Adding many parser dependencies for a cosmetic request was rejected. A proper extensible syntax subsystem would require a separate architectural decision later.
8. **No ADR added.** The iteration follows existing handbook boundaries and fixes behavior within them; no architecture constitution rule was intentionally changed. The known missing GPUI input/IME adapter remains a gap rather than being silently replaced by an OS-specific text subsystem.

For volatile GPUI surface APIs used here, the pinned GPUI 0.2.2 primary docs/source were rechecked for `AssetSource`, `Application::with_assets`, `TextLayout::{index_for_position,position_for_index}`, mouse-event fields/listeners and clipboard APIs.

## Checks

| Команда / проверка | Статус | Результат / причина |
|---|---|---|
| `bash -n scripts/source-audit.sh` | **passed** | Shell syntax valid. |
| `./scripts/source-audit.sh` | **passed** | `PASS=105 FAIL=0`. This is source-level consistency, not a Rust compiler substitute. |
| Parse workspace/app/core/search TOML and `Cargo.lock` with Python `tomllib` | **passed** | All selected TOML files parse. |
| Parse `packager.json` with Python JSON parser | **passed** | JSON parses. |
| Parse all `crates/app/assets/icons/*.svg` as XML | **passed** | 16 SVG assets parse as XML. |
| `cargo metadata --format-version 1 --locked` | **not-run** | `cargo` not installed in the execution sandbox. |
| `cargo fmt --all --check` / `just fmt-check` | **not-run** | `cargo`/`rustfmt`/`just` not installed. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` / `just clippy` | **not-run** | Rust toolchain not installed. |
| `cargo test --workspace --locked` / `just test` | **not-run** | Rust toolchain not installed. |
| `cargo deny check` / `just deny` | **not-run** | `cargo` and `cargo-deny` unavailable. |
| `cargo build -p inkvault-app --locked` | **not-run** | Rust toolchain unavailable. |
| `cargo run -p inkvault-app --locked --` / `just dev` | **not-run** | Rust toolchain and native GPUI runtime unavailable in this sandbox. |
| Native screenshot comparison against `current-obs-2-screen` | **not-run** | Referenced screenshot was not supplied/visible to this iteration. |

Tool availability check in the sandbox: `cargo`, `rustc`, `rustfmt`, `rustup`, `just` → **NOT FOUND**.

## Точные команды build / run / manual verify

From repository root on the user's macOS machine:

```bash
cargo metadata --format-version 1 --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
cargo build -p inkvault-app --locked
cargo run -p inkvault-app --locked --
```

Native project recipes are also available as:

```bash
just audit-source
just fmt-check
just clippy
just test
just deny
just dev
```

If the local shell has the user's `j` alias for `just`, the previously used smoke command remains:

```bash
j dev
```

### Manual verification order

1. Open several notes with long names; switch tabs repeatedly. Verify exactly one file-tree row is selected and labels are clipped/ellipsized rather than painting beyond tab bounds.
2. Compare rail/sidebar/top/editor icons to `docs/ui/ink-ref.png`: check optical centering, consistent line weight and hit-box alignment.
3. Click at the start/middle/end of Latin, Cyrillic and emoji-containing lines. Verify the caret is 1 px and follows the clicked glyph position instead of the middle/end of the line.
4. Drag-select within and across Markdown visual blocks. Verify selection tracks the pointer and `Cmd/Ctrl+C` copies source Markdown. Verify Cut, Paste and Select All.
5. Right-click selected editor text and exercise Cut/Copy/Paste/Select All. Right-click a tree item and exercise Rename/New Note/New Folder.
6. Enter rename from the editor title and from the tree. Confirm only the clicked surface has a caret, the mirrored name has no outline/caret, tree geometry does not shift, Enter or clicking elsewhere commits, and Escape cancels. Also verify `F2` and tree context-menu rename preserve `.md`.
7. Create a fenced code block containing blank lines, e.g. a Rust fence with two paragraphs. Verify all body rows keep one continuous code background and endpoint corners/padding are stable.
8. Verify a four-backtick opening fence is **not** closed by three backticks or by a tilde fence, but closes with four or more backticks. Verify fences preceded by several spaces or a tab are still classified as fenced code and use the matching closing marker.
9. Open global search and verify the back arrow returns the sidebar to the file tree without opening a result. Then use fences such as `rust`, `js`, `typescript`, `python`, `bash`, `json`, `yaml`, `toml`, `html`, `css` and verify recognized language badge/basic token coloring.
10. Press `COPY` on a code block. Verify clipboard contains body only and a transient `Code copied` notice appears in the lower-right corner.
11. Re-run existing search jump, autosave, conflict, create-note/folder, tab-close and external watcher flows to ensure the UI pass did not regress domain behavior.
12. Capture a new screenshot at the same scale as the supplied Obsidian reference and use it as the next iteration's factual visual baseline.

## Известные ограничения

- **No native compiler/runtime proof yet.** The source may still expose Rust type/lifetime/API errors that only `cargo` can reveal. The first next action on the user's machine should be the native check sequence above; any compiler output takes precedence over this source audit.
- **Handbook Stage 2 remains incomplete.** The editor still routes ordinary character input through workspace key handling instead of a full GPUI `EntityInputHandler`/`ElementInputHandler` bridge. Therefore marked text, Japanese/CJK IME composition, candidate geometry and the complete UTF-16 platform input contract are not claimed complete.
- Mouse selection/caret positioning now uses GPUI shaped `TextLayout`, but this is not a substitute for the missing IME adapter.
- The tree context menu currently implements the user-requested basic menu behavior, but handbook-required Move, Move to Trash and Reveal in system file manager actions are still absent.
- Syntax highlighting is deliberately shallow/per-line. It does not attempt complete language grammars, multiline lexical states, semantic tokens or parser-quality highlighting. This is a visual enhancement, not a compiler/editor syntax service.
- DisplayMap is still rebuilt at document scale and the live projection is not yet driven by an immutable current `MarkdownTree` snapshot as required by the later handbook foundation gates. Large-document performance/scroll-anchoring gates remain open.
- Rename of dirty/saving affected documents still follows the existing safety block rather than the full handbook flush-and-resume operation state machine.
- A fresh `current-obs-2-screen` was not available, so exact visual residuals after Iteration 2 could not be measured. The next native screenshot should be treated as the new baseline rather than assuming pixel parity from source constants alone.

## Что важно следующей итерации

1. Run `fmt → clippy → tests → deny → build → dev` on the pinned Rust 1.98/macOS environment and fix any compiler/runtime findings before adding more UI scope.
2. Supply/capture the actual post-Iteration-3 screenshot. Perform a narrow visual comparison against `ink-ref.png` for tab height/spacing, rail width, toolbar icon optical sizes, dividers, tree indentation, code padding and editor typography.
3. Implement the handbook Stage 2 GPUI `EntityInputHandler`/IME bridge with native testing; do not continue expanding ad-hoc key-char handling.
4. Move DisplayMap projection toward MarkdownTree/revision authority and visible/overscan work rather than whole-document reconstruction.
5. Complete file-tree context operations and durable rename/move/trash sequencing on the existing domain operation contracts.
6. If richer code syntax becomes product scope, decide it separately: add explicit language grammar strategy/dependency policy rather than growing regex rules indefinitely.
