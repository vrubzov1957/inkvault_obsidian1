# InkVault — Iteration 69 report

**Status:** SUCCESS. Every clause of the brief is done and every gate that can run is green:
`cargo fmt --all --check` 0, `cargo clippy --workspace --all-targets --locked -- -D warnings` 0,
`cargo test --workspace --locked` **652 passed / 0 failed**. `scripts/source-audit.sh` remains red, as
agreed, and this iteration established with hard evidence that it cannot be fixed by a script alone
(§5).

**Task:** continue the `window.rs` split, following `obs_windows_refactor-claude.md` as the primary
plan and `obs_windows_refactor.md` as supplementary — careful, scripted, with a compile check and a
fix at every micro-step. Rust must compile and the tests must pass throughout; the audit is not a gate
while it needs hand rewriting.

**Baseline:** `a36b80c` (iteration 68, pushed). `crates/app/src/ui/window/mod.rs` = 34 392 lines,
114 free functions, `impl WorkspaceWindow` = 27 978 lines.

---

## 1. What was done, by task clause

| # | Clause | State | Where |
| --- | --- | --- | --- |
| 1 | Fresh single-file snapshot of the current `window.rs`, made with `tools/rust-file-map` | **done** | `docs/working/inkvault-iteration-69-window-mod-rs-map.md` (4 553 lines; 34 392 lines, 832 fns, 114 free fns, largest item `impl WorkspaceWindow` 27 978) |
| 2 | Finish plan Phase 2 item 3 — move the remaining free functions out | **done** | 113 functions → 13 modules, in four compile-verified rounds; **1 left** (`plugin_manifest_color`, shared) |
| 3 | Regenerate the map, record the metrics | **done** | `docs/working/inkvault-iteration-69-window-module-map.md` (16 735 lines) + §3 |
| 4 | Start plan Phase 3 — slice `impl WorkspaceWindow` by feature | **done** | three slices: `plugins.rs`, `git.rs`, `read_aloud.rs` |

## 2. Files changed and added

| Path | Change |
| --- | --- |
| `crates/app/src/ui/window/mod.rs` | −7 793 lines (34 392 → 26 599). Gains `mod`/`use …::*;` for 13 new helper modules and `mod` for the three Phase 3 slices. |
| `crates/app/src/ui/window/text_utf16.rs` | **new** — the UTF-16/byte-offset and selection conversions (13 fns). `pub(crate) mod`, because `ui/filter_field.rs` imports two of them. |
| `crates/app/src/ui/window/rename_helpers.rs` | **new** — the rename lane's editing, geometry and sanitising (12 fns). |
| `crates/app/src/ui/window/editor_shaping.rs` | **new** — block shaping, the shaped-line eligibility test, code-block rounding and copy range (8 fns). |
| `crates/app/src/ui/window/editor_pointer.rs` | **new** — pointer → row/cell/offset mapping and spelling block height (10 fns). |
| `crates/app/src/ui/window/editor_scroll.rs` | **new** — scrollbar frame units, stable block geometry, caret visibility and drag-autoscroll (12 fns). |
| `crates/app/src/ui/window/chrome_helpers.rs` | **new** — tab/tree colour, spinner, the activity rail's plugin ordering and the git-history labels (15 fns). |
| `crates/app/src/ui/window/search_helpers.rs` | **new** — find field slot, spotlight title/highlight, counts, replacement summary, filter highlights (11 fns). |
| `crates/app/src/ui/window/text_measure.rs` | **new** — single-line shaping, the trailing-ellipsis and excerpt-to-width fixes, the match-centred window, wrapped-row index (6 fns). |
| `crates/app/src/ui/window/external_flat.rs` | **new** — external-file status derivation and the flat list's row/preview helpers (9 fns). |
| `crates/app/src/ui/window/ui_scale.rs` | **new** — `ui_text_scale`, `scaled_ui_text_px`, `ui_text_px`, `ui_px` (4 fns; `ui_text_px` alone has 63 call sites). |
| `crates/app/src/ui/window/vault_paths.rs` | **new** — path containment, markdown test, watcher-echo matching, rewritten paths (5 fns). |
| `crates/app/src/ui/window/lifecycle_helpers.rs` | **new** — watcher service start, initial index, `index_document`, focus-mode transition (4 fns). |
| `crates/app/src/ui/window/read_aloud_helpers.rs` | **new** — highlight lookup, chunk offset, playback position (3 fns). |
| `crates/app/src/ui/window/plugins.rs` | **new** — Phase 3 slice: 10 `impl WorkspaceWindow` methods, 861 lines (plugin run, transform preview, command picker). |
| `crates/app/src/ui/window/git.rs` | **new** — Phase 3 slice: 30 methods, 1 942 lines (status, staging, commit, history, preview, rename prompt, sidebar). |
| `crates/app/src/ui/window/read_aloud.rs` | **new** — Phase 3 slice: 76 methods, 2 709 lines (providers, voices, plan, queue, playback, recording, panel, launch panel, consent). |
| `crates/app/src/ui/filter_field.rs` | one import line: `crate::ui::window::{…}` → `crate::ui::window::text_utf16::{…}`. The only file outside the module that had to change. |
| `docs/working/inkvault-iteration-69-window-mod-rs-map.md` | **new** — generated snapshot of `mod.rs`. |
| `docs/working/inkvault-iteration-69-window-module-map.md` | **new** — generated map of all 28 files. |
| `docs/working/inkvault-iteration-69-worklog.md` | **new** — the worklog. |
| `docs/iteration_reports/inkvault-iteration-69-report.md` | **new** — this report. |
| `scripts/source-audit.sh` | **unchanged**, with a measured justification in §5. |

No ADR and no CHANGELOG entry, per the standing brief. No behaviour changed: this is relocation.

## 3. Result

| Metric | Iteration 68 end | Iteration 69 end |
| --- | --- | --- |
| `crates/app/src/ui/window/mod.rs` | 34 392 lines | **26 599 lines** (−7 793, **−22.7 %**) |
| files in the module | 12 | 28 |
| free functions in `mod.rs` | 114 | **1** |
| **functions in the module, total** | **1019** | **1019** — unchanged |
| **test functions** | **84** | **84** |
| `cargo test --workspace --locked` | 652 / 0 | **652 / 0** |
| `pub(super)` items in the module | 143 | 198 |

The 1019/1019 and 84/84 identities again come from summing the generated map's per-file counts, and
they are the strongest evidence that this was a move and not a rewrite. Two iterations in, `mod.rs` has
gone from 41 947 to 26 599 lines (−36.6 %) with the function count untouched.

Phase 3 slices, each an `impl WorkspaceWindow { … }` block in a child module:

| Module | Methods | Lines | Needed `pub(super)` |
|---|---:|---:|---:|
| `plugins.rs` | 10 | 861 | 7 |
| `git.rs` | 30 | 1 942 | 16 |
| `read_aloud.rs` | 76 | 2 709 | 31 |
| **total** | **116** | **5 512** | **54** |

## 4. Important decisions

* **Phase 3's mechanism, and why it is cheap.** An inherent method resolves by *type*, not by module
  path. So a method moved into `window::git` can still call any method left behind in `mod.rs` — a
  child module sees the parent's private items — and only the methods the *parent* calls back need
  `pub(super)`. There is no re-export and no glob for these slices; the new file is just
  `use super::*;` plus `impl WorkspaceWindow { … }`.
* **The compiler decides the visibility, not me.** `fix_private_methods.py` reads
  `method `X` is private` out of the cargo log and widens exactly those definitions. 54 of 116 methods
  needed it; the other 62 stayed private. That is the plan's "метод, который вызывается не только из
  своего файла, получает `pub(in crate::ui::window)`", executed literally.
* **`plugin_manifest_color` stays in `mod.rs`** — used by the settings window *and* the activity rail.
* **`text_utf16` is a `pub(crate) mod`.** `word_range_utf16` and `utf8_offset_for_utf16_in_str` were
  already `pub(crate)` because `ui/filter_field.rs` imports them by path. The honest fix was to move
  the *importer's* path with the code, not to keep two functions behind or to widen the window module
  itself. The plan warns that growing `pub(crate)` means the boundary is wrong; one outside consumer
  importing a text helper is a real dependency, and it now points at the helper's own module.
* **Sixteen small helper modules, not one `helpers.rs`.** The plan asks for the functions to be moved
  "по смыслу" and names `fmt.rs`, `text/utf16.rs`, `editor/page_math.rs`, `find/regex_shading.rs`,
  `table/layout.rs` and `ui/caption.rs`; the thirteen added here follow the same naming discipline.
* **The audit was left alone** — see §5. It is not that the fix is uninteresting; it is that it is not
  a script.

## 5. Checks

| Command | Result |
| --- | --- |
| `cargo build -p inkvault-app --locked` after each of the 7 steps | **passed** after fixes; the two failures are recorded below |
| `cargo fmt --all` / `cargo fmt --all --check` | **passed** — `EXIT=0` / `EXIT=0` |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **passed** — `EXIT=0`, no new warnings |
| `cargo test --workspace --locked` | **passed** — **652 passed / 0 failed**, `EXIT=0` (baseline was also 652/0) |
| `bash ./scripts/source-audit.sh` | **NOT PASSED** — `PASS=348 FAIL=515` of 863 guards, `TOTAL=162000ms` |
| `cargo deny` | **not run** — binary absent from this host. Not reported as passing. |
| `cargo check --target x86_64-pc-windows-msvc` | **not run** — target not installed; the Windows-only caption variant is parsed but not type-checked here. |
| launching the app | **not run** — `main.rs` has no headless mode. Manual steps below. |

**Errors during the iteration: two, both mine, both fixed.**

1. `error: visibility `pub(crate)` is not followed by an item` — the mover prefixed `pub(super)` to two
   functions that were already `pub(crate)`. Fixed by repairing the definitions, making `text_utf16` a
   `pub(crate) mod`, repointing `filter_field.rs`, and hardening the mover never to add a visibility
   to a line that already carries one.
2. The first visibility fixer **dropped method names** on multi-line signatures (it rebuilt the line
   from the regex match end, producing `pub(super) fn (`). The compiler caught it
   (`error: expected identifier, found `(``); the fixer was repaired to insert at the line start, and
   `mod.rs` was restored from a pre-slice backup and the slice redone.

**Pre-existing failures: none.** Baseline 652/0, final 652/0.

**Why the audit cannot be fixed by a script — four verified blockers.** Measured, not guessed:

1. 504 failing guards name `crates/app/src/ui/window.rs` (matched back to their definitions).
2. A repoint to the directory was measured in iteration 68 and is *worse* — `PASS=421 FAIL=442`.
3. `git cat-file -e ":crates/app/src/ui/window"` fails —
   `fatal: path '…/window' exists on disk, but not in the index` — so the audit's backend probe cannot
   accept a directory, and the probe would have to name a file while the guards name a directory.
4. **Some guards are Python, not grep:** the run emits
   `FileNotFoundError: [Errno 2] No such file or directory: 'crates/app/src/ui/window.rs'` and Python
   tracebacks. Plus 17 guards do arithmetic on `grep -c` of the path (which `-r` breaks) and 3 use raw
   `grep -A/-B` on it.

Also worth recording: the audit's runtime went from 55 s to 162 s for a reason that has nothing to do
with the guards' logic. It picks its search backend by timing `grep` against `git grep` on
`window_file`, and in iteration 68 that probe still succeeded because the deleted path was still in
the Git index — the changes had not been staged yet. Committing the split removed the index entry, so
the audit lost its index-backed search. **Its speed depended on a stale index entry.**

## 6. Commands to build, run and check by hand

```sh
export PATH=/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH

cargo build -p inkvault-app --locked
cargo test  --workspace --locked          # 652 / 0
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all --check
bash ./scripts/source-audit.sh            # red, by agreement — see §5

# regenerate the maps (also recorded inside each document)
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
  crates/app/src/ui/window/mod.rs -o docs/working/inkvault-iteration-69-window-mod-rs-map.md
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
  crates/app/src/ui/window/*.rs -o docs/working/inkvault-iteration-69-window-module-map.md

just dev
```

Manual checks (no test reaches painting or the OS), focused on what moved:

1. `just dev`; open a workspace.
2. **Plugins** (the `plugins.rs` slice): run a plugin transform, cancel a preview mid-build, open the
   plugin command picker, reload the catalog in Settings, and force a plugin fault to see the notice.
3. **Git** (`git.rs`): stage and unstage a file, commit staged and commit all, open the history popup,
   preview a revision, restore the preview, rename through the git prompt, and toggle the changes
   sidebar.
4. **Read aloud** (`read_aloud.rs`): start, pause, next/previous paragraph, follow the position,
   change provider/voice/model/speed/style, open and minimise the panel, record a segment and cancel
   the render queue, and let a document change prompt appear while playing.
5. **Text helpers** (`text_utf16.rs`, `rename_helpers.rs`): IME composition in the search field and the
   vault switcher, and a tree/flat rename with the caret dragged to the viewport edge.
6. **Editor helpers**: page down/up, the animated scroll, the editor scrollbar drag, and the flat
   list's two-line preview (iteration 67's feature).
7. macOS: traffic lights and the draggable top bar (`caption.rs`).

## 7. Not done / limitations, and what matters next

1. **`scripts/source-audit.sh` is red** (`PASS=348 FAIL=515`) and needs a dedicated pass, not a script.
   Order: fix `search_q`/`gq`/the backend probe for a directory, convert the 17 `grep -c` guards and
   the 3 `grep -A/-B` guards, then the Python guards, then re-pin only the guards that pin a
   definition that left the module.
2. **`impl WorkspaceWindow` is still the bulk of `mod.rs`** — measured at **22 473 lines** (it was
   27 978 at the start of this iteration; the three slices took 5 512 lines out of it). Against
   `mod.rs`'s 26 599 lines, the giant `impl` is 84 % of what is left. The next slices, in the plan's
   order: overlays (item 1), find/spellcheck (4), search/spotlight (5), sidebar (7).
   `EditorSurface` and `editor_render.rs` last.
3. **`WorkspaceWindow` still has 187 fields** (plan Phase 4, not started).
4. **The settings overlay is still duplicated** inside `WorkspaceWindow` alongside `settings.rs`, and
   it is why `SettingsSection` and `FontSettingTarget` live in `mod.rs`. Removing it is plan Phase 1
   item 1 and a product decision.
5. **Constants are still in `mod.rs`** (plan Phase 2 item 4: `FIND_*` → find, `SIDEBAR_*` → sidebar,
   `TOPBAR_*`/`RAIL_*` → chrome, `EDITOR_*` → editor, ~445 lines). Not attempted here: it is a
   different kind of move (many cross-references, no test pressure) and it deserves its own step.
6. **`filter_field.rs` now imports from `window::text_utf16`.** If more outside files start reaching
   into the module, that is the signal the boundary is drawn wrong — do not answer it by widening.
7. **Windows is unverified here** (target not installed).
8. No deliverable zip: the brief for these iterations says not to leave build artifacts (`dist` among
   them) in the repository.
