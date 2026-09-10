# Iteration 32 — measured editor scroll hot path and retained wrapped-text spike

## Inputs and jurisdiction

Iteration 32 starts from the tested Iteration-31 result. The user supplied two target-host reports:

- `perf_report.md`: output from the opt-in `just debug-dev` telemetry path while rapidly scrolling;
- `clippy_report.md`: Rust 1.98 `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`.

The implementation handbook and accepted ADRs remain architectural authority. Nexus v131 is used only
as a performance reference. No Nexus source is copied into InkVault.

## What the telemetry actually proves

The trace finally separates the attractive suspects from the expensive boundary.

### Minimap is not the sustained-scroll culprit

After initial startup, the minimap atlas has no rebuilds during the heavy intervals. At roughly 59-60
editor frames/second it records one atlas hit per minimap frame and only about 0.014 ms per minimap
paint call. That means another minimap cache rewrite would be cargo-cult optimization, not a response
to the measurement.

### Cache misses are not the warm-scroll culprit

During the later 82-83% CPU intervals, prepared-block, single-line shape and line-number shape misses
are all zero. CPU remains high while the same roughly 25 materialized rows are rebuilt at ~60 Hz.
Cold shaping matters for first exposure, but it does not explain the warm plateau.

### The expensive work is after the measured app scopes

A representative 4-second interval reports about 85% process CPU while all recorded InkVault-owned
stage totals remain small: row materialization roughly 106 ms, viewport paint roughly 93 ms and
Workspace build roughly 61 ms. These wall-clock scopes overlap and are not additive CPU accounting,
but even taken generously they leave most of the process cost outside the measured code. The likely
boundary is GPUI's high-level list/text layout, prepaint, scene generation and compositor work that
occurs after the app has built the element tree.

### Iteration-31 `fast_shaped` / `rich` labels were too coarse

The old counter increments `fast_shaped` whenever a cached one-line shape exists, even if the line is
wider than the viewport and is therefore rejected later. Conversely, every non-single-line row is
called `rich`, including ordinary static paragraphs containing explicit newlines. In the sampled
trace, roughly 5,000-5,600 of about 5,900-6,400 materialized rows per interval fall into that bucket.
The trace therefore tells us the direct path is rarely authoritative, but not which fallback reason
is responsible.

Iteration 32 fixes the counters at the same time as the hot path: direct counts describe the path
actually used, and high-level fallback reasons are typed as dynamic, hanging-prefix, code or other.

## Nexus v131 comparison

The useful Nexus lesson is the boundary, not its terminal-specific cell renderer.

- Iteration 48 observed ~60 Hz repaint while its high-level `PaneView::render` timer stayed tiny, then
  attributed the remaining work to GPUI list materialization/text/layout/paint and introduced a
  direct ordinary-row path.
- Iteration 57 records a failed optimization where caches/shaping were improved but rich semantic
  output still owned normal display frames; the fix made normal scroll use a direct scene and moved
  rich output behind explicit interaction.
- Iteration 58 makes the acceptance condition explicit: normal-scroll direct-frame ratio should be
  above 95%; only if CPU remains high after that should the architecture move toward a single custom
  timeline element.
- Iteration 118 retains one authoritative direct surface and insists on target profiling before
  replacing GPUI's public paint path with a custom backend.

InkVault already has a viewport scene and should exploit it before contemplating a new editor
renderer. The missing piece is wrapped static text, which still goes through fresh high-level
`StyledText` layout on every materialized frame.

## Iteration-32 implementation

### Retained wrapped-text cache

Eligible immutable text now has a two-level direct path:

1. keep the existing cached one-line `ShapedLine` when it fits;
2. otherwise cache GPUI's `shape_text` `WrappedLine` array by prepared content identity, typography
   generation and exact wrap width.

The wrapped cache is bounded to 1024 entries. It does not touch the LRU queue on every hit while under
the hard bound, matching the existing low-churn editor caches.

### One viewport paint boundary

A wrapped row materializes only a fixed-height canvas placeholder. Its prepaint captures current row
bounds and appends a compact descriptor to the capacity-retaining `ViewportScene`; the placeholder
itself paints nothing. The existing sibling viewport canvas then replays retained wrapped-line
backgrounds and glyphs under one content mask.

This removes repeated `StyledText`/measured-layout ownership from the normal static wrapped-scroll
path while retaining GPUI's own shaping and glyph representation. There is no new text engine.

### Rich path remains deliberate

The retained path is intentionally conservative. Rows with dynamic caret/selection/search state,
hanging/list prefixes, code or special surfaces stay on the existing high-level path. This prevents
a performance patch from silently changing interaction semantics. New telemetry tells the next
iteration exactly which fallback class still dominates.

### Telemetry stays opt-in

`INKVAULT_RENDER_TELEMETRY=1` and `just debug-dev` remain unchanged as the diagnostic entry point.
New metrics add `direct_wrapped`, high-level fallback reasons and wrapped-shape cache miss timing. The
normal `just dev` path still pays only the disabled telemetry gate.

## Clippy report repair

Every diagnostic in the supplied Rust 1.98 report is addressed in source rather than suppressed:

- initialize the Activity Rail normalization test fields in the `AppSettings` struct literal instead
  of reassigning immediately after `Default`;
- restore `std::sync::Arc` inside the minimap rasterizer test module;
- elide needless frontmatter helper lifetimes;
- collapse manifest icon/color validation let-chains;
- replace the 10-argument manifest section helper with small draft/output parameter structs;
- box the large plugin TTS backend enum variant and derive its default;
- box queued `SpeakRequest` worker messages;
- use integer `div_ceil` for provider timeout seconds.

No `#[allow(clippy::...)]` is added for these findings.

## Required target verification

1. `cargo fmt --all -- --check`
2. `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`
3. `cargo test --workspace --all-targets --all-features --locked`
4. `cargo build --workspace --all-targets --all-features --locked`
5. Run the same note/window/minimap workload with `just debug-dev` and capture idle -> rapid scroll ->
   idle telemetry.
6. Compare `direct_single`, `direct_wrapped`, `high_level` and the typed high-level reasons. The
   intended result is that ordinary static paragraphs move to direct retained painting and wrapped
   cache misses collapse after first exposure.
7. Re-run the same workload in an optimized build under Instruments Time Profiler before making any
   concrete CPU-performance claim.

If the direct ratio is high but process CPU remains materially elevated, stop tuning editor caches and
profile GPUI list/layout/scene/compositor stacks. If one high-level reason dominates, optimize only
that proven fallback class.
