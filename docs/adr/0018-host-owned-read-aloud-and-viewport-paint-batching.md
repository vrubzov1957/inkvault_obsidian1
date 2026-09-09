# ADR-0018: Host-owned Read Aloud and viewport paint batching

**Status:** Accepted
**Date:** 2026-09-09

## Context

Iteration 29 must reduce editor scroll paint overhead and add useful Read Aloud behavior without bypassing the existing source, display-map, GPUI, plugin-runtime, privacy, or dependency gates. The Nexus reference shows that virtual list rows can retain layout ownership while prepared static rows are painted through one viewport canvas. The TTS supplement requires InkVault to own Markdown speech projection, revision-bound sessions, source highlighting, follow-scroll and audio lifecycle; a provider plugin may adapt a service but must not receive raw editor, filesystem, process, audio-device or unrestricted network access. The current installed plugin ABI only accepts `document-transform@0.1.0`, and the accepted Automation host-call gate has not yet passed.

The supplied Edge TTS 7.2.8 reference uses a private consumer WebSocket endpoint, a trusted client token and Chromium-version-derived `Sec-MS-GEC` behavior. Activating that endpoint would add mutable network/protocol and service-policy risk and cannot be treated as a stable offline plugin contract.

## Decision

- Keep GPUI virtual list rows as geometry and hit-test owners.
- Eligible immutable, already-shaped single-line text and line-number rows record their absolute bounds during prepaint and are replayed through one clipped viewport-level canvas. Wrapped, selected, caret, search, speech, quote, code-control and image paths retain the existing rich rendering path.
- Implement Read Aloud as a built-in host plugin first. `inkvault-core::speech` derives bounded plain-text segments and UTF-8 source ranges from the existing reading `DisplayMap`; it skips YAML frontmatter, fenced code and images and never creates a second Markdown parser/source model.
- Bind every speech plan to `DocumentId + Revision`. Navigation or any source revision change stops playback and clears its highlight. The host owns play/pause/stop/previous/next, source-range highlighting and follow-scroll.
- The first audio provider is the operating system speech service, run on one bounded background worker through fixed executable/argument vectors without a shell. Guest plugins receive no process capability and note text is not logged. Pause stops the current utterance; resume restarts that bounded segment.
- Keep `inkvault:tts-provider@0.1.0`, bounded HTTP/WebSocket transport, decoded-audio playback and the Edge community provider gated. They require live plugin host-call lifecycle conformance plus a separate network/privacy/threat-model decision and target-host verification. Do not disguise an unexecutable WIT/sample as an activated provider.
- Add no Cargo dependency in this migration.

## Consequences

Static-row glyph/background painting now has one viewport paint callback rather than one callback per eligible text/number canvas while pointer geometry and rich fallbacks remain unchanged. The gain must still be measured on the reference Mac; this environment cannot establish the requested 30–40% CPU target.

Read Aloud is functional wherever the supported OS speech service exists (`/usr/bin/say` on macOS, `System.Speech` through non-interactive PowerShell on Windows, or `spd-say`/`espeak-ng`/`espeak` on Linux). Voice selection, rate UI, word-boundary metadata and provider-backed compressed-audio queues remain limitations. The public community-plugin surface is not broadened prematurely, and the earlier “plugin demonstration” remains the Markdown Cleanup `DocumentTransform`/Automation preview—not a search plugin.

## Evidence / benchmarks

- Pure projection tests cover Markdown semantics, YAML/code/image exclusion, Cyrillic selection ranges, CJK/emoji segment caps and malformed Markdown fail-open behavior.
- State-machine tests cover stale result suppression and ordered completion.
- Source audit checks the one-overlay/static-placeholder topology and host-owned revision/highlight contracts.
- Native Rust tests, Clippy and GPUI/macOS CPU measurements are required on a machine with Rust 1.98 and macOS; they were not available in the artifact environment.

## Migration / rollback

The viewport path is isolated in `ui/editor_viewport_paint.rs`; removing the module and restoring the former per-row paint closures returns to Iteration 28 behavior without changing projection or hit testing. Read Aloud state is session-only and adds no durable migration. Disabling/removing its command/UI integration leaves note data and the public plugin ABI unchanged.
