# ADR-0022: Content-addressed minimap atlas and bounded editor scroll hot path

**Status:** Accepted
**Date:** 2026-09-10
**Refines:** ADR-0018 viewport paint batching and the Iteration-31 correction recorded in ADR-0021.

## Context

Target-host testing invalidated two successive performance assumptions in Iteration 31. Merging
common-row prepaint capture did not reduce the observed editor-scroll CPU and coincided with a
minimap viewport-highlight regression, so that experiment was reverted. The first correction then
introduced fixed 256-visual-row minimap image tiles. Although tiles bounded each raster operation,
fast bidirectional scrolling could still cross cold tile boundaries and synchronously rasterize a
pixel buffer, allocate a `RenderImage`, submit a new image resource and evict another image from the
minimap paint path. The next target test reported process CPU rising from roughly 80% to roughly
100%.

The same test also exposed a GPUI 0.2.2 type error from a redundant
`fill(bounds, BG_EDITOR)`: InkVault theme tokens convert to `Rgba`/`Hsla`/`Fill`, but GPUI's
`window::fill` expects an `Into<Background>`. Separately, Global Search and Spotlight had working
selection state but used the subtle shell/list `BG_SELECTED` token instead of the editor's visible
text-selection token.

Nexus v131 remains reference material only. Its relevant transferable rule is that expensive paint
products survive scroll frames under stable content identity, while scroll changes transform/frame
geometry rather than becoming part of the expensive cache key. Its small per-frame hit-test geometry
also uses compact vectors rather than hash maps.

## Decision

- GPUI `ListState` remains the only editor scroll/layout authority. `DisplayMap` remains projection
  authority and the Iteration-30 `ViewportScene` remains the static editor paint boundary.
- The interactive minimap keeps **one bounded sampled-row atlas per immutable render identity**. Its
  cache identity contains document/revision, physical width, max columns, theme generation and
  device scale. Scroll/window position is explicitly excluded from that identity.
- `MinimapSnapshot::sampled_rows` is already bounded to 4096 representatives. The atlas stores those
  representatives consecutively at the existing two-device-pixel pitch, so its height is bounded to
  8192 device pixels independently of the document's virtual visual-row count. For larger documents,
  the existing uniform source sampling is stretched across the virtual minimap height by GPUI.
- Ordinary minimap scrolling may update only stable follow arithmetic, clip/transform geometry and a
  **separate viewport overlay**. It must not synchronously rasterize, allocate/upload a new
  `RenderImage`, evict tiles, or key image content by scroll position.
- Minimap viewport geometry derives from editor scrollbar source units mapped through the immutable
  minimap source-to-visual prefix. Incrementally materialized `ListState::bounds_for_item` values are
  not a minimap-thumb authority.
- The `editor-minimap` parent owns the semantic `BG_EDITOR` background. The custom minimap canvas
  paints only the retained image and overlay; it does not submit a duplicate background quad.
- Frame-local editor block/pointer geometry uses capacity-retaining `Vec`s because only the small
  materialized viewport is queried. Row ids use GPUI tuple ids rather than formatted strings, and
  row-invariant handles/decorations are borrowed or cloned only when the row/callback requires
  ownership. These are allocation/hash reductions only; they do not change editor semantics.
- Global Search and Spotlight render text selection with `EDITOR_SELECTION_BG`, the same semantic
  selection surface as editor text. Their shared UTF-16/IME/caret/clipboard/undo input behavior is
  unchanged.
- The interim fixed-tile minimap decision documented during the first Iteration-31 correction is
  rejected and superseded by this ADR. No custom scroll owner, repaint timer, new renderer, or new
  dependency is introduced without target profiling evidence.

## Consequences

Minimap raster/image creation is now content-addressed rather than scroll-addressed, so a normal
scroll frame can reuse one bounded image and only move/clip it. Very large documents trade exact
one-row-per-pixel overview detail for the already-authorized bounded sampling, avoiding an unbounded
full-document texture. Revision/theme/width/scale changes still rebuild the atlas as required.

Editor scroll frames also avoid several small recurring hash/string/refcount costs without replacing
the existing GPUI virtualization and shaped-row caches. These source-level changes are expected to
move CPU in the right direction, but no concrete CPU percentage is accepted until the same target
Mac/workload is measured with a release build and Instruments Time Profiler.

The supplied GPUI compile diagnostic is addressed at its cause by removing the redundant direct
semantic-token `fill` call. Native Rust compilation is still required as release evidence.
