# InkVault — Iteration 70 report

**Status:** SUCCESS. `cargo fmt --all --check` 0, `cargo clippy --workspace --all-targets --locked --
-D warnings` 0, `cargo test --workspace --locked` **652 passed / 0 failed**. The `window.rs` split
continues: plan phase 3 item 1, the **overlays** slice, left `mod.rs` and became `window/overlays.rs`.

**Task:** continue the `window.rs` split following `obs_windows_refactor-claude.md` as the primary plan
and `obs_windows_refactor.md` as supplementary — careful, scripted, with a compile check and a fix at
every micro-step. Rust must compile and the tests must pass throughout.

**Baseline:** `6a5bd18` (iteration 69, pushed). `crates/app/src/ui/window/mod.rs` = 26 599 lines;
`impl WorkspaceWindow` = 22 473 lines; 28 files; 1019 functions; 84 tests.

---

## 1. What was done

| # | Clause | State | Where |
| --- | --- | --- | --- |
| 1 | Take the next plan phase-3 slice in the plan's order | **done** | item 1, overlays (items 2, 3, 6 were iteration 69) |
| 2 | Move it with a script, compile-check and fix at every micro-step | **done** | `/tmp/iter70/move_overlays.py`; 7 micro-steps |
| 3 | Regenerate the map and record the metrics | **done** | `docs/working/inkvault-iteration-70-window-{mod-rs,module}-map.md` |
| 4 | All native gates green | **done** | §5 |

## 2. Files changed and added

| Path | Change |
| --- | --- |
| `crates/app/src/ui/window/mod.rs` | −1 351 lines (26 599 → 25 248). Gains `mod overlays;` + `use overlays::*;`. |
| `crates/app/src/ui/window/overlays.rs` | **new** — 1 370 lines. 13 top-level spans (11 names; `ControlTooltip` and `TtsRenderQueueTooltip` each bring their `impl Render`) and 14 methods of `impl WorkspaceWindow`. |
| `docs/working/inkvault-iteration-70-worklog.md` | **new** — the worklog. |
| `docs/working/inkvault-iteration-70-window-mod-rs-map.md` | **new** — generated snapshot of `mod.rs` (4 020 lines). |
| `docs/working/inkvault-iteration-70-window-module-map.md` | **new** — generated map of all 29 files (17 225 lines). |
| `docs/iteration_reports/inkvault-iteration-70-report.md` | **new** — this report. |

No ADR and no CHANGELOG entry, per the standing brief. No behaviour changed: this is relocation.
`scripts/source-audit.sh` is unchanged.

## 3. What the slice contains

- **Context menu** — `ContextMenuTarget`, `ContextMenuState`, `ContextMenuSpelling`,
  `CONTEXT_MENU_SPELLING_ROWS`, `CONTEXT_MENU_SPELLING_ROW_IDS`; methods `open_context_menu`,
  `open_tree_context_menu`, `request_context_menu_spelling`, `apply_context_menu_spelling`,
  `render_context_menu` — 671 lines and 35 branches, the largest single item moved in this refactor so
  far.
- **Tooltips** — `ControlTooltip` (+ `impl Render`), `FileTooltipPlacement`, `FileTooltipOverlay`,
  `FileTooltipPreview`, `TtsRenderQueueTooltip` (+ `impl Render`); methods `begin_file_tooltip`,
  `attach_file_tooltip_preview`, `end_file_tooltip`, `begin_search_result_tooltip`,
  `render_file_tooltip_overlay`.
- **Prompts** — `ExternalClosePrompt`; methods `cancel_external_close_prompt`,
  `discard_external_close_prompt`, `render_external_close_prompt`.
- **Notice** — `render_notice`.

**Left out on purpose.** The caret-anchored spell popup (`PendingSpellSuggestion`, `SpellSuggestionMenu`,
`render_spell_suggestion_menu`, `apply_spell_popup_result`, `active_caret_popup_anchor`) is the
*spellcheck* half of plan item 4, not the overlay half, and gets its own slice. `render_settings_overlay`
stays: it is the duplicated settings overlay of plan phase 1 item 1, a product decision, and it is why
`SettingsSection` and `FontSettingTarget` still live in `mod.rs`.

## 4. Result

| Metric | Iteration 69 end | Iteration 70 end |
| --- | --- | --- |
| `crates/app/src/ui/window/mod.rs` | 26 599 lines | **25 248 lines** (−1 351, **−5.1 %**) |
| `impl WorkspaceWindow` in `mod.rs` | 22 473 lines | **21 251 lines** (−1 222) |
| files in the module | 28 | 29 |
| functions in the module, total | 1019 | **1019** — unchanged |
| test functions | 84 | **84** |
| `cargo test --workspace --locked` | 652 / 0 | **652 / 0** |
| `pub(super)` methods in the new slice | — | 10 of 14 |

The 1019/1019 and 84/84 identities come from summing the regenerated map's per-file counts
(`fn` 242 + `method` 777 = 1019). Unchanged as well: `struct` 60, `enum` 17, `const` 135. The only
counts that rose are the ones a new module must raise: `mod` 27→28, `impl` 19→20 (the second
`impl WorkspaceWindow`), `use` 56→58, module attributes 98→103 (the 5-line module header).

Three iterations in, `mod.rs` has gone from 41 947 to 25 248 lines (−39.8 %) with the function count
untouched at 1019.

## 5. Checks

| Command | Result |
| --- | --- |
| `cargo build -p inkvault-app --locked` after each of the 7 micro-steps | **passed** after fixes |
| `cargo fmt --all` / `cargo fmt --all --check` | **passed** — `EXIT=0` / `EXIT=0` |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **passed** — `EXIT=0`, no lints |
| `cargo test --workspace --locked` | **passed** — **652 passed / 0 failed**, `EXIT=0` |
| `bash ./scripts/source-audit.sh` | **NOT PASSED** — `PASS=348 FAIL=515` of 863 guards, `TOTAL=208000ms` — byte-identical to iteration 69, as expected: the failing guards name the removed `crates/app/src/ui/window.rs` path and moving more code out cannot change that. Still needs a dedicated hand pass, not a script (§7). |
| `cargo deny` | **not run** — binary absent from this host. Not reported as passing. |
| `cargo check --target x86_64-pc-windows-msvc` | **not run** — target not installed; the Windows-only caption variant is parsed but not type-checked here. |
| launching the app | **not run** — `main.rs` has no headless mode. Manual steps below. |

**Errors during the iteration: three, all mine, all fixed.** All three are written up in the worklog
§3 and are the reusable part of this iteration:

1. **The last method's span swallows the impl's closing brace.** A method span runs to the next method
   or the next top-level item; for the *last* method that is `impl Drop for WorkspaceWindow`, so the
   span covered the `}` closing `impl WorkspaceWindow` — it was moved into the new file (doubling that
   file's own `}`) and deleted from `mod.rs` (leaving the impl unclosed). Iteration 69 never hit it
   because none of its slices held the impl's last method; this one holds `render_notice`. Fixed in
   the span, not the chunk: trim back over the trailing blank lines and the column-0 `}` before
   recording it.
2. **E0616 arrives before E0451.** A private field reached from the parent is E0616 when *read*
   (`prompt.waiting`) and E0451 when the struct is *constructed* (`ControlTooltip { text: … }`). rustc
   emits the E0616 wave first; the E0451 wave appears only after those are fixed. The field fix is
   therefore two builds, and grepping the log for "private" looks complete after the first wave while
   it is not. Fields widened: `ExternalClosePrompt::{relative_path, waiting}`,
   `ContextMenuState::spelling`, `ContextMenuSpelling::suggestions` (read by the sibling
   `editor_pointer.rs`), `ControlTooltip::text`, `TtsRenderQueueTooltip::lines`.
3. **`pub(super)` re-wraps long signatures.** Two signatures crossed 100 columns once `pub(super)` was
   inserted, so `cargo fmt --all --check` failed on the moved code alone; `cargo fmt --all` after the
   visibility pass fixes it.

**Pre-existing failures: none.** Baseline 652/0, final 652/0.

## 6. Commands to build, run and check by hand

```sh
export PATH=/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH

cargo build -p inkvault-app --locked
cargo test  --workspace --locked          # 652 / 0
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all --check

# regenerate the maps (also recorded inside each document)
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
  crates/app/src/ui/window/mod.rs -o docs/working/inkvault-iteration-70-window-mod-rs-map.md
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
  crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-70-window-module-map.md

just dev
```

Manual checks (no test reaches painting or the OS), focused on what moved:

1. `just dev`; open a workspace.
2. **Context menu** (`overlays.rs`): right-click in the editor (cut/copy/paste, and over a misspelled
   word the top corrections), right-click a tree row and the tab strip, right-click the sidebar sort
   control, and open the document menu — every target in `ContextMenuTarget`.
3. **Tooltips**: hover a sidebar file and a breadcrumb for the file tooltip and its excerpt; hover a
   search result; hover a TTS render-queue control.
4. **External-close prompt**: edit an external file while it changes on disk, then choose both
   "cancel" and "discard" in the prompt.
5. **Notice**: trigger a transient notice (a save, a git operation) and confirm it still draws.

## 7. Not done / limitations, and what matters next

1. **`scripts/source-audit.sh` is red** (`PASS=348 FAIL=515`, measured again this iteration and
   unchanged) and still needs a dedicated pass, not a script — the four verified blockers are in the
   iteration-69 report §5.
2. **`impl WorkspaceWindow` is still 21 251 of `mod.rs`'s 25 248 lines (84 %).** Next in the plan's
   order: find/spellcheck (item 4), search/spotlight (5), sidebar (7). `EditorSurface` and
   `editor_render.rs` last.
3. **`WorkspaceWindow` still has 187 fields** (plan phase 4, not started).
4. **The settings overlay is still duplicated** inside `WorkspaceWindow` alongside `settings.rs`
   (plan phase 1 item 1, a product decision).
5. **Constants are still in `mod.rs`** (plan phase 2 item 4, ~445 lines).
6. **Windows is unverified here** (target not installed).
7. No deliverable zip: the brief for these iterations says not to leave build artifacts in the
   repository.
