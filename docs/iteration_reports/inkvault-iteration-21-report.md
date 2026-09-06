# InkVault Iteration 21 Report — scroll shaping and gutter correction

**Date:** 2026-09-06
**Iteration:** 21 (second CPU/gutter correction pass, same iteration)
**Status: PARTIAL**

## Input roles / baseline

- **Implementation baseline:** latest supplied/generated `inkvault-iteration-21-result.zip` from the preceding Iteration 21 CPU correction. This is the only repository state modified in this pass.
- **Regression evidence:** `changes21.patch.md`, used to understand what changed since the low-CPU pre-Iteration-21 state. It was not applied or reversed into the repository.
- **Reference only:** `nexus_v130(1).zip`, inspected for GPUI large-list/render hot-path decisions. No Nexus code was copied or merged.
- **Architecture authority:** `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`, accepted ADRs, and the existing InkVault render-performance notes.

After the first Iteration 21 CPU correction, target feedback improved ordinary intensive editor scrolling from roughly **200% CPU to 70–80%**, while the Nexus reference reaches roughly **30–40% peaks** on its comparable intensive scrolling fixture. This pass therefore targets the remaining downstream visible-row shaping/layout work rather than reworking the already-corrected root invalidation boundary.

## Что сделано

1. **Локализован оставшийся scroll hot path.** The first correction cached `PreparedBlock`, but every materialized static row still cloned text/highlights, rebuilt `StyledText`, called `.layout()`, and paid GPUI shaping/layout again. A prepared semantic row was therefore not a prepared paint payload.
2. **Добавлен bounded `ShapedLine` cache для безопасного fast path.** Eligible static, single-line rows are shaped once with GPUI `WindowTextSystem::shape_line` and reused as `Arc<ShapedLine>`. Cache is bounded to **1024** entries and generation-keyed by the prepared-row identity plus typography generation.
3. **Cached rows рисуются напрямую через GPUI canvas.** The fast path calls `ShapedLine::paint_background` and `ShapedLine::paint`, avoiding repeated `StyledText` element/layout construction for unchanged visible rows.
4. **Rich text path сохранён там, где он нужен.** Caret, selection, search highlights, wrapped rows, quotes, hanging-prefix/list geometry, images, rules, blank/hidden rows and any highlight using unsupported `fade_out` bypass the shaped cache and use the existing `StyledText`/`TextLayout` path. This preserves variable-height Markdown behavior and prevents stale interaction geometry.
5. **Hit-testing/caret geometry remain exact for cached lines.** `EditorTextLayout` now abstracts either the original rich `TextLayout` or a cached shaped-line layout. The shaped variant uses GPUI `LineLayout` index/x methods plus the actual canvas bounds, so pointer-to-source and caret placement do not require a second editor model.
6. **Prepared-row cache policy aligned with the measured hot path.** The static prepared cache grows from **512 → 2048** entries. Below the hard limit, hits are hash lookup + `Arc` clone without LRU queue maintenance; recency bookkeeping is needed only once the cache is at capacity. Maintenance remains insertion/mutation-driven instead of frame-driven.
7. **Editor overdraw reduced from 192 px to 96 px.** This lowers rows materialized solely outside the viewport while retaining bounded prefetch for smooth wheel/trackpad scrolling.
8. **No O(document) sizing scan was introduced.** Gutter sizing uses the already-available `source_line_count` only as a safe digit upper bound; editor scroll prelude does not iterate all `DisplayMap::blocks` per frame.
9. **Outer line-number semantics corrected.** New `VisualBlock::gutter_line_number` is assigned **after the final projection exists**. An ordinary visual block consumes one outer ordinal; an entire fenced code block consumes one outer ordinal on its opening row. Code-body rows display only their local `1..N`; the closing fence is unnumbered. Thus an outer sequence like `71`, code local `1, 2`, then `72` is preserved instead of jumping to `74`.
10. **Reading mode numbering no longer develops gaps.** Because gutter ordinals are assigned over final `VisualBlock`s rather than raw physical source lines, collapsed CommonMark reading blocks do not skip external display ordinals.
11. **Narrow-window gutter clearance fixed without changing the wide editor geometry.** Line numbers remain an absolute decoration outside the readable column. When numbers are enabled, only the row's minimum horizontal padding is raised enough to clear the gutter; the existing 83-column max width remains authoritative. As the window narrows, the text column therefore begins shrinking/wrapping slightly earlier instead of overlapping the file tree/gutter digits.
12. **Nexus reference was applied selectively.** InkVault adopts the relevant principles demonstrated in Nexus Iterations 50/51/54: bounded resident caches, cheap below-limit hits, event-driven cache maintenance, small viewport overdraw, and a second shaped-text cache with direct paint for eligible rows. Nexus' terminal-specific glyph-atlas/full-scene renderer is intentionally not copied into the Markdown editor.

## Изменённые / новые файлы

- `crates/app/src/ui/window.rs` → bounded shaped-line cache, direct GPUI canvas paint, rich/shaped layout abstraction, cache policy changes, reduced overdraw, narrow-window gutter padding and corrected display of outer/local numbers.
- `crates/app/src/ui/editor_block.rs` → test fixtures updated for the new final-projection gutter ordinal metadata.
- `crates/core/src/display_map/model.rs` → added `VisualBlock::gutter_line_number`, distinct from physical `line_index` and fenced-code-local `code_line_number`.
- `crates/core/src/display_map/builder.rs` → outer gutter ordinals assigned after final visual projection; fenced code consumes one outer ordinal.
- `crates/core/src/display_map/hit_test.rs` → fixtures updated for the new gutter metadata.
- `crates/core/tests/display_map_golden.rs` → regressions for `71 → code 1..N → 72` semantics and Reading-mode gap-free visual ordinals.
- `scripts/source-audit.sh` → guards shaped cache/direct paint, cache limits/maintenance, 96 px editor overdraw, final-projection numbering, narrow-window padding and absence of a whole-projection sizing scan in the scroll prelude.
- `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` → clarifies visual-block gutter semantics and the bounded shaped-line fast path while preserving one editor/document/scroll authority.
- `docs/architecture/inkvault-iteration-21-editor-transform-note.md` → records the second target measurement, Nexus comparison and the shaping-specific correction.
- `CHANGELOG.md` → records this Iteration 21 correction pass.
- `docs/iteration_reports/inkvault-iteration-21-report.md` → this updated report; an identical standalone copy is delivered beside the ZIP.

No new dependencies, WIT/SDK ABI changes, settings schema migration, plugin-authority changes, or second editor/scroll model were introduced.

## Важные архитектурные решения

### 1. Prepared model cache is not a shaping cache

The 70–80% target result after isolating `EditorSurface` is useful evidence: root invalidation was real, but not the only cost. The remaining common path was downstream row payload construction and shaping. Therefore the next compatible step is a bounded shaped-payload cache, not another root cache or artificial frame cap.

### 2. Fast path is deliberately narrow

Only static, single-line, already-prepared rows may use cached `ShapedLine`. Interactive or variable-height rows remain on the canonical rich layout path. This keeps `DisplayMap`, document source, source hit-testing, selection and caret authority unchanged.

### 3. Cache maintenance must not scale with frame rate

Following the relevant Nexus evidence, stable scrolling must not scan the entire resident cache or update an LRU queue on every hit. Below capacity a hit is intentionally cheap; bounded eviction work is paid only when insertions exceed the hard limit.

### 4. Do not copy Nexus terminal renderer wholesale

Nexus can use more aggressive fixed-row terminal scene/glyph techniques because its rendering problem differs from Markdown. InkVault needs wrapping, mixed block heights, images, source-offset hit-testing and editing decorations. This pass uses only the reusable GPUI optimization seam: cache shaping for rows whose geometry is safe and directly paint those rows.

### 5. Outer gutter numbering is presentation identity, not physical source identity

`VisualBlock::line_index` remains the physical-source/navigation identity. `gutter_line_number` is presentation metadata assigned only after projection. This avoids conflating navigation anchors with the product requirement that a fenced block visually count as one outer block.

### 6. Narrow-window clearance may affect only the minimum width behavior

Line numbers remain absolute and never consume the normal 83-column readable width. Additional horizontal padding is conditional on the gutter and matters only when the window is narrow enough to need it; on wide windows the existing centered readable column is unchanged.

## Checks

| Команда | Статус | Причина / результат |
|---|---|---|
| `bash -n scripts/source-audit.sh` | passed | shell syntax корректен |
| `bash scripts/source-audit.sh` | passed | **400 PASS / 0 FAIL** on the working repository |
| parse repo `*.toml` with Python `tomllib` | pending packaging gate | repeated before delivery |
| parse repo `*.json` with Python `json` | pending packaging gate | repeated before delivery |
| `bash -n` for repo shell scripts | pending packaging gate | repeated before delivery |
| `git diff --no-index --check <baseline> <worktree>` | pending packaging gate | whitespace diagnostics checked before delivery |
| `unzip -t /mnt/data/inkvault-iteration-21-result.zip` | pending packaging gate | final artifact gate |
| extract result ZIP + `bash scripts/source-audit.sh` | pending packaging gate | final artifact gate |
| `cargo fmt --all --check` | not-run | `cargo` / `rustfmt` absent in artifact environment |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | not-run | `cargo` / `clippy` absent |
| `cargo test --workspace --locked` | not-run | `cargo` / `rustc` absent |
| `just --justfile plugins/markdown-cleanup/Justfile test` | not-run | `just` and Rust toolchain absent |
| `just --justfile plugins/markdown-cleanup/Justfile build` | not-run | `just` and Rust toolchain absent |
| `cargo build --workspace --release --locked` | not-run | `cargo` / `rustc` absent |
| macOS release run + Instruments CPU comparison | not-run | target GPUI/macOS runtime and profiler unavailable here |

## Точные команды build / run / manual verify

On the target Mac with repo-pinned Rust `1.98.0`:

```bash
rustup show
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
bash scripts/source-audit.sh
just --justfile plugins/markdown-cleanup/Justfile test
just --justfile plugins/markdown-cleanup/Justfile build
cargo build --workspace --release --locked
RUST_LOG=inkvault::plugins=debug cargo run -p inkvault-app --release --locked -- /absolute/path/to/test-vault
```

### Manual line-number verification

1. Open a note containing ordinary rows around a fenced block, e.g. outer row 71, a two-line fenced code block, then the next normal row.
2. With Line numbers enabled, verify the opening/code block consumes one outer number; body rows show only local `1`, `2`; the next normal outer row is `72`, not `74`.
3. Repeat in Reading mode with a multi-source-line paragraph before the code block. Visible outer ordinals must remain consecutive over visual blocks.
4. Resize the window from wide to narrow with the file tree visible. The 83-column wide layout must not move; once narrow, the text column should shrink/wrap earlier and leave the gutter digits clear instead of touching/overlapping the tree.
5. Toggle Line numbers Off/On and confirm the main content max-width/centering is unchanged on a sufficiently wide window.

### Performance A/B

1. Use the same long Markdown fixture, release profile, font/zoom/theme, window size, Reading mode and minimap setting as the 70–80% measurement.
2. Warm the document by traversing the same region once, then scroll intensively back and forth for 15–30 seconds.
3. Compare the previous Iteration 21 result with this result in Activity Monitor and Instruments Time Profiler.
4. In the new build, repeated movement through already visited static single-line rows should be dominated by shaped-cache hits rather than repeated `StyledText::layout` / text shaping.
5. Repeat with selection/search/caret-heavy and wrapped Markdown; these intentionally use the rich path and must remain visually and interactively correct even if they cost more than static rows.
6. Verify editor minimap and scrollbar still track the single `editor_list` scroll authority without lag or feedback loops.

## Известные ограничения

- **The CPU target is not empirically closed in this artifact environment.** The correction is based on the user's target measurement, the actual InkVault hot path and the supplied Nexus reference, but the new percentage must be measured on the same Mac/release fixture.
- The shaped fast path intentionally excludes wrapping and interactive rows. A document dominated by long wrapped paragraphs, active selection/search highlights, or other rich rows can therefore spend more time in GPUI layout than a mostly static single-line fixture.
- The first visit to an uncached static row still performs shaping; the gain is primarily warm/repeated scrolling within the bounded resident window. This matches the observed cold-versus-warm distinction in the Nexus reference.
- Cache sizes (**2048 prepared / 1024 shaped**) are bounded engineering defaults, not claimed universal optima. They should only be retuned from target telemetry/profile evidence, not by increasing them indefinitely.
- Native Rust compiler/lint/test gates are not available here; any compiler/API correction discovered on the target host should remain narrow and preserve the same authority boundaries.

## Что важно следующей итерации / следующего target gate

1. Run `fmt`, `clippy -D warnings`, workspace tests and the release build on the pinned target toolchain before judging performance.
2. Record the exact same scroll fixture in Instruments. If CPU remains materially above ~40%, distinguish **cold shaping misses** from **rich/wrapped-row layout** and **minimap/scrollbar painting** before changing architecture again.
3. Do not introduce a full custom Markdown renderer or second layout model unless profiling shows GPUI rich-text layout itself is the dominant irreducible cost and a separate ADR/migration is justified.
