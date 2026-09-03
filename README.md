# InkVault

InkVault is a native Rust/GPUI Markdown-vault editor aimed at low-latency work on large local note collections. A vault is still an ordinary folder of Markdown and images; `.inkvault/vault.json` is small non-authoritative identity metadata only. Search indexes and other derived caches stay outside the vault.

**Bootstrap status:** the repository contains the vertical product skeleton, but it is not yet "MVP complete" under the handbook gates. Two real Apple Silicon macOS compiler passes are preserved under `docs/build/evidence/`; source-level corrections for both `boot-fix` and `boot-fix2` are applied in this revision. A fresh macOS `just check`/`just build-release` is still required before Gate 0 can be marked green. Native GPUI IME input, `MarkdownTree`-driven projection, large-note `List` virtualization, and the remaining data-safety/product-shell gates are intentionally reported as open rather than silently treated as done.

## Bootstrap vertical slice

- launcher when no valid last vault exists;
- Open Vault flow using the platform folder picker;
- left Markdown/image tree and tabs;
- source editor with source-preserving Markdown styling/live-preview projection;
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
