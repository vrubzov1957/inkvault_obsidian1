# InkVault — Iteration 68 report

**Status:** SUCCESS — with one project gate deliberately left red. Every clause of the brief is done
and the tree builds, lints and tests clean (652 / 0, unchanged from baseline). `scripts/source-audit.sh`
does **not** pass, and that is the brief's explicit trade: the guards were not to be re-pinned this
iteration. The measurement and the fix are in §4 and §7.

**Task:** start the `window.rs` refactor by taking the largest *cheap* chunk from
`obs_windows_refactor-claude.md` — its Phase 2 ("переезд целых независимых блоков") plus the
`window.rs` → `window/mod.rs` prerequisite — and land it in steps, so that after every step the
project is still a compiling, working application. No ADR, no CHANGELOG, no handbook edits this
iteration; refactor first, documents after.

**Baseline:** `3c23268`. Working tree clean apart from the two untracked plan files. Baseline
`cargo test --workspace --locked` = 652 passed / 0 failed.

---

## 1. What was done, by task clause

| # | Clause | State | Where |
| --- | --- | --- | --- |
| 1 | `window.rs` → `window/mod.rs` | **done** | `crates/app/src/ui/window/mod.rs`; `ui/mod.rs` untouched (`pub mod window;` resolves to either form) |
| 2 | Move `LandingWindow` out | **done** | `crates/app/src/ui/window/landing.rs` (678 lines) — `LandingWindow`, `VaultManagerMenuState`, `impl LandingWindow`, `impl Render for LandingWindow` |
| 3 | Move `SettingsWindow` out | **done** | `crates/app/src/ui/window/settings.rs` (2 404 lines) — `SettingsWindow`, `validate_tts_manifest_exports`, both impls |
| 4 | Move the three test modules out | **done** | `window/tests.rs`, `window/iteration33_table_layout_tests.rs`, `window/iteration27_rename_tests.rs` — one file per module, so the module *paths* are unchanged |
| 5 | Move the pure-function groups out (plan Phase 2 item 3) | **done** | `caption.rs`, `fmt.rs`, `editor_page_math.rs`, `table_layout.rs`, `find_helpers.rs`, `editor_render.rs` |
| 6 | Regenerate the item map, record the metrics | **done** | `docs/working/inkvault-iteration-68-window-module-map.md` (9 956 lines) + §6 below |

Not attempted, deliberately and with reasons: `impl WorkspaceWindow` itself (plan Phase 3 — "основная
работа, 4–6 недель"); the settings-overlay deletion (plan Phase 1 item 1, which the plan itself calls a
*product* decision, and which would have changed behaviour rather than moved code); the 187-field
grouping (Phase 4).

## 2. Files changed and added

| Path | Change |
| --- | --- |
| `crates/app/src/ui/window.rs` | **removed** — the file became a directory module. 41 947 lines. |
| `crates/app/src/ui/window/mod.rs` | **new** — the remainder: 34 392 lines, `impl WorkspaceWindow` (27 978), the `WorkspaceWindow` struct, the editor layout types and caches, `impl Render`/`Drop`, and the shared helpers. Gains `mod`/`pub use` declarations for `landing` and `settings`, and `mod`/`use …::*;` for the six pure-function modules. |
| `crates/app/src/ui/window/landing.rs` | **new** — the landing window and its vault-manager menu. |
| `crates/app/src/ui/window/settings.rs` | **new** — the standalone settings window: navigation, sections, plugin cards, font picker. |
| `crates/app/src/ui/window/caption.rs` | **new** — `windows_caption_cluster`, `caption_button`, `floating_windows_caption` **both `#[cfg]` variants**. |
| `crates/app/src/ui/window/fmt.rs` | **new** — `breadcrumb_parts`, `middle_ellipsis`, `relative_modified_label`, `soft_wrap_filename`, `utc_timestamp_label`, `civil_from_days`, `git_auto_commit_interval_label`. |
| `crates/app/src/ui/window/editor_page_math.rs` | **new** — `EditorPagePath` (struct + impl) and the page/tween arithmetic. |
| `crates/app/src/ui/window/table_layout.rs` | **new** — `measure_table_text`, `table_column_metrics_px`, `table_cell_box_widths`. |
| `crates/app/src/ui/window/find_helpers.rs` | **new** — the find shading, field run, count label, outline overlay and highlight clipping. |
| `crates/app/src/ui/window/editor_render.rs` | **new** — `inline_title_styled_text`, `render_inline_title_block`, `render_editor_block` (the 937-line / 86-branch block), the two shaped canvases and the editor scrollbar renderer. |
| `crates/app/src/ui/window/tests.rs`, `iteration27_rename_tests.rs`, `iteration33_table_layout_tests.rs` | **new** — the three test modules, one file each, bodies dedented only. `iteration33_table_layout_tests.rs` also had its `include_str!` re-pointed (§3). |
| `docs/working/inkvault-iteration-68-worklog.md` | **new** — the iteration worklog (task split, code map, hypotheses, verification log). |
| `docs/working/inkvault-iteration-68-window-module-map.md` | **new** — generated map of all twelve files of the module; supersedes the single-file iteration-67 map. |
| `docs/iteration_reports/inkvault-iteration-68-report.md` | **new** — this report. |
| `scripts/source-audit.sh` | **unchanged, on purpose** — see §4. |

No ADR and no CHANGELOG entry, per the brief. No behaviour changed: this is a relocation.

## 3. Important decisions

* **Definitions move; call sites do not.** Each moved free function gains `pub(super)` and `mod.rs`
  globs its module back in (`mod fmt; use fmt::*;`). Every existing call site — including the
  `use super::*;` at the top of the three test files — therefore keeps resolving untouched, and the
  change reads as a move rather than a rewrite. The module itself stays private; only
  `LandingWindow` and `SettingsWindow` are re-exported, so the public paths
  (`ui::window::LandingWindow`) are unchanged and `ui/mod.rs` and `bootstrap.rs` needed no edit.
* **`SettingsSection` and `FontSettingTarget` stay in `mod.rs`.** They look like settings types, but
  the workspace's *own* inline settings overlay (`settings_section` field, `settings_nav_item`,
  `settings_font_button`, `adjust_font_size`) uses both. The first cut moved them and the build
  failed with 46 errors. They are shared, so the parent is their home — this is the iteration's one
  real discovery.
* **`plugin_manifest_color` also stays** — used by the settings renderer *and* by the workspace
  activity rail.
* **Three test files, not one.** Keeping one file per test module preserves the module paths
  (`window::iteration27_rename_tests`) exactly, so nothing that names them has to change. Renaming
  them "by meaning" is plan Phase 1 item 5 and is deferred.
* **Two source-pinning tests had to be re-pointed.** `iteration33_table_layout_tests.rs` reads the
  module's own source with `include_str!` and asserts on the table renderer branch. It pointed at
  `window.rs`; when the renderer moved to `editor_render.rs`, the path had to move with it. This is a
  path update, not a weakening — the assertion is unchanged.
* **One inherent method widened by hand:** `EditorPagePath::at` was private to `window`, became
  private to `editor_page_math`, and is now `pub(super)`. It is the only hand edit to a moved body in
  the whole iteration, and it is a visibility change, not a logic change.
* **No new ADR.** The plan's own principle is "сначала механика, потом смысл", and this iteration is
  pure mechanics; the architectural decision (window becomes a directory module) belongs with the
  Phase 3 work, when `impl WorkspaceWindow` is actually sliced.

## 4. Checks

| Command | Result |
| --- | --- |
| `cargo test --workspace --locked` (baseline) | **passed** — 652 / 0, `EXIT=0` |
| `cargo build -p inkvault-app --locked` (after each of the 7 steps) | **passed** — `EXIT=0` each time; see the worklog for the four intermediate failures and their fixes |
| `cargo fmt --all` / `cargo fmt --all --check` | **passed** — `EXIT=0` / `EXIT=0` |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **passed** — `EXIT=0`, no new warnings |
| `cargo test --workspace --locked` (final) | **passed** — **652 passed / 0 failed**, `EXIT=0` |
| `bash ./scripts/source-audit.sh` | **NOT PASSED** — `PASS=351 FAIL=512` (508 `FAIL:` lines). 504 of them fail only because their body names `crates/app/src/ui/window.rs`, a path that no longer exists; the text they pin is still in the tree, in `window/`. The remaining 4 name no window path and need individual review. |
| `cargo deny` | **not run** — binary absent from this host. Not reported as passing. |
| `cargo check --target x86_64-pc-windows-msvc` | **not run** — target not installed (`rustup target list --installed` → `aarch64-apple-darwin`, `wasm32-wasip2`). The Windows-only caption variant is therefore *parsed* (rustc parses cfg'd items) but not type-checked here. |
| launching the app | **not run** — `main.rs` has no headless mode; every path opens a GPUI window, and opening one on the user's desktop is not a check this iteration should impose. Manual steps in §5. |

**Pre-existing failures: none.** The baseline was 652/0 and the final state is 652/0. All four build
failures that appeared during the iteration were mine, were diagnosed from the compiler, and are
recorded in the worklog (§6 there): the shared-enums cut, the `include_str!` path, a missing
`mod caption;`, and `EditorPagePath::at`'s privacy.

**The obvious guard fix was tried and measured — it does not work.** A scratch copy of the audit with
the path repointed to the directory gives `PASS=421 FAIL=442` in 162 s (against 55 s), i.e. it fixes
399 guards and breaks others: the backend probe `git cat-file -e ":…/window"` fails for a tree, so the
audit drops to plain `grep` everywhere, and the context helper `gq` passes `-A8` but never `-r`, so
`grep -A8 … <directory>` dies with "Is a directory". Recorded in §7.

## 5. Commands to build, run and check by hand

```sh
export PATH=/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH

cargo build -p inkvault-app --locked
cargo test  --workspace --locked          # 652 / 0
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all --check
bash ./scripts/source-audit.sh            # red this iteration, by agreement — see §4/§7

just dev                                  # or: cargo run -p inkvault-app --locked
```

Manual checks, because no test can reach painting or the OS:

1. `just dev` — the landing window appears; the vault manager menu opens and closes.
2. Open a workspace; top bar and tab bar draw; the tab context menu opens.
3. macOS: traffic lights still sit in the reserved pad and the top bar is draggable (`caption.rs`).
4. Open Settings (its own window); switch every section; change a font; the editor updates.
5. Open Settings from an **external workspace** — the path in `open_settings` that copies
   `sidebar_visible`.
6. Editor: a note with a Markdown table and a fenced code block — alignment, wrapping, COPY control
   (`render_editor_block`, `table_layout`).
7. Editor: page down/up and an animated scroll (`editor_page_math`); the inline title block.
8. Find in file: the counter text and the regex shading (`find_helpers`).
9. Run twice and switch vaults, to exercise the untouched lifecycle in `mod.rs`.
10. Windows (unavailable here): confirm the caption buttons are real `WindowControlArea`s.

## 6. Result

| Metric | Before | After |
| --- | --- | --- |
| `crates/app/src/ui/window.rs` | 41 947 lines | removed |
| `crates/app/src/ui/window/mod.rs` | — | **34 392 lines** (−7 555, **−18.0 %**) |
| files in the module | 1 | 12 |
| functions & methods in `mod.rs` | 1019 (whole file) | 832 |
| free functions in `mod.rs` | 242 (whole file) | 114 |
| **functions in the module, total** | **1019** | **1019** — nothing lost, nothing duplicated |
| **test functions** | **84** | **84** |
| `cargo test --workspace --locked` | 652 / 0 | **652 / 0** |

The 1019/1019 and 84/84 identities are the strongest evidence available that this was a move and not
a rewrite: they come from the generated map's per-file function counts, summed.

Per-file sizes: `mod.rs` 34 392 · `settings.rs` 2 404 · `tests.rs` 1 738 · `editor_render.rs` 1 368 ·
`landing.rs` 678 · `iteration27_rename_tests.rs` 451 · `editor_page_math.rs` 220 ·
`find_helpers.rs` 198 · `iteration33_table_layout_tests.rs` 164 · `table_layout.rs` 142 ·
`fmt.rs` 127 · `caption.rs` 118.

Against the plan's own progress markers: `mod.rs` is not yet under 2 000 lines, but every *other*
file is now under 2 500, and the plan's "ни один файл больше ~1500 строк" is met by everything except
`settings.rs`, `tests.rs` and `editor_render.rs` — all three are the deliberately-whole blocks the
plan says to keep.

## 7. Not done / limitations, and what matters next

1. **`scripts/source-audit.sh` is red** (`PASS=351 FAIL=512`). Accepted in the brief. The recommended
   fix, in order: (a) teach `search_q` to add `-r` when the path is a directory and make the backend
   probe accept a tree, so the guards can point at `crates/app/src/ui/window`; (b) re-pin the handful
   of guards that pin a *definition which left the module* (`LandingWindow`, `SettingsWindow`, the
   caption helpers, the moved pure functions); (c) review the 4 guards that name no window path at
   all. Do not re-pin all 508 by hand — 504 of them are the same mechanical path change.
2. **`impl WorkspaceWindow` is untouched and is now 81 % of `mod.rs`** (27 978 of 34 392 lines).
   Phase 3 is the real work and is not started. The next cheap slice inside it, per the plan, is
   `overlays/` or `git/` — and the first thing to do before either is to regenerate the map, since
   this iteration changed every line number in the module.
3. **The settings overlay is still duplicated.** `WorkspaceWindow` still carries
   `render_settings_content` / `render_settings_overlay` / `render_font_picker` / `settings_*` /
   `font_*` alongside the now-separate `SettingsWindow`, and it is why `SettingsSection` and
   `FontSettingTarget` had to stay in `mod.rs`. Deciding its fate is a product decision (plan Phase 1
   item 1) and would remove roughly 1 200 lines.
4. **The two source-pinning tests** (`include_str!`) are a maintenance trap: any future move of the
   code they pin breaks them silently-but-loudly. Worth converting to a path constant, or leaving a
   comment at the pin — the comment is there now.
5. **Windows is unverified here.** The `#[cfg(target_os = "windows")]` caption variant moved
   verbatim, but only a build on that target can confirm it.
6. **No deliverable zip was produced.** The brief for this iteration says not to leave build
   artifacts (`dist` among them) in the repository, so the standing `dist/…-result.zip` convention
   was not applied; the iteration's whole deliverable is the source tree plus
   `docs/working/inkvault-iteration-68-worklog.md` and this report.
