# InkVault

InkVault is a native Rust/GPUI Markdown-vault editor aimed at low-latency work on large local note collections. A vault remains an ordinary folder of Markdown and images; `.inkvault/vault.json` is small non-authoritative identity metadata only. Search indexes and other derived caches stay outside the vault.

**Iteration 8 status:** this source iteration keeps the pinned Rust/GPUI foundation and hardens the first vault-Git slice while adding two editor-facing modes. Git status/history/preview/restore/commit are now guarded by the active document, relative path and revision; file-only commits preserve unrelated staged work, restore closes history only after success and reports the restored commit date, and the Git controls use quieter outline styling beside Back/Forward. A persisted global reading mode is available from the book icon beside the editor title.

The Iteration 7 minimap research is now implemented as a deliberately low-priority source-derived overview. A coalescing background worker samples a bounded snapshot, refreshes on a relaxed two-second cadence and paints simple GPUI Canvas quads rather than shaping a second tiny editor. Off/Auto/Always plus minimap width are real persisted settings, and the editor reserves the strip only when the minimap is visible. Handbook §19.6 `Tab`/`Shift+Tab` indentation behavior is also implemented without normalizing existing tab bytes.

The repository is still **not handbook-complete**. Gate 1 still requires the real GPUI `EntityInputHandler`/IME bridge; the live `DisplayMap` is not yet driven by the immutable `MarkdownTree` snapshot; large-document/large-vault performance gates and full release evidence remain open. This artifact-building sandbox still has no Rust toolchain, so Iteration 8 native compile/clippy/tests/runtime remain explicitly not-run here and require a target-Mac rerun.

## Current vertical slice

- launcher and native Open Vault flow;
- Obsidian-like activity rail and collapsible/sortable Markdown/image tree with persistent 180–480 px resize;
- recent-vault switcher plus a reference-shaped vault manager; successful switching replaces the current workspace only after durable-save gating;
- reference-shaped settings overlay with real sidebar/status/tree-sort controls plus asynchronously discovered installed-font selectors and independent interface/tree/editor font sizes;
- navigation-flow tabs with per-flow Back/Forward stacks and explicit context-menu **Open in New Tab**;
- tree context operations for New Note/New Folder/Rename/Move/Move to Trash/Reveal;
- source-preserving Markdown Live Preview with semantic active-line styling, caret/selection, fenced-code treatment and inactive typographic unordered-list bullets;
- smart Markdown list Enter handling, Tab/Shift+Tab indentation, plus Cmd/Ctrl formatting actions for bold, italic, strikethrough, inline code and heading levels 1–3;
- 500 ms autosave with expected-base fingerprint checks, durable tab-close flush and explicit conflict states;
- identity-preserving app-known rename/move reconcile for files and folder descendants;
- per-file cursor/top-visible editor position in atomically replaced `session.json`, coalesced to one-second writes with a 200-entry LRU;
- conditional floating scroll-to-top control plus rounded draggable tree/editor scroll-position thumbs; the virtual editor uses stable logical progress and measured visible rows instead of a shifting partially-measured pixel maximum;
- filesystem watcher/reconcile model;
- Nucleo filename Quick Open;
- SQLite FTS5 `unicode61` + BM25 background indexing, two-line global-search results/current-source jump, and coalesced active-note yellow match highlighting;
- versioned settings/session persistence including recent vaults, sidebar width/visibility and status-bar preference;
- vault-root Git MVP with explicit initialization, async file/path/revision-scoped status, durable-save-gated file-only commit, bounded history popup, dated read-only preview and non-committing restore;
- persisted global reading mode plus an asynchronous bounded Canvas/quad minimap with Off/Auto/Always and width settings;
- diagnostics, CI and macOS packaging/release recipes.

## Start

```bash
cargo run -p inkvault-app --locked -- /absolute/path/to/vault
```

Or run the application without a vault path and choose a folder. The first open creates `.inkvault/vault.json` inside the chosen vault. This directory is ignored by InkVault's note scanner and never contains the FTS database.

## Development checks

```bash
cargo metadata --format-version 1 --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
cargo build -p inkvault-app --locked
./scripts/source-audit.sh
```

`source-audit.sh` is deliberately only a source/package consistency check. It does not prove that Rust compiles or that GUI/runtime gates pass.

See `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` for architectural authority, `docs/architecture/inkvault-foundation-research-v2.md` for supporting research, `docs/architecture/inkvault-git-integration-research-v1.md` for the Git integration design and safety contract, `docs/architecture/inkvault-minimap-research-v1.md` for the VS Code-like minimap research/implementation plan, and `docs/build/verification.md` for the current gate/check status.

## Safety model

InkVault never treats watcher events as truth. Before replacing a note, the save worker compares the current on-disk BLAKE3 fingerprint with the base fingerprint of the edit session. A mismatch becomes a visible conflict rather than a silent overwrite. Symlinked notes are not editable in this MVP.
