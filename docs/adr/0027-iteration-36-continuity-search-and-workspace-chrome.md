# ADR-0027: Iteration-36 continuity, search commit visibility and workspace chrome

**Status:** Accepted  
**Date:** 2026-09-12

## Context

Iteration 36 is driven by target-host evidence. The optimized profiling capture lowers fast-scroll
CPU from the prior unoptimized range to roughly 19-33% while still sustaining about 47-57 editor
frames/s; InkVault-owned row/tree/build/paint scopes remain small compared with the 4 s interval.
That does not justify a renderer/entity rewrite without a reproducible visual-jank trace.

The TTS trace shows the following segment was already prepared for tens of seconds before the
current segment ended, while host handoff/spawn was only about 1-10 ms. Network/prefetch starvation
therefore cannot explain the observed Edge seam. The Python `edge-tts` reference yields MPEG audio
frames incrementally and appends successive frames directly to one output stream; InkVault's current
0.1 provider ABI instead returns one complete segment payload and the host starts a player process
per segment. For the system backend, the host additionally started `/usr/bin/say` itself at the
audible boundary, serializing local synthesis startup with playback.

Target compilation also proves GPUI 0.2.2 has no `tooltip_show_delay` method on `Stateful<Div>`.
The prior ADR-0026 assumption that importing an extension trait would provide it was incorrect.

Finally, filesystem reconciliation already queued FTS upserts for created/changed notes, but a
search generation could complete before the asynchronous index writer committed that upsert and was
not automatically re-dispatched afterward. This made newly added note bodies appear unsearchable
until another query mutation.

## Decision

1. Keep the Iteration-35 optimized rendering profile and current renderer architecture. No new cache,
   child-entity split or paint redesign is accepted from this capture alone.
2. The Read Aloud rail entry owns one bottom floating panel. The rail opens it but never toggles it
   closed; explicit close stops playback. Provider/start/stop/render/current-file actions, settings,
   status and active transport controls all live in this one panel.
3. On macOS, system speech is rendered ahead with `/usr/bin/say -o` on the existing bounded synthesis
   lane. The prepared private AIFF is then handed to the same platform-player boundary as plugin
   audio. Other platforms retain the direct system process until an equivalent native render path
   exists. Telemetry reports whether playback used `prepared-audio` or the fallback live system
   process.
4. Do not special-case Edge protocol in the host. Truly streaming provider playback needs a future
   provider ABI/player-queue design that can preserve bounded capabilities and per-chunk follow
   semantics. The supplied Python reference is architectural evidence, not code to embed.
5. Search-index `Flush` is an explicit writer barrier. Watcher/reconcile delta reindexing flushes
   after queued deletes/upserts, then emits `IndexChanged`; an active FTS query is re-dispatched only
   after that barrier. FTS5 remains the sole body-search authority.
6. GPUI 0.2.2 file details use supported `.tooltip(...)`; unsupported
   `tooltip_show_delay(...)` is removed. Long names are soft-breakable and the tooltip owns natural
   vertical height. A custom timer-based tooltip scheduler is deferred rather than adding a second
   hover state machine just to retain the old two-second delay.
7. Workspace chrome may use a draggable breadcrumb region between history and right-side document
   controls. Source Control moves to the right cluster between scroll-to-top and reading mode. Tree
   and flat-file visual changes remain presentation-only over the same vault/session models.
8. `show_markdown_source` defaults on for new/default settings. Existing persisted user preference is
   not overwritten.

## Consequences

The local macOS voice no longer performs synthesis-engine startup at every audible chunk boundary,
so target testing can isolate the remaining player/encoded-boundary seam. Edge can still have a seam
because the current bounded WIT ABI and per-segment platform player are not a continuous audio
stream; that limitation is explicit rather than hidden behind provider-specific host code.

New filesystem notes become body-searchable without requiring a second keystroke/query change once
the index writer commits the delta. The flush barrier is deliberately narrow and used off the GPUI
foreground thread.

The old delayed-tooltip claim in ADR-0026 is superseded by this ADR for GPUI 0.2.2. Native Rust/macOS
build, playback and visual verification remain target-host gates.
