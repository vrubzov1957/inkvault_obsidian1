# InkVault Iteration 13 — Spotlight input, minimap source geometry, and rich clipboard repair

**Date:** 2026-09-05  
**Status:** implemented at source level; native Rust/macOS verification remains required

## Authority and scope

- Baseline: user-supplied `osb_v12.zip`.
- Architecture authority: `inkvault-implementation-foundation-handbook-v1.md` plus accepted ADRs, especially ADR-0004 for the `Cmd/Ctrl+P` Spotlight boundary.
- Supporting references only: `inkvault-spotlight-research-v1.md` and `inkvault-minimap-research-v2.md`. They remain byte-identical to the supplied `spotlight-opt(1).md` and `minimap-opt(1).md`.
- No dependency, workspace manifest, lockfile, toolchain pin, or storage schema change is introduced here.

This iteration fixes four field-test regressions and takes the next coherent unfinished handbook slice: the dedicated platform text-input shell for Spotlight. That is the deferred Gate 1 work from Iteration 12, not a new editor/input stack.

## 1. Git history rows own the available list width

The Git history `list` already occupied the popup width, but each interactive row applied its own horizontal margin. That made selected/hover surfaces and the click target visibly narrower than the list.

Iteration 13 removes that row-local horizontal shrink and makes each history row `w_full()`. The date/stat/restore alignment inside the row is unchanged.

## 2. Minimap geometry follows source geometry

### Root cause

Iteration 12 corrected the expensive paint representation by caching one raster image and painting it with `Window::paint_image`, while keeping the viewport thumb separate. That architecture remains correct and is not reverted.

Two fidelity problems remained in the data-to-pixel mapping:

1. Every source row was mapped proportionally to the full minimap height. A short four-line note therefore placed its lines from the top almost to the bottom instead of keeping a compact group at the top.
2. Bounded sampling of very long notes chose the most visually prominent line in a bucket. Headings/code/dense lines could replace the geometrically representative line, including a real blank line, so the overview no longer corresponded to the document's vertical structure.

### Decision

- While the full document fits, source lines use a stable two-device-pixel pitch from the top. Empty source lines still consume source geometry even though they paint no ink.
- Only documents taller than the available bitmap are vertically compressed.
- For bounded long-document sampling, each bucket retains the source line nearest the bucket's geometric centre. Blank representatives are allowed and intentional.
- When multiple sampled rows collapse onto one bitmap row during final compression, the row nearest that output pixel's geometric centre wins. Semantic prominence is no longer a tiebreaker.
- The cached `RenderImage` and independently painted viewport thumb from Iteration 12 remain unchanged.

This is a correction inside the existing minimap model/paint boundary, so it does not require a new ADR.

### Explicit non-goal

The minimap still paints word/run texture rather than a precomputed tiny bitmap for each font glyph. The supplied minimap research explicitly treats the character-pattern cache as a post-profile fidelity step. Iteration 13 does not claim VS Code character-shape parity without native profiling and visual evidence.

## 3. Rich clipboard: repair the macOS HTML acquisition boundary

### Root cause

The existing HTML-to-Markdown converter already handled headings, paragraphs, line breaks, semantic emphasis, links, lists, code, blockquotes, tables, images and entities. The macOS bridge, however, requested the `HTML` pasteboard flavor through AppleScript and then assumed stdout was already literal UTF-8 HTML.

AppleScript can render raw pasteboard data as a `«data HTML…»` hexadecimal wrapper. The previous bridge rejected that output before the converter saw it. That explains the field symptom where even basic bold/headings/paragraphs degraded to plain text despite converter support.

### Decision

- Keep the dependency-free system bridge for this explicit paste operation; do not add an AppKit/Objective-C crate solely for one pasteboard flavor.
- Decode AppleScript `«data HTML…»` bytes before HTML parsing; direct literal HTML is still accepted.
- Keep the existing `pbpaste -Prefer rtf` + `textutil -convert html` fallback for Cocoa/Office sources that expose RTF but no usable HTML flavor.
- Extend the converter to common inline CSS produced by rich editors/textutil: `font-weight`, `font-style`, and line-through `text-decoration` on `span` and common block containers.
- Plain text remains the hard fallback. A rich bridge failure cannot make paste unusable.

Current primary platform contract checked for this iteration: Apple documents the HTML pasteboard type and `string(forType:)` as the native rich-text retrieval path. The AppleScript bridge is an implementation workaround for GPUI 0.2.2 not exposing arbitrary clipboard MIME types through `ClipboardItem`; it is not promoted to a second persistent platform-input subsystem.

## 4. Spotlight: one GPUI platform-input contract, not manual key characters

### Root cause

Iteration 12 rendered the placeholder as if it were query content and appended the visual caret to that display string. On an empty query the caret therefore appeared after the placeholder. The same shell also edited the query by manually appending/popping `key_char`, which bypassed the UTF-16/marked-text semantics already established for the editor.

### Decision

Spotlight now uses the existing workspace `EntityInputHandler` boundary when `SearchMode::Spotlight` owns input:

- selection is stored in UTF-16 code units, with active-edge direction;
- IME marked range is explicit and separate from the document editor's composition transaction;
- `replace_text_in_range` and `replace_and_mark_text_in_range` mutate the Spotlight query;
- normal printable/IME text is not appended from `KeyDownEvent::key_char`;
- Backspace/Delete/Left/Right/Home/End operate on the UTF-16 selection/caret and do not split Unicode scalar values;
- `Cmd/Ctrl+A/C/X/V` stays inside the modal input rather than acting on the note behind it;
- the input element is registered with GPUI `Window::handle_input`/`ElementInputHandler`;
- candidate bounds are derived from the current query prefix using the configured UI font metrics.

The placeholder is now presentation-only. The visible caret is a zero-width overlay inserted at the real query caret position, so blinking cannot consume layout width or move placeholder text. Global-empty and scoped-empty modes use the same mechanism.

### Remaining input-shell limitation

`character_index_for_point` for Spotlight currently returns the existing caret rather than performing precise x-to-character hit testing. Keyboard selection, native text replacement and IME candidate anchoring are wired, but mouse click/drag caret placement in the one-line Spotlight input remains a native hardening item. This is not hidden as completed Gate 1 evidence.

## 5. Verification boundary

The implementation sandbox is Linux and does not contain `cargo`, `rustc`, `rustfmt`, `rustup`, `just`, or `cargo-deny`. Therefore source audit and structural checks can validate repository invariants, but cannot establish Rust type correctness or native GPUI/macOS behavior.

The required native acceptance pass must specifically cover:

- Git-history row hover/selection/click width;
- Spotlight empty/scoped placeholder, Unicode selection, Cyrillic/emoji and Japanese IME candidate placement;
- short and long minimap source correspondence plus frame-time comparison with minimap Off vs Always;
- rich paste from browser + Pages/Word sources, including heading, emphasis, paragraph/BR, list, link and table cases.

If native evidence shows remaining minimap visual mismatch after the geometry fix, profile first. Only then evaluate the character-pattern cache from the supplied research; do not return to per-segment GPUI painting.
