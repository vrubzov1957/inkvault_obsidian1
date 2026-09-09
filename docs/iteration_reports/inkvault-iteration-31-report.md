# InkVault - Iteration 31 report (target-test correction 2)

**Date:** 2026-09-10
**Status:** **PARTIAL**

The current Iteration 31 artifact was corrected in place after the next target-host test. The supplied
native compiler diagnostic and the reported runtime regressions are treated as authoritative evidence
against the previous artifact: it did not compile because the minimap passed a semantic theme token
directly to GPUI `fill`, search selection state was effectively invisible, and the interim minimap
tile optimization made the fast-scroll CPU observation worse (about 80% -> about 100% on the user's
Mac). This correction removes those causes and replaces the scroll-addressed minimap cache with a
content-addressed retained atlas, but this host still has no Rust 1.98/Cargo/rustfmt/Clippy/just or
target macOS/GPUI runtime. Therefore native type-check/build/runtime and the actual post-fix CPU
percentage remain **not-run** here; no 30-40% or other CPU result is claimed from source inspection.

## Inputs and authority

| Input | Role |
|---|---|
| Previously delivered `inkvault-iteration-31-result.zip` | **Authoritative current baseline** for this same-iteration correction; it contained the fixed-tile minimap/search implementation tested by the user. |
| User target compile/runtime feedback | **Target evidence**: GPUI E0277 at minimap background fill, invisible search selection, and fast-scroll CPU worsening to ~100%. |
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
- the older bounded-window `rasterize(...)` helper remains for focused tests/future non-interactive
  use; the interactive scroll path uses `rasterize_sampled_atlas(...)` instead.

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

### 5. Earlier Iteration-31 functionality remains intact

No unrelated feature was rolled back: medium cross-paragraph TTS batching, the three-stage Read Aloud
waterfall, retry/backoff, background recording, floating traffic-light buffer state, plugin SVG/color
metadata, System/Community Activity Rail ordering, and GitHub Actions trigger/release corrections are
preserved.

## Changed / new files in this target-test correction

| Path | What and why |
|---|---|
| `crates/app/src/ui/minimap.rs` | Removed the ill-typed redundant background `fill`; replaced scroll-keyed fixed tiles with one content-addressed retained atlas; kept stable source-unit viewport marker geometry. |
| `crates/app/src/minimap/rasterizer.rs` | Added bounded sampled-atlas rasterization and focused atlas test; retained bounded range rasterizer for non-interactive/test use. |
| `crates/app/src/ui/window.rs` | Search selection now uses `EDITOR_SELECTION_BG`; frame-local block geometry uses `Vec`; tuple row IDs and deferred/borrowed row-invariant state reduce recurring scroll-frame work. |
| `docs/adr/0021-adaptive-read-aloud-recording-and-plugin-visuals.md` | Marks the interim fixed-tile minimap correction as rejected and points to the final rendering decision. |
| `docs/adr/0022-content-addressed-minimap-atlas-and-scroll-hot-path.md` | New accepted ADR for the final same-iteration minimap/editor hot-path policy. |
| `docs/adr/README.md` | Registers ADR-0022. |
| `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` | Replaces the superseded tile/search-color wording with the final ADR-0022 atlas and editor-selection semantics. |
| `docs/architecture/inkvault-iteration-31-editor-hot-path-spike.md` | Records both failed hypotheses, target evidence, Nexus comparison, final retained-atlas decision and required target verification. |
| `scripts/source-audit.sh` | Guards the final minimap cache identity, no scroll raster/tile path, search selection token, compact frame-local editor bookkeeping and ADR/handbook state. |
| `docs/iteration_reports/inkvault-iteration-31-report.md` | This updated report. |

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

## Checks

| Command / check | Status | Result / reason |
|---|---|---|
| `TERM=dumb bash scripts/source-audit.sh` | **passed** | **528 PASS / 0 FAIL** after the final ADR/hot-path changes. |
| `bash -n scripts/source-audit.sh` | **passed** | Audit script syntax valid. |
| Repository shell syntax check (`bash -n` for `scripts/*.sh`) | **passed** | No Bash syntax errors in repository scripts. |
| TOML parse of root/plugin manifests with Python `tomllib` | **passed** | Manifests parsed successfully. |
| YAML parse of `.github/workflows/*.yml` | **passed** | Workflow files are valid YAML on this host. |
| Workflow policy assertions in `source-audit.sh` | **passed** | macOS release remains manual/job-scoped; normal CI remains PR/manual without a push trigger. |
| SVG/XML parse of bundled plugin/TTS icons | **passed** | Checked SVG files are well-formed XML. |
| Whitespace/artifact hygiene checks | **passed** | No temporary `.before-fix2`/`.orig`/backup files are included; generated output excludes build/cache directories. |
| User's previous `just dev` compile | **failed on previous artifact** | Supplied target diagnostic: GPUI E0277 at `fill(bounds, BG_EDITOR)`. The offending expression is removed in this correction, but native recompilation is still required. |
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
# or directly:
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

1. Run `just dev ...` first. The previous `Background: From<ThemeColorToken>` E0277 at
   `ui/minimap.rs` must be gone.
2. In both Global Search and Spotlight, drag/Shift-select text and verify a clearly visible blue-ish
   classic-theme selection background. Recheck mouse caret placement, Shift+arrows, Cmd+A/C/X/V/Z,
   redo and IME so the color fix does not mask an input regression.
3. Open the same long note used for the ~100% observation, keep the minimap visible and rapidly
   scroll down/up for 20-30 seconds. The minimap viewport marker must move continuously while the
   minimap follows; there are no tile boundaries anymore.
4. Profile a **release build** with Instruments Time Profiler using the same note, font, window size,
   minimap state and display refresh rate. Compare total process CPU and top self-time stacks against
   the previous artifact rather than judging by animation alone.
5. In the profile, verify minimap bitmap rasterization / `RenderImage` creation is absent from normal
   scroll frames and appears only after document revision, theme, minimap width or device-scale
   identity changes.
6. Smoke editor caret/selection, wrapped rows, inline images/code blocks, scrollbar/minimap click and
   drag because the frame-local geometry representation changed from a hash map to a vector.
7. Re-smoke the earlier Iteration-31 TTS waterfall/recording and Activity Rail/plugin visuals; those
   code paths were intentionally not redesigned in this correction.

## Known limitations

- Native Rust format/type/Clippy/test/build checks could not be executed in this environment.
- The supplied E0277 cause is removed at source level, but only the target Rust/GPUI build can close
  the compile verification gate.
- The new atlas removes scroll-triggered raster/image/tile churn, but a specific CPU percentage is
  unknown until the same target workload is profiled. If CPU is still high, the next change must be
  selected from the actual Instruments self-time stack, not another speculative cache rewrite.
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
- The most useful next evidence is one release-build Instruments Time Profiler capture of the exact
  fast-scroll scenario plus the first compiler diagnostic, if any, after rebuilding this artifact.
