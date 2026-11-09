# ADR-0038: In-process rich clipboard paste with a literal escape hatch

- Status: Accepted
- Date: 2026-09-21
- Supersedes: the "Paste latency policy" section of
  [ADR-0032](0032-iteration-41-search-editor-geometry-and-runtime-coherence.md) and the
  corresponding paste bullet in §35.20 of the implementation handbook.

> **Reading note.** The handbook and ADR-0032 are frozen records and were deliberately left
> unedited. This ADR is the operative statement of paste behaviour; where the two disagree, this
> one wins. The superseded text is quoted in the Context below so the divergence is visible without
> editing history.

## Context

The rule this ADR replaces, from ADR-0032's "Paste latency policy" and handbook §35.20:

> Normal Cmd/Ctrl+V is an immediate plain-text edit using GPUI's clipboard text. […] The normal
> foreground paste path MUST NOT launch `osascript`, PowerShell, `wl-paste`/`xclip`, or
> HTML/RTF-to-Markdown conversion. […] If restored as a product action, it must be an explicit
> asynchronous command with revision/selection guards rather than a child-process call on the GPUI
> input path.

The first sentence and the child-process prohibition are upheld here. The conversion prohibition is
withdrawn, because the reasoning behind it no longer holds.

Iteration 10 built a bounded HTML→Markdown converter and a per-platform clipboard bridge.
Iterations 13 and 15 repaired that converter against real browser, Pages and Word payloads, and it
reached the Obsidian-equivalent output the field reports asked for.

Iteration 41 removed the feature from the paste path. Requirement 8 there was "paste latency plus
extra blank lines", and the fix it chose was to stop converting: `paste_editor_clipboard` became a
literal insert of GPUI's clipboard text, `rich_clipboard.rs` was demoted to a `#[cfg(test)]`
reference module, and the source-audit guard was inverted to assert the converter's *absence* from
the paste handler. Rich paste silently disappeared as a side effect of a latency fix.

Two independent defects were conflated in that iteration:

1. **Latency.** The macOS bridge spawned `/usr/bin/osascript` on *every* paste, including the
   overwhelmingly common plain-text case, because the only way to ask "does this clipboard carry
   HTML?" was to start an interpreter and read the answer from its stdout.
2. **Text corruption.** `markdown_from_rich_clipboard` replaced the clipboard's plain text with the
   conversion whenever the two differed, with no way to ask for the literal text.

Fixing (2) is what actually required a product decision. Fixing (1) required measuring the read.

Measured on the reference host:

| Read | Cost |
| --- | --- |
| `osascript` HTML read | ≈ 120 ms |
| RTF fallback (`pbpaste -Prefer rtf` → `textutil`) | ≈ 65 ms |
| In-process `NSPasteboard` read, cold | 7–8 ms |
| In-process `NSPasteboard` read, warm | 32–128 µs |

The in-process read is roughly a thousand times faster than the bridge it replaces. It also fixes a
correctness bug discovered while measuring: `pbpaste -Prefer html` accepts only `txt`, `rtf` and
`ps`, so asking it for HTML exits 0 and returns the *plain* text — the RTF fallback was the only
route to real HTML, and it paid the full helper-process cost to get there.

GPUI 0.2.2's `ClipboardItem` carries `ClipboardEntry::{String, Image}` only, so the HTML flavour
cannot come from the platform abstraction. It has to come from AppKit directly.

## Decision

On macOS, read the clipboard's HTML flavour in-process through `NSPasteboard`, and convert rich
content to Markdown synchronously on the standard paste path.

- `crates/app/src/rich_clipboard.rs` carries one module, `macos_pasteboard`, that reads
  `NSPasteboardTypeHTML` and falls back to `NSPasteboardTypeRTF`. It is the only `unsafe` in the
  workspace, and the only thing it does with that allowance is name two `extern` statics.

  > Iteration 109 added a second expression to the same module: the Finder file list is an untyped
  > AppKit property list, so it needs its own `unsafe` block. The audit pins both expressions and
  > both symbol sets (ADR-0243); the module, not the workspace, still owns the exception.
- The workspace lint becomes `unsafe_code = "deny"` so that one module can opt back in with
  `#![allow(unsafe_code)]`. `forbid` cannot be relaxed by an inner attribute; `deny` can. Every
  other crate and module still denies.
- `PASTE_READS_RICH_TEXT` is the single capability flag deciding whether the synchronous handler may
  convert at all. It is true on macOS and false on Windows and Linux, where the bridge spawns
  PowerShell or `wl-paste`/`xclip`. Those bridges stay reachable from tests and are the reference
  implementation for an in-process port, but they cannot be reached from the paste path.
- `markdown_for_paste` returns `None` unless the read is in-process, and the paste handler treats
  `None` as "insert the clipboard text verbatim". A plain-text clipboard costs one clipboard read
  and no helper process.
- Conversion is skipped when it would reproduce the plain text the clipboard already offers
  (`markdown_replacement` compares before substituting). Pasting plain text cannot invent markup.
- `PastePlainText` is added as the explicit escape hatch, bound to `Shift+Cmd+V` / `Shift+Ctrl+V`
  and offered in the editor context menu as "Paste as Plain Text".

This makes standard paste match the behaviour a Markdown editor is expected to have, which is what
the field reports were asking for, while keeping the latency guarantee that Iteration 41 was
protecting.

## Consequences

- **Performance.** A plain-text paste adds one in-process pasteboard read (tens of microseconds,
  warm) and no child process. The RTF fallback still spawns `textutil`, but only after an in-process
  presence check has established that the clipboard genuinely carries RTF and no HTML — a case that
  a plain-text clipboard never reaches.
- **Data safety.** The literal path is unchanged: `normalize_editor_paste_text` still canonicalizes
  CRLF/CR and preserves every other whitespace and blank-line detail. Conversion only ever replaces
  text when the rich flavour carries structure the plain text does not, and `Shift+Cmd+V` bypasses
  conversion unconditionally.
- **Platform.** macOS is the only platform that converts today. Windows and Linux keep literal
  paste, and the seam for promoting them is one function plus the `PASTE_READS_RICH_TEXT` constant:
  a Windows port reads `GetClipboardData` for the registered `"HTML Format"` format through the
  `windows` crate and skips the `CF_HTML` byte-offset header to `StartHTML`; Linux has no in-process
  X11/Wayland binding in this workspace, so its helper tools remain the cheapest option available.
- **Maintenance.** The workspace gives up `forbid` for `unsafe_code`. This is the cost of the
  decision and is bounded by an audit guard that pins the allowance to one module by path, asserts
  the file contains exactly one `unsafe` expression, and fails if any other `.rs` file in the tree
  names `allow(unsafe_code)`.
- **Dependencies.** `objc2-app-kit` was already in the graph through `blade-graphics`; declaring it
  with `default-features = false, features = ["std", "NSPasteboard"]` adds no crate. Its `default`
  feature is the whole of AppKit and would pull in `objc2-cloud-kit`, `objc2-core-data`,
  `objc2-core-graphics`, `objc2-core-image`, `objc2-core-text` and `objc2-core-video` as well.
- **Migration.** None. No persisted state, no document format and no vault layout changes.

## Verification

- `crates/app/src/rich_clipboard.rs` keeps the converter regressions from iterations 10/13/15 and
  gains two decision tests: `rich_text_that_adds_structure_becomes_markdown` and
  `identical_rich_text_falls_back_to_the_literal_clipboard`.
- `scripts/source-audit.sh` replaces the inverted Iteration-41 guard with one asserting that the
  module is compiled into the binary, that the conversion is gated on `PASTE_READS_RICH_TEXT`, that
  the literal fallback and the `convert` switch both remain, and that the `PastePlainText` action,
  both key bindings, the handler, the registration and the context-menu entry all exist. A second
  guard confines `unsafe` to the pasteboard module.
- Manual: copy rich content from a browser, `Cmd+V` must insert Markdown with headings, emphasis,
  links, lists, blockquotes and tables; `Shift+Cmd+V` must insert the same clipboard literally.
  Copying plain text must insert it byte-for-byte with no invented markup.
