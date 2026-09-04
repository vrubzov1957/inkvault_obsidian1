# InkVault — Iteration 6 report

**Status: PARTIAL**

Iteration 6 implements the requested editor/product-shell batch on top of the corrected Iteration 5 baseline. The source/package checks available in this sandbox pass, and the dependency foundation is unchanged. The iteration is marked **PARTIAL**, not SUCCESS, because this artifact-building environment has no Rust toolchain (`cargo`, `rustc`, `rustfmt`, `rustup`, `just`, `cargo-deny`), so native Rust type checking, clippy, tests, release build and GPUI runtime verification cannot be truthfully claimed here.

The requested future per-vault Git feature was explicitly a research task for this iteration. Its architecture and command semantics are documented, but no Git UI/runtime integration was added yet.

## Что сделано

### Search focus ownership

- Global search now separates **search mode visibility** from **search input ownership**.
- Clicking/beginning selection in the editor releases typing from the global-search field without closing search or discarding query/results.
- Clicking the search field explicitly gives typing back to search.
- `Escape` while global search owns input releases that input focus while preserving the search state.
- Formatting/editor mutations are not dispatched while Quick Open or the focused global-search input owns typing.

### Independent typography settings

- Added backward-compatible persisted settings for:
  - interface font family;
  - file-tree font family;
  - editor font family;
  - interface font size;
  - file-tree font size;
  - editor font size.
- Installed font families are enumerated through GPUI's OS text system rather than a hardcoded fake list.
- Settings UI exposes separate font pickers and size controls for interface/tree/editor.
- Existing `font_size` remains the persisted editor-size field for schema compatibility; new settings are additive under existing `serde(default)` behavior.
- Interface and tree font-size settings are clamped to 10–22 px; editor to 12–28 px. Blank persisted families fall back to Menlo.

### Editor and tree vertical scroll-position affordances

- Added a slim rounded vertical scroll thumb for the file tree and editor.
- Thumb is rendered only when the corresponding content actually overflows the viewport.
- Tree thumb follows GPUI `ScrollHandle`; editor thumb follows the existing virtualized `ListState` scrollbar contract.
- Both thumbs are draggable and update the framework-owned scroll state rather than introducing a parallel scroll model.
- No whole-document measurement path was introduced for the virtualized editor.
- Wheel scrolling triggers repaint so the custom thumb follows native scroll position.

### Markdown smart-list editing

- `Enter` on a non-empty unordered item continues the marker for `-`, `*`, and `+` lists.
- Checked/unchecked task items continue as a new unchecked task.
- Ordered `N.` lists continue with incremented numbering.
- Indentation is preserved.
- `Enter` on an otherwise empty list item removes the current list marker instead of creating another empty bullet.
- With a selection, Enter keeps ordinary newline replacement semantics.

### Live Preview unordered-list marker projection

- On inactive lines, raw Markdown unordered markers (`- ` / `* ` / `+ `) project to the typographic `• ` marker.
- On the active line, raw Markdown remains visible/editable as before.
- Replacement remains source-addressable through `DisplayMap`, avoiding a visual-only mapping hole.

### Markdown formatting shortcuts/actions

Added centralized actions and source mutations for:

- Cmd/Ctrl+B — bold;
- Cmd/Ctrl+I — italic;
- Cmd/Ctrl+Shift+X — strikethrough;
- Cmd/Ctrl+Shift+C — inline code;
- Cmd/Ctrl+Alt+1/2/3 — heading levels 1–3.

Behavior:

- selected text can be wrapped and unwrapped;
- existing markers immediately surrounding a selection can be removed;
- with no selection, paired inline markers are inserted around the caret;
- when the caret sits between an empty matching pair, invoking the same formatting removes the pair;
- heading actions operate on the current line or all selected lines, replacing/toggling an existing Markdown heading prefix;
- editor mutation remains inside `EditorAdapter`, then follows the existing projection invalidation/autosave path.

Regression coverage includes Cyrillic selection to guard UTF-8 byte-boundary assumptions.

### Future vault Git support — research/design only

Added `docs/architecture/inkvault-git-integration-research-v1.md` with a pragmatic small-team architecture for the future feature requested in this iteration.

Main decisions:

- use the **system Git CLI behind one serialized background worker** first; do not add `git2` yet;
- never run Git subprocesses or parsing on the GPUI thread;
- never auto-initialize a repository; show an explicit “Initialize Git?” product state when the vault is not a repository;
- distinguish a vault that is itself a repository from a vault merely inherited inside a parent repository;
- use asynchronous active-file status requests keyed by vault/document/path/revision/request generation and discard stale responses;
- gate a file commit on InkVault's existing durable-save/conflict checks;
- for a tracked active file, use path-limited `git commit --only ... -- <relative-path>` so unrelated staged changes are preserved;
- use literal path semantics (`GIT_LITERAL_PATHSPECS=1`), direct argv spawning and NUL-delimited machine formats;
- history popup is based on file history with date/time and `--numstat` additions/deletions;
- historical preview is an **ephemeral read-only projection** and must not replace the live document or checkout the worktree;
- “restore/play” copies historical source into the normal live `EditorAdapter` as one dirty edit transaction, does not commit automatically, and then follows normal autosave;
- closing a preview without restoring simply drops preview state and returns to the current live document.

A temporary repository spike was run with system Git 2.47.3 to verify the command assumptions described in the research document.

## Изменённые/новые файлы

| Путь | Что и зачем |
| --- | --- |
| `README.md` | Iteration 6 state, implemented product slice, explicit Git-research-only scope and current handbook gaps. |
| `CHANGELOG.md` | Iteration 6 functional/architectural summary and validation status. |
| `crates/app/src/commands.rs` | New formatting actions for bold/italic/strikethrough/inline code/headings. |
| `crates/app/src/keymap.rs` | Cross-platform Cmd/Ctrl bindings for the new Markdown formatting actions. |
| `crates/app/src/models/search_state.rs` | Separate logical `input_focused` state so visible search no longer permanently captures editor typing. |
| `crates/app/src/ui/shell.rs` | Shared scrollbar visual token; existing theme remains centralized. |
| `crates/app/src/ui/window.rs` | Search-focus handoff, installed-font settings UI, independent typography application, custom tree/editor scroll thumbs, pointer drag handling, formatting action dispatch and related product-shell wiring. |
| `crates/core/src/display_map/builder.rs` | Source-addressable inactive typographic unordered-list marker replacement. |
| `crates/core/src/document/editor_adapter.rs` | Smart list Enter semantics plus centralized Markdown wrapper/heading mutations. |
| `crates/core/src/session.rs` | Backward-compatible independent interface/tree/editor typography settings, defaults and normalization. |
| `crates/core/tests/display_map_golden.rs` | Live Preview bullet projection/source-mapping regressions. |
| `crates/core/tests/editor_properties.rs` | Smart-list, task/ordered-list, UTF-8 formatting and heading-toggle regressions. |
| `docs/architecture/inkvault-git-integration-research-v1.md` | Requested research/decision document for future per-vault Git support. |
| `docs/build/verification.md` | Iteration 6 external API checks, source/native check status, exact native rerun and GUI smoke plan. |
| `scripts/source-audit.sh` | Iteration 6 source/package contracts for search focus, Markdown actions, typography, scrollbars and Git design. |
| `docs/iteration_reports/inkvault-iteration-6-report.md` | This iteration report, bundled in the repository as requested. |

`Cargo.toml` and `Cargo.lock` were not changed.

## Важные архитектурные решения

1. **Search visibility and keyboard ownership are different state.** Closing search just to return focus to the editor would violate the requested Obsidian-like workflow, so `Global` search now has an explicit logical input-focus bit.
2. **Typography stays additive to the current settings schema.** No settings migration or dependency was introduced. The historical editor `font_size` field is retained and treated as the editor size to avoid invalidating existing persisted settings.
3. **Custom scroll visuals reuse framework scroll state.** Tree uses GPUI `ScrollHandle`; editor uses `ListState`'s dedicated scrollbar APIs. There is no second authoritative offset and no full-document measurement fallback.
4. **Markdown edit semantics belong in `EditorAdapter`.** Key bindings/actions are UI concerns, but source mutation rules remain in the document adapter so they can be tested without GPUI and share the existing dirty/autosave path.
5. **Typographic bullets are a projection, not source rewriting.** Markdown stays `-`/`*`/`+` on disk; inactive Live Preview renders a source-mapped replacement.
6. **Future Git starts with system Git, not a new library dependency.** The design favors a narrow worker/process boundary that uses the user's installed Git and preserves current Cargo foundation. A `git2` dependency is deferred until a concrete need justifies the maintenance/native-build cost.
7. **Git history preview must never mutate the live worktree.** Historical content is read-only UI state; restore is an explicit normal editor mutation. This keeps autosave/conflict/session behavior centralized and makes “close preview” lossless.
8. **Git mutation requests are serialized and stale read results are discarded.** This avoids index races and prevents a status result for an old file/revision from lighting up UI for the newly active file.

No new ADR was required for Iteration 6 because these changes stay within the handbook's existing ownership boundaries; the Git document is a pre-implementation research/decision note rather than an implemented architecture migration.

## Checks

| Команда / проверка | Статус | Результат / причина |
| --- | --- | --- |
| `bash -n scripts/source-audit.sh` | **passed** | Audit script parses successfully. |
| `./scripts/source-audit.sh` | **passed** | `PASS=206 FAIL=0`. |
| comments/strings-aware bracket/delimiter sanity over Rust sources | **passed** | 89 `.rs` files structurally balanced. |
| parse all TOML with Python `tomllib` | **passed** | All manifests/config TOML parse. |
| parse all SVG with Python `xml.etree.ElementTree` | **passed** | All bundled SVG assets are valid XML. |
| merge/conflict-marker scan | **passed** | No unresolved merge markers. |
| `cmp Cargo.toml <iteration-5>/Cargo.toml` | **passed** | Byte-identical. SHA-256 `8d70b4b08885a602d7e3b8e42f35457d22d313420ae7a277c1778e32d3c4e42c`. |
| `cmp Cargo.lock <iteration-5>/Cargo.lock` | **passed** | Byte-identical. SHA-256 `44eb3b5931ca98619a9c5c19857c11eb0108e1d5a9938dda5b1d133869d87997`. |
| `git --version` | **passed** | System Git 2.47.3 available for research spike. |
| temporary-repository Git contract spike | **passed** | Tracked path-limited commit preserved unrelated staged work; direct untracked commit failed as expected; intent-to-add + path-limited commit succeeded; hook-failure/index behavior inspected; literal metacharacter filename handled with `GIT_LITERAL_PATHSPECS=1`. |
| `cargo metadata --format-version 1 --locked` | **not-run** | `cargo` not installed in artifact sandbox. |
| `cargo tree -d --locked` | **not-run** | `cargo` not installed in artifact sandbox. |
| `cargo fmt --all --check` | **not-run** | `cargo`/`rustfmt` not installed. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **not-run** | `cargo`/`clippy` not installed. |
| `cargo test --workspace --locked` | **not-run** | `cargo` not installed. |
| `cargo deny check` | **not-run** | `cargo-deny` not installed. |
| `cargo build -p inkvault-app --release --locked` | **not-run** | Rust toolchain not installed. |
| native macOS GPUI runtime smoke | **not-run** | This Linux artifact environment cannot run the target GPUI/macOS application. |
| final ZIP re-extraction / package audit | **passed** | Final artifact was re-extracted; bundled report exists, source audit remains `PASS=206 FAIL=0`, Rust delimiter/TOML/SVG checks pass, manifest/lock remain identical and forbidden generated/cache/log paths are absent. |

The source audit is intentionally not treated as a substitute for Rust compilation, clippy, tests or the native GUI/runtime gates.

### External API checks used by implementation/research

Pinned GPUI 0.2.2 primary docs/source were rechecked for:

- `TextSystem::all_font_names()`;
- `ScrollHandle::{offset,max_offset,bounds,set_offset}`;
- `ListState::{scrollbar_drag_started,scrollbar_drag_ended,set_offset_from_scrollbar,max_offset_for_scrollbar,scroll_px_offset_for_scrollbar,viewport_bounds}`;
- `StatefulInteractiveElement::track_scroll` / `overflow_y_scroll`;
- `CursorStyle::ResizeUpDown`.

Official Git documentation was rechecked for literal pathspecs, porcelain-v2 `status -z`, path-limited `commit --only`, and file-history/numstat behavior. The command-line spike then validated the important assumptions against Git 2.47.3.

## Точные команды build / run / verify

Run from the repository root on the target Mac with the pinned Rust 1.98.0 toolchain:

```bash
cargo metadata --format-version 1 --locked
cargo tree -d --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
cargo build -p inkvault-app --release --locked
./scripts/source-audit.sh
```

Interactive run against a disposable vault:

```bash
cargo run -p inkvault-app --locked -- /absolute/path/to/disposable-vault
```

Project convenience command for the normal development launch:

```bash
j dev
```

### Manual Iteration 6 verification

1. Open Global Search, type a query, click editor text. Query/results must remain visible, but typing must edit the note. Click the search input again and verify typing edits the query.
2. Settings: choose different installed font families and sizes for UI, tree and editor. Verify each surface changes independently and settings persist after restart.
3. Use a vault/tree and note long enough to overflow. Tree/editor must show a slim rounded vertical thumb only when overflow exists. Wheel and drag both to top/bottom.
4. While the tree scrollbar is visible, repeatedly resize the sidebar on Cyrillic filenames to re-run the Iteration 5 GPUI UTF-8 panic regression.
5. Test Enter behavior with `- item`, `* item`, `+ item`, `- [x] done`, indented bullets and `9. item`. Empty list marker + Enter must exit the list item.
6. Move the caret away from an unordered-list line: marker should render as `•`; return to that line: raw Markdown marker should be visible again.
7. Test Cmd+B, Cmd+I, Cmd+Shift+X and Cmd+Shift+C on ASCII and Cyrillic selections, then with no selection; repeat action to verify toggling/unwrapping.
8. Test Cmd+Alt+1/2/3 on one current line and multiline selection, including replacing an existing heading level and toggling the same level off.
9. Re-run Iterations 4–5 navigation-flow, global-search jump, autosave/conflict, tree operations, vault switching/settings and long-note scrolling smoke.
10. Do **not** expect Git controls in Iteration 6; the Git deliverable for this iteration is the architecture/research document only.

If native compilation/runtime produces diagnostics, preserve the exact output. Fix the actual pinned-stack incompatibility rather than upgrading dependencies opportunistically.

## Известные ограничения

- Native Iteration 6 build, clippy, tests and GPUI runtime are unverified until run on the target Mac.
- The real GPUI `EntityInputHandler`/IME integration is still an open handbook Gate 1 item; this iteration's search input ownership remains within the current input architecture.
- The live `DisplayMap` projection still is not driven by the immutable `MarkdownTree` snapshot as the sole architectural authority.
- Large-document and large-vault latency/performance gates still need measurement on representative hardware/data.
- The custom scrollbar implementation is source-checked against GPUI 0.2.2 APIs but still needs native interaction testing for drag geometry, first-layout/repaint timing and edge viewport sizes.
- Installed-font picker behavior needs native macOS verification with a large font catalog and unusual font names.
- Git support is **not implemented**. No repository initialization prompt, dirty indicator, commit button, history popup, historical preview or restore UI exists yet.
- The Git research intentionally assumes a usable system Git binary for the first implementation. Product behavior for missing/too-old Git is specified as an explicit unavailable/error state and must be implemented later.
- Release signing/notarization and full Gate 7 evidence remain open.

## Что важно следующей итерации

1. First run the full native gate and Iteration 6 GUI smoke on the Mac; any compiler/runtime issue discovered there should be fixed against this Iteration 6 implementation before adding more product scope.
2. Handbook foundation priority remains the real `EntityInputHandler`/IME bridge and composition/candidate geometry, because editor correctness for non-Latin/IME input is more fundamental than adding more chrome.
3. Continue moving Live Preview authority toward the immutable `MarkdownTree` snapshot and add representative large-note/large-vault latency gates rather than growing ad-hoc projection state.
4. If Git implementation is scheduled, start only with **Phase A** from `inkvault-git-integration-research-v1.md`: repository discovery, explicit initialize prompt and async active-file status worker/state. Keep Git process code outside `ui/window.rs` and preserve stale-result protection from day one.
5. Only after Phase A is stable add path-limited commit, then read-only history preview, then explicit restore-as-dirty-editor. Do not collapse those into a single UI-first patch.
