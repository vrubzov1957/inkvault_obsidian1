# InkVault — Iteration 14 report

**Status: PARTIAL**  
**Date:** 2026-09-05  
**Baseline/current:** saved `inkvault-iteration-13-result.zip` from the previous iteration  
**Architecture authority:** `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` plus accepted ADRs and the existing minimap/Live Preview ownership decisions.  
**Field evidence:** user-supplied `obs-12.png` (external test evidence; intentionally not copied into the repo as an acceptance dependency).

`PARTIAL` is deliberate. The requested source-level changes are implemented and structural/source checks are green, but this Linux artifact environment has no Rust toolchain and is not a macOS/GPUI runtime. Rust type checking, formatting, clippy, unit/integration tests, native rendering, scrollbar interaction and minimap FPS/visual fidelity therefore remain `not-run` rather than being overstated as passed.

## What was done

### 1. Minimap now follows the editor's visible projection

The remaining field defect was not in the raster blit itself. The minimap worker still independently classified raw Markdown source, while the editor renders `DisplayMap` Live Preview. That let minimap colors/segments describe syntax that was hidden or transformed on screen.

Iteration 14 changes the minimap snapshot boundary:

- snapshot generation now consumes `build_display_map(...)` and `VisualRun` data instead of raw-line Markdown classification;
- hidden Markdown runs and inactive code fences produce no ink;
- visible replacement tokens and inline style classes follow the same projection semantics as the editor;
- H1/body remain normal text, H2/H3/link use the same link color family as `editor_block::color`, strong/emphasis/strike use accent, code uses code color, quote/dim use muted;
- horizontal rules are represented as the visible divider rather than raw marker characters;
- the projection is deliberately non-revealed (`reveal_line = usize::MAX`) so moving the caret does not cause whole-minimap churn.

This removes the duplicate raw-source classifier that produced false visual regions in the supplied `obs-12` field test.

### 2. Minimap geometry is now projected visual rows, including the 83ch readable measure

`MinimapSnapshot` now stores projected visual-row geometry separately from source-line navigation ranges.

- `visual_row_count`, `visual_row_start` and `visual_row_end` drive minimap y placement;
- long visible source lines wrap into multiple minimap rows;
- the worker's effective width is clamped to the editor's existing `EDITOR_READABLE_COLUMNS = 83`;
- heading rows receive a smaller logical column budget consistent with their larger editor font size;
- wrapped list continuations retain the visible hanging indent;
- source↔visual mapping helpers keep click/drag navigation available after bounded sampling;
- the 4096-row worker bound and coalescing behavior remain intact.

Short documents still use the Iteration 13 fixed two-device-pixel pitch from the top. Only projected documents taller than the bitmap are compressed.

### 3. Minimap texture is more text-like without undoing the image-backed architecture

The Iteration 12 `RenderImage` design remains the performance boundary: a revision/device-size keyed bitmap is rasterized once and reused during scrolling.

Instead of solid word/run bars, visible characters now create tiny deterministic two-pixel cell patterns. Whitespace stays background. This gives the overview local text density/shape variation without reintroducing GPUI text shaping or thousands of paint primitives in the scroll hot path.

This is intentionally not claimed to be pixel-identical to VS Code's font-derived minimap glyph atlas. Current VS Code minimap sources were rechecked and still support the same high-level split: editor/view-line geometry plus cached/downsampled character rendering. A real once-per-font/scale glyph atlas remains a measured follow-up if native visual evidence still shows synthetic texture after this projection fix.

### 4. Minimap viewport highlight and editor scrollbar are now independent

The previous implementation still allowed these two affordances to share state/model assumptions. They now have distinct ownership:

**Minimap viewport highlight**

- uses projected visual-row ratios from `MinimapSnapshot`;
- is painted as a separate cheap overlay over the cached minimap image;
- uses a small minimap-specific minimum instead of the editor scrollbar's minimum thumb size;
- minimap drag no longer enters/exits `ListState` scrollbar drag state.

**Editor scrollbar**

- no longer reads `MinimapSnapshot`, `visual_row_count` or minimap navigation ratios;
- uses the virtual editor list's stable logical item extent plus a fixed viewport-row estimate;
- no longer derives thumb fraction from whichever variable-height rows GPUI happens to have measured at that moment;
- drag target calculation stays in the scrollbar's own logical list coordinate model.

This removes the model coupling and addresses the reported random thumb-height changes caused by incremental virtual-list measurement.

### 5. Intentionally deleted historical screenshots are no longer static-test requirements

Iteration 13 had converted missing historical PNG checks into proxy/report-reference assertions. The user clarified that those images were intentionally deleted and should no longer be requirements.

Iteration 14 removes those historical image assertions from `scripts/source-audit.sh` entirely. The source audit contains no current `docs/ui/*.png`/Iteration-10 screenshot requirement and does not fabricate replacement evidence.

### 6. Reported native warnings cleaned up

- Removed the unused `MinimapSegmentKind` public re-export from `crates/app/src/minimap/mod.rs`.
- Removed the unused GPUI `Window` import from `crates/app/src/ui/minimap.rs`.

No warning suppressions were added.

## Changed / new files

| Path | What / why |
|---|---|
| `crates/app/src/minimap/mod.rs` | Removes the stale/unused `MinimapSegmentKind` re-export; keeps public minimap surface minimal. |
| `crates/app/src/minimap/model.rs` | Replaces source-segment rows with visible character cells and source + projected visual-row geometry/mapping helpers. |
| `crates/app/src/minimap/worker.rs` | Builds snapshots from `DisplayMap`, applies the editor-readable width/wrapping model, preserves hanging indents, hidden projection semantics and bounded geometric sampling. |
| `crates/app/src/minimap/rasterizer.rs` | Rasterizes projected visual rows and tiny per-character patterns while retaining one bounded BGRA bitmap per accepted revision/device size. |
| `crates/app/src/ui/minimap.rs` | Uses the visible editor palette, removes unused `Window`, and keeps viewport highlight separate from the cached content image with minimap-specific geometry. |
| `crates/app/src/ui/window.rs` | Clamps minimap work to 83ch, maps minimap viewport/navigation through projected rows, separates minimap drag from scrollbar drag, and stabilizes editor scrollbar geometry independently of measured-row churn/minimap state. |
| `scripts/source-audit.sh` | Removes obsolete historical image expectations; updates minimap invariants and adds Iteration 14 projection/scrollbar/warning guards. |
| `docs/architecture/inkvault-iteration-14-minimap-scroll-model.md` | Records root cause, ownership boundaries, trade-offs, primary-source direction and native acceptance gate. |
| `docs/build/verification.md` | Adds exact Iteration 14 native commands and an interactive visual/scroll/performance regression matrix. |
| `CHANGELOG.md` | Records Iteration 14 behavior and verification boundary. |
| `docs/iteration_reports/inkvault-iteration-14-report.md` | This report, bundled in the deliverable repo. |

No root dependency manifest, lockfile, toolchain pin, `Justfile`, `deny.toml`, or app-crate dependency manifest changed.

## Important architecture decisions

1. **`DisplayMap` is the minimap content authority.** Live Preview already owns hidden markers, replacements and visible text styles; the minimap must not maintain a second Markdown interpretation.
2. **Projected visual rows, not raw source lines, own minimap y geometry.** Source lines remain only the navigation bridge back to the editor.
3. **Keep the cached raster architecture.** The fidelity fix changes snapshot semantics/raster cells; it does not restore thousands of GPUI quads or per-frame shaping.
4. **Do not make caret reveal part of minimap revision identity.** The minimap uses a stable non-revealed projection so cursor movement stays cheap.
5. **Scrollbar and minimap are separate navigation systems.** The scrollbar does not consume minimap state; the minimap highlight does not use scrollbar thumb geometry or drag state.
6. **Stable scrollbar extent beats incrementally changing pseudo-precision.** Until InkVault owns a stable full-document pixel-height model, logical-list extent is a deliberate approximation that avoids GPUI measurement-driven thumb-height oscillation.
7. **No new ADR.** This iteration corrects implementation inside established Live Preview, virtualization and image-backed minimap boundaries rather than changing the architectural constitution.
8. **No resurrected screenshots.** Intentionally deleted historical UI images are not silently reintroduced just to satisfy static tests.

## Checks

| Command / check | Status | Result / reason |
|---|---|---|
| `./scripts/source-audit.sh` on saved Iteration 13 baseline | **passed** | `PASS=312 FAIL=0`; establishes the current baseline before Iteration 14 changes. |
| `bash -n scripts/source-audit.sh` | **passed** | Shell syntax valid after removing stale image checks and adding Iteration 14 guards. |
| `./scripts/source-audit.sh` on final source tree | **passed** | `PASS=315 FAIL=0` after Iteration 14 architecture/report guards were bundled. |
| Auxiliary comment/string-aware delimiter scan of all six changed Rust files | **passed** | Balanced delimiters/strings/comments; structural aid only, not a Rust parser/compiler. |
| Trailing-whitespace scan of changed Rust/source-audit files | **passed** | No trailing whitespace in changed code/audit files. |
| `rg` for historical PNG requirements inside `scripts/source-audit.sh` | **passed** | No Iteration-10/docs-ui image-file requirement remains. |
| `cmp` against Iteration 13: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `Justfile`, `deny.toml`, `crates/app/Cargo.toml` | **passed** | All byte-identical to the baseline/current. |
| `cargo fmt --all --check` | **not-run** | `cargo`/`rustfmt` unavailable in this environment. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **not-run** | `cargo`/Rust toolchain unavailable; warning cleanup therefore requires native confirmation. |
| `cargo test --workspace --locked` | **not-run** | `cargo`/Rust toolchain unavailable. |
| `cargo deny check` | **not-run** | `cargo-deny` unavailable. |
| `cargo build --workspace --release --locked` | **not-run** | `cargo`/Rust toolchain unavailable. |
| `just check` | **not-run** | `just` and Rust toolchain unavailable. |
| Native macOS `obs-12` visual comparison | **not-run** | No macOS/GPUI target runtime in the artifact environment. |
| Native scrollbar drag/constant-thumb acceptance | **not-run** | Requires real GPUI virtual-list measurement/interaction. |
| Minimap Off/Always FPS/frame-time profile | **not-run** | Requires native window/renderer profiling. |
| Repository packaging + `unzip -t` + forbidden-artifact scan | **passed** | Full repo packaged; `docs/build` retained as committed documentation, while generated build/cache/secret/log patterns are excluded; archive integrity is clean. |

Tool discovery in this sandbox reports `cargo`, `rustc`, `rustfmt`, `rustup`, `just`, and `cargo-deny` all missing.

## Exact build / run / manual verification commands

Run from the repository root on macOS with the pinned Rust 1.98.0 toolchain:

```bash
rustup show
cargo metadata --format-version 1 --locked
cargo tree -d --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
./scripts/source-audit.sh
cargo build --workspace --release --locked
just check
just package-macos
```

Run against a disposable vault:

```bash
RUST_BACKTRACE=1 cargo run -p inkvault-app --locked -- /absolute/path/to/disposable-vault
# or through the repo-native recipe:
just dev /absolute/path/to/disposable-vault
```

Manual acceptance sequence:

1. Reopen/paste the note shown in `obs-12.png`. Compare visible Live Preview and minimap: blank bands, colored spans and line lengths must correspond; hidden Markdown syntax must not create standalone minimap color rows.
2. Create ordinary body text longer than the 83ch readable measure. One logical source line must occupy multiple minimap visual rows and preserve whitespace/text density.
3. Exercise H1/H2/H3, strong/emphasis/strike/link, list hanging wraps, horizontal rules and fenced code. Hidden fences remain blank; code body and visible inline styles use the matching editor palette family.
4. Scroll a long note normally. The minimap viewport highlight and far-right scrollbar must remain visibly and behaviorally separate; their y/height need not coincide.
5. Drag the minimap, then the scrollbar. Minimap drag must not acquire scrollbar drag state; scrollbar drag must use its own logical track progress.
6. Without resizing/editing/changing zoom, scroll top → middle → bottom while watching the far-right thumb. Its height must remain constant. Repeat on large wrapped paragraphs/headings/code blocks.
7. Resize, change editor font size/zoom and change document length; thumb height may then change because the actual geometry contract changed.
8. Profile the same long note with Minimap Off and Always, both steady-state scrolling and an edit burst. The base minimap texture should be reused while only the viewport overlay moves during scroll.
9. Confirm `cargo clippy ... -D warnings` no longer emits the two supplied minimap unused-import warnings.
10. Run source audit with the old Iteration 10 image files absent. It must stay green.

## Known limitations

- The minimap now uses the same visible projection and 83ch container budget, but it does **not** shape every off-screen block with GPUI. Exact proportional-glyph/kerning wrap points can still differ by a character from native text layout. Full-document synchronous shaping was deliberately rejected because it would undermine virtualization/performance.
- The new two-pixel character patterns are an inexpensive text texture, not VS Code's true font-derived/downsampled glyph atlas. If the next native screenshot still looks materially synthetic after the false-color/wrap fix, the appropriate next spike is a once-per-font/scale atlas, not per-frame text rendering.
- The stable scrollbar uses logical virtual-list extent rather than a fully known pixel extent. This fixes random thumb-height oscillation, but very heterogeneous row heights can make scrollbar progress an approximation. A future exact solution should introduce a stable document-height estimator/cumulative layout model rather than reading GPUI's partially measured row set.
- Native compile/type correctness is not established in this environment despite structural source checks.

## What matters next iteration

1. First run the exact native matrix above and retain one fresh screenshot matching the `obs-12` scenario plus a short screen recording of minimap-vs-scrollbar dragging.
2. Capture a frame-time profile before expanding minimap fidelity further. If the projection/cell worker is cheap and only glyph texture remains visibly unlike VS Code, implement the already-researched once-per-font/scale character atlas as a narrow measured spike.
3. If scrollbar progress is visibly inaccurate on notes dominated by very tall wrapped rows, solve it with a stable cumulative editor-height model; do not reconnect scrollbar geometry to `MinimapSnapshot` or GPUI's incrementally measured maximum.
