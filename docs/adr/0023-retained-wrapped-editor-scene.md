# ADR-0023 — Retain wrapped editor text layouts and keep rich rendering as an explicit fallback

Status: Accepted
Date: 2026-09-10

## Context

Iteration 31 added opt-in render telemetry specifically because successive source-only minimap and
row micro-optimizations did not explain the target-Mac CPU plateau. The first trace from
`just debug-dev` changes the diagnosis materially:

- sustained fast scrolling drives Workspace and EditorSurface at roughly 59-60 renders/second while
  process CPU remains about 82-85%;
- after the caches are warm, prepared-block, single-line shape and line-number shape misses reach
  zero while the high CPU remains;
- the retained minimap atlas is hit on every sampled scrolling frame, does not rebuild, and its
  InkVault-owned paint scope is only about 0.014 ms/frame;
- the measured InkVault build/materialization/viewport-paint scopes account for only a small fraction
  of four seconds of wall time, so the missing work is downstream GPUI element layout/text
  layout/prepaint/paint/compositor work rather than minimap rasterization or cache misses;
- most materialized static rows still take the high-level text path. The Iteration-31 telemetry named
  every non-`ShapedLine` row `rich`, even when a cached line existed but exceeded the available width,
  so it also over-reported actual direct-path coverage.

The current editor already has the right ownership boundaries: `DisplayMap` owns projection,
`ListState` owns scrolling/virtualization, and `ViewportScene` batches immutable row paint. The
problem is that ordinary static text that wraps still creates a `StyledText`/`TextLayout` element on
every materialized scroll frame. GPUI 0.2.2 exposes the lower-level `shape_text` result as reusable
`WrappedLine` values, so the expensive wrap result can be retained by stable content identity just as
the existing single-line `ShapedLine` cache is retained.

Nexus v131 is reference material, not code authority. Its iterations 48 and 57-58 reached the same
profiling boundary: high-level render methods were cheap while sustained 60 Hz scrolling remained
CPU-heavy, and the successful direction was to make normal display frames direct retained scenes and
reserve rich GPUI trees for explicit interaction/complexity. InkVault should apply that principle to
its editor without importing terminal-specific rendering or replacing GPUI scroll ownership.

## Decision

1. `DisplayMap` remains the projection authority and GPUI `ListState` remains the sole editor
   scroll/layout authority. No custom scroll model, frame-rate cap or scroll debounce is introduced.
2. Static text that is safe for retained painting is split into two direct paths:
   - a cached `ShapedLine` for one-line content that already fits the current wrap width;
   - a cached `Arc<[WrappedLine]>` produced by GPUI `shape_text` for explicit multi-line content or a
     one-line shape wider than the current wrap width.
3. Wrapped cache identity contains the prepared-block identity, typography generation and exact wrap
   width. The cache is bounded to 1024 entries and uses the same lazy stamped-LRU policy as the
   existing editor caches, avoiding per-hit LRU churn while below the bound.
4. The existing viewport-level canvas remains the paint boundary. Wrapped rows contribute a
   fixed-height prepaint placeholder and the viewport painter replays each retained `WrappedLine`
   background/text pair under the current content mask. Cursor hit testing maps indices/positions
   with the same explicit-line accounting used by GPUI `TextLayout` (`line.len() + 1` between lines).
5. Rich/high-level `StyledText` remains authoritative for dynamic decorations and presentation that
   is not yet proven safe for the retained scene, including caret/selection/search-intersecting rows,
   hanging/list-prefix rows, code rows, quotes and other special block surfaces.
6. Telemetry is retained and refined rather than removed. It reports **actual** `direct_single`,
   `direct_wrapped` and `high_level` row counts, separate high-level fallback reasons, and wrapped
   shape-cache misses. The special `just debug-dev`/environment-variable gate remains opt-in.
7. This iteration does not claim a CPU target from source inspection. Acceptance requires another
   target-Mac trace and, for release claims, a normal optimized build plus Instruments.

## Consequences

Warm scrolling no longer needs to recreate GPUI measured wrapped-text layout for ordinary eligible
static rows. First exposure may perform one additional `shape_text` call and retain its result; width,
typography, projection or content identity changes naturally select a different cache entry.

The cache consumes bounded memory and shifts more static text into the existing viewport scene. This
is intentionally narrower than a custom editor renderer: dynamic/complex rows keep the old path, so
selection, IME, code chrome, hanging-prefix layout and other interaction semantics are not rewritten
merely to chase a profiler number.

The new telemetry makes the next decision evidence-based. If target traces show `direct_single +
direct_wrapped` dominating visible rows but CPU is still high, further cache tuning is not justified;
the next investigation must profile GPUI list/layout/scene/compositor stacks. If `high_level` remains
dominant, its typed fallback counters identify which retained specialization is worth considering.

## Evidence / benchmarks

Authoritative target evidence for this decision is the Iteration-32 input `perf_report.md`. Sustained
scroll intervals show approximately 82-85% CPU at approximately 59-60 Workspace/EditorSurface
renders per second, including warm intervals with zero reported prepared/shape/number cache misses.
The minimap atlas remains hit-only in those intervals.

Reference evidence is Nexus v131:

- `docs/ITERATION_48_SNAPSHOT_REPAINT_BUDGET_FAST_LOG_ROWS_2026-08-04.md`
- `docs/ITERATION_57_DISPLAY_FIRST_TERMINAL_TIMELINE_2026-08-05.md`
- `docs/ITERATION_58_TERMINAL_SCENE_RENDERER_V2_2026-08-05.md`
- `docs/ITERATION_118_AUTHORITATIVE_TERMINAL_SURFACE_2026-08-14.md`

The GPUI behavior used here is from the repository-pinned GPUI 0.2.2 API: `WindowTextSystem::shape_text`
returns reusable `WrappedLine` values whose size, paint and index/position methods are public. No new
crate or renderer backend is introduced.

## Migration / rollback

The change is internal and needs no persisted-data migration. Rollback is localized: remove the
wrapped cache/layout variant and `wrapped_placeholder`, then route those rows back to the existing
`StyledText` branch. `ListState`, `DisplayMap`, document/session data and minimap state are unaffected.
