# InkVault Iteration 15 — minimap/scroll geometry and rich Live Preview follow-up

**Date:** 2026-09-05
**Baseline:** user-supplied `obs_v14.zip` (treated as the sole implementation baseline).
**Architecture authority:** `inkvault-implementation-foundation-handbook-v1.md`, accepted ADRs, and `inkvault-foundation-research-v2.md`.
**Reference evidence only:** user-supplied `sublime.png`, `ink-obs.png`, `obs-ink.png`, `obs-obs.png`, `ink.md`, and `obs.md`.

## 1. Field evidence and root causes

### Minimap / scrollbar

Iteration 14 removed the old raw-Markdown minimap classifier, but two mismatches remained:

- y navigation was still mediated by a bounded sampled raster model rather than an exact source-line to projected-visual-row prefix, so the viewport overlay and click/drag mapping could drift from the editor on wrapped content;
- the rasterizer compressed a long document into the entire minimap height. That makes short documents incorrectly behave as if content reaches the bottom and makes a long document's viewport rectangle behave like a document scrollbar instead of a viewport over a slowly-following miniature document.

The editor scrollbar also mixed stable logical-list progress with measurements that change as GPUI virtual rows become known. Using the current measured set to infer total/visible extent makes the thumb height oscillate during ordinary scrolling.

### Rich browser paste / Live Preview

A direct comparison of the supplied browser-paste results (`ink.md` versus the Obsidian result `obs.md`) exposed four concrete converter defects:

1. browser `<mark>` semantics were dropped (`==...==` disappeared);
2. ordinary square brackets around citation links were escaped even though Obsidian preserved them;
3. block-level CSS typography was interpreted as semantic Markdown bold, while the browser/Obsidian result treated it as visual layout only;
4. ordered-list continuations and card-like list descendants lost the two-space hard break / four-space continuation indentation used by the Obsidian paste result.

The rendering side had a separate ownership problem: the existing reveal model was line-wide. Any caret on a line containing a URL or embedded base64 image could expose every raw target on that line. A base64 Markdown image was also only a textual replacement; there was no bounded asynchronous decode/cache path.

## 2. External behavior research

The goal is behavioral compatibility, not source-code imitation.

- **Sublime Text:** public settings/documentation distinguish the minimap viewport/border from ordinary scrollbar behavior, but Sublime's internal follow algorithm is not public. The supplied screenshot is therefore the behavioral reference: short miniature documents stay top-packed; long miniature documents form their own scrollable window and move only as the editor viewport approaches a comfort edge.
- **Obsidian / CodeMirror 6:** Obsidian's editor API exposes CodeMirror 6. Current CodeMirror documentation describes exact source-range `Decoration.replace`/widgets and viewport/visible-range based work, which supports the source-range replacement model adopted in ADR-0005.
- **`image` crate 0.25.10:** current primary API documentation confirms `ImageReader::with_guessed_format`, `into_dimensions`, decoder `Limits`, and strict `max_image_width` / `max_image_height` plus a best-effort allocation cap. The implementation uses the already-locked `image` dependency; no dependency change is required.

## 3. Minimap decision

### Exact logical mapping, bounded raster

`MinimapSnapshot` now owns an exact `source_visual_starts` prefix table with one entry per source line plus a sentinel. Source-line ↔ projected-visual-row mapping therefore does not depend on the 4096-row raster sampling bound.

The projected row count continues to use the same 83-column readable-width budget established by the editor/minimap architecture. The raster snapshot remains bounded for performance; geometry and navigation are exact even when the texture is sampled.

### Fixed-pitch minimap viewport

Minimap content uses a fixed 2-device-pixel visual-row pitch instead of compressing the whole document into the panel. A texture cache records its `window_start_visual_row`. For a short document, the start is always zero and unused panel space remains blank. For a long document, a sticky follow function keeps the editor viewport inside an 18% comfort margin and shifts the minimap window only when needed.

The viewport overlay is painted after the cached image and maps the actual visible editor visual rows into that minimap window. Pointer navigation first maps panel y into the current minimap visual window, then uses the exact prefix table to resolve a source line.

This deliberately models the supplied Sublime behavior without claiming proprietary algorithm parity.

## 4. Scrollbar decision

The far-right editor scrollbar remains independent from the minimap.

- thumb size uses a stable logical item count and a stable estimated visible-row count;
- position adds the fractional offset within the current top item using a measured current-row height when available, with the stable estimate as fallback;
- ordinary scrolling no longer changes the thumb height merely because GPUI has measured a different set of virtual rows.

This is still a logical extent model, not a full-document pixel-height index. It intentionally prefers stable feedback over false precision. A true exact scrollbar for highly heterogeneous wrapped rows would require a stable cumulative height model, not reuse of minimap state or partially measured GPUI totals.

## 5. Rich paste decision

The existing bounded HTML-to-Markdown converter stays dependency-free and is adjusted narrowly around observed browser/Obsidian behavior:

- `<mark>` → `==...==`;
- block container `style="font-weight:..."` is not treated as semantic Markdown; inline `<span>` style remains eligible for rich text formatting;
- ordinary Markdown punctuation from rendered text is preserved rather than over-escaped, while literal backslashes stay escaped;
- `<br>` inside a list item produces an Obsidian-style Markdown hard break (`two spaces + newline`) and continuation indentation;
- block descendants inside list items remain under the parent item indentation;
- link and image output retain surrounding text whitespace instead of concatenating formatted and plain fragments.

The converter is still not a browser DOM/CSS engine. Unsupported style/layout constructs continue to degrade to text rather than expanding scope with an HTML engine dependency.

## 6. Exact inline reveal and highlight semantics

ADR-0005 narrows reveal from logical-line-wide to exact source ranges for inline constructs. `DisplayMap` emits source-backed typed image runs and zero-width highlight boundaries. The latter lets `==...==` keep its yellow Live Preview background even when nested styles such as strong text are projected, while raw `==` delimiters only appear when the caret is inside that highlight construct.

The projection cache records the inline ranges containing the caret. A plain caret move that does not cross an inline syntax boundary therefore keeps the same projection cache identity.

## 7. Embedded data-image preview

Only standalone collapsed Markdown image rows are promoted to an image preview in this slice; an image embedded inside prose stays a lightweight textual replacement to avoid redesigning mixed text/image line layout.

For supported `data:image/{png,jpeg,jpg,webp,gif};base64,...` targets:

- target source bytes stay in the document and are not duplicated into `DisplayMap`;
- a compact content key is computed during projection, not every paint frame;
- a bounded async channel feeds a dedicated `inkvault-inline-image` worker;
- duplicate requests for the same content coalesce while pending;
- the decoder rejects encoded URIs above 32 MiB, dimensions above 8192×8192, and decoded RGBA above 64 MiB;
- `image::Limits` is applied before full decode and dimensions/decoded bytes are checked again afterward;
- successful decoded images enter a 128 MiB soft-cap LRU keyed by content rather than document revision, so editing elsewhere does not re-decode the same payload;
- GPUI image materialization is done only after decode, and evicted images are explicitly handed to `Window::drop_image` on the next render;
- stale document/revision waiters never splice current editor rows;
- failures are cached for that content key to prevent tight retry loops;
- remote `http(s)` images are never fetched.

The renderer downscales-only to the readable width and a bounded preview height. Clicking the rendered image maps to the image source start, which causes the next projection to reveal the exact raw Markdown/base64 source as requested.

## 8. Performance boundaries

The changes intentionally preserve the handbook's virtualization constraints:

- minimap scroll does not shape or measure the whole document;
- minimap geometry prefix computation happens in the worker snapshot, and rasterization remains bounded;
- normal editor scrolling reuses the current minimap texture until sticky follow moves the minimap window;
- image base64 decode/decompression is never performed inside a GPUI callback/render path;
- giant data URI hashing is moved out of per-frame rendering into `DisplayMap` construction;
- cached decoded image memory is bounded and LRU-evicted.

The remaining performance limitation is that `DisplayMap` construction itself is still document-wide on revision invalidation. This iteration does not introduce a new incremental parser solely for embedded images.

## 9. Acceptance gate

This source artifact is **PARTIAL** until a macOS machine with the pinned Rust 1.98.0 toolchain runs the native matrix in `docs/build/verification.md`. The current sandbox has no `cargo`, `rustc`, `rustfmt`, `rustup`, `just`, or macOS/GPUI runtime, so type correctness, native rendering, texture follow feel, clipboard flavor behavior and image responsiveness cannot be represented as passed here.
