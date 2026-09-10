# Iteration 31 editor/minimap hot-path spike: second target-host correction

## Scope and evidence

This note records the performance decisions for the **same Iteration 31** after two target-Mac test
rounds. It is intentionally explicit about rejected approaches so a later maintainer does not revive
them because they looked plausible in source review.

The packaging host cannot run the macOS GPUI application or Instruments, so target observations from
the user are the performance evidence and source inspection is used only to identify/remediate the
corresponding work. No CPU percentage in this note is presented as locally measured.

### Target round 1

The first Iteration-31 attempt merged some editor row prepaint/capture work. Target testing reported:

- fast editor scrolling remained around the same ~80% process CPU;
- the minimap viewport marker started jumping while scrolling upward as the minimap follow window
  moved.

That row-prepaint experiment was rejected and the conservative Iteration-30 ownership was restored.
The first correction also replaced the old 16-row minimap window rebuild with 256-visual-row cached
tiles and moved viewport-marker geometry away from incrementally materialized `ListState` bounds.

### Target round 2

The next target build supplied three stronger signals:

1. native compilation failed at `fill(bounds, BG_EDITOR)` because GPUI 0.2.2 `fill` accepts a concrete
   `Into<Background>` (`Hsla`/`Rgba`), while `ThemeColorToken` intentionally is not a `Background`;
2. search selection existed logically but its background was effectively invisible;
3. fast scrolling regressed from about ~80% to ~100% process CPU.

The third result falsifies the tile design as a useful scroll optimization for this renderer. The
correct response is not a larger tile cache: the scroll position must stop causing raster/upload work
at all.

## Root-cause analysis

### 1. Scroll-driven minimap tile misses remained foreground work

The 256-row correction removed the old 16-row rebuild cadence, but a cold tile was still created from
inside the minimap paint path when scrolling crossed a tile boundary. A miss performed all of the
following synchronously on the UI/render path:

- select/rasterize sampled rows into a pixel buffer;
- allocate an image buffer;
- construct a new `RenderImage`;
- submit a new GPUI image resource and eventually evict/drop an old one.

Fast bidirectional scrolling can therefore turn viewport movement into repeated CPU rasterization and
image-resource churn. The target increase to ~100% is consistent with this newly introduced cold-miss
work and is enough evidence to remove it from the scroll-addressed path.

### 2. The previous direct background quad was both redundant and ill-typed

`editor-minimap` already paints `BG_EDITOR` as its GPUI element background. The custom canvas then
tried to paint the same background again with `fill(bounds, BG_EDITOR)`. Besides an unnecessary quad,
that bypassed the semantic-token conversion boundary expected by GPUI 0.2.2 and produced the reported
`Background: From<ThemeColorToken>` error.

The custom painter now owns only image/viewport overlay work. The parent element remains the semantic
background owner.

### 3. Search used the wrong semantic selection token

`BG_SELECTED` is a subtle shell/list selected-row color. The editor's text-selection contract uses
`EDITOR_SELECTION_BG`, which the classic theme resolves to the visible blue selection surface.
Global Search and Spotlight had native selection state but rendered it with the shell token. Both now
use the same `EDITOR_SELECTION_BG` as editor text.

### 4. Ordinary editor frames still had avoidable row-local bookkeeping

The retained prepared/shaped caches and the single viewport paint canvas are still the correct major
architecture. However, every materialized scroll frame also rebuilt a `HashMap` of visible text
layouts, allocated a formatted `SharedString` for every `editor-block-N` id, cloned row-invariant
search/source/font/worker handles before knowing whether a row needed them, and cloned both editor and
code font `String`s before selecting one.

These are not claimed to explain the whole historic ~80%, but unlike a new renderer rewrite they are
safe, frame-local costs that can be removed without changing layout or scroll authority.

## Nexus v131 comparison

The relevant Nexus evidence is its `TimelineViewportPipeline` and performance iterations 48, 50,
51-58, 115 and 116. Nexus is reference material only; no Nexus source is copied into InkVault.

The transferable rules are:

- expensive source/paint products are keyed by **stable content identity**, not virtual/scroll
  position;
- frame-local hit-test/paint geometry is held in compact `Vec`s whose capacity survives `clear()`;
- scrolling changes viewport geometry/transforms while retained content caches survive frames;
- one viewport paint boundary is preferred over per-row paint ownership for eligible immutable rows;
- GPUI `ListState` remains the scroll/layout authority unless target profiling proves a replacement is
  necessary;
- performance work must not add a periodic repaint/debounce mechanism just to make numbers look lower.

The failed minimap tile cache violated the first rule because scroll movement could still cause an
expensive cache miss inside paint.

## Final Iteration-31 correction decision

The accepted architectural form of this correction is recorded in **ADR-0022**; this spike retains the failed hypotheses and target evidence that led to it.

### A. One bounded, content-addressed minimap atlas

The interactive minimap now creates one compact sampled-row atlas for an immutable minimap snapshot.
Its `TextureIdentity` contains only:

- document id and revision;
- physical texture width;
- max projected columns;
- theme generation;
- device scale factor.

**Scroll/window start is not part of the identity.** `MinimapSnapshot::sampled_rows` is already bounded
to 4096 geometric samples; with the existing two-device-pixel pitch the atlas is therefore bounded to
8192 device pixels in height, even for a much larger virtual document.

For documents above the sample bound, the worker already samples uniform visual buckets. The atlas
stores those bucket representatives consecutively and GPUI stretches the retained image over the
virtual fixed-pitch document height. During ordinary scrolling the minimap performs only:

1. stable viewport/follow arithmetic;
2. a clipped image transform/position update using the same retained `RenderImage`;
3. a separate lightweight viewport-highlight quad.

No bitmap allocation, rasterization, `RenderImage::new`, upload/drop, or tile eviction is keyed by
scroll position. Revision/theme/width/scale changes still correctly rebuild the atlas.

The old focused-window `rasterize(...)` helper has no production caller after the retained-atlas
migration and produced a target `dead_code` warning. It is now a private `#[cfg(test)]` helper because
focused rasterizer tests still exercise it; production builds compile only
`rasterize_sampled_atlas(...)`. This removes the warning without an allow attribute and without
throwing away useful test coverage.

### B. Keep the source-stable minimap marker geometry from the first correction

The round-1 fix that removed `ListState::bounds_for_item` from minimap marker geometry remains valid.
The marker uses the editor scrollbar's stable source-line units and the minimap snapshot's
`source_visual_starts` mapping. This avoids the original upward-scroll jitter caused by opportunistic
virtual-row measurements entering/leaving the materialized viewport.

The retained atlas and the marker are separate: the viewport highlight is never baked into cached
pixels, so marker movement cannot invalidate image content.

### C. Remove the redundant custom background fill

The minimap canvas no longer calls `fill(bounds, BG_EDITOR)`. `editor-minimap` already owns
`.bg(BG_EDITOR)`. This both fixes the supplied GPUI 0.2.2 type error and removes one redundant paint
quad per minimap frame.

### D. Use the editor text-selection semantic color in both search surfaces

Global Search and Spotlight selection highlights now resolve `EDITOR_SELECTION_BG`. Mouse/keyboard
selection, clipboard, undo/redo and the shared UTF-16/IME input model from the first correction are
unchanged; only the semantic paint token was corrected.

### E. Make remaining frame-local editor bookkeeping cheaper without changing rendering semantics

The editor keeps its existing prepared-block cache, shaped-line cache, `ListState` virtualization and
viewport scene painter. The same-iteration correction only removes avoidable recurring work:

- `editor_block_layouts` is now a capacity-retaining `Vec<EditorBlockLayout>` instead of a per-frame
  `HashMap`; consumers operate over the small materialized viewport, matching Nexus' frame-local
  geometry pattern;
- common row ids use GPUI's tuple id `("editor-block", line_index)` instead of allocating a formatted
  string each frame;
- static rows test whether dynamic decorations intersect the row **before** cloning the search-match
  `Arc`/selection into a `BlockDecorations` value;
- the source `Arc`, image-worker/cache handles, viewport scene and workspace weak handle are borrowed
  into `render_editor_block`; owned clones are taken only by the rare callbacks/rows that require
  them;
- editor/code font families are borrowed into the row renderer and only the selected family is
  materialized for the GPUI style, instead of cloning both strings for every row.

These are deliberately narrow allocation/hash reductions. The rejected prepaint merge is not
reintroduced, and no custom scroll owner or dependency is added.

## Invariants retained

- `DisplayMap` remains projection authority.
- GPUI `ListState` remains editor scroll/layout authority.
- editor scrollbar and minimap derive from the same stable source scroll state.
- the minimap cache is a derived paint product, never scroll authority.
- static shaped rows still paint through the existing single viewport scene boundary.
- rich/dynamic/code rows retain their existing fallback path.
- search platform input stays on the shared UTF-16 `EntityInputHandler` path.

## Target verification required

On the same Mac and note used for the ~80% / ~100% observations:

1. run the pinned Rust 1.98 `just dev` path first; the previous `ThemeColorToken` `fill` diagnostic
   must be gone;
2. verify Global Search and Spotlight selections are visibly blue in the classic theme;
3. scroll a long note rapidly both directions for at least 20-30 seconds with the minimap visible;
4. verify the minimap marker remains continuous while the minimap follow window moves up and down;
5. compare a release build in Instruments Time Profiler against the previously tested artifact;
6. confirm minimap raster/image creation appears only on snapshot/theme/device identity changes, not
   repeatedly as scroll position crosses ranges;
7. inspect the remaining top self-time stacks before any further architectural renderer change.

The expected direction is lower scroll CPU because the newly introduced tile-miss work is eliminated
and row-local allocation/hash work is reduced. A specific 30-40% result remains a target-host
measurement, not a source-level claim.

## Target debug telemetry path added after the third Iteration-31 test pass

The remaining scroll-CPU problem should no longer be attacked by source inspection alone. InkVault
now has an opt-in render telemetry path whose ordinary `just dev` probes stop at a cheap disabled gate; no timers, atomic updates, process sampling or reporter thread run unless it is enabled.
Set `INKVAULT_RENDER_TELEMETRY=1`, or use the repository recipe:

```bash
just debug-dev /absolute/path/to/vault
```

`debug-dev` also enables the existing diagnostics flag and defaults
`INKVAULT_RENDER_TELEMETRY_INTERVAL_MS` to 4000. The interval is clamped to 3000-5000 ms so console
output is useful without turning stdout/stderr into a new hot path.

The telemetry aggregates with atomics and a background reporter thread. Once per interval it prints:

- process CPU percentage and RSS sampled by `ps` on the target host;
- Workspace and EditorSurface render cadence per second;
- number of materialized editor rows, static/dynamic split, fast-shaped/rich split;
- prepared-block, shaped-line and line-number cache lookup/miss ratios;
- wall-clock total/average/max time for editor preparation, row materialization, cache-miss shaping,
  row prepaint, viewport paint, minimap paint and minimap atlas rebuilds;
- minimap atlas hit/rebuild/byte counts;
- InkVault-owned explicit paint submissions (`ShapedLine::paint_background`, `ShapedLine::paint`,
  minimap `paint_image`, minimap viewport `paint_quad`).

The last counter is deliberately named `known_paint_ops`: GPUI 0.2.2 does not expose the renderer's
internal primitive count through the app-level API. Inventing a fake "exact primitive" metric would
be worse than admitting the boundary. Comparing process CPU with the measured InkVault scopes is the
important diagnostic: if CPU remains high while row materialization/prepaint/paint totals are low,
the next target is GPUI layout/compositor/event invalidation rather than another editor cache rewrite.

Telemetry scopes are wall-clock and can overlap; they are diagnostic slices, not a CPU accounting
ledger. The reporter runs off the foreground render thread so the 4-second console formatting and
`ps` process sampling do not stall normal frame work. The debug path itself still adds `Instant`
reads and relaxed atomic updates, so CPU percentages from it should be used to locate relative hot
areas, then verified against a normal release/Instruments run before changing architecture.

