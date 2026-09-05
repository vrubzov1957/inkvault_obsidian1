# InkVault Iteration 14 — projection-faithful minimap and independent scroll geometry

**Date:** 2026-09-05  
**Status:** applied source-level implementation; native macOS verification required  
**Baseline:** saved current `inkvault-iteration-13-result.zip`

## Why this iteration exists

The Iteration 12 raster migration fixed the dominant paint-cost problem, and Iteration 13 fixed vertical source-line stretching/sampling. Native field evidence (`obs-12.png`, supplied externally for this iteration) still showed a more fundamental fidelity defect: minimap color/line texture could describe Markdown source syntax that the Live Preview editor was not displaying, and the minimap did not model the editor's readable-width wrapping. The editor scrollbar also shared too much state/geometry with the minimap overview and its thumb height could change as GPUI incrementally measured virtual rows.

These are model-boundary problems, not reasons to undo the cached `RenderImage` architecture.

## Decision 1 — the minimap consumes the visible projection, not raw Markdown classification

`inkvault_core::display_map::DisplayMap` is already the authority for the editor's visible Markdown projection. Iteration 14 therefore builds the minimap snapshot from `build_display_map(source, revision, usize::MAX)`:

- `VisualRun::Hidden` contributes no ink;
- `VisualRun::Replacement` contributes the visible replacement label;
- visible run styles map to the same semantic palette classes used by `editor_block::color`;
- hidden fenced-code markers remain blank while code-body rows remain code;
- horizontal-rule presentation is represented as a rule rather than three source characters.

The non-revealed projection is intentional. Caret movement can transiently reveal source markers in Live Preview, but it must not invalidate/re-rasterize the whole minimap on every line change.

This removes the second Markdown classifier that previously allowed the minimap to invent heading/code/accent regions that were not present in the visible projection.

## Decision 2 — snapshot vertical geometry is projected visual rows

A source line can occupy multiple editor rows after wrapping. `MinimapSnapshot` therefore owns both source-line ranges and projected visual-row ranges:

- `source_line_start/source_line_end` remain the navigation bridge back to the editor;
- `visual_row_start/visual_row_end` define minimap y geometry;
- `visual_row_count` is the overview document height;
- source↔visual ratio helpers keep minimap navigation bounded even when long documents are sampled to at most 4096 rows.

The effective minimap width is clamped to `EDITOR_READABLE_COLUMNS` (83) before work is dispatched. Heading blocks receive a smaller logical column budget according to their larger editor font size, and list continuations retain the projected hanging indent. This is deliberately a cheap background approximation of the editor's wrapping rather than synchronous full-document GPUI shaping.

For short documents, each visual row keeps a fixed two-device-pixel pitch and remains packed at the top. Only documents whose projected rows exceed bitmap height are compressed.

## Decision 3 — retain one cached image, but make its cells character-shaped instead of solid runs

The image-backed base layer from Iteration 12 remains intact: one BGRA bitmap per accepted document revision/device size is converted to one cached `RenderImage`; scrolling does not rebuild it.

Each visible character is now represented by a tiny two-pixel cell pattern rather than a solid word segment. Whitespace remains background. The pattern is deterministic and cheap; it is not claimed to be the same as VS Code's precomputed downsampled font atlas.

Current VS Code sources still support the architectural direction used here: minimap layout works in editor/view-line geometry and the character renderer caches/downsamples font samples instead of shaping tiny text every frame. Primary references rechecked for this iteration:

- `src/vs/editor/browser/viewParts/minimap/minimap.ts`
- `src/vs/editor/browser/viewParts/minimap/minimapCharRendererFactory.ts`
- <https://github.com/microsoft/vscode/tree/main/src/vs/editor/browser/viewParts/minimap>

A true InkVault font-atlas cache remains a measured follow-up if the native screenshot shows that the deterministic cell texture is still visibly too synthetic.

## Decision 4 — minimap viewport highlight and editor scrollbar are separate systems

The two right-side affordances have different jobs and now have separate coordinate ownership.

### Minimap viewport highlight

- lives in minimap projected visual-row coordinates;
- uses the minimap snapshot's source↔visual mapping;
- paints as a cheap overlay over the cached minimap image;
- has no scrollbar minimum-thumb constraint;
- minimap pointer drag changes editor position directly and does not enter/leave GPUI scrollbar-drag state.

### Editor scrollbar

- lives in the virtual editor-list coordinate model;
- does not read `MinimapSnapshot` or `visual_row_count`;
- derives thumb fraction from a stable logical item count plus a fixed viewport row estimate;
- does not use the set of currently measured GPUI row bounds to decide thumb height.

The trade-off is explicit: until the editor owns a stable full-document pixel-height estimator, the custom scrollbar is a stable logical approximation rather than an exact total-pixel scrollbar. Stability is preferable to the previous thumb-height oscillation caused by incremental virtual-list measurement. Minimap projection fidelity must not be used as a hidden scrollbar model.

## Decision 5 — deleted historical screenshots are not acceptance dependencies

Iteration 13 converted missing Iteration 10 image assertions into report-reference checks. The user has now confirmed those image files were intentionally deleted. Iteration 14 removes the historical PNG requirements from `scripts/source-audit.sh` entirely. Historical prose may mention old evidence, but the current source audit no longer requires or simulates those files.

## Warning cleanup

The two reported native warnings are addressed at their ownership points:

- `MinimapSegmentKind` is no longer re-exported from `minimap::mod`;
- the unused GPUI `Window` import is removed from `ui/minimap.rs`.

## ADR impact

No new ADR is required. The persistent boundaries are unchanged:

- `DisplayMap` remains the Live Preview projection authority;
- the minimap remains a bounded, coalesced, image-backed derived view;
- editor virtualization remains intact and `measure_all()` is still forbidden in this path;
- the scrollbar remains a UI navigation affordance, not a new document model.

This note supersedes only the Iteration 13 minimap fidelity assumptions that treated source-line geometry as sufficient. Historical iteration notes remain unchanged as records of the state at that time.

## Native acceptance gate

Before claiming SUCCESS, verify on macOS with the pinned Rust toolchain:

1. the `obs-12` note (or the same text) has minimap colors/blank gaps/line lengths corresponding to visible Live Preview, including wraps near the 83ch readable measure;
2. a single long source paragraph creates multiple minimap visual rows;
3. hidden code fences do not create colored minimap rows while code bodies do;
4. minimap highlight and far-right scrollbar render/move independently;
5. scrollbar thumb height remains constant while scrolling top→middle→bottom and changes only for real geometry changes such as viewport/font/document changes;
6. minimap On/Off frame-time and edit-refresh profiling confirms the richer projection/cell snapshot has not regressed steady-state scrolling;
7. clippy/build no longer report the two supplied unused-import warnings.
