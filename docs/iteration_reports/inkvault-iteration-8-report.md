# InkVault — Iteration 8 report

**Status: PARTIAL**  
**Date:** 2026-09-04  
**Baseline:** `inkvault-iteration-7-result.zip`  
**Architecture authority:** `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`  
**Git design authority:** `docs/architecture/inkvault-git-integration-research-v1.md`  
**Minimap design authority:** `docs/architecture/inkvault-minimap-research-v1.md`

`PARTIAL` here means the requested source iteration is implemented and the available source/package/Git command checks pass, but this artifact sandbox has no `cargo`, `rustc`, `rustfmt`, `clippy`, or `cargo-deny`. Therefore the Iteration 8 Rust compiler/test/clippy/native-GPUI gates are explicitly **not-run**, not represented as passed. The Iteration 7 native macOS log supplied for this iteration showed that the previous baseline compiled and ran, with four project-local dead-code warnings plus two future-incompatibility notices from transitive crates.

## What was done

### 1. Iteration 7 warning cleanup

The four project-local warnings from the supplied native log were handled at their root rather than suppressed:

- `GitResult::History.path` is now consumed by a current active-document/path guard before history results are accepted.
- the unused `EditorViewState::projection` wrapper was removed; the live code uses `projection_with_reveal` directly.
- `ActiveGitFileStatus.path` and `document_revision` are now part of the Commit-button/current-file stale-state guard rather than dead payload.
- `HistoricalPreview.path` now participates in historical-preview identity and restore validation.

No `#[allow(dead_code)]` was added for these warnings.

The remaining native warning:

```text
block v0.1.6, proc-macro-error2 v2.0.1 contain code that will be rejected by a future Rust version
```

is not project-local dead code. `Cargo.lock` shows `block 0.1.6` as a direct transitive dependency of the handbook-pinned `gpui 0.2.2`; `proc-macro-error2 2.0.1` arrives through `gpui -> stacksafe -> stacksafe-macro`. Iteration 8 intentionally does not churn the pinned GPUI/dependency foundation merely to hide that warning. On the target Mac, use `cargo report future-incompatibilities --id 1` after the next native run to preserve the exact compiler diagnostics for a later planned dependency/platform migration.

### 2. Git file-scope hardening and UI behavior

Git state is now guarded as an active-file operation, not merely a repository-wide signal:

- async status results already carry `DocumentId + relative path + revision`; all three must still match before the result is shown;
- history results must match the active `DocumentId + relative path` before they are accepted;
- the history UI now remembers both `history_for_document` and `history_for_path`, preventing an old history list from being presented after the file scope changes;
- historical preview also requires current `DocumentId + relative path` identity;
- restore validates the path again immediately before touching the editor;
- navigation invalidates status/history/preview generations, closes the history viewer, clears preview state, and prevents late worker results from reopening stale state;
- the Commit action checks active path and current editor revision again before dispatch and still runs only after the existing durable-save gate.

The command contract remains intentionally file-scoped:

- status: `git status --porcelain=v2 -z ... -- <relative-path>`;
- history: `git log --follow ... -- <relative-path>`;
- tracked commit: `git commit --only -m <filename> -- <relative-path>`;
- untracked commit: literal-path `git add --intent-to-add -- <relative-path>` followed by the same `commit --only` path contract;
- preview reads the requested path's blob with `ls-tree` + `cat-file`; it never checks out the worktree;
- restore remains one live-editor transaction and does not run `git checkout`, `git restore`, or an automatic commit.

Two repository tests were added under `git/command.rs`: one proves that an active tracked note commit excludes an unrelated staged note and preserves that staged state; another covers the untracked/intent-to-add path with the same unrelated-stage guarantee. A real Git 2.47.3 temporary-repository spike was also repeated in this sandbox and produced:

```text
HEAD_FILES=alpha.md
STAGED_AFTER=beta.md
ALPHA_HISTORY=alpha.md,baseline
BETA_HISTORY=baseline
```

The untracked/intent-to-add spike likewise committed only `alpha.md` while leaving `beta.md` staged.

Repository-controlled Git hooks are still intentionally honored, consistent with the Git research document. InkVault itself never broadens the pathspec, but a user-controlled hook is external repository behavior and may perform arbitrary actions; hook failures are surfaced rather than bypassed.

### 3. Git history restore/preview polish

- Clicking a history entry only enters preview and keeps the history window open.
- Historical editor mode is labeled `PREVIEW · YYYY-MM-DD HH:MM` when the commit timestamp is known.
- Successful Play/Restore performs the one editor transaction, closes the history popup, invalidates stale preview requests, restores the prior live scroll anchor, marks the note dirty, and shows the normal transient corner notice: `Restored Git version from <date>; not committed`.
- A failed restore leaves the preview/history state available so the error does not silently destroy the user's context.
- Commit subjects are now just the active filename, e.g. `note.md`, instead of a generated `Update file ...` phrase.

Git controls were moved into the editor's left navigation cluster immediately after Back/Forward. The history popup is positioned under that cluster. Commit and Initialize Git now use transparent/dark surfaces with blue text and a blue outline rather than a solid blue fill.

### 4. Global reading mode

A persisted `reading_mode` app setting and book SVG control were added.

- The book icon sits on the right side of the editor header, beside the filename/title area.
- Normal mode uses the muted gray icon color; reading mode uses the existing purple/pink `ACCENT` token.
- The mode is global application/workspace state, so navigating to another note does not silently leave reading mode.
- Reading mode suppresses caret/edit actions and formatting/cut/paste/undo mutations while still rendering the current Markdown projection and allowing normal pointer/scroll interaction.
- Raw-marker reveal is disabled while reading; the projection is requested with no active reveal line.
- The same setting can also be toggled from **Settings → Editor**.

Historical Git preview remains a stronger read-only state and is kept distinct from this global user-controlled reading mode.

### 5. Low-priority minimap implementation

The Iteration 7 minimap research was implemented with the performance policy requested for Iteration 8: minimap freshness is intentionally lower priority than typing, scrolling and navigation latency.

Architecture:

- dedicated `inkvault-minimap` background worker;
- bounded async channel and aggressive request coalescing;
- source-derived snapshot, not a second editor instance;
- maximum 4096 sampled minimap rows regardless of source length;
- character-column based sampling, safe for UTF-8 content;
- lightweight structural classification for normal text, headings, lists, fenced code and accent-like Markdown;
- no font enumeration, `StyledText`, `TextLayout`, glyph shaping, syntax-tree rebuild, or GPUI `measure_all()` inside the minimap worker/render path;
- GPUI Canvas paints simple bounded quads; duplicate rows that land on the same device-pixel Y are skipped, so the number of painted content bars is effectively bounded by the minimap's on-screen height;
- generation/document/revision guards discard stale worker results.

Scheduling:

- first snapshot for a newly active note is eligible immediately;
- subsequent document changes schedule a refresh on a relaxed two-second cadence;
- if the worker queue is busy, the minimap retries later instead of blocking the GPUI thread;
- the old snapshot may remain visible while a newer revision is being prepared; this is deliberate because the minimap is navigational context, not an editing source of truth.

UI:

- persisted `MinimapMode`: `Off`, `Auto`, `Always`;
- `Auto` displays the strip for notes longer than the current 200-source-line threshold;
- persisted width defaults to 88 px and is clamped to 64–120 px;
- when visible, the minimap occupies real horizontal layout space, so editor content becomes narrower instead of being covered by it;
- the normal editor scrollbar remains at the far right;
- the floating scroll-to-top button moves left by the minimap width when needed;
- clicking/dragging the minimap maps the pointer ratio through source lines back into the current virtual `DisplayMap`/`ListState` without moving the caret.

The minimap is disabled during Git historical preview so it cannot display a stale live-document snapshot beside historical content.

### 6. Next handbook §19.6 editor details

The next small baseline interaction slice from the handbook was implemented:

- `Tab` with a non-empty selection indents every touched logical line by four spaces in one editor transaction;
- `Tab` with no selection inserts four spaces at the caret;
- `Shift+Tab` removes one indentation level from the selected logical lines or current line;
- existing leading tab bytes are preserved as tabs unless that exact indentation level is being removed;
- source mutations remain inside `EditorAdapter` and retain normal undo/delta behavior.

UTF-8/source-preservation regression tests cover the selected-line behavior.

## Changed / new files

- `crates/core/src/session.rs` → additive persisted reading/minimap settings, mode enum/defaults/clamping, backward-compatible legacy-setting regressions.
- `crates/core/src/document/editor_adapter.rs` → handbook Tab/Shift+Tab indentation transactions.
- `crates/core/tests/editor_properties.rs` → indentation/source-preservation regressions.
- `crates/app/src/main.rs` → registers the minimap module.
- `crates/app/src/minimap/mod.rs` → minimap module boundary.
- `crates/app/src/minimap/model.rs` → bounded source-derived minimap snapshot/row/segment model.
- `crates/app/src/minimap/worker.rs` → coalescing background snapshot worker and minimap unit tests.
- `crates/app/src/ui/minimap.rs` → Canvas/quad minimap painter with viewport overlay.
- `crates/app/src/ui/mod.rs` → exports the minimap UI module.
- `crates/app/src/ui/icons.rs` → book icon constant for reading mode.
- `crates/app/src/models/editor_view_state.rs` → removes the unused projection wrapper from the warning log.
- `crates/app/src/models/git_state.rs` → explicit history path scope and dated historical preview state.
- `crates/app/src/git/command.rs` → current-file Git regression tests, including unrelated-stage preservation and untracked intent-to-add behavior.
- `crates/app/src/ui/window.rs` → Git scope/stale-result guards, restore notices, Git chrome relocation/restyling, global reading mode, minimap scheduling/input/layout/settings, Tab/Shift+Tab dispatch integration.
- `scripts/source-audit.sh` → Iteration 8 source contracts and updated PREVIEW semantics.
- `README.md` → Iteration 8 vertical-slice status.
- `CHANGELOG.md` → Iteration 8 change record.
- `docs/iteration_reports/inkvault-iteration-8-report.md` → this report.

`Cargo.toml` and `Cargo.lock` were not modified.

## Important architectural decisions

1. **Do not weaken the pinned dependency foundation to hide transitive future-incompat warnings.** Project-local warnings were fixed; GPUI 0.2.2 dependency migration remains a separate compatibility task.
2. **Git UI scope is `DocumentId + relative path + revision`, not only `DocumentId`.** A stable document identity can survive rename/move while the Git path identity changes.
3. **History preview never mutates the worktree.** Restore enters the existing editor/save pipeline as one local dirty transaction.
4. **Git commit remains `--only` and literal-path scoped.** Existing unrelated index state is preserved; `commit -a` is prohibited.
5. **Reading mode is global persisted UI state.** It is intentionally independent from per-tab navigation flow and from Git's temporary historical preview.
6. **Minimap is eventually fresh, not synchronously fresh.** Sampling, coalescing and simple geometry are preferred over a second text-rendering pipeline.
7. **Minimap reserves width instead of overlaying editor content.** This prevents the overview from obscuring text/click targets.
8. **Indentation stays in the editor domain adapter.** GPUI key handling chooses the operation; source mutation/undo/delta logic remains below the UI layer.

## Checks

| Command / check | Status | Result / reason |
|---|---|---|
| `./scripts/source-audit.sh` | **passed** | `PASS=245 FAIL=0` before final packaging. |
| Rust delimiter/lexical structural sanity over `crates/**/*.rs` | **passed** | 100 Rust files checked; no unmatched delimiters detected by the repository-side scanner used for artifact verification. This is not a Rust parser/compiler. |
| Python `tomllib` parse of repository TOML files | **passed** | All TOML parsed. |
| XML parse of embedded SVG icons | **passed** | 20 SVG files parsed. |
| merge-marker scan | **passed** | No `<<<<<<< / ======= / >>>>>>>` source merge markers. |
| `sha256sum Cargo.toml Cargo.lock` vs Iteration 7 baseline | **passed** | Both hashes unchanged (`8d70b4…`, `44eb3b…`). |
| tracked-file Git 2.47.3 scope spike | **passed** | HEAD contained only `alpha.md`; unrelated staged `beta.md` remained staged; history for `beta.md` did not include the alpha-only commit. |
| untracked intent-to-add Git 2.47.3 scope spike | **passed** | New `alpha.md` committed alone; staged `beta.md` remained staged. |
| GPUI 0.2.2 Canvas/PaintQuad API spot-check | **passed** | Primary GPUI 0.2.2 docs confirm `canvas`, `Window::paint_quad`, `fill`, and `PaintQuad::corner_radii` used by the minimap painter. |
| final ZIP re-extraction + `./scripts/source-audit.sh` | **passed** | The packaged repository was unpacked into a fresh directory and again returned `PASS=245 FAIL=0`. |
| final ZIP TOML/SVG/report/hygiene verification | **passed** | 20 SVGs parsed, TOML parsed, no excluded build/cache/secret/log classes found, and the embedded Iteration 8 report matched the standalone report byte-for-byte. |
| `cargo metadata --format-version 1 --locked` | **not-run** | `cargo` is not installed in the artifact sandbox. |
| `cargo fmt --all --check` | **not-run** | `cargo`/`rustfmt` are not installed. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **not-run** | Rust toolchain/clippy unavailable. This is the critical follow-up for the supplied warning report. |
| `cargo test --workspace --locked` | **not-run** | Rust toolchain unavailable. New Git/minimap/indentation tests therefore require the target-Mac run. |
| `cargo deny check` | **not-run** | `cargo-deny`/Cargo unavailable. |
| `cargo build -p inkvault-app --locked` | **not-run** | Rust toolchain unavailable. |
| `just dev` / native GPUI manual test | **not-run** | Requires the user's macOS GPUI environment. |

## Exact build / run / manual verification commands

From the unpacked repository on the target Mac:

```bash
cargo metadata --format-version 1 --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
cargo build -p inkvault-app --locked
./scripts/source-audit.sh
cargo report future-incompatibilities --id 1
just dev
```

Recommended manual Iteration 8 sequence:

1. Open a Git-enabled vault with at least two tracked Markdown notes.
2. Stage an unrelated note in Terminal; modify the active note in InkVault; wait for save; press the outlined **Commit** button. Verify the commit contains only the active note and the unrelated note remains staged.
3. Confirm the commit subject is just the active filename.
4. Open Git history from the icon beside Back/Forward. Confirm only the active file's history/line stats are shown.
5. Click several history rows: the popup must stay open and the editor badge must show `PREVIEW · <date>`.
6. Navigate to another note while preview/history is open: preview and history must close/reset and late results must not appear on the new note.
7. Reopen history and press Play on an older revision. Confirm the popup closes, a corner notice names the restored date, the editor becomes a normal dirty editable note, no commit is created, and other files are untouched.
8. Toggle the book icon. It must become the purple accent, raw-marker reveal/editing must stop, and navigating to other files must retain reading mode. Toggle again to return to editing.
9. In Settings → Editor, test Minimap Off/Auto/Always and width. With Always, editor content should reserve horizontal space and the normal scrollbar should remain at the far right.
10. Open a long note, type/scroll rapidly for at least 10–20 seconds. The minimap may lag by a couple seconds, but typing, selection, scrolling and navigation should remain responsive. Click/drag the minimap and verify approximate source-position navigation.
11. Select multiple Markdown lines and press Tab, then Shift+Tab. Confirm one undo restores each transaction and existing tabs are not globally normalized.
12. Run `cargo clippy ... -D warnings` and verify the four Iteration 7 project-local warnings are gone. Record the separate future-incompatibility report for `block` / `proc-macro-error2`.

## Known limitations

- This exact Iteration 8 source has not been compiled in the artifact sandbox. Any GPUI/Rust API/type error discovered by the target Mac should be treated as an Iteration 8 hotfix, not a new feature iteration.
- The two future-incompatibility crates remain in the lockfile through pinned GPUI 0.2.2. They require an explicit dependency/platform migration decision rather than warning suppression.
- The minimap is intentionally coarse and source-derived. It is not a pixel-perfect miniature of GPUI's shaped editor output and does not attempt to mirror images or every syntax highlight.
- `Auto` minimap currently uses a simple 200-source-line threshold; adaptive width/complexity heuristics can be tuned after native performance measurements.
- Git hooks are honored by design. InkVault keeps its own Git command path-scoped, but repository-defined hooks are external executable behavior.
- Git history follows a path with `--follow`, but sophisticated merge/rename history remains subject to Git's own history semantics.
- The handbook's real GPUI `EntityInputHandler`/IME bridge, immutable MarkdownTree-driven Live Preview, split panes and full performance/release gates remain outside this iteration.

## What matters for the next iteration

1. First close any native compiler/clippy/runtime findings from this exact package as Iteration 8 hotfixes.
2. Measure minimap cost on a realistic long Markdown note while typing/scrolling; tune row budget/update cadence only from native evidence.
3. Exercise Git with missing identity, unborn HEAD, hook failure, rename history and unusual Unicode filenames on macOS; the command module already has the intended narrow boundary for adding those regressions.
4. Continue handbook §19.6 interaction details next: Cmd/Ctrl-click internal link navigation, explicit Open Link at caret, and source-backed task-checkbox toggling are the next high-value editor behaviors that remain incomplete.
5. Preserve the current rule that no Git or minimap operation may block the GPUI interaction path.
