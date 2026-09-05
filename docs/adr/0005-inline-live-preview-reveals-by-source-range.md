# ADR-0005: Inline Live Preview reveal follows exact source ranges

- **Status:** Accepted
- **Date:** 2026-09-05
- **Iteration:** 15

## Context

The foundation handbook intentionally started Live Preview with a simple rule: the current logical line/block may reveal Markdown source markers. That rule was adequate for ordinary short syntax, but field evidence in Iteration 15 contains browser-pasted Markdown with long URL targets and multi-megabyte `data:image/...;base64,...` image targets. Revealing every inline construct merely because the caret is elsewhere on the same logical line makes unrelated links noisy and can replace an image preview with a very large raw payload.

Obsidian is the product reference for this project. Its editor is based on CodeMirror 6, whose decoration model supports replacing exact source ranges with widgets while retaining source-backed positions. Current CodeMirror documentation also recommends viewport-local decoration work for layout-changing replacements. This is compatible with InkVault's existing `DisplayMap` authority and virtualized editor, but not with the handbook's original line-wide inline reveal simplification.

## Decision

1. Structural/block chrome keeps its existing line/block reveal semantics where that is useful: headings, list prefixes, block quotes, task markers and focused fenced-code chrome are not converted to per-token editor widgets in this iteration.
2. Inline constructs are collapsed unless the caret falls inside that construct's exact source byte range. This applies to Markdown links/images, wikilinks/embeds, strong, emphasis, strike, inline code and `==highlight==` delimiters.
3. `DisplayMap` remains the only authority for source-to-visible mapping. UI code consumes typed runs and source ranges; it does not independently parse Markdown to decide whether a construct is revealed.
4. Projection-cache invalidation uses the set of containing inline source ranges, not the caret's raw byte offset. Moving within plain text or within the same inline construct does not rebuild the projection solely because the caret advanced by one byte.
5. Collapsed image runs carry the exact target source range. Embedded `data:image/...;base64,...` content may become a replacement image only while the raw syntax is collapsed. Clicking/placing the caret inside the image source reveals that one image's Markdown and payload.
6. Embedded-image content identity is computed while `DisplayMap` already scans the target. The paint path must not re-hash a multi-megabyte data URI on every frame.
7. Embedded image decoding stays off the GPUI foreground path, is bounded, coalesces duplicate in-flight content, uses a bounded decoded LRU, and never performs remote HTTP fetches.

## Consequences

- This ADR supersedes the handbook's line-wide reveal rule **for inline constructs only**. It does not declare complete Obsidian element parity for every future Markdown extension.
- Source coordinates remain UTF-8 byte offsets and remain authoritative for selection, hit testing, editing and reveal decisions.
- Large embedded images no longer force raw payload display merely because another part of the same line has focus.
- The renderer receives a typed image replacement rather than deriving image semantics by reparsing a rendered string.
- Projection work can still be O(document) when a document revision invalidates `DisplayMap`; this ADR removes the avoidable per-frame payload hash/decode path but does not introduce a new incremental parser.
- Remote image targets remain textual/replacement content under the existing no-network policy.
