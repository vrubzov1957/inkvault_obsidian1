# InkVault input + rich clipboard spike — Iteration 10

**Date:** 2026-09-05
**Status:** narrow compatibility spike + partial implementation
**Authority:** `inkvault-implementation-foundation-handbook-v1.md`; `inkvault-foundation-research-v2.md` is supporting research.

## Scope

Iteration 10 needed two editor-foundation changes that depend on upstream/platform contracts: vertical caret movement and rich clipboard paste. The handbook still makes GPUI the input boundary and forbids a parallel private AppKit/Win32 text stack unless Gate 1 proves GPUI inadequate.

## Upstream verification

Primary GPUI 0.2.2 documentation was rechecked against the pinned dependency:

- `InputHandler` remains GPUI's platform text-input/IME contract, including selected/text ranges, replacement, marked text and bounds for ranges: https://docs.rs/gpui/0.2.2/gpui/trait.InputHandler.html
- GPUI's input example uses the framework input handler rather than an OS-specific Cocoa/Win32 editor bridge: https://docs.rs/gpui/0.2.2/gpui/examples/input/index.html
- `Window::handle_input` is the GPUI registration point for the current input handler: https://docs.rs/gpui/0.2.2/gpui/struct.Window.html#method.handle_input
- `ClipboardItem` exposes text/image-oriented access, not a generic arbitrary-MIME reader: https://docs.rs/gpui/0.2.2/gpui/struct.ClipboardItem.html

Conclusion: **no editor-framework migration and no private native IME stack**. Stage 2 should continue with the GPUI `InputHandler` adapter and the handbook's bounded UTF-8 byte ↔ UTF-16 bridge.

## Vertical movement decision

The current UI had no Up/Down caret action. Iteration 10 adds a Unicode-safe logical-line fallback in `EditorAdapter`:

- movement stays on xi-rope grapheme boundaries;
- a preferred grapheme column is preserved across repeated Up/Down operations;
- Shift+Up/Down extends the selection through the existing cursor contract;
- the app layer retains only the preferred column, not rope internals.

This deliberately does **not** pretend to solve soft-wrapped visual-row movement. The final behavior must use the shaped visible-row geometry/DisplayMap once that coordinate bridge is available, while retaining the adapter fallback for hard-line boundaries and non-shaped states.

## Rich clipboard decision

Adding a browser/DOM or heavyweight HTML parser solely for paste would be disproportionate to the foundation. Iteration 10 therefore uses a bounded platform bridge on the explicit paste action and an in-repo HTML→Markdown converter:

- macOS: first query the HTML pasteboard flavor via system AppleScript; if only RTF is available, use system `pbpaste` + `textutil` to obtain HTML;
- Windows: query native CF_HTML via the system PowerShell/WinForms clipboard API;
- Linux: query `text/html` through `wl-paste`, then `xclip` when present;
- every failure falls back to GPUI's plain-text clipboard value;
- no shell interpolation and no note content is logged.

The converter covers paragraphs/headings, strong/emphasis/strike, inline/fenced code, blockquotes, ordered/unordered nested lists, links, images, horizontal rules, basic GFM tables, entities and CF_HTML fragments. Script/style/noscript contents are discarded. Raw HTML is never executed.

This is pragmatic rather than exhaustive. Application-specific clipboard formats (for example spreadsheets with proprietary binary payloads) are accepted only when they also publish HTML/RTF/plain text.

## Follow-up required by Stage 2

The next foundation slice should implement, in this order:

1. bounded UTF-8 byte ↔ UTF-16 mapping on the active document;
2. a GPUI 0.2.2 `InputHandler` adapter around the existing editor/document API;
3. composition transaction grouping and Japanese IME fixtures/candidate geometry;
4. soft-wrap-aware vertical caret movement using shaped row x/y geometry;
5. real macOS Gate-1 verification for typing, selection, clipboard, undo/redo, Cyrillic, emoji/ZWJ and Japanese IME.

If that real-platform gate shows GPUI cannot satisfy candidate geometry without a private native input stack, stop and write the framework ADR required by the handbook rather than layering a second editor input system beside GPUI.
