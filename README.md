# InkVault

InkVault is a native Rust/GPUI Markdown-vault editor aimed at low-latency work on large local note collections. A vault remains an ordinary folder of Markdown and images; `.inkvault/vault.json` is small non-authoritative identity metadata only. Search indexes and other derived caches stay outside the vault.

**Iteration 4 status:** this source iteration takes the next handbook file-tree/session batch. Tabs are now browser-like navigation flows with independent Back/Forward history; ordinary file activation replaces the active flow while **Open in New Tab** is explicit in the tree context menu. Tree sorting/collapse/sidebar visibility controls are functional, the context menu now implements Move, Move to Trash and Reveal, per-file cursor/top-visible position is persisted through the coalesced session writer, and global-search results use a strict two-line filename/snippet layout with match-background highlighting. ADR-0002 records the deliberate tab-identity deviation from handbook §19.5 while keeping `DocumentId` as loaded-document identity.

The repository is still **not handbook-complete**. Gate 1 still requires a real GPUI `EntityInputHandler`/IME bridge; the live `DisplayMap` is not yet driven by the immutable `MarkdownTree` snapshot; projection/large-vault performance gates and full release evidence remain open. This artifact-building sandbox has no Rust toolchain, so Iteration 4 has source-level audit evidence only, not a fresh compile/runtime proof.

## Current vertical slice

- launcher and native Open Vault flow;
- Obsidian-like activity rail and collapsible/sortable Markdown/image tree;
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
- settings/session persistence, diagnostics, CI and macOS packaging/release recipes.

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
