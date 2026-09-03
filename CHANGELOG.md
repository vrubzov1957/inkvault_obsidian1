# Changelog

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
