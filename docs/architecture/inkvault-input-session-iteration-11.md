# InkVault Iteration 11 — shaped input/session bridge

Date: 2026-09-05

## Scope

This note records the bounded Stage 2 implementation decision for Iteration 11. It does not replace the architecture handbook and is not a new ADR: the handbook already requires source-authoritative editor coordinates, a bounded UTF-8/UTF-16 bridge, GPUI platform input, composition grouping, soft-wrap-aware caret movement, and per-file session cursor/scroll state.

Iteration 11 extends that existing contract in four places:

1. visual Up/Down uses the exact GPUI `TextLayout` that painted a visible editor block;
2. platform text input is registered through GPUI 0.2.2 `EntityInputHandler` / `ElementInputHandler` rather than a second AppKit/Win32 text stack;
3. session view state persists a selection anchor in addition to active caret and top logical line;
4. indentation guides are derived from real source indentation and are clipped to the source row rather than repeated through soft-wrapped continuation rows.

No dependency or pin change is required.

## Primary-source revalidation

The implementation was checked against current primary/public sources on 2026-09-05:

- GPUI 0.2.2 `TextLayout` maps byte indices to/from pixel positions and exposes the shaped layout bounds/line height: <https://docs.rs/gpui/0.2.2/gpui/struct.TextLayout.html>
- GPUI 0.2.2 official input example implements `EntityInputHandler`, UTF-16 selection/marked ranges and candidate bounds, then registers `ElementInputHandler` during paint: <https://docs.rs/crate/gpui/0.2.2/source/examples/input.rs>
- GPUI 0.2.2 `Window::handle_input` is explicitly a paint-phase platform/IME boundary; key dispatch forwards printable `key_char` to the active input handler only when the key event is allowed to propagate: <https://docs.rs/crate/gpui/0.2.2/source/src/window.rs>
- Sublime Text's public API exposes selection state (`View.sel`) separately from viewport state (`viewport_position` / `set_viewport_position`), and its settings document `hot_exit` as application behavior. This is used only as a UX/state-model reference, not as a claim about Sublime's private workspace file format: <https://www.sublimetext.com/docs/api_reference.html> and <https://www.sublimetext.com/docs/settings.html>
- Obsidian documents “Show indentation guides” as vertical relationship lines between list items; guides therefore represent source/list hierarchy, not presentation-only soft wrapping: <https://obsidian.md/help/settings>

## Decision 1 — exact shaped geometry for vertical caret movement

The canonical editor position remains `SourceOffset`. The UI keeps a bounded cache of the exact `TextLayout` instances produced for currently rendered virtual-list blocks. Up/Down performs:

`SourceOffset -> visible byte -> TextLayout pixel position -> target visual row at preferred x -> TextLayout byte -> SourceOffset`.

The preferred x is retained across repeated vertical movement so proportional fonts, headings, zoom and wrapped lines behave like a text editor rather than like a character-grid approximation. The cache is deliberately limited to rendered/overscan rows; the entire document is never synchronously shaped just to move the caret. If a target block is outside the shaped cache, the existing grapheme-safe logical-line mover remains a deterministic fallback until layout is available.

For hanging-list layouts, the cached body layout records its visible-byte origin so Markdown marker bytes are not confused with body text coordinates.

### GPUI frame-lifecycle correction after the first native run

The first macOS run of Iteration 11 exposed an important GPUI 0.2.2 lifecycle constraint. `StyledText::layout()` returns a handle immediately, but its `TextLayout` geometry is not initialized until GPUI has completed element measurement and prepaint. Upstream `TextLayout::len`, `line_height` and `bounds` unwrap that internal measured state; `position_for_index` / `index_for_position` likewise require both measurement and prepaint. Calling any of those methods while constructing a virtual-list row can therefore panic inside `gpui::elements::text` before the frame is painted.

The cache contract is consequently stricter than “layout created for a visible block”: **an `EditorBlockLayout` may enter the shared geometry cache only from paint, after the corresponding text element has passed request-layout/prepaint**. Render-time metadata that does not require shaped geometry (for example the hanging-list body `visible_offset`) is carried beside the pending layout handle and copied into the cache from a paint callback. No render/list-construction path calls `TextLayout::len`, `bounds`, `line_height`, `position_for_index` or `index_for_position`.

All consumers were re-audited against this contract:

- visual Up/Down reads only the paint-ready cache and falls back to logical movement if a row has not yet been published;
- `EntityInputHandler` candidate bounds / point conversion read only the paint-ready cache;
- pointer hit testing runs from mouse events after the frame is painted;
- caret geometry is queried only inside canvas paint closures;
- `Window::handle_input` remains registered from a canvas paint callback, matching GPUI's documented requirement.

The native crash was therefore fixed without introducing a second layout engine or synchronous full-document shaping.

## Decision 2 — GPUI owns the platform input boundary

`WorkspaceWindow` implements GPUI `EntityInputHandler` and registers `ElementInputHandler` during the editor paint phase only while the main editor accepts text input.

Canonical conversion is through the existing rope-backed `CoordinateMapper`:

- source coordinates are UTF-8 byte offsets on valid codepoint boundaries;
- platform selection/marked ranges are UTF-16 code-unit offsets;
- no second linear UTF-16 shadow string/index is introduced.

Platform ranges that land inside a surrogate pair are clamped deterministically by boundary affinity at the platform boundary only. The adapter moves by at most one UTF-16 code unit—the only possible in-range non-scalar boundary—and rejects offsets beyond the current document instead of silently clamping them to EOF. The core mapper remains strict and rejects non-boundary UTF-16 offsets.

Rejected/stale IME replacement ranges are validated before composition/redo bookkeeping is mutated. A platform callback that references an invalid range is therefore a no-op from the editor-history point of view: it cannot accidentally open a composition transaction or consume redo state.

Printable key input is no longer inserted a second time from `KeyDownEvent::key_char`; it is allowed to reach GPUI's input handler. Editor command keys that InkVault handles directly stop propagation so they are not subsequently forwarded as text. Rename/find/search keyboard owners also stop propagation to prevent accidental editing of the main document.

## Decision 3 — one undo transaction per IME composition

`EditorAdapter` stores one pre-composition rope/cursor snapshot. Repeated `replace_and_mark_text_in_range` updates mutate the marked range without pushing an undo record for each candidate update. `unmark_text`, final replacement, undo/redo, document switch and direct editor command keys finish the composition and push the pre-composition snapshot exactly once.

While marked text is active:

- autosave skips that document;
- periodic session view-state capture skips it;
- final committed text returns to the normal dirty/autosave path.

This avoids persisting an intermediate Japanese/other IME candidate state as if it were committed source.

## Decision 4 — crash-resilient per-file view state

The existing handbook/session architecture remains authoritative: vault-local cache, atomic session file, LRU capped in core, one-second coalesced write-behind and final clean-shutdown flush.

Per-file view state now contains:

- active caret UTF-8 byte offset;
- optional opposite selection anchor;
- top logical line.

The optional field is `serde(default)`, so existing schema-1 sessions load without migration failure. Restore clamps both offsets to current UTF-8 character boundaries and reconstructs selection direction by restoring anchor first and active caret second.

The one-second write-behind is intentionally a bounded checkpoint window rather than a trailing debounce that could postpone persistence indefinitely during continuous interaction. Clean shutdown flushes the latest snapshot synchronously; abrupt process/power loss can still lose at most the most recent unflushed checkpoint window. Eliminating that window would require journaling/fsync on interaction and is not appropriate on the typing/scroll hot path.

This mirrors the useful part of Sublime's behavior model—selection and viewport are independent restorable view state—without depending on Sublime's private storage format or implementing Sublime-style multiple selections before InkVault's editor model supports them.

## Decision 5 — indentation guides are source semantics, not wrap decoration

Editor guide count is computed from the raw source line's leading spaces/tabs (four-column stops) and is not inferred from projected/hanging/presentation text. A guide is painted only over the first shaped source row. Soft-wrapped continuation rows therefore do not acquire a false guide merely because their rendered text has a hanging/presentation offset.

Fenced-code rows remain excluded from this generic Markdown indentation guide path because their internal source indentation is code content, not document/list hierarchy.

## Verification gates and risks

Native acceptance must specifically cover:

- ASCII, Cyrillic, emoji/ZWJ and Japanese IME composition/candidate placement;
- no duplicate printable characters after removing the direct `key_char` insertion path;
- one Undo returning a completed IME composition to the exact pre-composition text/caret;
- Up/Down and Shift+Up/Down across several soft-wrapped rows while preserving preferred x;
- movement at virtual-list viewport boundaries where the adjacent shaped block may not yet be cached;
- selection direction, caret and scroll restoration after normal quit/relaunch and after a forced termination performed more than one checkpoint interval after the last state change;
- indentation guides on indented source lines versus visually wrapped continuation rows.

The sandbox cannot perform these native GPUI/macOS gates, so this implementation remains source-level verified until the pinned Rust/macOS rerun is supplied.
