# Iteration 5 verification

Architecture authority: `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`.
Supporting research: `docs/architecture/inkvault-foundation-research-v2.md`.
Iteration baseline: `inkvault-iteration-4-result.zip`; the original `obs_v3.zip` remains provenance/reference only and was not overlaid onto the newer baseline.
Visual inputs retained in-repo: `docs/ui/iteration-5-vault-manager-reference.png` and `docs/ui/iteration-5-settings-reference.png`.

Iteration 5 takes the next coherent handbook Stage 8 settings/session/product-shell batch: recent-vault management, same-workspace switching, sidebar sizing/visibility, settings UI and context-menu hit-test correctness. GPUI 0.2.2 primary documentation was rechecked for `InteractiveElement::occlude`, `CursorStyle::ResizeLeftRight`, mouse move/up APIs, `Window::replace_root` and `AnyWindowHandle`/typed window-handle update behavior. No foundation dependency was upgraded.

The first native macOS Iteration 5 run supplied by the user failed during `inkvault-app` compilation. The diagnostics were specific to the pinned GPUI 0.2.2 type-state API: four plain `Div` values called stateful-only `overflow_y_scroll()`, the context-menu row builder called stateful-only `active()` before assigning an element ID, and `render_settings_overlay` declared `Div` while returning the `Stateful<Div>` produced by `.id(...)`. The same log also exposed an unused `button_label`, which revealed that the manager action buttons were not rendering their labels. Those issues were corrected in the first Iteration 5 hotfix.

The user's next native macOS run compiled `inkvault-core`, `inkvault-search-index` and `inkvault-app` successfully and launched `target/debug/inkvault`. It reported one app-level warning: the UI-local `DEFAULT_TREE_WIDTH` constant was unused because the persisted/core `SIDEBAR_DEFAULT_WIDTH` is the actual authority. On live sidebar resize the process then panicked in GPUI 0.2.2's macOS text system with an UTF-8 char-boundary slice failure. The crash coincides with width-dependent `text_ellipsis()`/`TextOverflow::Truncate` relayout of dynamic Cyrillic labels. GPUI's 0.2.2 text element routes truncating overflow through `LineWrapper::truncate_line`, which mutates text-run lengths before platform shaping; the refreshed source avoids that version-sensitive path for dynamic chrome and uses `overflow_hidden()` + `whitespace_nowrap()` one-line clipping instead. The redundant UI constant is removed, and a Cyrillic search-highlight regression asserts byte ranges remain UTF-8 char boundaries.

This artifact-building sandbox still does **not** contain `cargo`, `rustc`, `rustfmt`, `rustup`, `just`, or `cargo-deny`. Therefore this second runtime hotfix cannot be recompiled here and must be rerun on the target Mac. `Cargo.toml` and `Cargo.lock` remain byte-identical to the Iteration 4 baseline.

## Checks run in this sandbox

```bash
bash -n scripts/source-audit.sh
./scripts/source-audit.sh

# delimiter-only Rust structural sanity check used by the artifact builder
python3 <local delimiter-check script>

# parse all workspace Cargo manifests and the new SVG asset
python3 <local tomllib/xml parse script>

cmp Cargo.toml <iteration-4-baseline>/Cargo.toml
cmp Cargo.lock <iteration-4-baseline>/Cargo.lock
```

Current results:

- `bash -n scripts/source-audit.sh` — **passed**;
- `./scripts/source-audit.sh` — **passed, PASS=179 FAIL=0**;
- Rust delimiter structural sanity check over `crates/**/*.rs` — **passed**;
- TOML parse for root/app/core/search-index manifests — **passed**;
- XML parse for `crates/app/assets/icons/settings.svg` — **passed**;
- `Cargo.toml` comparison with Iteration 4 baseline — **passed, identical**;
- `Cargo.lock` comparison with Iteration 4 baseline — **passed, identical**.

The source audit now covers the Iteration 4 behavior plus Iteration 5 contracts, including GPUI 0.2.2 stateful-element preconditions for the newly added scroll/active surfaces, the Unicode live-resize workaround (no truncating text-overflow calls remain in workspace chrome), removal of the redundant sidebar default constant, and the Cyrillic byte-boundary regression. It also covers known-vault persistence, successful-open recording, reference-shaped vault manager, durable same-workspace switch gating and late-edit recheck, file-tree semantics for the folder buttons, persistent bounded sidebar resize/visibility, settings gear/overlay and real settings controls, conditional status bar/editor font integration, and explicit context-menu/Quick Open hitbox occlusion. It is not a substitute for Rust compilation or GUI execution.

## Required native compiler/test rerun

The exact command now has two pieces of native evidence: the first Iteration 5 build exposed type-state compile errors, while the next hotfix compiled and launched before hitting the resize-time UTF-8 panic. Re-run `cargo run -p inkvault-app --locked --` first against this newest package and aggressively drag the sidebar divider across Cyrillic file/vault names before running the full gate below.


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

If native diagnostics expose an upstream GPUI/library incompatibility, preserve the log and follow the handbook upstream/ADR process rather than opportunistically upgrading the pinned foundation.

## Interactive Iteration 5 smoke

Use two disposable vaults, each containing several Markdown files, and keep at least one long/dirty note in the first vault.

1. Right-click tree and editor targets. Move the pointer across every menu item and press/click it. Verify menu hover/pressed surfaces are opaque and the tree/editor target underneath never receives the click.
2. Click the folder icon in the activity rail and the folder icon in the top chrome. Verify both return to/show file-tree mode; neither opens a vault picker.
3. Click the current vault name in the tree footer. Verify a popup lists recent vaults with the active vault marked and includes **Управление хранилищем…**.
4. Select another recent vault while the active note has unsaved edits. Verify the UI saves first, blocks on conflict/missing state, and replaces the current workspace only after the old vault is durable. Verify a late edit made while target preparation is in flight causes a second save gate rather than being lost.
5. Open **Управление хранилищем…**. Compare against the supplied reference: recent vaults are on the left; Create/Open/Sync/language actions are on the right. Verify Sync/language visibly report that they are not wired rather than silently pretending to work.
6. Launch InkVault with no `last_vault`. Verify the same manager is the initial surface and opening a vault replaces that launcher window instead of leaving an orphan launcher behind.
7. Populate the tree/vault title with Cyrillic names, then drag the file-tree divider left/right rapidly and repeatedly across the full 180–480 px range. Verify there is no UTF-8/text-system panic, the cursor becomes horizontal-resize, width clamps at 180/480 px, and the chosen width survives restart. Long labels may be hard-clipped on the right in this pinned-GPUI compatibility path; they must stay single-line and must not crash. Hide the tree and verify rail/top controls remain available so the tree can always be restored.
8. Click the SVG gear beside the vault footer. Compare layout against the supplied settings reference. Verify General/Appearance/Interface/Editor/Files & Links/Hotkeys/plugin sections can be selected without click-through.
9. In Settings → Interface, toggle sidebar and status bar and reset sidebar width. Verify changes apply immediately and persist. In Editor, change font size and verify rendered body/code scale. In Files & Links, cycle file-tree sort and verify the tree changes/persists.
10. Restart the app and verify recent vault order, sidebar width/visibility, status-bar setting and font size survive. Confirm legacy Iteration 4 `settings.json` still loads with safe defaults for new fields.
11. Re-run the Iteration 4 navigation/search/session smoke to ensure tab-flow history, scroll restore and two-line search results did not regress.
12. Capture native macOS screenshots of the manager, vault switcher, resized/hidden sidebar, context menu and settings surface for the next visual pass.

## Handbook gate snapshot after Iteration 5

- **Gate 0 — PARTIAL / native rerun required.** Workspace/toolchain policy and lockfile are unchanged; source audit is green, but native `fmt/clippy/test/build/deny` remain not-run in this sandbox.
- **Gate 1 — OPEN.** Real GPUI `EntityInputHandler`/IME composition and complete platform text-input behavior remain missing.
- **Gate 2 — OPEN/PARTIAL.** Live Preview behavior exists, but the live projection is still not driven by the immutable current `MarkdownTree` as architectural authority.
- **Gate 3 — PARTIAL.** GPUI `ListState` rendering and durable top-visible restoration exist; large-document projection/performance evidence remains open.
- **Gate 4 — PARTIAL.** Expected-base saves/conflicts, durable tab close, dirty-flush structural operations and now durable vault-switch gating exist. Full quit/window-close durable orchestration and the complete external mutation matrix still require work/native evidence.
- **Gate 5 — PARTIAL.** Watcher/reconcile, Quick Open, FTS and current-source search jump exist; large-vault/storm latency benchmarks remain unverified.
- **Gate 6 — PARTIAL, materially advanced.** File tree/navigation/search/session plus vault manager, recent vaults, sidebar sizing/visibility and settings product shell are implemented. Image opening/rendering behavior, rendered-link navigation, complete keyboard tree navigation and full IME/editor interaction remain open.
- **Gate 7 — OPEN.** Signed/notarized release artifacts and release evidence are not produced in this iteration.
