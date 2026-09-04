# InkVault minimap follow-up — Iteration 9

**Date:** 2026-09-04
**Status:** implemented bounded fidelity correction
**Baseline:** Iteration 8 source-derived minimap
**Authority:** `inkvault-implementation-foundation-handbook-v1.md`; this note refines, not replaces, `inkvault-minimap-research-v1.md`.

## Why the Iteration 8 minimap looked unlike the source

The worker classified each source line but collapsed the entire visible part of that line into one solid horizontal segment. That preserved rough line length and semantic color, but destroyed the two visual signals humans use most in a minimap: indentation and the internal whitespace/token rhythm of the line. A paragraph, heading, list item, and code line of similar length therefore converged into nearly the same bar. On tall files, multiple sampled rows could also quantize to the same physical y coordinate; the renderer kept the first row, so a weak/empty candidate could hide a denser or more semantic row. The two-second update delay further made the map feel unrelated immediately after edits.

## What VS Code/Monaco actually does

Primary sources checked during Iteration 9:

- VS Code `src/vs/editor/browser/viewParts/minimap/minimap.ts`: the minimap is a dedicated view part with its own line sampling/layout, viewport slider, token-color tracker, and a `MinimapCharRenderer`; it is not a shrunken editor DOM.
  - https://github.com/microsoft/vscode/blob/main/src/vs/editor/browser/viewParts/minimap/minimap.ts
- Monaco `IEditorMinimapOptions`: `renderCharacters` defaults to true and `maxColumn` defaults to 120; character rendering can be disabled in favor of blocks.
  - https://microsoft.github.io/monaco-editor/typedoc/interfaces/editor_editor_api.editor.IEditorMinimapOptions.html

The fidelity gap is therefore expected: VS Code can preserve miniature character/token texture and has a richer sampling pipeline. Reproducing that literally in InkVault would violate the current performance decision by creating a second text-shaping/raster path for the document.

## Cheap bounded correction chosen for InkVault

Iteration 9 keeps the existing architecture and changes only the compact snapshot/detail level:

1. A sampled source line now stores up to 24 non-whitespace runs instead of one bar. Spaces and tabs advance x but are not painted, so indentation and word/punctuation gaps survive.
2. Tabs advance to four-column stops. Unicode remains one logical minimap cell; this is structural texture, not terminal-width emulation.
3. Bucket selection considers semantic priority, total ink, and segment count so a richer representative row wins inside a large-document bucket.
4. If multiple sampled rows map to one device y, paint keeps the strongest visual row rather than the first row.
5. Edit refresh is reduced from 2 s to 400 ms while the worker remains bounded/coalescing and off the GPUI input/render path.

The hard caps remain: maximum 4096 sampled rows, maximum 24 segments per row, configured max columns, no `StyledText`/`TextLayout`/`measure_all()` in the minimap worker/renderer.

## Deferred fidelity work

Do not add tiny glyph shaping until profiling proves the current bounded quad renderer is insufficient. The next low-cost steps, in order, are: derive a few additional semantic run colors from existing display/highlight data; add current-find/search ticks as a separate overlay; and profile segment count/paint time on the benchmark vault. A character atlas comparable to VS Code is a separate measured spike, not an incremental tweak.
