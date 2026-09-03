# InkVault

InkVault is a native Rust/GPUI Markdown-vault editor aimed at low-latency work on large local note collections. A vault remains an ordinary folder of Markdown and images; `.inkvault/vault.json` is small non-authoritative identity metadata only. Search indexes and other derived caches stay outside the vault.

**Iteration 2 status:** this source iteration concentrates on the supplied Obsidian visual reference and the editor interaction defects reported against `archive_v1.zip`. It adds a visible blinking caret, preserves semantic heading/inline styling while source syntax is revealed, treats fenced code as a stable block with rounded corners/fence reveal/copy affordance, adds per-tab close controls, makes global-search activation jump to and select a current-source match, aligns sidebar/tab geometry and uses a single monospaced font family, and adds keyboard inline rename (`F2`) with stable file identity for app-initiated rename reconciliation.

The repository is still **not handbook-complete**. In particular, Gate 1 requires a real GPUI `EntityInputHandler`/IME bridge and shaped hit-testing; the live `DisplayMap` is not yet driven by the `MarkdownTree` syntax snapshot; projection rebuild cost is still O(document); move/trash and full durable quit flows remain incomplete; and scale/release gates require native evidence. This artifact-building sandbox has no Rust toolchain, so Iteration 2 has source-level audit evidence only, not a fresh compile/runtime proof.

## Current vertical slice

- launcher and native Open Vault flow;
- Obsidian-like activity rail, Markdown/image tree, extensionless note labels and tabs;
- explicit tab close controls using the durable close/save contract;
- source-preserving Markdown Live Preview with semantic active-line styling and visible caret/selection;
- fenced code block styling with rounded boundaries, raw code body, revealable fences and copy control;
- `F2` inline tree rename with stem-only note rename and known-operation FileId preservation;
- 500 ms autosave with expected-base fingerprint check and explicit conflict states;
- filesystem watcher/reconcile model;
- Nucleo filename Quick Open;
- SQLite FTS5 `unicode61` + BM25 background indexing and global search with current-source jump;
- session/settings persistence and diagnostics;
- macOS-first packaging with Windows/Linux compile targets.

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
