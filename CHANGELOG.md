# Changelog

## Bootstrap runtime/UI correction pass v1.4 — 2026-09-03

- Replaced focus-dependent mouse action dispatch for visible create controls with direct GPUI entity click listeners; New Note/New Folder now start the domain create flow from the clicked control itself.
- Creation now targets the selected folder (or selected note/active note parent), immediately reconciles the vault, selects the created item, expands its parent and opens a new note.
- Added a nested-folder creation regression fixture.
- Replaced the old full-document scroll div with GPUI `ListState`/`list`, preserving variable row heights and letting GPUI handle pixel scrolling; the 32 ms background poll only redraws when state actually changes.
- Added soft wrapping for normal Markdown and capped the readable text column at 800 px; fenced code remains non-wrapping.
- Added GPUI 0.2.2 transparent titlebar/traffic-light positioning and a custom draggable tab strip so macOS chrome is integrated instead of stacked under the native titlebar.
- Rebuilt the top tab strip, editor toolbar, activity rail, tree toolbar/footer and transient placeholder notices around the supplied `ink-ref.png` composition.
- Sampled the reference surfaces/accent colors directly (`#1c2127`, `#181c20`, `#282c34`, `#272b2f`, pink `#ff82b2`, blue `#2f80f2`) and centralized them in `ui/shell.rs`.
- Markdown note extensions are hidden in tree/tab chrome while `.md` remains unchanged on disk.
- Fixed the two local warnings shown by `boot-fix3`: `NoteLoadFailed.path` is now surfaced in the error text and the unused `VaultModel::path_item` helper is removed.
- Preserved the `boot-fix3` native run and before-screenshot as build/UI evidence.

## Bootstrap GPUI compile correction pass v1.2 — 2026-09-03

- Re-exported `create_note`, `create_folder`, file operations and `full_reconcile` from the public `core::vault` boundary used by the app.
- Replaced invalid `const gpui::rgba(...)` theme initialization with a local `const fn` that constructs `gpui::Rgba` directly.
- Corrected GPUI 0.2.2 return types for `.id(...)` interactive elements (`Stateful<Div>`), including tree/rail/action buttons.
- Made the Quick Open result container stateful before calling `overflow_y_scroll()`.
- Removed the unused `AppContext` import that failed the handbook `-D warnings` clippy gate.
- Bundled the second real macOS compiler log under `docs/build/evidence/boot-fix2-macos-2026-09-03.md`.
- Added `scripts/source-audit.sh` for non-compiler repository/source hygiene checks. It is intentionally not a substitute for `cargo check`, tests, clippy, or the handbook runtime gates.

## Bootstrap compiler correction pass — 2026-09-03

- Fixed public re-exports required by `document::file_io` and vault/link consumers.
- Aligned `EditorAdapter` cursor/selection calls with published `floem-editor-core 0.2.0`.
- Made worker channel payload types explicit where inference failed under Rust 1.98.0.
- Fixed `notify-debouncer-full 0.7.0` event-path borrowing and removed warning-only code that broke `-D warnings`.
- Added the handbook-required 2 s `PollWatcher` fallback when the native watcher cannot start; symlink following is disabled for both watcher paths.
- Added `Hash` to `Revision`, required by `DisplayMapKey`.
- Removed bootstrap-only `clippy::pedantic` enablement; handbook gate remains `cargo clippy ... -D warnings`.
- Added the real macOS compiler log under `docs/build/evidence/`.

## 0.1.0 — bootstrap MVP

- GPUI desktop shell with launcher and vault workspace.
- Local vault metadata in `.inkvault/vault.json` (non-authoritative; ADR-0001).
- Markdown/image tree, tabbed note editor, 500 ms autosave and disk-conflict guard.
- Markdown parser worker + source-preserving projection prototype; the live UI is not yet `MarkdownTree`-driven.
- Nucleo Quick Open and SQLite FTS5 background index/search architecture.
- Settings/session persistence, diagnostics, CI and macOS packaging/release recipes.
