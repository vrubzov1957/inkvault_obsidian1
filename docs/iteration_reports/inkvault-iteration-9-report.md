# InkVault — Iteration 9 Report

**Status: PARTIAL**

Iteration 9 implementation is complete for the requested scope in the supplied `obs_v8.zip` baseline, but the status is **PARTIAL** because this sandbox has no Rust 1.98.0 toolchain (`cargo`, `rustc`, `rustfmt`, `clippy`) or `just`, and outbound DNS/package download is unavailable. Source-level repository checks pass; native Rust/GPUI compile, tests, clippy and macOS runtime verification are therefore explicitly **not-run**, not reported as passed.

## Baseline and authority

- Baseline: supplied `obs_v8.zip`; no additional archive was merged.
- Architecture authority: `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`.
- Supporting research: `docs/architecture/inkvault-foundation-research-v2.md` and existing focused architecture notes.
- Supplied visual references were treated as reference/evidence only and copied under `docs/ui/iteration-9-*`.
- `Cargo.toml`, `Cargo.lock`, and `rust-toolchain.toml` are unchanged.

## What was done

1. **83-column readable editor width.** The old fixed pixel cap is replaced by a runtime width computed as `83 * ch_advance` using the configured editor font resolved through GPUI's text system at the effective zoomed size. The column is centered; extra viewport width becomes side margins.
2. **Editor title centering.** The title now sits between symmetric left/right toolbar lanes, so the variable Git Commit/history control width no longer changes the title center.
3. **Minimap fidelity correction.** Root cause from Iteration 8 was one solid segment per sampled line: it erased indentation and internal whitespace/token texture. The worker now stores up to 24 non-whitespace runs per sampled row, uses four-column tab stops, prefers richer/semantic rows in buckets, resolves same-pixel y collisions by visual score, and refreshes edited snapshots after 400 ms instead of 2 s. The architecture remains bounded and text-shaping-free.
4. **Native app identity/menu.** Window title/app id are explicitly `InkVault` / `io.inkvault.app`, GPUI native menus are installed and the app is activated. The application menu exposes Settings and Vault Manager; Edit exposes Find in Note and Open Link; View exposes zoom commands.
5. **Application-wide zoom.** Added persisted `ui_zoom` (`0.75..=1.50`, 10% steps), `Cmd/Ctrl+=`, `Cmd/Ctrl+-`, and `Cmd/Ctrl+0`. Shell geometry/icons were moved to GPUI rem scaling; editor/canvas geometry that must stay in `Pixels` is explicitly multiplied by the same zoom. Persisted logical sidebar/minimap widths are not rewritten by zoom; sidebar drag converts physical pointer x back to logical width. Editor top source line is retained across zoom cache invalidation.
6. **Reading/editing position preservation.** Toggling reading mode captures the virtual list's logical top item and restores that source line after projection invalidation.
7. **In-file find.** Added `Cmd/Ctrl+F` and a floating top-right find surface beside the scroll-to-top control, with previous/next controls, case-sensitive / whole-word / regex modes, yellow match backgrounds, invalid-regex feedback, and a bounded coalescing worker with generation/document/revision stale-result guards.
8. **List hanging indentation.** A shared Markdown list-prefix parser now provides the source content anchor for unordered, ordered (`1.` and `1)`), and task-list items. Normal wrapped list content is rendered as prefix + independently wrapping body, so continuation lines align under the first content character rather than the left edge. This directly addresses the supplied `abz-current` vs `abz-obs-ref` discrepancy.
9. **Next handbook §19.6 slice.** Added one-transaction Markdown task-checkbox toggling and internal Markdown/wikilink navigation via `Cmd/Ctrl+click` plus explicit `Cmd/Ctrl+Enter` Open Link. Ordinary click remains caret placement.
10. **Architecture/evidence.** Added ADR-0003 for the rem-based zoom contract, a focused minimap follow-up comparing the bounded implementation with VS Code/Monaco, current visual evidence, changelog entries, and expanded source-audit coverage.

## Important architecture decisions

- **Readable width is font-metric based, not another magic pixel cap.** GPUI 0.2.2 documents `TextSystem::ch_advance` as the advance of the `0` glyph; this is used as the stable CSS-like `ch` measure. A 0.60-em fallback is used only if the platform metric call fails.
- **Zoom does not mutate domain/layout preferences.** `ui_zoom` is a presentation scale. Shell dimensions/icons use rems; source offsets, revisions, selections, sidebar/minimap logical widths and session line anchors remain unscaled. See `docs/adr/0003-rem-based-application-zoom.md`.
- **Find/minimap work remains off the GPUI input/render path.** Both use bounded/coalescing background workers and reject stale results against live document revision/scope.
- **Minimap stays source-derived.** VS Code has a dedicated `MinimapCharRenderer`, token color tracking and richer sampling; reproducing that literally would add a second miniature text-rendering path. Iteration 9 instead preserves indentation/whitespace texture with bounded quads. See `docs/architecture/inkvault-minimap-iteration-9-followup.md`.
- **List behavior has one prefix parser.** Smart Enter, display-map metadata, hanging indent and task toggling share the same list-prefix interpretation instead of maintaining diverging parsers.
- **No dependency churn.** The implementation uses the already pinned GPUI/regex/core stack and adds no crate.

## Changed / new files

- `CHANGELOG.md` → Iteration 9 implementation and validation summary.
- `crates/app/assets/icons/chevron-up.svg` → previous-match icon for in-file find.
- `crates/app/src/assets.rs` → registers the new embedded icon asset.
- `crates/app/src/bootstrap.rs` → explicit native title/app id in window options.
- `crates/app/src/commands.rs` → find, open-link, native settings/vault-manager and zoom actions.
- `crates/app/src/find_in_file.rs` → bounded/coalescing literal/regex in-file matcher with whole-word/case handling.
- `crates/app/src/keymap.rs` → `Cmd/Ctrl+F`, Open Link, zoom and Settings bindings.
- `crates/app/src/main.rs` → find module plus native menu installation/activation.
- `crates/app/src/minimap/worker.rs` → bounded whitespace-preserving minimap segments and richer bucket selection.
- `crates/app/src/models/find_state.rs` → in-file find query/options/result/generation state.
- `crates/app/src/models/mod.rs` → find-state export.
- `crates/app/src/platform/app_menu.rs` → GPUI native application/Edit/View menu definition.
- `crates/app/src/platform/mod.rs` → native menu module export.
- `crates/app/src/ui/editor.rs` → 83-column readable-width constants/helper.
- `crates/app/src/ui/editor_block.rs` → source-to-visible hanging prefix calculation and regression coverage.
- `crates/app/src/ui/icons.rs` → rem-scaled SVG icons and chevron-up constant.
- `crates/app/src/ui/minimap.rs` → multi-segment painting and same-y collision selection.
- `crates/app/src/ui/window.rs` → readable width metric, centered toolbar, zoom application, find UI/actions, scroll restoration, task/link mouse handling, rem shell migration, minimap cadence and native action wiring.
- `crates/core/src/display_map/builder.rs` → list content/task-marker metadata populated from source.
- `crates/core/src/display_map/hit_test.rs` → `VisualBlock` fixtures updated for new metadata fields.
- `crates/core/src/display_map/model.rs` → `list_content_start` and `task_marker` source metadata on visual blocks.
- `crates/core/src/document/editor_adapter.rs` → task-checkbox mutation and shared list-prefix use.
- `crates/core/src/links.rs` → internal Markdown-link detection plus relative-first link resolution.
- `crates/core/src/markdown/projection.rs` → shared unordered/ordered/task list-prefix parser.
- `crates/core/src/session.rs` → backward-compatible persisted/bounded `ui_zoom` setting and tests.
- `crates/core/tests/editor_properties.rs` → task-toggle and parenthesized ordered-list regressions.
- `crates/core/tests/link_resolution.rs` → internal-link detection and sibling-relative resolution regressions.
- `docs/adr/0003-rem-based-application-zoom.md` → accepted zoom architecture decision.
- `docs/architecture/inkvault-minimap-iteration-9-followup.md` → minimap root-cause analysis, VS Code/Monaco comparison and bounded follow-up.
- `docs/ui/iteration-9-current-workspace.png` → supplied current workspace evidence.
- `docs/ui/iteration-9-ink-reference.png` → supplied Obsidian workspace reference.
- `docs/ui/iteration-9-list-current.png` → supplied current list-render evidence.
- `docs/ui/iteration-9-list-reference.png` → supplied Obsidian list-render reference.
- `scripts/source-audit.sh` → Iteration 9 assertions plus rem-aware updates; replaces four stale historical-PNG assertions because those PNGs were absent from the supplied Iteration 8 baseline itself.
- `docs/iteration_reports/inkvault-iteration-9-report.md` → this report, included in the result archive as requested.

## Checks

| Command | Status | Result / reason |
|---|---|---|
| `./scripts/source-audit.sh` | **passed** | `PASS=260 FAIL=0`. |
| `bash -n scripts/source-audit.sh` | **passed** | Shell syntax valid. |
| `git diff --no-index --check /mnt/data/obs_v8_baseline_cmp /mnt/data/obs_v8_work` (diagnostics inspected; diff exit status ignored) | **passed** | No whitespace-error diagnostics after cleanup. |
| XML parse of `crates/app/assets/icons/*.svg` using Python stdlib | **passed** | All 21 SVG assets parse as XML, including the new chevron. |
| `cmp` on `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` vs baseline | **passed** | All three are byte-identical to baseline. |
| `cargo fmt --all -- --check` / repo-native `cargo fmt --all --check` | **not-run** | `cargo`/`rustfmt` are not installed in the sandbox. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **not-run** | Rust toolchain/clippy unavailable. |
| `cargo test --workspace --locked` | **not-run** | Rust toolchain unavailable. |
| `cargo deny check` | **not-run** | `cargo`/`cargo-deny` unavailable. |
| `just check` | **not-run** | `just` and Rust toolchain unavailable. |
| `cargo build --workspace --release --locked` | **not-run** | Rust toolchain unavailable. |
| Native macOS UI/runtime verification | **not-run** | Sandbox is not a macOS GPUI runtime environment. |

Toolchain recovery was not possible inside this environment: `cargo`, `rustc`, `rustfmt`, `just`, and `cargo-deny` are absent, and a direct request to `https://static.rust-lang.org/...` failed DNS resolution. No native check is represented as passed.

## Exact build / run commands

From the repository root on the intended development machine:

```bash
rustup show
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
./scripts/source-audit.sh
cargo build --workspace --release --locked
cargo run -p inkvault-app --locked -- /absolute/path/to/vault
```

Repo-native aggregate gate:

```bash
just check
```

macOS package path, after the checks:

```bash
just package-macos
```

## Manual verification checklist

1. Open a long paragraph at several editor font sizes and zoom levels. Verify the centered readable measure never exceeds the 83-`ch` target and wider windows add side margins rather than widening the line indefinitely.
2. Toggle Git state so Commit/history controls appear/disappear. Verify the note title remains centered in the editor toolbar.
3. Set Minimap to **Always**, use a note containing indentation, lists, prose and fenced code, edit several lines, and verify indentation/word gaps are visible and the map refreshes within roughly 400 ms without blocking typing.
4. On macOS, launch InkVault, verify the active menu belongs to InkVault, then use **InkVault → Settings…** and **InkVault → Vault Manager…** from an active workspace.
5. Exercise `Cmd+=`, `Cmd+-`, `Cmd+0` (and Ctrl equivalents on non-macOS). Verify text, tree rows, panels, modals, hit targets and SVG icons scale together, persisted sidebar/minimap widths remain logically stable, and the editor stays anchored near the prior top line.
6. Scroll into a note, toggle reading mode twice, and verify the same source line remains at the top rather than jumping to the start.
7. Press `Cmd/Ctrl+F`; test literal search, `Aa`, `W`, `.*`, invalid regex, Enter / Shift+Enter and both chevrons. Verify matches are yellow, navigation scrolls to each source line, and Esc closes the surface.
8. Compare the supplied list sample: long unordered/task/ordered items must wrap with continuation text aligned under the first body character, not under the bullet/left edge.
9. Click a task marker, undo, redo; then test `Cmd/Ctrl+click` and `Cmd/Ctrl+Enter` on sibling-relative wikilinks/Markdown links. Verify external URLs are not treated as vault-file navigation.

## Known limitations

- Native Rust compiler/test/clippy/runtime validation is still required before calling the iteration fully green; this is the reason for `PARTIAL`.
- The new find field follows the repository's current key-driven input pattern. It does not yet implement GPUI `EntityInputHandler`, native IME composition, arbitrary caret placement/selection, or full clipboard editing inside the field. The same broader input-system gap is already called out by the handbook's remaining editor/input gate and should be addressed centrally rather than patched only in find.
- The minimap deliberately remains a bounded quad approximation, not VS Code's character/token rasterizer. It is materially closer to source structure but cannot reproduce miniature glyph shapes.
- The Settings native-menu action is hosted by the active `WorkspaceWindow`; the initial launcher/vault-manager window does not yet host the settings overlay. The Vault Manager action itself opens the existing manager from a workspace.
- Task toggling is source-range based and shares the projected list prefix rather than rendering a separate native checkbox widget. A dedicated checkbox hit sub-region can be tightened in the later editor-interaction polish pass if needed.
- No visual screenshot could be generated from the modified build in this sandbox because the GPUI/macOS app cannot be compiled/run here; the supplied before/reference screenshots are preserved as iteration evidence, not misrepresented as post-change screenshots.

## What matters for Iteration 10

The highest-value next architectural gate is to replace key-driven text-entry surfaces with the handbook-aligned GPUI input/IME contract (`EntityInputHandler` or the repository's eventual centralized equivalent), then use that same infrastructure for editor/find/rename/search composition, caret/selection and clipboard behavior. In parallel, add a repeatable native macOS visual-regression fixture for the supplied reference note so 83-column width, list hanging indents, title centering and zoom can be verified from screenshots rather than source assertions alone.
