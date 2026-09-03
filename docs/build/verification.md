# Local verification

The handbook authority is `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`.
The latest real Apple Silicon macOS compiler/runtime evidence supplied by the user is `docs/build/evidence/boot-fix3-macos-2026-09-03.md`: the v1.2 app compiled and launched, with two local warnings plus two upstream future-incompatibility notices. v1.4 fixes those local warnings and the reported runtime/UI issues, but v1.4 itself has not been compiled in this artifact-building sandbox because no Rust toolchain is installed here.

## Required v1.4 compiler rerun

Run from repository root on the same Apple Silicon macOS environment:

```bash
# If you already have the resolver-generated Cargo.lock from the working checkout, keep it.
# Otherwise generate once, inspect, and commit it.
test -f Cargo.lock || cargo generate-lockfile
cargo metadata --format-version 1 --locked
cargo tree -d --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
cargo build -p inkvault-app --locked
cargo run -p inkvault-app --locked -- /absolute/path/to/disposable-vault
```

Do not hand-edit or fabricate `Cargo.lock`.

The compiler log also reports future incompatibilities in transitive `block 0.1.6` and `proc-macro-error2 2.0.1`. Run `cargo report future-incompatibilities --id 1` in the native checkout and retain the output. Do **not** opportunistically upgrade foundation packages in the same bug-fix pass; dependency changes follow the handbook upstream/ADR process.

## Interactive v1.4 smoke

Use a disposable vault and check these in order:

1. The window has one integrated dark 48 px title/tab strip with native traffic lights over it; no second standard titlebar is visible.
2. New Note and New Folder buttons react immediately with a short notice, create real filesystem entries, refresh the tree, select the new item, and create inside the selected folder when a folder is selected.
3. Markdown note labels in tree/tabs hide `.md`; disk filenames retain `.md`.
4. Normal paragraphs soft-wrap inside the centered 800 px readable column. Resize the window narrower/wider and confirm the column remains bounded.
5. Scroll a long wrapped note continuously. The viewport should move at pixel granularity without the old periodic 32 ms repaint jerk.
6. Inactive Markdown hides syntax markers; headings/emphasis/link/code colors follow the supplied reference. Move the caret to a line and confirm its raw source appears.
7. Wait >500 ms after editing and verify exact on-disk bytes. Dirty external modification must produce a conflict rather than overwrite.
8. Cmd+P Quick Open and Cmd+Shift+F full-text search work while indexing is active. Verify the status eventually reports the actual note count instead of `Indexed 0 notes` for a nonempty vault.
9. Placeholder chrome controls show a transient `not implemented` notice instead of silently doing nothing.

Capture a new screenshot at the same approximate window size as `docs/ui/ink-ref.png` and compare against `docs/ui/reference-v1.4.md`.

## Handbook gate status after v1.4 source work

- **Gate 0 — PARTIAL / native rerun required.** A prior native `cargo run` passes; delivered artifact still cannot contain the user's resolver-generated `Cargo.lock`, and v1.4 `fmt/clippy/test/deny/release-build` are not run here.
- **Gate 1 — OPEN.** Real GPUI `EntityInputHandler`, marked-text/IME composition, candidate bounds and shaped x/y hit-testing are still missing.
- **Gate 2 — OPEN.** `MarkdownParser`/`MarkdownTree` worker exists, but the live `DisplayMap` cache is still rebuilt from source/classification rather than consuming the current `SyntaxSnapshot` as authority.
- **Gate 3 — PARTIAL.** The editor now uses GPUI `ListState`/`list`, variable-height wrapped rows and conditional repainting, which removes the known scroll architecture defect. The projection itself is still rebuilt O(document) after an edit, so the 5 MiB/100k-line performance gate is not yet passed.
- **Gate 4 — PARTIAL.** Atomic expected-base save/conflict machinery and close-tab flush exist; whole-window/whole-app durable quit interception and complete external rename/delete state transitions still need completion and native real-filesystem tests.
- **Gate 5 — PARTIAL.** Watcher + 2 s polling fallback, Nucleo Quick Open, SQLite writer/search worker, interrupt/generation suppression and incremental reindex wiring exist. The handbook 20k-vault/storm/latency run remains unverified.
- **Gate 6 — PARTIAL.** The product shell is now materially closer to the supplied reference and create controls are wired. Rename/move/trash UI, real inline image paint, full rendered-link navigation, settings, and final IME/editor interactions remain incomplete.
- **Gate 7 — OPEN.** Signed/notarized package and release evidence are not produced in this iteration.

The repository is therefore suitable for the **next native bootstrap iteration**, but must not yet be called handbook-complete MVP.
