# Iteration 2 verification

Architecture authority: `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`.
Supporting research: `docs/architecture/inkvault-foundation-research-v2.md`.
Iteration baseline: the repository supplied as `archive_v1.zip`.
Visual inputs retained in-repo: `docs/ui/current-iteration-2-before.png` and `docs/ui/ink-ref.png`.

This sandbox does **not** contain `cargo`, `rustc`, `rustfmt`, `rustup`, or `just`. Therefore no Iteration 2 Rust compiler, test, clippy, or runtime claim is made here. `Cargo.lock` is present and was left intact.

## Source-level checks run here

```bash
bash -n scripts/source-audit.sh
./scripts/source-audit.sh
```

Current results:

- `bash -n scripts/source-audit.sh` — **passed**;
- `./scripts/source-audit.sh` — **passed, 62/62 checks**.

The audit covers package hygiene and the source-level presence of the iteration's contracts (semantic reveal styling, fenced-code behavior, visible caret decoration, tab close contract, search jump, rename identity handling, reference assets, layout/font tokens). It is not a substitute for Rust compilation or GUI execution.

## Required native compiler/test rerun

Run from repository root on a machine with the pinned Rust toolchain available:

```bash
cargo metadata --format-version 1 --locked
cargo tree -d --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
cargo build -p inkvault-app --locked
cargo run -p inkvault-app --locked -- /absolute/path/to/disposable-vault
```

If dependency/toolchain diagnostics report an upstream incompatibility, preserve the log and follow the handbook upstream/ADR process rather than upgrading foundation packages opportunistically.

## Interactive Iteration 2 smoke

Use a disposable vault containing headings, inline emphasis/links, multiple fenced code blocks, and repeated search terms.

1. Compare the window against `docs/ui/ink-ref.png`: activity rail/tree proportions, top-tab strip surface, control alignment, and monospaced font should be materially closer to the reference.
2. Open several notes. Each tab has a visible close `×`; closing a dirty tab must wait for the existing durable save outcome rather than discard edits.
3. Click/type in the editor. A blinking caret must be visible. Move into a heading or formatted inline text: Markdown source markers appear, but heading size/color and inline semantic styling remain intact.
4. Focus a fenced code block. Code-body text and block background remain stable; the opening/closing fences become visible for the active code block; rounded top/bottom edges remain continuous; the opening fence exposes a `COPY` control that copies only the code body.
5. Verify long normal and fenced-code lines soft-wrap, as required by handbook §19.6.
6. Press `Cmd/Ctrl+Shift+F`, search for a term that appears more than once, and activate a result by keyboard and mouse. The file should open, the first current-source occurrence should be selected/highlighted, and the editor should scroll it into view. If the indexed match disappeared on disk, the note should open at the start with a non-modal changed-match status.
7. Select a tree file/folder and press `F2`. The inline rename field shows a blinking caret; Markdown note rename edits the stem only. Confirm a successful app-initiated note/folder rename preserves the open tab/document identity and rewrites expanded-folder state.
8. Verify autosave/conflict behavior still works: edit, wait >500 ms, then make an external conflicting modification and confirm no silent overwrite occurs.
9. Exercise Quick Open, global search, New Note/New Folder, tab close, and rename after several watcher/index updates to catch stale-model issues.
10. Capture a new screenshot at roughly the supplied reference size for the next visual pass.

## Handbook gate audit after Iteration 2

- **Gate 0 — PARTIAL / native rerun required.** Workspace/toolchain policy and committed `Cargo.lock` are present, and the source audit passes, but no Rust toolchain is available in this sandbox for `fmt/clippy/test/build/deny`.
- **Gate 1 — OPEN.** A visible renderer caret now exists in editor/search/rename modes, but the editor still consumes `KeyDownEvent::key_char` directly. Real GPUI `EntityInputHandler`, marked-text/IME composition, candidate geometry, and shaped x/y hit-testing are still missing.
- **Gate 2 — OPEN.** Live Preview behavior is improved, including semantic active-line styling and multi-line fenced-code reveal, but `DisplayMap` is still rebuilt from source classification rather than consuming the current immutable `MarkdownTree` syntax snapshot as authority.
- **Gate 3 — PARTIAL.** GPUI `ListState`/`list` variable-height rendering is present and changed rows are invalidated. Projection remains O(document), scroll-anchor restoration is incomplete, and the 5 MiB/100k-line performance contract has not been run.
- **Gate 4 — PARTIAL.** Atomic expected-base saves, conflict states, close-tab flush, external delete handling, and app-known rename identity preservation exist. Whole-app durable quit, watcher/self-operation suppression for all file mutations, and the full external rename state matrix still need completion and native filesystem tests.
- **Gate 5 — PARTIAL.** Watcher/reconcile, polling fallback, Quick Open, background FTS, generation suppression, incremental reindex, and current-source search jump are wired. The 20k-vault/storm/latency benchmarks remain unverified.
- **Gate 6 — PARTIAL.** Visual shell, tab close, caret, semantic reveal, fenced-code treatment, search jump, and `F2` inline rename are improved. Move/Trash/context menus, full tree interaction semantics (single-vs-double click), real inline image painting, rendered-link navigation, settings, and complete IME/editor interactions remain incomplete.
- **Gate 7 — OPEN.** Signed/notarized package and release evidence are not produced in this iteration.

The source is ready for the next **native verification** pass, but it must not be called a handbook-complete MVP yet.
