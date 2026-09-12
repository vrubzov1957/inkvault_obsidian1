# ADR-0026: Iteration-35 profiled UI and Read Aloud boundary observability

**Status:** Accepted  
**Date:** 2026-09-12

## Context

Iteration 35 starts from target-host feedback on Iteration 34 rather than from a speculative UI
rewrite. The supplied macOS run exposed two GPUI integration defects (`tooltip_show_delay` missing
its extension-trait import and duplicate hover-style application during drag), plus a dynamic
settings label type mismatch. Its render trace was collected from Cargo's ordinary `dev` profile,
explicitly reported as unoptimized, while sustained process CPU was much larger than the measured
InkVault-owned render scopes. Search/list gestures also invalidate the monolithic workspace and
therefore rebuild editor/sidebar surfaces together; that boundary is observable, but a component
split is too large to justify before an optimized-profile comparison.

Read Aloud still has an audible gap even after the worker poll interval was reduced. Both the system
backend and prepared plugin backend currently hand each segment to a fresh platform process, so the
remaining seam may contain process/player startup, provider trailing silence, or a not-yet-ready
next segment. The host has no truthful audibility callback for `/usr/bin/say`, so it cannot infer
which portion is audible without additional target telemetry.

## Decision

1. GPUI interactive rows have one hover-style declaration. Drag insertion feedback is folded into
   that declaration, and delayed tooltips explicitly import GPUI's stateful interactive extension
   trait. This is an API invariant, not a panic-recovery workaround.
2. The Read Aloud Activity Rail action opens a host-owned centered launch palette. Detailed provider,
   buffer and chunk controls remain in the existing left settings surface opened by the palette's
   settings button. Both surfaces drive the same `ReadAloudState`/worker and do not create a second
   playback authority.
3. Playback and file rendering use one persisted `chunk_target_chars` setting routed through the
   existing `SpeechChunkPolicy`. The UI may adjust the target only inside that policy's bounds; the
   provider hard cap remains authoritative.
4. `INKVAULT_RENDER_TELEMETRY=1` also enables content-safe TTS seam diagnostics. The worker records
   segment completion, next-segment readiness, prepared age, host handoff and process-spawn time;
   inspectable PCM/WAV output records estimated trailing near-digital silence. Spoken text and
   credentials are never logged. MP3 trailing silence remains unknown without a decoder.
5. Provider synthesis retries transient network/remote-provider failures up to five attempts with a
   bounded exponential 250/500/1000/2000 ms backoff and an explicit connect timeout. Policy,
   credential and local playback errors remain fail-fast. No sleep/retry authority is delegated to
   guest plugins.
6. The interactive development profile keeps debug assertions while using modest optimization
   (`opt-level=1` for workspace code and stronger dependency optimization). `just perf-dev` uses a
   release-derived symbol-bearing `profiling` profile as the comparison baseline. No editor/GPUI
   invalidation architecture is rewritten until the same target workload is captured under this
   profile.
7. Trailing-silence measurement is diagnostic only. Provider bytes are not trimmed until target
   traces establish that a stable, format-safe silence tail is materially responsible for the seam.

## Consequences

Target debug builds may compile somewhat slower but are less distorted by opt-level-0 GPUI/text
work. The new profiling recipe makes CPU/FPS comparisons actionable without pretending source-scope
wall time accounts for GPUI's internal layout/composition work. A future optimized trace can justify
splitting the monolithic `WorkspaceWindow` into independently invalidated entities if cross-surface
rebuilds remain a dominant cost.

Read Aloud now reports where the host boundary time goes and tolerates short transient network
failures more robustly, but this iteration deliberately does not claim physically gapless system
speech: `/usr/bin/say` and the platform player expose process lifetime rather than audible onset.
