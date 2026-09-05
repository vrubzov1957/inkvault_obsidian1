# InkVault Iteration 12 — Spotlight/minimap integration note

**Date:** 2026-09-05
**Status:** implemented deterministic slice; native verification pending

This note records the narrow architecture decisions made while applying the supplied Spotlight and minimap research to the Iteration 11 baseline. The longer research documents remain the rationale; this file records only what Iteration 12 actually changed.

## 1. Fenced-code chrome has one structural owner

A fenced code block keeps the persistent connected surface introduced in Iteration 11, but language/COPY chrome is now owned only by the `OpeningFence` visual row. The body and closing rows never render those controls. Marker visibility is still an editing projection concern: hiding or revealing the raw fence does not move the header to another row and does not change outer block geometry.

## 2. Indent-guide x geometry is source-space geometry

The editor's readable line width continues to use GPUI's `ch` metric, because that is deliberately an `83ch` content-width policy. Indentation is different: Markdown indentation is defined by literal source spaces. GPUI 0.2.2 defines `ch_advance` from the `0` glyph, which may be materially wider than a space in a proportional editor font. Using it for guide placement caused a four-space source indent to appear near the eighth visual space.

Iteration 12 therefore measures the editor font's actual `' '` advance with `TextSystem::advance(...)` and uses `4 × space_advance` as one guide level. The guide count remains source-derived and guides remain clipped to the real source row rather than soft-wrapped continuation rows.

## 3. Minimap paint path is image-backed

The semantic minimap model/worker from earlier iterations remains bounded and coalesced. The paint layer is replaced:

1. the worker still produces a bounded `MinimapSnapshot` containing source-line sampling and non-whitespace runs;
2. a rasterizer converts the current snapshot to one fixed BGRA bitmap for the current minimap device-pixel size;
3. the UI caches one `Arc<RenderImage>` by `(document_id, revision, device_width, device_height, max_columns)`;
4. the base minimap is one GPUI `paint_image` call per frame;
5. the viewport thumb is one separate `paint_quad` and does not participate in the texture cache key.

Pure scrolling therefore reuses the same `RenderImage`/image id and only moves the thumb. A new texture is created only for a new accepted snapshot or a canvas size/DPI change, and the old sprite-atlas image is explicitly dropped. The old per-row segment cap was removed because segments no longer translate into GPUI primitives.

The first image-backed version intentionally uses source-run texture rather than a precomputed per-character bitmap atlas. The supplied research explicitly recommends measuring the base image-blit path before adding that fidelity layer. CPU rasterization is bounded by the physical minimap canvas and runs only when the cache signature changes, not on scroll frames.

## 4. Cmd/Ctrl+P is now the deterministic Spotlight shell

ADR-0004 supersedes the handbook's path-only Quick Open rule for `Cmd/Ctrl+P`. The persistent global-search sidebar remains separate. Spotlight uses existing authorities rather than introducing another search stack:

- commands: cheap synchronous fuzzy ranking, at most five, with command frecency as a small tie/reorder bonus;
- files/folders: the existing Nucleo path matcher;
- content: the existing asynchronous SQLite FTS worker with the same generation cancellation/stale-result guard used by global search.

Late content publication preserves selection by stable result identity instead of raw list index. Empty input shows persisted frecency-ranked recent files and recent searches; old sessions with no Spotlight history bootstrap recent files from the existing per-file view-state LRU. File, command and query histories are bounded to 200 records and use the existing one-second coalesced atomic session persistence path.

`Cmd/Ctrl+1..5` activates top command matches. `Tab` on a file/folder enters explicit scoped content search. File scope uses exact relative-path filtering; folder scope uses an escaped SQL `LIKE` prefix so `%`, `_`, and the escape character in real path names remain literal. `Esc`, or Backspace on an empty scoped query, exits the scope.

## 5. Explicit deferrals

Iteration 12 does **not** add the proposed OpenRouter/LLM agent. The supplied research classifies that as the later, highest-risk M4 slice and requires provider abstraction, cancellation, bounded tool loops/cost, and explicit diff preview for writes. Adding a network client or inert agent placeholder before the deterministic picker is native-tested would violate the project's minimal-coherent-change rule.

The current Spotlight shell also still receives text through the workspace key-routing input path rather than a dedicated reusable one-line GPUI `InputHandler` editor. That means the main editor's Stage-2 IME/selection work is not yet inherited by Spotlight. Native macOS profiling/field testing should decide the next step: first close any image-cache/frame-time regressions, then promote Spotlight input to the shared platform-input contract before starting agent work.
