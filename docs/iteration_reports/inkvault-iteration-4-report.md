# InkVault — Iteration 4 report

**Date:** 2026-09-04
**Project id:** `inkvault`
**Baseline:** user-supplied `obs_v3.zip`
**Architecture constitution:** `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`
**Research reference:** `docs/architecture/inkvault-foundation-research-v2.md`
**Visual inputs:** supplied `obs-3-screen.png` and `ink-ref.png`, retained as `docs/ui/current-iteration-4-before.png` and `docs/ui/ink-ref.png`
**Status: PARTIAL**

`PARTIAL` is deliberate. The Iteration 4 source work is implemented, the source-level repository audit is green (`PASS=139 FAIL=0`), structured project files parse, and no dependency/lockfile change was introduced. However, this execution sandbox does not contain `cargo`, `rustc`, `rustfmt`, `rustup`, `just`, or `cargo-deny`. Rust type-checking, formatting, clippy, tests, build, native GPUI execution, and a post-change screenshot are therefore **not-run**, not reported as passed.

The work takes the next coherent handbook batch around §10.4 tree ordering, §13.5–13.7 structural file operations, §19.4 file-tree interaction, and §21 session persistence. The requested browser-like tab behavior intentionally differs from handbook §19.5 and is recorded in ADR-0002 rather than hidden as an implementation accident.

## Что сделано

### 1. Tabs are now independent navigation flows

- Added an app-local `TabId` and per-tab `current_file`, `back`, and `forward` state.
- Ordinary file activation from the tree, Quick Open, global search, and note creation replaces the current active flow instead of creating another tab.
- Back/Forward buttons in the editor toolbar navigate only the active flow.
- Opening a separate flow is explicit: Markdown tree context menu → **Open in New Tab**. The previous tab-strip plus/new-tab mock was removed.
- Each flow can visit the same note while sharing the same loaded `Document` object; `DocumentId` remains document identity and is not duplicated per tab.
- Back/Forward histories are bounded to 100 entries per direction.
- Slow asynchronous note loads attach to the document registry without stealing activation from a newer navigation target.
- Clean documents that fall out of all bounded flow histories are pruned from the in-memory document registry; dirty/saving/conflict documents are retained until safe.
- Dirty flow close keeps the existing durable-close contract, including waiting for in-flight saves and flushing edits made while a save is already running.

### 2. Flow/session persistence and per-file editor position

- `session.json` now carries durable flow current/back/forward paths and the active flow index, while legacy `open_tabs` / `active_tab` are still migrated/read for compatibility.
- Added `TreeSortMode` session persistence.
- Added per-file cursor + top-visible editor item state with a 200-entry LRU, change-only updates, and rename/move path rewriting.
- Session writes are coalesced for one second, performed on a background thread, skipped when the snapshot has not changed, and finalized on clean `WorkspaceWindow` drop.
- A newer unsupported session schema is loaded with defaults but marked persistence-blocked so the older binary does not overwrite the newer file.
- The user asked for the position to be saved “in DB”. The handbook §21 explicitly makes `session.json` the authority for `per_file_cursor_and_scroll_lru`, while SQLite is derived/cache state. The implementation follows that constitution instead of introducing user-session authority into the derived FTS database.

### 3. Scroll restore and floating “up” control

- GPUI `ListState::logical_scroll_top()` supplies the persisted top visible list item.
- Restore uses exact `ListOffset { item_ix, offset_in_item: 0 }`, with stale/out-of-range persisted values clamped to the current editor list.
- When the first editor item is no longer visible, a floating top-right SVG up-arrow appears.
- Clicking the control scrolls to the first item, updates session state, and hides the control.
- The persisted anchor is intentionally an editor-list item/top block, not an exact pixel offset; this is more stable across Live Preview reflow and matches the requested “top visible line/item” level of fidelity.

### 4. File-tree visibility, sorting, and real controls

- Sidebar hide/show now hides tree/search content while preserving the activity rail.
- File tree visibility remains derived from expanded relative paths; Collapse All clears the expanded set and persists it.
- Sorting is functional and persisted. The default ordering follows handbook §10.4: folders first, files second, Unicode-lowercase display name, original-name deterministic tie-breaker.
- Sort control cycles Name A–Z, Name Z–A, Modified newest, and Modified oldest while still keeping folders before files.
- Remaining non-functional workspace chrome buttons were removed rather than left as clickable mocks.
- The active rail now exposes only functional Search, New Note, and Open Vault actions; the tree toolbar exposes New Note, New Folder, Sort, and Collapse.

### 5. File-tree context operations completed for this handbook batch

- Tree context menu now includes New Note, New Folder, Rename, Move…, Move to Trash, and Reveal in File Manager; Markdown files additionally expose Open in New Tab.
- Move uses the native folder picker, requires a tracked destination inside the open vault, rejects non-folder destinations, and prevents moving a folder into itself or a descendant.
- Trash uses the existing `trash` crate domain operation: there is no permanent-delete fallback.
- Reveal uses GPUI’s platform `reveal_path` boundary.
- Rename/Move/Trash collect affected loaded documents and flush every non-clean affected note before the filesystem operation. Conflict/Missing state blocks the operation; save failure cancels it.
- Save-queue rejection no longer leaves structural operations or a close request waiting forever; the operation is cancelled and surfaced non-modally.
- App-known rename/move uses `full_reconcile_after_rename`, preserving `FileId` for the moved source and descendants. Loaded `DocumentId` mappings therefore survive the operation instead of being modeled as delete+create.
- Added integration regressions for note move identity/delta and folder descendant identity.

### 6. Global search result layout

- Every global-search hit is a fixed 54 px row containing exactly two 20 px visual text lines.
- First line is the file name only and ellipsizes on overflow.
- Second line is the normalized one-line snippet and ellipsizes on overflow.
- Current query terms are matched literally/case-insensitively and rendered with a background highlight.
- Overlapping/adjacent match ranges are merged before passing highlights to GPUI so styled ranges remain non-overlapping.
- Mouse and keyboard search activation navigate the current flow rather than implicitly creating a tab.

### 7. Documentation and source-level contracts

- Added ADR-0002 for the navigation-flow tab model and indexed it from `docs/adr/README.md`.
- Updated README, changelog, and build verification to describe Iteration 4 rather than claiming Move/Trash/session behavior is still absent.
- Bundled both supplied screenshots in `docs/ui/` for the next native visual comparison.
- Expanded `scripts/source-audit.sh` for the Iteration 4 contracts; final result is `PASS=139 FAIL=0`.
- Rechecked the pinned GPUI 0.2.2 primary docs/source for `ListState`/`ListOffset`, `Context::reveal_path`, `PathPromptOptions`, and `StyledText::with_highlights` / highlight background support. No GPUI or other dependency upgrade was required.

## Изменённые / новые файлы

| Путь | Что и зачем |
|---|---|
| `CHANGELOG.md` | Added Iteration 4 behavior and verification summary. |
| `README.md` | Updated current vertical slice/known foundation gaps to the actual Iteration 4 state. |
| `crates/app/assets/icons/arrow-up.svg` | New embedded scroll-to-top icon. |
| `crates/app/src/app_events.rs` | Added file-aware load failure and explicit app-initiated trash event payloads. |
| `crates/app/src/assets.rs` | Embeds the new up-arrow SVG in the GPUI asset source. |
| `crates/app/src/models/editor_view_state.rs` | Tracks pending/top scroll item and whether the editor is away from the top; removes obsolete close-state ownership. |
| `crates/app/src/models/mod.rs` | Exposes the new `TabId` app model type. |
| `crates/app/src/models/vault_model.rs` | Replaces document-keyed UI tabs with bounded navigation flows, restores/persists flows, lazy-load attachment, and clean-document pruning. |
| `crates/app/src/platform/paths.rs` | Adds native directory-only Move picker options. |
| `crates/app/src/ui/file_tree.rs` | Implements persisted sort modes with handbook default ordering and tests. |
| `crates/app/src/ui/icons.rs` | Adds up-arrow token and removes now-unused mock-control icon constants. |
| `crates/app/src/ui/search_panel.rs` | Adds fixed search-result geometry, filename/snippet helpers, literal highlight range merging, and tests. |
| `crates/app/src/ui/shell.rs` | Adds centralized global-search match background token. |
| `crates/app/src/ui/window.rs` | Wires navigation flows/history, durable session writer, scroll restore/up control, functional tree controls/context operations, dirty flush coordination, and two-line search rendering. |
| `crates/core/src/session.rs` | Extends v1 session with flows, tree sort, per-file cursor/scroll LRU, rename/move path rewrite, forward-schema overwrite protection, and regression tests. |
| `crates/core/tests/vault_integration.rs` | Adds app-known note/folder move identity regression coverage. |
| `docs/adr/0002-navigation-flow-tabs.md` | Accepted ADR documenting the intentional handbook §19.5 deviation. |
| `docs/adr/README.md` | Adds ADR-0002 to the architecture decision index. |
| `docs/build/verification.md` | Replaces stale Iteration 2 verification text with current Iteration 4 checks/gate snapshot/manual smoke. |
| `docs/ui/current-iteration-4-before.png` | Exact copy of the supplied current screenshot for factual before-state reference. |
| `docs/ui/ink-ref.png` | Exact copy of the supplied Obsidian reference screenshot. |
| `scripts/source-audit.sh` | Adds source-level checks for Iteration 4 contracts; 139/139 currently pass. |
| `docs/iteration_reports/inkvault-iteration-4-report.md` | This report, included in the repository as requested. |

No workspace dependency version or feature was changed. Root `Cargo.toml`, `crates/app/Cargo.toml`, and `Cargo.lock` are byte-for-byte unchanged from the supplied baseline.

## Важные архитектурные решения

1. **UI tab identity is now a navigation-flow identity, not `DocumentId`.** This is the only intentional deviation from handbook §19.5 and is recorded in ADR-0002. `DocumentId` remains the identity of one loaded editable document, so two flows visiting the same file do not fork buffers/save state.
2. **Paths are durable session identity; runtime IDs are not.** Flow history and per-file view state persist by `VaultRelativePath`, preserving the handbook §21 contract and allowing missing paths to be skipped on restore.
3. **Per-file editor position belongs in `session.json`, not SQLite.** The FTS SQLite database remains derived/disposable cache state. User session state is atomically persisted through the core session module.
4. **Known structural operations preserve logical file identity.** Rename and Move use the operation-authoritative reconcile path to preserve `FileId` through the moved subtree. The watcher remains an observer, not the authority for app-known mutation semantics.
5. **Dirty structural mutation is a save-first state machine.** Rename/Move/Trash are not allowed to race ahead of known dirty affected documents; they wait for durable save success and abort on conflict/error/queue failure.
6. **Scroll persistence stores a logical top item rather than pixels.** Exact pixel offsets are fragile under Live Preview reflow. GPUI’s logical list offset is the stable source available in the pinned API and is clamped on restore.
7. **No dependency expansion for sorting or search highlighting.** Unicode lowercase sorting uses the standard library as the handbook requests; search highlighting reuses the already-pinned `regex` dependency.

## Checks

| Команда / проверка | Статус | Причина / результат |
|---|---|---|
| `bash -n scripts/source-audit.sh` | **passed** | Shell syntax is valid. |
| `./scripts/source-audit.sh` | **passed** | `PASS=139 FAIL=0`; source/package consistency only, not compiler proof. |
| Parse every repository `*.toml` with Python `tomllib` | **passed** | All TOML files parsed. |
| Parse every repository `*.json` with Python JSON parser | **passed** | All JSON files parsed. |
| Parse all `crates/app/assets/icons/*.svg` as XML | **passed** | All embedded SVG assets parsed. |
| Changed-text trailing-whitespace / accidental chain-after-semicolon heuristic | **passed** | No findings in changed text files. |
| Compare `Cargo.toml` with baseline | **passed** | Byte-for-byte unchanged. |
| Compare `crates/app/Cargo.toml` with baseline | **passed** | Byte-for-byte unchanged; no dependency additions. |
| Compare `Cargo.lock` with baseline | **passed** | Byte-for-byte unchanged. |
| Compare bundled screenshots with supplied files | **passed** | Both are byte-for-byte copies. |
| Pinned GPUI 0.2.2 primary API documentation review | **passed** | Confirmed logical list offsets/scrolling, reveal-path, path prompt options, and styled-text highlights used by this iteration. |
| `cargo metadata --format-version 1 --locked` | **not-run** | `cargo` is not installed in this sandbox. |
| `cargo fmt --all --check` / `just fmt-check` | **not-run** | `cargo`, `rustfmt`, and `just` are not installed. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` / `just clippy` | **not-run** | Rust toolchain/`just` unavailable. |
| `cargo test --workspace --locked` / `just test` | **not-run** | Rust toolchain/`just` unavailable. |
| `cargo deny check` / `just deny` | **not-run** | `cargo` and `cargo-deny` unavailable. |
| `cargo build -p inkvault-app --release --locked` | **not-run** | Rust toolchain unavailable. |
| `cargo run -p inkvault-app --locked -- /absolute/path/to/vault` | **not-run** | Rust toolchain and native GPUI runtime unavailable. |
| Post-change native screenshot comparison | **not-run** | The source cannot be run in this sandbox; supplied before/reference screenshots are retained for the native pass. |

Tool availability checked directly: `cargo=MISSING`, `rustc=MISSING`, `rustfmt=MISSING`, `rustup=MISSING`, `just=MISSING`, `cargo-deny=MISSING`.

## Точные команды build / run / manual verify

Run from the repository root on the target macOS/native development machine:

```bash
cargo metadata --format-version 1 --locked
cargo tree -d --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
cargo build -p inkvault-app --release --locked
cargo run -p inkvault-app --locked -- /absolute/path/to/disposable-vault
```

Equivalent repository recipes where applicable:

```bash
just audit-source
just fmt-check
just clippy
just test
just deny
just dev /absolute/path/to/disposable-vault
```

### Manual verify order

1. Open note A, then B with ordinary tree clicks. Verify one flow/tab remains and its label/content changes. Back must return to A; Forward must return to B.
2. Right-click note C → **Open in New Tab**. Verify a second flow appears. Navigate each flow through different files and confirm Back/Forward histories are independent.
3. Edit a note and close its flow while autosave is pending/in-flight. Confirm close waits for durable save and does not discard the latest edit.
4. Toggle the sidebar. Confirm tree/search content disappears but the activity rail remains. Reopen it, expand nested folders, use Collapse All, and verify all descendants collapse.
5. Cycle Sort through all modes. In every mode folders must stay before files; default Name A–Z must match lowercase-name ordering with deterministic original-name tie-break.
6. Right-click note/folder and exercise New Note, New Folder, Rename, Move, Move to Trash, Reveal. For a dirty note or folder containing a dirty open note, verify the mutation waits for save and aborts on conflict/save failure.
7. Move a currently open note and a folder containing an open note. Verify the tab/flow/history remain attached to the same logical document and the new paths appear without duplicate buffers.
8. Scroll a long note until the first item is not visible. Verify the floating up-arrow appears; click it and verify the editor returns to top and the button disappears.
9. Put the cursor and scroll position away from the top, wait >1 second, quit cleanly, relaunch, and reopen the note. Verify cursor/top item restore. Repeat without changing state and verify there is no visible session-write churn/error.
10. Rename/move a note/folder after storing view state and flow history. Restart and verify current/back/forward paths, expanded folders, and per-file view state follow the renamed/moved path.
11. Open global search with a long file name and long matching line. Verify every result is exactly two visual lines: file name first, one-line snippet second; both ellipsize and the matching term has background highlighting. Activate by mouse and keyboard and confirm it navigates the current flow.
12. Run the existing autosave/conflict/watcher/Quick Open/create/rename regression smoke, then capture a post-Iteration-4 screenshot at roughly the supplied reference dimensions.

## Известные ограничения

- **No native compiler/runtime proof in this environment.** Source may still expose Rust type/lifetime/clippy/API issues that only the pinned native toolchain can reveal. The first action after unpacking should be the native check sequence above.
- **No post-change screenshot was generated.** Visual behavior was implemented against the supplied current/reference images, but pixel/runtime fidelity is not claimed until the app is run natively.
- **Persisted scroll anchor is a logical editor-list item with zero intra-item pixel offset.** It intentionally restores the top block/item, not the exact sub-line pixel offset inside a wrapped/reflowed block.
- **Handbook Gate 1 remains open:** there is still no full GPUI `EntityInputHandler`/IME composition bridge, marked-text handling, candidate geometry, or complete platform text-input contract.
- **Live projection is still not `MarkdownTree`-authoritative and remains O(document)** in important paths; large-document/20k-vault performance gates have not been run here.
- **Whole-application durable quit orchestration remains broader than this iteration.** Iteration 4 finalizes session state on workspace drop and preserves durable per-tab close semantics, but it does not claim the handbook’s complete quit/window-close dirty-document matrix.
- **Move is picker-based, not drag-and-drop**, intentionally matching handbook §13.6 MVP scope.
- Sidebar visibility itself remains runtime UI state; the constitution’s current session payload persists expanded paths/tree sort/navigation/view state, not a new visibility schema field.

## Что важно следующей итерации

1. **Run native verification first** (`fmt → clippy -D warnings → tests → deny → release build → dev`) and treat compiler/runtime output as higher priority than further feature scope.
2. Capture the real post-Iteration-4 screenshot and compare it against `docs/ui/ink-ref.png`; fix only concrete visual residuals rather than guessing from source constants.
3. Take the next foundation-sized architecture batch: implement the real GPUI input/IME bridge required by Gate 1, with macOS/CJK composition/manual evidence.
4. Move Live Preview toward immutable `MarkdownTree`/revision authority and incremental/visible projection work rather than full-document classification/rebuild.
5. Complete the remaining Gate 4/6 edge matrix: whole-app quit durability, external move/delete combinations, keyboard-complete tree navigation, image open-with-system behavior, and settings UI as prioritized by the handbook.
6. Run the long-note and large-vault performance/latency gates once the native toolchain/runtime environment is available; do not treat source audit as performance evidence.
