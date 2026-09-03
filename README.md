# InkVault

InkVault is a native Rust/GPUI Markdown-vault editor aimed at low-latency work on large local note collections. A vault is still an ordinary folder of Markdown and images; `.inkvault/vault.json` is small non-authoritative identity metadata only. Search indexes and other derived caches stay outside the vault.

**Bootstrap status:** the last supplied Apple Silicon macOS run (`boot-fix3`) proves that the v1.2 tree compiled and launched. This v1.4 iteration fixes the reported runtime/UI defects on top of that evidence: create buttons use direct GPUI click handlers, creation follows the selected folder and reconciles immediately, the editor uses a variable-height GPUI `List` with soft wrapping and an 800 px readable column, redraw polling is conditional, and the macOS window uses GPUI's transparent titlebar with custom integrated chrome. The supplied reference palette/geometry is centralized in the UI tokens.

This still must not be called handbook-complete: v1.4 itself needs a fresh native `cargo`/`clippy`/test pass, Gate 1 IME/`EntityInputHandler` remains open, live projection is not yet driven by the `MarkdownTree` snapshot, whole-window durable quit is not complete, and real inline-image painting/rename-move-trash chrome remain product-shell work.

## Bootstrap vertical slice

- launcher when no valid last vault exists;
- Open Vault flow using the platform folder picker;
- Obsidian-like activity rail, Markdown/image tree, extensionless note labels and tabs;
- source editor with source-preserving Markdown styling/live-preview projection, soft wrapping and a fixed readable column;
- 500 ms autosave with expected-base fingerprint check and explicit conflict states;
- filesystem watcher/reconcile model;
- Nucleo filename Quick Open;
- SQLite FTS5 `unicode61` + BM25 background indexing and global search;
- session/settings persistence and diagnostics;
- macOS-first packaging with Windows/Linux compile targets.

## Start

```bash
just bootstrap
just dev /path/to/vault
```

Or run `just dev` and choose a folder. The first open creates `.inkvault/vault.json` inside the chosen vault. This directory is ignored by InkVault's note scanner and never contains the FTS database.

## Development

```bash
just fmt-check
just clippy
just test
just deny
just build-release
./scripts/source-audit.sh
```

`source-audit.sh` checks source/package hygiene only. It does not prove that Rust compiles or that the GUI/runtime gates pass.

See `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` for architecture and `docs/adr/0001-vault-metadata-folder.md` for the single product-driven deviation added during bootstrap.

## Safety model

InkVault never treats watcher events as truth. Before replacing a note, the save worker compares the current on-disk BLAKE3 fingerprint with the base fingerprint of the edit session. A mismatch becomes a visible conflict rather than a silent overwrite. Symlinked notes are not editable in this MVP.
