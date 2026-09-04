# Iteration 4 verification

Architecture authority: `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`.
Supporting research: `docs/architecture/inkvault-foundation-research-v2.md`.
Iteration baseline: user-supplied `obs_v3.zip`.
Visual inputs retained in-repo: `docs/ui/current-iteration-4-before.png` and `docs/ui/ink-ref.png`.

This artifact-building sandbox does **not** contain `cargo`, `rustc`, `rustfmt`, `rustup`, `just`, or `cargo-deny`. Therefore no Iteration 4 Rust compiler, test, clippy, formatter, dependency-audit, or GPUI runtime claim is made here. `Cargo.lock` is present and unchanged.

## Source-level checks run here

```bash
bash -n scripts/source-audit.sh
./scripts/source-audit.sh
```

Current results:

- `bash -n scripts/source-audit.sh` — **passed**;
- `./scripts/source-audit.sh` — **passed, PASS=139 FAIL=0**.

The audit checks repository/package contracts and the source-level presence of Iteration 4 behavior: navigation-flow tabs/history, explicit new-tab routing, session LRU/coalescing/final flush, newer-schema overwrite protection, exact list-position restore, floating scroll-to-top control, file-tree sorting/collapse/sidebar visibility, dirty-flush structural operations, identity-preserving move reconciliation, OS Trash, two-line global-search rendering, and ADR-0002. It is not a substitute for Rust compilation or GUI execution.

Additional non-Rust checks are recorded in `docs/iteration_reports/inkvault-iteration-4-report.md`.

## Required native compiler/test rerun

Run from repository root on a machine with the pinned Rust 1.98.0 toolchain available:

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

If native diagnostics expose an upstream GPUI/library incompatibility, preserve the log and follow the handbook upstream/ADR process rather than opportunistically upgrading foundation packages.

## Interactive Iteration 4 smoke

Use a disposable vault with nested folders, long file names, multiple notes, a long scrollable note, and searchable text.

1. Open note A, then B by ordinary tree clicks. Verify the same tab/flow changes title/content. Back returns to A; Forward returns to B.
2. Right-click note C and choose **Open in New Tab**. Verify a second flow is created and each flow keeps independent Back/Forward history.
3. Edit a note and close its flow. Verify close waits for durable save and does not discard edits.
4. Exercise tree sorting, Collapse All, and sidebar hide/show. Verify folders remain before files and the activity rail remains visible when the tree content is hidden.
5. Exercise New Note/New Folder/Rename/Move/Move to Trash/Reveal. For dirty affected notes, verify the filesystem operation waits for save. For move/rename, verify the open document stays the same logical document rather than reopening as a new buffer.
6. Scroll a note so the first editor item is no longer visible. Verify the floating up-arrow appears, returns to the top on click, and disappears at the top.
7. Scroll/caret to a nonzero position, wait over one second, close/reopen the app, and reopen the note. Verify cursor and top-visible item restore. Inspect session write cadence only if diagnostics are enabled; unchanged state should not churn writes.
8. In global search, verify each result is exactly two visual lines: file name and one-line snippet. Long text ellipsizes and every current query match in the visible snippet receives a background highlight.
9. Rename/move a folder that contains a note with stored view state, then restart. Verify persisted navigation paths, expansion paths, and per-file view state follow the move.
10. Capture a new native screenshot at approximately the supplied reference size for the next visual pass.

## Handbook gate snapshot after Iteration 4

- **Gate 0 — PARTIAL / native rerun required.** Workspace/toolchain policy and committed lockfile remain present; source audit is green, but native `fmt/clippy/test/build/deny` are not-run here.
- **Gate 1 — OPEN.** Real GPUI `EntityInputHandler`/IME composition and full platform text-input contract remain missing.
- **Gate 2 — OPEN/PARTIAL.** Live Preview behavior exists, but the live projection is still not driven by the immutable current `MarkdownTree` as architectural authority.
- **Gate 3 — PARTIAL.** GPUI `ListState` variable-height rendering plus durable top-visible restoration now exist; O(document) projection and large-document performance evidence remain open.
- **Gate 4 — PARTIAL.** Expected-base saves/conflicts, durable tab close, dirty-flush rename/move/trash, identity-preserving known moves, and OS Trash are implemented. Full quit/window-close durable orchestration and the complete external mutation matrix still need native evidence/work.
- **Gate 5 — PARTIAL.** Watcher/reconcile, Quick Open, FTS, generation suppression, incremental indexing and current-source search jump exist; large-vault/storm latency benchmarks remain unverified.
- **Gate 6 — PARTIAL.** File-tree operations, navigation flows, search result layout and scroll restoration are materially more complete. Settings UI, image opening behavior, rendered-link navigation, complete keyboard tree navigation and full IME/editor interaction remain open.
- **Gate 7 — OPEN.** Signed/notarized release artifacts and release evidence are not produced in this iteration.
