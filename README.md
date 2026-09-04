# InkVault

InkVault is a native Rust/GPUI Markdown-vault editor aimed at low-latency work on large local note collections. A vault remains an ordinary folder of Markdown and images; `.inkvault/vault.json` is small non-authoritative identity metadata only. Search indexes and other derived caches stay outside the vault.

**Iteration 5 status:** this source iteration takes the next handbook Stage 8 settings/session/product-shell batch. The file-tree rail no longer opens a vault picker; the current vault footer now exposes a recent-vault switcher and a dedicated vault manager. Switching a vault stays in the current workspace, waits for dirty notes to reach durable storage, and rechecks the old workspace before replacement. The sidebar is resizable with the handbook 180–480 px bounds and persists its width/visibility. The SVG gear opens an Obsidian-shaped settings surface with real sidebar/status/font/tree-sort controls and clearly labelled scaffold-only account/update/plugin sections. Context menus now occlude underlying hitboxes so hover/press/click cannot fall through to the row/editor beneath them.

The repository is still **not handbook-complete**. Gate 1 still requires a real GPUI `EntityInputHandler`/IME bridge; the live `DisplayMap` is not yet driven by the immutable `MarkdownTree` snapshot; projection/large-vault performance gates and full release evidence remain open. The second native macOS Iteration 5 run reached the application successfully, then exposed a GPUI 0.2.2 UTF-8 text-truncation panic while live-resizing the sidebar. The refreshed Iteration 5 source removes that truncation path from dynamic chrome and removes the only app-level `dead_code` warning reported by that run. This artifact-building sandbox still has no Rust toolchain, so the latest runtime hotfix requires a target-Mac rerun before it can be called native-verified.

## Current vertical slice

- launcher and native Open Vault flow;
- Obsidian-like activity rail and collapsible/sortable Markdown/image tree with persistent 180–480 px resize;
- recent-vault switcher plus a reference-shaped vault manager; successful switching replaces the current workspace only after durable-save gating;
- reference-shaped settings overlay with real sidebar/status/font-size/tree-sort settings and explicit mock-only future integrations;
- navigation-flow tabs with per-flow Back/Forward stacks and explicit context-menu **Open in New Tab**;
- tree context operations for New Note/New Folder/Rename/Move/Move to Trash/Reveal;
- source-preserving Markdown Live Preview with semantic active-line styling, caret/selection and fenced-code treatment;
- 500 ms autosave with expected-base fingerprint checks, durable tab-close flush and explicit conflict states;
- identity-preserving app-known rename/move reconcile for files and folder descendants;
- per-file cursor/top-visible editor position in atomically replaced `session.json`, coalesced to one-second writes with a 200-entry LRU;
- conditional floating scroll-to-top control;
- filesystem watcher/reconcile model;
- Nucleo filename Quick Open;
- SQLite FTS5 `unicode61` + BM25 background indexing and two-line global-search results with current-source jump;
- versioned settings/session persistence including recent vaults, sidebar width/visibility and status-bar preference;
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

See `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` for architectural authority, `docs/architecture/inkvault-foundation-research-v2.md` for supporting research, and `docs/build/verification.md` for the current gate/check status.

## Safety model

InkVault never treats watcher events as truth. Before replacing a note, the save worker compares the current on-disk BLAKE3 fingerprint with the base fingerprint of the edit session. A mismatch becomes a visible conflict rather than a silent overwrite. Symlinked notes are not editable in this MVP.
