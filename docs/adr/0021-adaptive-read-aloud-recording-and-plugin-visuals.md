# ADR-0021: Adaptive Read Aloud buffering, background recording and bounded plugin visuals

**Status:** Accepted  
**Date:** 2026-09-09  
**Refines:** ADR-0020 pipeline policy and plugin-package presentation metadata.

## Context

Iteration 30 made Read Aloud host-owned and bounded, but sentence-per-request speech projection was
still too fine-grained for network providers, the pipeline had no user-visible buffer diagnostics,
and prefetched work was not tied to measured provider throughput. There was also no independent
whole-document render lane for creating an audio file.

Community plugins could contribute Activity Rail commands, but their visual identity was a generic
host icon. Allowing arbitrary image URLs or arbitrary package paths would conflict with the existing
immutable local plugin store and would create a new network/file authority solely for decoration.

## Decision

- Speech projection targets medium provider batches around 500 Unicode scalar values. Sentence
  boundaries remain preferred, but adjacent readable blocks/paragraphs may share one provider
  request and retain `\n\n` structural pauses. Oversized sentences are split on whitespace and
  one request is capped at 650 characters. Fenced code/frontmatter exclusions are hard batch
  boundaries and are never represented by highlight ranges. A non-selection caret forces a batch
  boundary at the first readable speech unit at/after the caret so "read from caret" never starts by
  replaying earlier text merely because it shared a provider-sized batch.
- Playback remains a host-owned ordered pipeline. A new session queues only the current chunk; the
  next chunk is admitted after the current chunk reaches `Prepared`. A third visible/lookahead slot
  is queued only after measured synthesis is real-time-or-slower (`audio_seconds / render_seconds
  <= 1`) **and** the current plus next chunks are already ready/playing. This keeps the waterfall
  demand-driven instead of turning the three-slot display into an unconditional cache. The worker
  still caps concurrent provider synthesis at two as a safety bound.
- Provider diagnostics are process-local only: state, character count, render duration, estimated
  audio duration, characters/second, audio/render ratio and retry count. They are not telemetry and
  are not persisted.
- Transient TTS transport failures use a host-owned bounded retry policy: maximum three attempts,
  exponential 250 ms / 500 ms backoff. Network failures and explicitly reported remote-provider
  failures may retry; policy, credential and playback errors fail immediately. Guests do not own
  retry timing or gain new transport capabilities.
- "Record" is a separate host thread/lane from playback. It renders the complete readable document
  serially with the same provider policy, reports `rendered / total` progress, assembles one bounded
  output and writes it to the system Downloads directory only after successful completion. Provider
  MP3 remains MP3; PCM / compatible 16-bit PCM WAV becomes one WAV. System-voice playback cannot be
  recorded through this path because it does not return provider audio bytes.
- Recording is not a persistent TTS cache. Audio chunks append to a private bounded temporary file
  (512 MiB cap), rejects mid-document format/sample-layout changes, and only a complete result is
  copied into Downloads. Cancellation prevents publication or further chunks after the current
  bounded provider request returns; the private partial file is removed on every exit path.
- Plugin manifests may declare optional `icon = "<basename>.svg"` and `color = "#RRGGBB"` metadata.
  The icon must be a package-local SVG basename. Install validates a bounded passive SVG, copies it
  into the immutable app-owned plugin directory as `icon.svg`, and host UI addresses it through a
  plugin-ID virtual asset path. The declared color tints `currentColor`; plugins do not receive
  arbitrary GPUI/UI authority.
- Activity Rail ordering remains split into System and Community sections. Visual metadata changes
  icon rendering only; it does not weaken the cross-section drag prohibition or separate persisted
  orders established in Iteration 30.

## Editor/minimap hot-path implementation note (same-iteration correction)

Target-host testing rejected both the first common-row prepaint experiment and the interim
256-visual-row minimap tile cache. The prepaint experiment is reverted to Iteration-30 ownership;
the tile design still allowed synchronous cold raster/image work to be triggered by scroll position
and the next target test reported worse CPU. ADR-0022 is the authoritative final Iteration-31
correction: the interactive minimap uses one bounded sampled atlas keyed only by immutable
content/theme/device identity, stable source-unit viewport geometry, and a separate overlay.
Frame-local editor geometry remains compact and does not become a second scroll model.

## Consequences

Network TTS gets fewer small requests across normal paragraph boundaries, explicit bounded backoff
and observable buffer health without creating a general networking runtime. Background export stays isolated from audible playback and
fails closed on incompatible provider output. Plugin illustrations are deterministic app-owned
assets rather than remote content.

The iteration cannot claim a concrete macOS CPU percentage from the corrected renderer change
without target Instruments/GPUI profiling; the source-level claim is limited to removing repeated
minimap raster/image churn, bounding cold-tile scans, stabilizing minimap geometry, and avoiding
frame-local pointer-row hashing.
