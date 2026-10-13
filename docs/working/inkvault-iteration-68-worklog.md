# InkVault — iteration 68 worklog

**Theme:** start the `window.rs` refactor. Take the largest *cheap* chunk from
`obs_windows_refactor-claude.md` (its Phase 2, "переезд целых независимых блоков", plus the
`window.rs` → `window/mod.rs` prerequisite) and land it step by step, with the tree compiling and
the app working after **every** step.

Baseline commit: `3c23268`. Working tree at start: only the two untracked plan files
(`obs_windows_refactor.md`, `obs_windows_refactor-claude.md`) — no uncommitted source changes.

Explicit scope limits given with the task:
- no ADR, no CHANGELOG, no handbook edits this iteration — refactor first, docs after;
- `scripts/source-audit.sh` is **not** to be re-pinned wholesale. If its guards break on text that
  moved, that is accepted for now and recorded for a later pass (§7).

## 0. Baseline (measured before any edit)

| Metric | Value |
|---|---|
| `crates/app/src/ui/window.rs` lines | 41 947 |
| `impl WorkspaceWindow` | 27 978 lines, 669 methods |
| `WorkspaceWindow` fields | 187 |
| `impl SettingsWindow` | 2 227 lines (2855–5081) |
| `impl LandingWindow` + `Render` | 437 + 217 lines |
| in-file test modules | 3 (`tests`, `iteration33_table_layout_tests`, `iteration27_rename_tests`) |
| functions & methods / free functions | 1019 / 242 |
| `cargo test --workspace --locked` | **652 passed / 0 failed**, `EXIT=0` (`/tmp/iter68-baseline-test.log`) |
| toolchain | `/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin` (`rust-toolchain.toml` = 1.98.0) |

## 1. Task, split into numbered points, each with a checkable done-criterion

1. **`window.rs` → `window/mod.rs`** (the plan's prerequisite: "Сначала `window.rs` →
   `window/mod.rs`. Объявление `mod window;` при этом не меняется.").
   *Done when:* the file is at `crates/app/src/ui/window/mod.rs`, `ui/mod.rs` is untouched, and
   `cargo build -p inkvault-app` succeeds. — **done**
2. **`LandingWindow` (+ `VaultManagerMenuState`) → `window/landing.rs`.**
   *Done when:* `ui::window::LandingWindow` still resolves, so `bootstrap.rs` is untouched. — **done**
3. **`SettingsWindow` (+ `validate_tts_manifest_exports`) → `window/settings.rs`.**
   *Done when:* `ui::window::SettingsWindow` still resolves. — **done**
4. **The three `#[cfg(test)]` modules → their own files.**
   *Done when:* 652/0 and the module *paths* are unchanged. — **done**
5. **Pure-function groups → their own files** (plan Phase 2 item 3): `caption.rs`, `fmt.rs`,
   `editor_page_math.rs`, `table_layout.rs`, `find_helpers.rs`, `editor_render.rs`.
   *Done when:* each group's definitions live in its file and every call site is unchanged. — **done**
6. **Regenerate the item map and record the new metrics.** — **done**
   (`docs/working/inkvault-iteration-68-window-module-map.md`)

Not attempted, deliberately: `impl WorkspaceWindow` itself (plan Phase 3 — "основная работа,
4–6 недель"), the settings-overlay deletion (plan Phase 1 item 1 — the plan itself calls that a
*product* decision), and the 187-field grouping (Phase 4).

## 2. Code map — what moved, what must not

| Item | Destination | Note |
|---|---|---|
| `VaultManagerMenuState`, `LandingWindow`, `impl LandingWindow`, `impl Render for LandingWindow` | `window/landing.rs` | `VaultManagerMenuState` is referenced only inside this block |
| `SettingsWindow`, `validate_tts_manifest_exports`, `impl SettingsWindow`, `impl Render for SettingsWindow` | `window/settings.rs` | `validate_tts_manifest_exports` has a single call site, inside the `impl` |
| `mod tests`, `mod iteration33_table_layout_tests`, `mod iteration27_rename_tests` | one file each | one file per module keeps the module *path* identical |
| `windows_caption_cluster`, `caption_button`, `floating_windows_caption` ×2 (both `#[cfg]` variants) | `window/caption.rs` | both cfg variants moved verbatim |
| `breadcrumb_parts`, `middle_ellipsis`, `relative_modified_label`, `soft_wrap_filename`, `utc_timestamp_label`, `civil_from_days`, `git_auto_commit_interval_label` | `window/fmt.rs` | |
| `EditorPagePath` (struct + impl), `editor_scroll_eased`, `editor_scroll_tween_line`, `editor_page_target_y`, `editor_page_offset_for_y`, `editor_page_down_path`, `editor_page_up_path`, `editor_list_offsets_match` | `window/editor_page_math.rs` | |
| `measure_table_text`, `table_column_metrics_px`, `table_cell_box_widths` | `window/table_layout.rs` | |
| `find_regex_shaded_ranges`, `find_field_text_run`, `find_count_label`, `find_match_outline_overlay`, `clip_highlights` | `window/find_helpers.rs` | |
| `inline_title_styled_text`, `render_inline_title_block`, `render_editor_block`, `editor_shaped_number_canvas`, `editor_shaped_line_canvas`, `render_editor_surface_scrollbar` | `window/editor_render.rs` | `render_editor_block` is the 937-line / 86-branch monster; it moves **whole**, as the plan requires |

**Deliberately left in `mod.rs`:**

- `plugin_manifest_color` — used by the settings window **and** by the workspace activity rail.
- `SettingsSection` / `FontSettingTarget` (+ their impls) — the workspace's own inline settings
  overlay still uses both. Found the hard way: the first cut of step 3 moved them and the build
  failed with 46 `cannot find type` errors. They are shared, so the parent is their home.
- `enum NavigationDisposition` — a workspace type that merely sat next to the settings block.

**Reachability (the plan's principle 3):** a child module of `window` sees `window`'s private items,
so every moved file starts with one `use super::*;` and reaches the helpers it already used. No
struct field was made `pub`, no signature changed, `ui/mod.rs` and `bootstrap.rs` are untouched.

Two visibility mechanisms were needed, and only these:

```rust
// mod.rs — module stays private, the public path is unchanged
mod landing;   pub use landing::LandingWindow;
mod settings;  pub use settings::SettingsWindow;

// a moved definition the parent still calls gets pub(super); call sites do not move
mod caption;  use caption::*;   // glob, so an unused name is never an unused-import warning
```

## 3. Hypotheses, how each was checked, and the result

| # | Hypothesis | Check | Result |
|---|---|---|---|
| H1 | `LandingWindow`/`SettingsWindow` never call into `WorkspaceWindow` methods | grep for `SettingsWindow::` / `LandingWindow::` → no hits; only `bootstrap::open_settings_window` | confirmed |
| H2 | `VaultManagerMenuState` belongs to `LandingWindow` | grep → 3 hits, all inside the landing block | confirmed |
| H3 | `validate_tts_manifest_exports` belongs to `SettingsWindow` | definition + one call site inside the `impl` | confirmed |
| H4 | `plugin_manifest_color` is shared | hits in the settings renderer **and** the workspace rail | confirmed → stays |
| H5 | `use super::*;` in a child module reaches the parent's private items **and** its private `use` bindings | compile — moved files use gpui / `crate::` names they never import | **confirmed** |
| H6 | `SettingsSection`/`FontSettingTarget` are settings-only | first cut moved them; build failed with 46 errors | **refuted** → they stay in `mod.rs` |
| H7 | A `#[cfg]`-gated pair survives a move intact | `caption.rs` carries all three `#[cfg(target_os = …)]` attributes verbatim | confirmed |
| H8 | Moving code out of `window.rs` breaks the audit's path-pinned guards | ran the audit | confirmed, 508 `FAIL` lines (§7) |
| H9 | A one-line repoint of the guards' path fixes most of them | ran a repointed copy from `/tmp` | **refuted** — worse (§7) |

## 4. Plan of work, with progress

- [x] 0. Baseline captured (652/0).
- [x] 1. `window.rs` → `window/mod.rs`.
- [x] 2. `landing.rs`.
- [x] 3. `settings.rs` (second attempt, with the shared enums left behind).
- [x] 4. test files.
- [x] 5. `caption.rs`, `fmt.rs`, `editor_page_math.rs`, `table_layout.rs`, `find_helpers.rs`,
      `editor_render.rs`.
- [x] 6. module map regenerated; metrics recorded (§6).

## 5. Decisions, risks, what must not break

- **Three test files, not one.** `window/tests.rs` + `window/iteration33_table_layout_tests.rs` +
  `window/iteration27_rename_tests.rs` keeps each module's *path* byte-identical
  (`window::iteration27_rename_tests`), so nothing that names them has to change. Renaming them "by
  meaning" (plan Phase 1 item 5) is deliberately deferred.
- **Definitions move, call sites do not.** A moved free function gains `pub(super)` and `mod.rs`
  globs its module back in. This is what keeps the change reviewable as a move and keeps every
  existing call site — including `use super::*` in the test files — resolving unchanged.
- **`impl` blocks never get a visibility modifier** — only `fn`/`struct`/`enum`/`type`/`const`.
- **One inherent method had to be widened by hand:** `EditorPagePath::at` was private to `window`
  and became private to `editor_page_math`; it is now `pub(super)`. This is the only *hand* edit to
  a moved body in the whole iteration, and it is a visibility change, not a logic change.
- **Two source-pinning tests had to be re-pointed** (see §8). They read the module's own source with
  `include_str!`; when the code they pin moved, the path had to move with it.
- **Do not break:** `impl Render for SettingsWindow` calls `floating_windows_caption(window)`, which
  has two `#[cfg]` variants. Both moved verbatim into `caption.rs` and both are still compiled by
  the same `#[cfg]` predicates.
- **Risk accepted:** no Windows target is installed (`rustup target list --installed` →
  `aarch64-apple-darwin`, `wasm32-wasip2`), so the Windows-only caption variant is *parsed* but not
  type-checked here. `cargo check --target x86_64-pc-windows-msvc` is **not run** — see §6.

## 6. Verification log

| # | Command | Result |
|---|---|---|
| 0 | `cargo test --workspace --locked` (baseline) | passed — 652 passed / 0 failed, `EXIT=0` |
| 1 | `cargo build -p inkvault-app --locked` | passed, `EXIT=0` (1 m 41 s, cold) |
| 2 | `cargo build -p inkvault-app --locked` (landing) | passed, `EXIT=0` |
| 3a | `cargo build -p inkvault-app --locked` (settings, 1st cut) | **failed**, `EXIT=101` — 46 × `E0425/E0433 cannot find type SettingsSection / FontSettingTarget`. My error: the two enums are shared with the workspace's inline settings overlay. |
| 3b | `cargo build -p inkvault-app --locked` (settings, 2nd cut) | passed, `EXIT=0` |
| 4a | `cargo test --workspace --locked` (test split) | **failed** — `include_str!("window.rs")` no longer resolves |
| 4b | `cargo test --workspace --locked` | passed — 652 / 0, `EXIT=0` |
| 5 | `cargo build -p inkvault-app --locked` (caption) | **failed** once — `E0432 unresolved import caption` (the mover emitted `use caption::*;` without `mod caption;`); fixed, then passed |
| 6 | `cargo build -p inkvault-app --locked` (4 helper groups) | **failed** — 2 × `E0624 method 'at' is private`; fixed with `pub(super)`, then passed |
| 7 | `cargo build -p inkvault-app --locked` (editor_render) | passed, `EXIT=0` |
| 8 | `cargo fmt --all` then `cargo fmt --all --check` | both `EXIT=0` |
| 9 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | passed, `EXIT=0` |
| 10 | `cargo test --workspace --locked` (after the `include_str!` re-point) | passed — **652 passed / 0 failed**, `EXIT=0` |
| 11 | `bash ./scripts/source-audit.sh` | **not passing** — `PASS=351 FAIL=512` (508 `FAIL:` lines). Expected and accepted; analysis in §7 |
| 12 | `cargo deny` | **not run** — binary absent from the host (standing note; never report as passing) |
| 13 | `cargo check --target x86_64-pc-windows-msvc` | **not run** — target not installed; would need a Windows SDK for gpui's shader step |
| 14 | launching the app | **not run** — `main.rs` has no headless mode; every path opens a GPUI window. Manual steps in §8 |

Only errors 3a, 4a, 5 and 6 appeared, and all four were mine (this iteration's), all fixed. No
pre-existing failures: the baseline was 652/0 and the final state is 652/0.

## 7. The audit, measured

`scripts/source-audit.sh` was **left byte-identical** — per the task, guards are not to be
re-pinned wholesale this iteration.

- Before: `PASS=853 FAIL=0`. After: `PASS=351 FAIL=512` (863 guards, 508 `FAIL:` lines).
- **504 of the 508 failing guards fail for exactly one reason:** their body names
  `crates/app/src/ui/window.rs`, which no longer exists. The pinned *text* is still in the tree —
  it is just in `window/` now.
- 4 failures name no window path at all (`Iteration 54 the active find match…`, `Iteration 60 the
  minimap marker extent…`, `Iteration 60 read-only mode tints the top bar`, `Iteration 64 a tab
  carries a persisted colour label…`) — they search several paths and will need looking at
  individually.
- **The obvious one-line fix was tried and measured, and it does not work.** A scratch copy with
  `crates/app/src/ui/window.rs` → `crates/app/src/ui/window` (a directory, so `grep -R` finds the
  moved text) gives `PASS=421 FAIL=442` in **162 s** instead of 55 s. It fixes 399 guards and
  breaks others, because:
  1. the backend probe `git cat-file -e ":crates/app/src/ui/window"` fails for a tree, so
     `git_grep_ok=0` and every guard falls back to plain `grep`;
  2. the context helper `gq` passes flags such as `-A8` but never `-r`, so
     `grep -A8 … <directory>` dies with "Is a directory" — that is where the new failures and the
     3× runtime come from.
- **Recommended next-iteration fix** (not done here): teach `search_q` to add `-r` for a directory
  argument and make the backend probe accept a tree, then re-run and re-pin only the handful of
  guards that pin a *definition which left the module* (`LandingWindow`, `SettingsWindow`, the
  caption helpers, the moved pure functions) plus the 4 guards above.

## 8. Manual verification steps (no autotest can reach them)

The change is a move, so the risk is "the code moved and something no longer links or paints".
Type-checking and 652 tests cover the link; painting is manual:

1. `just dev` — the landing window appears, the vault manager menu opens and closes.
2. Open a workspace; confirm the top bar and tab bar draw, and the tab context menu opens.
3. macOS: confirm the traffic lights still sit in the reserved pad and the top bar is draggable
   (`caption.rs`).
4. Open Settings (its own window); switch every section; change a font; the editor updates.
5. Open Settings from an **external workspace** (the path that copies `sidebar_visible` in
   `open_settings`) and confirm nothing regressed.
6. Editor: open a note with a fenced code block and a Markdown table; confirm the table's alignment
   and wrapping and the code block's COPY control (the `render_editor_block` move).
7. Editor: page down/up and the animated scroll (the `editor_page_math` move), and the inline title
   block on a note with a heading.
8. Find in file: open the bar, check the counter text, and the regex shading.
9. Run the app twice and switch vaults, to exercise `mod.rs`'s unchanged lifecycle.
10. Windows (not available on this host): build and confirm the caption buttons are real
    `WindowControlArea`s — the `#[cfg(target_os = "windows")]` variants are parsed but not
    type-checked here.

## 9. Result

| Metric | Before | After |
|---|---|---|
| `crates/app/src/ui/window.rs` | 41 947 lines | — (removed) |
| `crates/app/src/ui/window/mod.rs` | — | **34 392 lines** (−7 555, −18.0 %) |
| files in the module | 1 | 12 |
| functions & methods in `mod.rs` | 1019 (whole file) | 832 |
| free functions in `mod.rs` | 242 (whole file) | 114 |
| **total functions in the module** | **1019** | **1019** (unchanged — nothing lost or duplicated) |
| **test functions** | **84** | **84** |
| `cargo test --workspace --locked` | 652 / 0 | **652 / 0** |

Per-file sizes: `settings.rs` 2 404 · `tests.rs` 1 738 · `editor_render.rs` 1 368 ·
`landing.rs` 678 · `iteration27_rename_tests.rs` 451 · `editor_page_math.rs` 220 ·
`find_helpers.rs` 198 · `iteration33_table_layout_tests.rs` 164 · `table_layout.rs` 142 ·
`fmt.rs` 127 · `caption.rs` 118.

Still untouched, and the next iteration's real work: `impl WorkspaceWindow` is 27 978 lines — 81 %
of what is left in `mod.rs` — and `WorkspaceWindow` still has 187 fields.

The generated map for the whole module is
`docs/working/inkvault-iteration-68-window-module-map.md` (9 956 lines); it is generated, so it goes
stale — the exact regeneration command is recorded inside it.
