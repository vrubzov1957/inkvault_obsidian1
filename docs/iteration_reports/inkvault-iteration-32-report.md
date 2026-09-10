# InkVault Iteration 32 Report

**Status: PARTIAL**

Iteration 32 is implemented against the tested Iteration-31 result. The supplied target telemetry
finally gives a useful boundary for the scroll problem: the sustained CPU plateau remains while the
editor caches are warm and the minimap atlas is hit-only, so another minimap/cache tweak would be the
software equivalent of kicking the thermometer. The implementation therefore moves ordinary static
wrapped text out of repeated high-level `StyledText` measured layout and into the existing retained
viewport scene. Every diagnostic present in the supplied Rust 1.98 Clippy report is also repaired in
source.

The status is **PARTIAL**, not SUCCESS, because this packaging host has no Rust 1.98/Cargo/rustfmt/
Clippy toolchain or macOS GPUI runtime. Native compilation, the requested `-D warnings` Clippy rerun,
and the post-change CPU measurement must still be run on the target Mac. No CPU percentage is claimed
without that measurement.

## Что сделано

### 1. Диагноз производительности по `perf_report.md`

The trace changes the root-cause hypothesis:

- sustained scrolling is approximately 59-60 Workspace/EditorSurface renders per second at roughly
  82-85% process CPU;
- later warm intervals keep that CPU while prepared-block, one-line shape and line-number shape
  misses are all zero;
- minimap atlas rebuilds are zero during those intervals, atlas hits match minimap frames, and the
  app-owned minimap paint scope is roughly 0.014 ms/frame;
- measured InkVault row materialization/viewport paint/Workspace build scopes account for only a
  small part of the 4-second sample, so the dominant cost is downstream GPUI high-level
  list/text-layout/prepaint/paint/compositor work.

The old `fast_shaped`/`rich` telemetry was also imprecise: a cached line was counted as fast before
checking whether it fit, and all wrapped static text fell into `rich`. Iteration 32 corrects those
labels so the next target trace reports the path actually used.

### 2. Editor hot path: retained wrapped text

The existing architecture is kept: `DisplayMap` remains projection authority, GPUI `ListState`
remains the only scroll/virtualization authority, and the Iteration-30 `ViewportScene` remains the
single paint boundary for eligible immutable rows.

The direct path is extended:

- eligible one-line text that fits keeps the existing cached `ShapedLine` path;
- eligible explicit-multiline or over-width static text is shaped with GPUI 0.2.2 `shape_text` only on
  cache miss and retains `WrappedLine` output;
- wrapped-cache identity is prepared-block identity + typography generation + exact wrap-width bits;
- the cache is bounded to 1024 entries with the same low-touch stamped-LRU policy as the existing
  editor caches;
- list materialization creates only a fixed-height placeholder that records current bounds;
- the viewport sibling canvas paints retained wrapped-line background/text pairs under one content
  mask;
- wrapped caret/hit-test mapping preserves GPUI explicit-line `len + 1` index accounting.

Dynamic caret/selection/search rows, hanging/list-prefix rows, code rows, quotes and other special
presentation remain on the existing high-level path. This is deliberate: performance work does not
get to rewrite editing semantics just because Activity Monitor looks judgmental.

### 3. Telemetry retained and refined

The special opt-in path remains:

```bash
just debug-dev /absolute/path/to/vault
```

and still uses `INKVAULT_RENDER_TELEMETRY=1`. Normal `just dev` behavior is unchanged.

New telemetry distinguishes:

- `direct_single`;
- `direct_wrapped`;
- `high_level`;
- high-level reasons: `dynamic`, `hanging`, `code`, `other`;
- wrapped-shape lookups/misses;
- `editor.wrap_shape_miss` total/average/max timing.

This makes the next trace actionable: if the direct ratio is high but CPU remains high, stop tuning
editor caches and profile GPUI layout/scene/compositor stacks; if one high-level reason dominates,
optimize only that proven fallback class.

### 4. Nexus v131 reference review

Reviewed the relevant Nexus performance history and source, especially iterations 48, 57, 58 and
118. The transferable pattern is consistent with the supplied InkVault telemetry: high-level render
functions can be cheap while GPUI list/text/layout/paint dominates at ~60 Hz; normal display frames
should use retained/direct scene data and rich rendering should be reserved for explicit complexity or
interaction.

InkVault does **not** copy Nexus terminal architecture, introduce a custom renderer, cap scroll frame
rate or create a second scroll owner. ADR-0023 records the narrower editor decision.

### 5. Supplied Rust 1.98 Clippy report repaired

Every diagnostic present in `clippy_report.md` is addressed without blanket lint suppression:

- `crates/core/src/session.rs`: Activity Rail normalization test initializes changed fields in the
  `AppSettings` struct literal instead of immediate `Default` field reassignment;
- `crates/app/src/minimap/rasterizer.rs`: test-only `Arc` import restored;
- `crates/app/src/plugins/automation/frontmatter.rs`: needless explicit lifetimes elided;
- `crates/app/src/plugins/manifest.rs`: icon/color nested `if`s collapsed and the 10-argument section
  finalizer replaced with typed draft/output parameter structs;
- `crates/app/src/plugins/read_aloud.rs`: large `SpeechBackend::Plugin` and `WorkerRequest::Queue`
  payloads boxed; `SpeechBackend` now derives `Default` with `System` as the default variant;
- `crates/app/src/plugins/tts_host.rs`: manual timeout ceiling division replaced by `div_ceil`;
- `crates/app/src/ui/window.rs`: all `SpeechBackend` construction/matching call sites adapted to the
  boxed plugin backend without changing provider behavior.

Because the supplied Clippy run stopped on those errors, a target rerun is still required to discover
whether Rust 1.98 reports any subsequent diagnostics after these are cleared.

## Изменённые/новые файлы

- `CHANGELOG.md` → Iteration-32 implementation summary and validation caveat.
- `crates/core/src/session.rs` → Clippy-clean Activity Rail test initialization.
- `crates/app/src/minimap/rasterizer.rs` → restore test-only `Arc` import reported by target compiler.
- `crates/app/src/plugins/automation/frontmatter.rs` → elide reported needless lifetimes.
- `crates/app/src/plugins/manifest.rs` → Clippy-clean validation and lower-arity section finalization.
- `crates/app/src/plugins/read_aloud.rs` → box large enum/worker variants and derive default backend.
- `crates/app/src/plugins/tts_host.rs` → use `div_ceil` for timeout seconds.
- `crates/app/src/render_telemetry.rs` → actual direct/wrapped/high-level counters, fallback reasons,
  wrapped-cache timing/miss counters.
- `crates/app/src/ui/editor_viewport_paint.rs` → retained wrapped-row scene descriptors,
  fixed-height placeholders and viewport-level wrapped-line paint.
- `crates/app/src/ui/window.rs` → bounded wrapped-text cache, GPUI wrapped shaping, direct-path
  selection, wrapped hit testing and boxed TTS-backend call-site adaptation.
- `docs/adr/0023-retained-wrapped-editor-scene.md` → accepted measured hot-path decision.
- `docs/adr/README.md` → ADR-0023 index entry.
- `docs/architecture/inkvault-iteration-32-scroll-hot-path-evidence.md` → telemetry/Nexus spike and
  target verification plan.
- `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` → §35.11 Iteration-32
  architectural amendment.
- `scripts/source-audit.sh` → Iteration-32 guards and maintenance of older source checks after the
  retained-wrapped specialization extended the relevant function ranges/invariant wording.
- `docs/iteration_reports/inkvault-iteration-32-report.md` → this report.

## Важные архитектурные решения

1. **No second scroll authority.** GPUI `ListState` remains authoritative for scroll/layout.
2. **No minimap rework from this trace.** Warm scrolling proves atlas hit-only behavior while CPU
   remains high; the minimap is not the measured sustained-scroll bottleneck.
3. **Retain GPUI text results, not a new text engine.** Wrapped text uses GPUI 0.2.2 `WrappedLine`
   output and the existing viewport paint scene.
4. **Rich fallback is explicit.** Dynamic/special rows retain the established high-level path until a
   typed telemetry reason proves the next worthwhile specialization.
5. **No frame-rate trick.** Scroll cadence is not artificially capped/debounced to make CPU numbers
   look smaller.
6. **Telemetry remains opt-in.** The diagnostic instrumentation is preserved exactly because this
   iteration was possible only after measuring instead of guessing.
7. **No new dependency.** The change uses already-pinned GPUI and existing standard-library data
   structures.

See ADR-0023 for the complete rationale and rollback boundary.

## Checks

- `bash scripts/source-audit.sh` → **failed (expected artifact limitation)** → final run: all
  Iteration-32 guards pass; repository summary is expected to be `PASS=534 FAIL=1`, with the sole
  failure being the existing bundled PT-font payload check because generated handoff archives must
  not include font binaries. This is not a source regression.
- `bash -n <all repository *.sh scripts>` → **passed**.
- `python3` + `tomllib` over repository TOML files → **passed**, 15 files.
- `python3` + PyYAML over `.github/workflows`/GitHub YAML → **passed**, 5 files.
- `python3` XML parse over repository SVG assets (excluding build/dist outputs) → **passed**, 35 files.
- merge-conflict marker scan (`<<<<<<<` / `>>>>>>>`) → **passed**.
- conservative delimiter smoke over the 9 modified Rust source files → **passed**. This is a syntax
  hygiene check only, not a Rust parser/compiler substitute.
- `cargo fmt --all -- --check` → **not-run** → Rust 1.98/rustfmt unavailable on this host.
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` → **not-run** →
  Rust 1.98/Cargo/Clippy unavailable on this host. The supplied target report was used as the exact
  repair list.
- `cargo test --workspace --all-targets --all-features --locked` → **not-run** → Rust toolchain and
  target GUI/platform prerequisites unavailable here.
- `cargo build --workspace --all-targets --all-features --locked` → **not-run** → same reason.
- target macOS `just debug-dev` before/after CPU trace → **not-run** here → requires the user's Mac,
  actual GPUI window/display stack and the same scrolling fixture.
- Instruments Time Profiler optimized-build comparison → **not-run** here → requires macOS target.

## Точные команды build/run/manual verify

Run from repository root on the target Mac with the pinned Rust 1.98 toolchain:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-targets --all-features --locked
cargo build --workspace --all-targets --all-features --locked
```

Normal development run, with telemetry disabled:

```bash
just dev /absolute/path/to/vault
```

Measured diagnostic run, preserving the Iteration-31 telemetry path:

```bash
just debug-dev /absolute/path/to/vault
```

Recommended manual performance sequence:

1. Open the same long note, same window size/theme/fonts/minimap state used for `perf_report.md`.
2. Let the app idle for 8-12 seconds.
3. Scroll rapidly up/down for 25-30 seconds.
4. Idle another 8-12 seconds.
5. Save every `[render-telemetry]` block.
6. Compare `direct_single`, `direct_wrapped`, `high_level`, the four high-level reasons and
   `wrap miss` after the first exposure.
7. Repeat in an optimized build under Instruments Time Profiler before accepting a concrete CPU
   improvement claim.

The intended functional checks are unchanged: caret/selection/search/IME, list/hanging prefixes,
code blocks, quote presentation, minimap follow and editor scrolling must remain correct while the
new direct-wrapped path is active for ordinary static text.

## Известные ограничения

- Native Rust 1.98 formatting/compile/Clippy/tests were not executable on this artifact host.
- The supplied Clippy report may expose additional diagnostics only after the reported blocking errors
  are cleared; therefore only a new target `-D warnings` run can close that gate.
- No post-change target telemetry exists yet. The implementation is evidence-driven, but the actual
  CPU delta remains unverified until the same workload is rerun.
- The retained wrapped cache is deliberately conservative. Hanging/list-prefix, code, quote and
  dynamic rows still use high-level rendering and may become the next dominant class.
- Generated handoff archives omit font binaries. Restore/retain the authoritative repo's existing
  `crates/app/assets/fonts` payloads when applying the artifact; no font source was changed here.

## Что важно следующей итерации

- First consume the new target telemetry, not another source-only theory.
- If `direct_single + direct_wrapped` dominates and CPU is still high, profile GPUI
  list/layout/prepaint/scene/compositor stacks in Instruments; do not add another editor cache.
- If `high_level` dominates, use the typed reason counters to choose exactly one fallback class for a
  correctness-preserving retained specialization.
- Re-run the full Rust 1.98 `-D warnings` Clippy command and repair any newly revealed diagnostics
  before broadening performance work.
