# InkVault — Iteration 5 report

**Date:** 2026-09-04  
**Project id:** `inkvault`  
**Baseline:** `inkvault-iteration-4-result.zip` (Iteration 4 current); the original `obs_v3.zip` is retained only as older provenance/reference and was not overlaid.  
**Architecture constitution:** `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`  
**Research reference:** `docs/architecture/inkvault-foundation-research-v2.md`  
**Visual references:** `docs/ui/iteration-5-vault-manager-reference.png`, `docs/ui/iteration-5-settings-reference.png`  
**Status: PARTIAL**

`PARTIAL` remains deliberate because the newest runtime correction cannot be recompiled inside this sandbox. The user's first native macOS Iteration 5 run exposed six GPUI 0.2.2 type errors plus one warning in `crates/app/src/ui/window.rs`; the first hotfix corrected those type-state mistakes. The user's next native run then compiled all three workspace crates, finished the dev build and launched `target/debug/inkvault`. That run exposed two follow-up facts: one redundant app-level `dead_code` warning for `DEFAULT_TREE_WIDTH`, and a resize-triggered GPUI 0.2.2 macOS text-system panic (`end byte index ... is not a char boundary`) when dynamic Cyrillic labels were being relaid out.

The refreshed Iteration 5 package removes the redundant UI constant and avoids GPUI 0.2.2's truncating text-overflow path (`text_ellipsis()` → `TextOverflow::Truncate` → `LineWrapper::truncate_line`) for dynamic workspace/launcher chrome. These labels now use one-line `overflow_hidden()` + `whitespace_nowrap()` clipping, so live sidebar width changes no longer request GPUI to rewrite text/run lengths. The global-search highlight helper was separately audited: regex match ranges are UTF-8 byte ranges, and a Cyrillic regression now asserts every highlight start/end is a valid char boundary.

After this second correction, the repository source audit is green (`PASS=179 FAIL=0`), Rust delimiter-level structural sanity passes, all workspace manifests parse as TOML, the settings SVG parses as XML, and `Cargo.toml` / `Cargo.lock` remain byte-identical to the Iteration 4 baseline. This sandbox still does not contain `cargo`, `rustc`, `rustfmt`, `rustup`, `just`, or `cargo-deny`; therefore the **latest** Rust type-check, formatter, clippy, tests, dependency audit, release build, native GPUI execution and screenshot comparison are **not-run locally** and are not represented as passed.

Iteration 5 takes the next coherent Stage 8 / product-shell batch from the handbook: vault management and same-window switching, persistent sidebar geometry/visibility, settings UI, and overlay hit-test correctness. It also addresses the concrete defects observed during the user's Iteration 4 native test.

## Что сделано

### 1. Исправлены контекстные меню и click-through

- Context-menu surfaces now have an explicit opaque background and GPUI hit-test occlusion, so clicks do not reach the tree/editor row behind the popup.
- Menu items now expose visible hover and pressed/active states.
- Quick Open, the vault switcher and settings surface use the same occlusion discipline where they overlap workspace controls.
- Outside-click dismissal remains supported without turning menu rows into transparent hit targets.

### 2. Иконки папки теперь управляют деревом файлов

- The folder button in the activity rail and the folder button in the top-left chrome now restore/show **file-tree mode**.
- They no longer invoke the vault picker.
- Hiding the file tree no longer hides every way to restore it: the activity rail remains rendered, and the top-left chrome keeps the file-tree / sidebar controls reachable.

### 3. Переключатель vault и окно управления хранилищами

- Clicking the active vault name in the footer opens a context-like vault switcher.
- The switcher lists every vault currently known by InkVault, newest first, marks the active vault, and does not silently discard older known vault entries.
- Added a dedicated **Управление хранилищем…** action.
- The vault manager follows the supplied reference structurally: known vaults on the left; InkVault identity/version plus Create/Open/Sync/language actions on the right.
- **Create** and **Open** use the native directory picker. For Create, the user can create/select a directory in the system picker and InkVault initializes its vault metadata only after a successful open.
- Sync and language remain deliberate product-shell mocks and explicitly surface that the backing service is not wired instead of pretending to work.
- With no `last_vault`, the same manager surface is the initial launcher.
- Opening a vault from the initial launcher replaces that launcher's root instead of leaving an orphan launcher window.

### 4. Безопасное переключение vault в текущем workspace

The handbook's “one writable vault per workspace/window” rule remains intact.

- A vault switch is rejected while another structural file operation/switch is already pending.
- Loaded notes in Conflict/Missing state block the switch.
- Every non-clean loaded note is flushed before the old workspace is replaced.
- If a save is already in flight, switching waits for that result rather than duplicating the write.
- Save queue failure/conflict/failure cancels the pending switch and reports the problem.
- Target vault preparation happens in the background.
- Immediately before replacing the root, the old workspace is rechecked for newly arrived dirty edits. If an edit landed while the target was opening, the prepared target is dropped and the durable-save gate is run again.
- Successful switching uses GPUI root replacement in the current workspace instead of creating a second simultaneously writable vault window.
- The auxiliary vault-manager window routes the selected target back through the live workspace switching protocol and then closes itself.
- A vault is remembered only after successful preparation/lock/model startup reaches `WorkspaceWindow` construction.

### 5. Изменяемая ширина sidebar и безопасное скрытие

- Sidebar default/min/max are centralized at handbook values: **280 / 180 / 480 px**.
- Added a 5 px drag handle on the tree divider.
- Pointer hover/drag uses the horizontal-resize cursor.
- Width is clamped while dragging and persisted at drag end, avoiding settings writes for every mouse-move event.
- Sidebar visibility is now persisted in app settings.
- The activity rail is always present even when the tree/search content is hidden, so the user cannot get stuck without a restore control.
- The top-left chrome keeps a fixed reachable control area when the sidebar is hidden.

### 6. Настройки по референсу Obsidian

- Added an embedded SVG settings gear beside the current vault footer.
- The gear opens a reference-shaped settings surface with a left navigation column and a large scrollable content panel.
- Sections are present for General, Appearance, Interface, Editor, Files & Links, Hotkeys, Core Plugins and Community Plugins.
- **Real controls in this iteration:**
  - Interface → show/hide sidebar;
  - Interface → reset sidebar width to 280 px;
  - Interface → show/hide status bar;
  - Editor → persisted font size with 12–24 px bounds and immediate rendered Markdown/code scaling;
  - Files & Links → real persisted file-tree sort mode.
- **Explicitly scaffold-only:** updater, account/sign-in, language switching, theme switching beyond current dark mode, hotkey editor and plugin subsystems. Their UI is not represented as functional.
- The settings surface occludes the workspace underneath, so its rows/buttons cannot click through.

The settings UI is intentionally a workspace-level modal surface rather than a second vault-owning workspace. This keeps real settings attached to the current `AppModel` and avoids introducing a new cross-window global mutable-state layer merely for this visual shell. It does not create or own a second vault.

### 7. Settings schema/backward compatibility

- `AppSettings` now uses serde defaults so an Iteration 4 `settings.json` loads safely with Iteration 5 fields absent.
- Added persistent `sidebar_visible`, `show_status_bar`, and the known-vault list.
- `normalize()` clamps sidebar/font values and deduplicates the known-vault list while preserving all known entries.
- The current `last_vault` is promoted to the front during normalization.
- Added regression tests for legacy settings, known-vault dedup/newest ordering, and settings bounds.

### 8. Следующая крупная пачка handbook / документация

- Advanced Stage 8 product shell rather than introducing new dependencies or rewriting the editor architecture.
- Updated README, changelog and verification docs to match Iteration 5 behavior.
- Bundled both supplied reference screenshots in `docs/ui/` so the next native visual pass can compare against the exact inputs.
- Rechecked the pinned GPUI 0.2.2 primary API documentation for popup occlusion, horizontal resize cursor, mouse move/up handling, root replacement, typed/any window handles and embedded image rendering. No dependency upgrade was needed.
- No new ADR was added: same-window vault switching follows the handbook, and the settings/modal choice does not change a durable/public architectural contract.

### 9. Follow-up compile correction inside Iteration 5

- Added stable IDs to the four new GPUI scroll surfaces before calling `overflow_y_scroll()`, matching the pinned GPUI 0.2.2 `StatefulInteractiveElement` contract.
- Changed `render_settings_overlay` to return `Stateful<Div>` consistently and made its closed-state sentinel stateful as well.
- Changed the context-menu item factory to accept the final item ID up front, so `.active(...)` is applied only after the row is stateful; this preserves the requested pressed-state styling without removing the interaction.
- Restored the missing Create/Open/Sign in text on the vault-manager action buttons by actually attaching `button_label` to the button element.
- Added source-audit regressions specifically for these GPUI type-state preconditions so the same class of source mistake is no longer invisible to the non-compiler audit.
- No dependency or architecture migration was required; the failure was local API misuse, not an upstream incompatibility.

### 10. Follow-up runtime correction: sidebar resize + UTF-8

- The second user-native Iteration 5 run is now meaningful evidence: the previous compile hotfix builds and reaches the running GPUI app.
- Removed `ui/sidebar.rs::DEFAULT_TREE_WIDTH`; it duplicated the persisted/core `SIDEBAR_DEFAULT_WIDTH` and was the sole app-level `dead_code` warning shown in that native run.
- Audited all width-sensitive dynamic labels in `window.rs` (launcher recent vaults, tree names, vault footer/switcher, global-search rows/query, tabs and editor title/breadcrumb). Every GPUI `text_ellipsis()` call was removed from these surfaces.
- Replaced truncating overflow with `overflow_hidden()` + `whitespace_nowrap()`. This deliberately trades the decorative ellipsis for a hard right-edge clip while the project remains pinned to GPUI 0.2.2; labels remain one line and the library's truncation/run-rewrite path is not invoked during live resize.
- Audited search-highlight indices independently of the GPUI workaround and added `cyrillic_highlights_are_utf8_byte_boundaries`, which proves the app-generated ranges slice valid UTF-8 boundaries for Cyrillic terms.
- Added source-audit contracts that fail if truncating `text_ellipsis()` is reintroduced into `window.rs`, if the redundant sidebar default returns, or if the Cyrillic boundary regression disappears.
- No dependency/lockfile upgrade was made. The future-incompatibility notice printed for transitive `block 0.1.6` / `proc-macro-error2 2.0.1` is distinct from the removed app `dead_code` warning and should be inspected through Cargo's future-incompatibility report on the target toolchain rather than hidden by an unrelated version bump in this hotfix.

## Изменённые / новые файлы

| Путь | Что и зачем |
|---|---|
| `CHANGELOG.md` | Added the Iteration 5 feature/fix summary, compile hotfix and UTF-8 resize runtime-hotfix notes; refreshed audit count. |
| `README.md` | Updated the current product slice plus the second native-run/runtime-hotfix status. |
| `crates/core/src/session.rs` | Added Iteration 5 app-setting fields/defaults, handbook sidebar bounds, known-vault persistence/deduplication and regression tests. |
| `crates/app/src/models/app_model.rs` | Initializes runtime sidebar visibility from persisted settings. |
| `crates/app/src/bootstrap.rs` | Adds reference-sized manager/launcher window behavior, reusable vault preparation and manager utility-window entry point. |
| `crates/app/src/ui/window.rs` | Implements the Iteration 5 UI batch and type-state hotfix; now also removes GPUI truncating text overflow from dynamic Unicode chrome to prevent the resize-time char-boundary panic. |
| `crates/app/src/ui/sidebar.rs` | Keeps rail/tree geometry tokens only; removes the redundant unused 280 px default because core session settings are authoritative. |
| `crates/app/src/ui/search_panel.rs` | Adds a Cyrillic UTF-8 highlight-boundary regression for the two-line search result path. |
| `crates/app/src/assets.rs` | Embeds the settings SVG and launcher logo used by the Iteration 5 surfaces. |
| `crates/app/src/ui/icons.rs` | Adds the settings icon token. |
| `crates/app/assets/icons/settings.svg` | New monochrome settings gear asset. |
| `docs/ui/iteration-5-vault-manager-reference.png` | Supplied vault-manager visual reference retained in the repo. |
| `docs/ui/iteration-5-settings-reference.png` | Supplied settings visual reference retained in the repo. |
| `scripts/source-audit.sh` | Adds Iteration 5 contracts plus regressions for GPUI stateful APIs, Unicode-safe resize clipping, redundant-width removal and Cyrillic highlight boundaries. |
| `docs/build/verification.md` | Records both user-native runs (compile failure, then successful launch/runtime panic), the latest correction, smoke plan and handbook gate snapshot. |
| `docs/iteration_reports/inkvault-iteration-5-report.md` | This iteration report, bundled inside the result archive. |

`Cargo.toml`, crate manifests and `Cargo.lock` were not changed.

## Важные архитектурные решения

1. **Iteration 4 result is the sole code baseline.** `obs_v3.zip` is older provenance/reference and was not mixed back into the current tree.
2. **Vault switching is same-workspace root replacement, not multi-vault concurrency.** Dirty-state gating and a late-edit recheck protect the old vault before replacement.
3. **The vault manager is an auxiliary chooser, not a second writable vault workspace.** Selection is routed through the existing workspace's durable switch protocol.
4. **Known vault history is app-level settings state.** The user explicitly requires all known previously opened vaults; therefore the list is deduplicated/newest-first but not arbitrarily truncated to a small recent-list cap.
5. **Sidebar bounds are centralized in core settings.** UI uses those constants and only persists the drag result at the end of the gesture.
6. **Settings are a workspace-level modal surface.** Real settings update the existing `AppModel` immediately; this avoids adding a new shared global state mechanism solely for a secondary native window.
7. **Hit-test correctness uses the native GPUI overlay primitive.** Popup surfaces use `occlude()` instead of local pointer-handler workarounds.
8. **No dependency/lockfile migration.** The requested scope is implementable on the pinned foundation.
9. **GPUI type-state is treated as an API contract, not a styling detail.** `overflow_y_scroll()` and `active()` remain on `StatefulInteractiveElement`; new scroll/pressed surfaces now become stateful via stable IDs before using those methods rather than weakening the UI behavior.
10. **Pinned-GPUI Unicode truncation uses a narrow compatibility workaround.** While GPUI remains pinned at 0.2.2, dynamic one-line chrome is clipped rather than routed through `TextOverflow::Truncate`; no dependency upgrade or custom fork is introduced for a crash that can be avoided at the UI boundary.

## Checks

| Команда / проверка | Статус | Результат / причина |
|---|---|---|
| `bash -n scripts/source-audit.sh` | **passed** | Audit script syntax valid. |
| `./scripts/source-audit.sh` | **passed** | `PASS=179 FAIL=0`. Includes regressions for the Iteration 5 GPUI stateful-element preconditions; still not a compiler. |
| Python delimiter sanity scan over `crates/**/*.rs` | **passed** | Balanced Rust delimiters after comments/strings are excluded; not type checking. |
| Python `tomllib` parse of root/app/core/search-index manifests | **passed** | All selected manifests parse. |
| XML parse of `crates/app/assets/icons/settings.svg` | **passed** | New SVG is well-formed XML. |
| `cmp Cargo.toml /mnt/data/baseline_iter4/Cargo.toml` | **passed** | Byte-identical. |
| `cmp Cargo.lock /mnt/data/baseline_iter4/Cargo.lock` | **passed** | Byte-identical. |
| User native `cargo run -p inkvault-app --locked --` against initial Iteration 5 | **failed at compile** | Six compiler errors + one warning; fixed by the first Iteration 5 hotfix. |
| User native `cargo run -p inkvault-app --locked --` against first hotfix | **compile/run reached; runtime failed** | All workspace crates compiled and the app launched. One unused app constant was reported, then live sidebar resize hit GPUI 0.2.2 macOS UTF-8 char-boundary panic. Both app-side causes addressed in this refreshed package. |
| Latest `cargo run -p inkvault-app --locked --` | **not-run locally** | The Unicode resize hotfix is packaged, but `cargo` is not installed in this sandbox; must be rerun on the target Mac. |
| `cargo metadata --format-version 1 --locked` | **not-run** | `cargo` is not installed in this sandbox. |
| `cargo tree -d --locked` | **not-run** | `cargo` is not installed in this sandbox. |
| `cargo fmt --all --check` | **not-run** | `cargo` / `rustfmt` are not installed. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **not-run** | Rust toolchain/clippy is not installed. |
| `cargo test --workspace --locked` | **not-run** | Rust toolchain is not installed. |
| `cargo deny check` | **not-run** | `cargo-deny` and `cargo` are not installed. |
| `cargo build -p inkvault-app --release --locked` | **not-run** | Rust toolchain is not installed. |
| Native GPUI/macOS smoke + screenshot comparison | **not-run** | This artifact sandbox cannot launch the target macOS GPUI application. |

The environment was also checked for `cargo`, `rustc`, `rustfmt`, `rustup`, `just` and `cargo-deny`; all were `NOT_FOUND`. A package-manager toolchain installation attempt could not reach the configured Debian mirrors, so no unavailable native gate is promoted to passed.

## Точные команды build / run / manual verify

Run from the unpacked refreshed repository root on the target machine with the pinned Rust 1.98.0 toolchain. First repeat the exact command that failed before this correction, then run the full gate:

```bash
cargo run -p inkvault-app --locked --
cargo metadata --format-version 1 --locked
cargo tree -d --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
cargo build -p inkvault-app --release --locked
cargo run -p inkvault-app --locked -- /absolute/path/to/disposable-vault
```

Manual verification, using two disposable vaults:

1. Right-click tree/editor targets; hover and press each item. Confirm the popup has visible hover/pressed surfaces and the underlying row/editor never receives the click.
2. Click both folder icons (activity rail and top-left chrome). Confirm both show file-tree mode and never open the vault picker.
3. Click the current vault name. Confirm every known vault is listed, active vault is marked, and **Управление хранилищем…** is present.
4. Switch vault with a dirty note. Confirm the old vault saves before replacement; conflicts/missing notes block switching.
5. While target-vault preparation is in flight, make another edit in the old vault. Confirm the switch re-enters the save gate rather than losing the late edit.
6. Open the vault manager and compare with `docs/ui/iteration-5-vault-manager-reference.png`: known vaults left, logo/version + Create/Open/Sync/language right. Confirm Sync/language clearly behave as mocks.
7. Start with no last vault. Confirm the manager is the first surface and opening a vault replaces that launcher rather than leaving it behind.
8. Put Cyrillic names in the vault/tree and rapidly resize the sidebar through and beyond 180/480 px. Confirm no text-system panic, one-line right-edge clipping, resize cursor, clamping, persistence after restart and always-available restore controls when hidden.
9. Open settings with the footer SVG gear and compare with `docs/ui/iteration-5-settings-reference.png`. Confirm navigation and buttons cannot click through to the workspace.
10. Verify real settings: sidebar visibility/width reset/status bar, editor font size, and tree sort. Restart and confirm app-level settings persist.
11. Re-run the Iteration 4 navigation-flow, search, tree-operation and per-file scroll/session smoke to detect regressions.
12. Capture native screenshots of context menu, hidden/resized sidebar, vault switcher, manager and settings; visual residuals should be fixed from those real screenshots rather than guessed from source constants.

## Известные ограничения

- **The first hotfix is native-proven to compile and launch, but the newest Unicode resize hotfix still needs a native rerun.** Source audit and delimiter parsing are not substitutes for type checking or runtime testing.
- **Long one-line chrome labels use hard clipping instead of a rendered ellipsis while pinned to GPUI 0.2.2.** This is intentional crash avoidance; reintroduce decorative ellipsis only after a safe upstream/foundation path is verified.
- **Visual fidelity is source/reference-driven, not pixel-validated.** A native macOS screenshot pass is still required against the two supplied Iteration 5 references.
- **Settings search is visual scaffolding.** Updater, account, language, system/light theme switching, hotkey editor and plugin management do not have backing subsystems yet and are explicitly presented as such.
- **Create/Open share the native directory picker.** “Create” relies on creating/selecting a directory in the OS picker, after which InkVault initializes metadata on successful open; there is no custom folder-name modal in this iteration.
- **Handbook Gate 1 remains open:** real GPUI `EntityInputHandler`/IME composition, marked text and candidate geometry are not complete.
- **Live Preview architecture/performance gates remain open:** the live projection is not yet fully `MarkdownTree`-authoritative and large-document/large-vault native latency evidence is still missing.
- **Full app quit/window-close durable orchestration remains broader than this iteration.** Vault switching and tab/file operations use durable gates, but the entire shutdown matrix still needs native completion/evidence.
- **Gate 6 remains partial:** local image behavior, rendered-link navigation and keyboard-complete tree navigation are still incomplete.
- Window geometry persistence and signed/notarized release evidence remain open handbook work.

## Что важно следующей итерации

1. **First rerun `cargo run -p inkvault-app --locked --` on this refreshed Iteration 5 package and stress sidebar resize with Cyrillic names.** Confirm the app-level unused warning is gone and the GPUI char-boundary panic no longer reproduces. If any diagnostic/crash remains, keep it inside Iteration 5 until compile/clippy/tests/runtime smoke are clean.
2. Take the next coherent Gate 6 interaction batch: rendered internal-link navigation/back-history integration, local image open/render behavior and keyboard-complete tree navigation.
3. Run a focused Gate 1 spike for GPUI input/IME (especially macOS/CJK composition) before expanding editor feature breadth; preserve primary-upstream evidence if GPUI behavior is version-sensitive.
4. Continue moving Live Preview toward immutable `MarkdownTree`/revision authority and visible/incremental projection rather than whole-document classification.
5. Finish whole-app quit/window-close durable-save orchestration and the remaining external filesystem mutation matrix.
6. Once a native performance environment is available, run long-note/20k-vault benchmark gates and treat measured regressions as architecture inputs rather than pre-optimizing blindly.
