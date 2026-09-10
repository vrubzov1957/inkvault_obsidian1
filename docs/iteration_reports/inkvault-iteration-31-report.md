# InkVault - Iteration 31 report (target-test correction 3)

**Date:** 2026-09-10
**Status:** **PARTIAL**

The current Iteration 31 artifact was corrected in place again after target-host testing. The latest
native feedback is now a single actionable compiler warning: the old focused-window minimap
`rasterize(...)` helper became unused in production after the retained-atlas migration. It is now
private and `#[cfg(test)]` because focused rasterizer tests still use it, instead of being hidden with
`#[allow(dead_code)]`. The unresolved fast-scroll CPU problem is no longer being
approached through another speculative optimization: this correction adds an opt-in render telemetry
path and a `just debug-dev` recipe that aggregates process CPU/RSS, render cadence, row/cache activity,
paint submissions and stage timings every 3-5 seconds in the launch console. Normal `just dev` keeps
this instrumentation dormant. This artifact host still has no Rust 1.98/Cargo/rustfmt/Clippy/just or
target macOS/GPUI runtime, so native build/runtime and the warning's target-host closure remain
**not-run** here.

## Inputs and authority

| Input | Role |
|---|---|
| Previously delivered `inkvault-iteration-31-result.zip` | **Authoritative current baseline** for this same-iteration correction; it contained the retained-atlas minimap/search implementation tested by the user. |
| User target compile/runtime feedback | **Target evidence**: prior E0277/search regressions, fast-scroll CPU near 100%, and latest `dead_code` warning for `minimap/rasterizer.rs::rasterize`. |
| `obs_v30.zip` / extracted v30 baseline | Historical baseline only; not merged wholesale. |
| `nexus_v131(1).zip` / extracted Nexus v131 | **Reference only** for renderer/hot-path patterns. No Nexus source was copied into InkVault. |
| Foundation handbook + accepted ADRs | Architecture constitution. |
| Iteration 31 hot-path spike and previous reports | Same-iteration design/test history. |

## What was done

### 1. Fixed the supplied GPUI E0277 at the minimap paint boundary

The exact failing expression from the tested artifact, `fill(bounds, BG_EDITOR)`, is removed.
`BG_EDITOR` is an InkVault `ThemeColorToken`; the local theme layer converts that token to
`Rgba`/`Hsla`/`Fill`, while the GPUI 0.2.2 `fill` call in the user's diagnostic requires something
convertible to `Background`. More importantly, the custom quad was redundant: the enclosing
`editor-minimap` element already owns `.bg(BG_EDITOR)`.

The minimap canvas now paints only retained image content and the viewport overlay. A source-audit
guard explicitly rejects reintroducing `fill(bounds, BG_EDITOR)`.

### 2. Replaced the failed 256-row minimap tile cache with one content-addressed bounded atlas

The first same-iteration correction used fixed 256-visual-row image tiles. Target testing showed that
this made scrolling worse. The root cause is architectural rather than a tile-size tuning problem:
a cold tile boundary could still make scroll position trigger synchronous pixel rasterization,
allocation, `RenderImage` construction/upload and eviction inside the minimap paint path.

The final Iteration-31 minimap policy is now recorded in **ADR-0022** and implemented as follows:

- one retained minimap `RenderImage` is keyed only by immutable render identity: document/revision,
  physical width, max columns, theme generation and device scale;
- scroll/window start is explicitly **not** part of the image cache identity;
- `MinimapSnapshot::sampled_rows` is already bounded to 4096 representatives, so the interactive
  atlas stores those representatives consecutively at the existing two-device-pixel pitch and is
  bounded to at most 8192 device pixels high regardless of virtual document height;
- ordinary scroll now changes only stable follow arithmetic, clip/transform geometry and a separate
  viewport-highlight quad; it does not rasterize a new bitmap, create/upload a new image, or evict a
  scroll-keyed tile;
- the viewport marker keeps the previous correction's stable source-unit mapping and still avoids
  `ListState::bounds_for_item`, preventing opportunistically materialized virtual rows from becoming
  minimap-thumb geometry authority;
- the older bounded-window `rasterize(...)` helper has no production caller and is now compiled only
  under `#[cfg(test)]`; `rasterize_sampled_atlas(...)` is the sole production minimap raster entry point.

This follows the useful Nexus v131 pattern: expensive paint products survive scroll frames under
stable content identity, while scroll updates geometry/transform rather than expensive cache keys.

### 3. Reduced additional editor-frame bookkeeping without changing scroll/render authority

Because the previous target test proved that minimap work was not the only cost worth examining, the
same Nexus hot-path history/source was compared against InkVault's materialized editor-row path. The
following narrow recurring costs were removed without replacing GPUI virtualization:

- `editor_block_layouts` is now a capacity-retaining `Vec<EditorBlockLayout>` instead of a per-frame
  `HashMap`; like pointer rows, it only contains the small materialized viewport geometry;
- both block and pointer frame-local collections reuse capacity across `clear()`;
- common editor row IDs use GPUI tuple identity `("editor-block", line_index)` rather than formatting
  a new string for every visible row every frame;
- a row checks whether dynamic decorations intersect it before cloning selection/search state into a
  dynamic `BlockDecorations` value;
- source `Arc`, inline-image handles, viewport-scene and workspace weak handles are borrowed into the
  row renderer and cloned only where an owned callback/element actually needs them;
- editor/code font families are borrowed into row rendering and only the selected family is
  materialized for GPUI styling instead of cloning both strings per row.

The rejected Iteration-31 common-row prepaint experiment stays reverted. `DisplayMap`, GPUI
`ListState`, the prepared/shaped caches and the Iteration-30 `ViewportScene` remain authoritative.
There is no custom scroll owner, periodic repaint timer, renderer rewrite or new dependency.

### 4. Search selection now uses the editor's actual text-selection semantic color

The shared Global Search/Spotlight input behavior from the first correction is retained: mouse caret
placement/drag selection, Shift extension, platform clipboard/select/undo shortcuts, UTF-16 ranges and
IME handling still use one input subsystem.

The paint token was wrong. Both search surfaces used `BG_SELECTED`, which is intended for subtle
shell/list selected rows and can be visually indistinguishable in the classic theme. They now use
`EDITOR_SELECTION_BG`, the same semantic selection background used by editor text. The source audit
requires both search selection paint sites to use this token.

### 5. Added opt-in render telemetry instead of guessing at the remaining CPU hot path

A new `crates/app/src/render_telemetry.rs` module is initialized once at startup. It is inactive unless
`INKVAULT_RENDER_TELEMETRY` is set to a truthy value. The new repository recipe is:

```bash
just debug-dev /absolute/path/to/disposable-vault
```

The recipe sets `INKVAULT_RENDER_TELEMETRY=1`, defaults
`INKVAULT_RENDER_TELEMETRY_INTERVAL_MS=4000`, enables the existing `--diagnostics` application flag,
and launches the same `inkvault-app` package. The report interval is clamped to 3000-5000 ms.

The instrumentation records, with relaxed atomics and wall-clock scopes only while enabled:

- process CPU percentage and RSS sampled by a background reporter via `ps` on the target Mac;
- Workspace and EditorSurface render calls per interval/per second;
- materialized editor rows with static/dynamic and fast-shaped/rich splits;
- prepared-block, shaped-line and line-number lookup/miss ratios;
- total/average/max time for editor prepare/build/materialization, cache-miss shaping, pointer/static
  prepaint, viewport paint, minimap paint and atlas rebuilds;
- minimap atlas cache hits/rebuilds/generated bytes;
- InkVault-owned explicit paint submissions from the viewport batcher and minimap.

The paint counter is intentionally reported as `known_paint_ops`, not as an invented exact GPUI
primitive count: GPUI 0.2.2 does not expose its internal primitive total through this app-level API.
The important diagnostic is the gap between process CPU and measured InkVault scopes. If CPU is high
while row/prepaint/paint totals are low, the next investigation moves into GPUI layout/compositor or
invalidation cadence rather than another row/minimap cache rewrite.

The console formatting and process sampling run on a named background reporter thread, so the
3-5-second aggregate does not itself block the foreground render callback. Enabled telemetry still
adds `Instant` reads and atomics, so it is for localization; final performance numbers must still be
validated with normal release/Instruments profiling.

### 6. Earlier Iteration-31 functionality remains intact

No unrelated feature was rolled back: medium cross-paragraph TTS batching, the three-stage Read Aloud
waterfall, retry/backoff, background recording, floating traffic-light buffer state, plugin SVG/color
metadata, System/Community Activity Rail ordering, and GitHub Actions trigger/release corrections are
preserved.

## Changed / new files in this target-test correction

| Path | What and why |
|---|---|
| `crates/app/src/ui/minimap.rs` | Removed the ill-typed redundant background `fill`; replaced scroll-keyed fixed tiles with one content-addressed retained atlas; kept stable source-unit viewport marker geometry. |
| `crates/app/src/render_telemetry.rs` | New env-gated atomic telemetry aggregator/background reporter with 3-5 second console summaries and process CPU/RSS sampling. |
| `crates/app/src/main.rs` | Initializes render telemetry from environment before GPUI launch. |
| `crates/app/src/ui/editor_viewport_paint.rs` | Adds opt-in static-prepaint/viewport-paint timing plus known paint-op and painted-row counters. |
| `Justfile` | Adds `debug-dev` recipe setting render telemetry and existing diagnostics mode. |
| `crates/app/src/minimap/rasterizer.rs` | Gates the focused-window `rasterize(...)` helper behind private `#[cfg(test)]`, preserving raster tests while removing the production `dead_code` warning. |
| `crates/app/src/ui/window.rs` | Preserves prior search/hot-path fixes and adds opt-in timing/counter probes around editor preparation, row materialization, cache misses and pointer prepaint. |
| `docs/adr/0021-adaptive-read-aloud-recording-and-plugin-visuals.md` | Marks the interim fixed-tile minimap correction as rejected and points to the final rendering decision. |
| `docs/adr/0022-content-addressed-minimap-atlas-and-scroll-hot-path.md` | New accepted ADR for the final same-iteration minimap/editor hot-path policy. |
| `docs/adr/README.md` | Registers ADR-0022. |
| `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` | Replaces the superseded tile/search-color wording with the final ADR-0022 atlas and editor-selection semantics. |
| `docs/architecture/inkvault-iteration-31-editor-hot-path-spike.md` | Adds the target telemetry protocol, metric interpretation, overhead caveat and production/test gating of the unused raster path. |
| `scripts/source-audit.sh` | Extends same-iteration guards to require the debug recipe/telemetry probes and the private `#[cfg(test)]` minimap raster gate. |
| `docs/iteration_reports/inkvault-iteration-31-report.md` | This updated report. |
| `docs/build/verification.md` | Restored unchanged from the authoritative `obs_v30.zip` because it had been accidentally omitted from the previous handoff artifact and is required by the repository audit. |

## Important architecture decisions

1. **Scroll position must not key expensive minimap image creation.** The interactive overview image
   is keyed by immutable content/theme/device identity; scroll changes geometry only.
2. **Minimap remains a derived paint product.** GPUI `ListState` and editor source scroll units remain
   authoritative; the overview never owns editor scroll state.
3. **The viewport marker is a separate overlay.** Baking it into cached image pixels would invalidate
   expensive content every scroll frame.
4. **Bound memory through source sampling, not scroll-addressed image tiles.** The existing <=4096
   minimap samples bound the atlas while avoiding tile cold misses on scroll.
5. **Use semantic tokens by UI role.** `EDITOR_SELECTION_BG` is for text selection;
   `BG_SELECTED` remains a shell/list row-selection surface.
6. **Frame-local viewport geometry favors compact capacity-retaining vectors.** This matches the
   materialized-row access pattern and avoids recurring hashing without changing editor semantics.
7. **Rejected performance hypotheses stay rejected.** Neither the common-row prepaint merge nor the
   256-row minimap tile cache is retained just because it looked plausible in source review.
8. **Profile before the next renderer change.** Render telemetry is opt-in and observational; when
   disabled, probes perform only the cheap telemetry gate and create no `Instant`, atomic-update or
   reporter work. The next optimization must be selected from target telemetry/Instruments evidence.

## Checks

| Command / check | Status | Result / reason |
|---|---|---|
| `TERM=dumb bash scripts/source-audit.sh` | **passed** | **529 PASS / 0 FAIL** with the authoritative user-supplied font payloads temporarily restored for the integrity checks; binary fonts are stripped again from the handoff artifact per sandbox policy. |
| `bash -n scripts/source-audit.sh` | **passed** | Audit script syntax valid. |
| Repository shell syntax check (`bash -n` for `scripts/*.sh`) | **passed** | No Bash syntax errors in repository scripts. |
| TOML parse of root/plugin manifests with Python `tomllib` | **passed** | Manifests parsed successfully. |
| YAML parse of `.github/workflows/*.yml` | **passed** | Workflow files are valid YAML on this host. |
| Workflow policy assertions in `source-audit.sh` | **passed** | macOS release remains manual/job-scoped; normal CI remains PR/manual without a push trigger. |
| SVG/XML parse of bundled plugin/TTS icons | **passed** | Checked SVG files are well-formed XML. |
| Whitespace/artifact hygiene checks | **passed** | No temporary/original/backup files are included; generated output excludes build/cache directories. |
| Latest target warning | **source-fixed / target re-run required** | `minimap/rasterizer.rs::rasterize` had no production caller after the atlas migration; it is now private `#[cfg(test)]`, so normal builds no longer compile the helper while tests retain coverage. Native Clippy/build must confirm closure. |
| `cargo fmt --all --check` | **not-run** | `cargo`/`rustfmt` are not installed on this artifact host. |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **not-run** | Cargo/Clippy unavailable. |
| `cargo test --workspace --locked` | **not-run** | Cargo/Rust unavailable. |
| `cargo build --workspace --release --locked` | **not-run** | Cargo/Rust unavailable. |
| Bundled plugin tests and `wasm32-wasip2` builds | **not-run** | `cargo`, `just` and target toolchain unavailable here. |
| `actionlint .github/workflows/*.yml` | **not-run** | `actionlint` is not installed. |
| GPUI application smoke | **not-run** | Target macOS GPUI runtime unavailable. |
| Instruments/Activity Monitor fast-scroll profile | **not-run** | Requires the same target Mac/note/workload used for the user's ~80/~100% observations. |

Static/source checks are not represented as proof of Rust type correctness or target runtime
performance.

## Exact build / run commands

Run from the repository root on the target development Mac:

```bash
rustup toolchain install 1.98.0 --profile minimal --component rustfmt --component clippy
rustup default 1.98.0
rustup target add wasm32-wasip2 --toolchain 1.98.0

cargo metadata --format-version 1 --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
bash scripts/source-audit.sh

just --justfile plugins/markdown-cleanup/Justfile test
just --justfile plugins/markdown-cleanup/Justfile build
just --justfile plugins/read-aloud/Justfile test
just --justfile plugins/read-aloud/Justfile build

just dev /absolute/path/to/disposable-vault

# Render/CPU telemetry for the same scroll scenario (prints every ~4 seconds):
just debug-dev /absolute/path/to/disposable-vault
# Equivalent explicit form:
INKVAULT_RENDER_TELEMETRY=1 INKVAULT_RENDER_TELEMETRY_INTERVAL_MS=4000 \
  cargo run -p inkvault-app --locked -- --diagnostics /absolute/path/to/disposable-vault

# or normal direct launch without telemetry:
cargo run -p inkvault-app --locked -- /absolute/path/to/disposable-vault
```

Release/profile path:

```bash
cargo build --workspace --release --locked
just build-release
just package-macos
```

If installed:

```bash
actionlint .github/workflows/*.yml
```

## Manual verification on the target Mac

1. Run `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` and confirm the
   previous `minimap/rasterizer.rs::rasterize` `dead_code` warning is gone without an allow attribute.
2. Run `just debug-dev /absolute/path/to/the/same-test-vault`, reproduce fast bidirectional scrolling
   for at least 20-30 seconds, and keep the complete `[render-telemetry]` console blocks. Capture one
   idle 8-12 second period before scrolling and one idle period after it so frame cadence can be
   distinguished from baseline timers.
3. For the high-CPU interval compare `editor_surface_frames/s`, materialized rows/editor-frame,
   prepare/shape/number miss ratios and the top timing stages. Repeated `minimap_atlas_rebuild` during
   pure scrolling is a bug; it should normally remain zero after the initial identity build.
4. If process CPU stays near 100% while measured row/prepaint/viewport/minimap totals stay small,
   capture the same interval in Instruments Time Profiler. That evidence points outside the currently
   instrumented InkVault stages, most likely GPUI layout/compositor/invalidation work, and should gate
   the next renderer change.
5. Re-smoke minimap marker continuity, search selection/caret/shortcuts, editor caret/selection,
   wrapped/code/image rows and earlier Iteration-31 TTS/Activity Rail functionality; telemetry must
   not change behavior when the environment variable is absent.

## Known limitations

- Native Rust format/type/Clippy/test/build checks could not be executed in this environment.
- The prior E0277 fix and this correction still require the target Rust/GPUI build to close the native compile gate.
- A specific post-fix CPU percentage is unknown here. `debug-dev` is intended to localize the remaining work; the next performance change must be selected from its target output and/or Instruments self-time stacks.
- A very large document uses the existing bounded minimap sampling and therefore compresses more
  source rows into each atlas representative. This is an intentional overview/detail trade-off for
  bounded memory and scroll-stable rendering.
- Frame-local block-layout lookup is linear over the materialized viewport. That is intentional while
  the set remains small; profiling, not theoretical asymptotics, should gate any further structure
  change.
- Search input remains a single-line search control, not a general multiline editor.
- All earlier Iteration-31 recording/provider limitations documented in ADR-0021 remain unchanged.
- Sandbox handoff policy does not permit redistributing binary font files. The result ZIP therefore
  omits the unchanged `crates/app/assets/fonts/**/*.ttf` binaries; restore those exact files from the
  authoritative prior InkVault baseline before running Cargo, because `assets.rs` embeds them at
  compile time. No font source/configuration was changed by this correction.

## What is important for the next iteration

- Treat this as **Iteration 31**, not a new baseline number, until target compile/search/minimap/CPU
  verification is complete.
- Preserve ADR-0022's content-addressed minimap rule unless target Instruments evidence disproves it.
- The most useful next evidence is the full console output from one `just debug-dev` idle/fast-scroll/idle run, plus any native Clippy/build diagnostic. Instruments is the second step if process CPU is not explained by the new stage timings.
