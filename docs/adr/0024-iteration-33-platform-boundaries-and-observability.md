# ADR-0024: Iteration-33 platform boundaries and observability

**Status:** Accepted  
**Date:** 2026-09-11

## Context

Iteration 33 exposed a UTF-8 boundary panic in background indexing and confirmed that the existing
render telemetry described InkVault-owned work but not the size of the document/projection being
processed. The requested macOS Now Playing and OS spell-check features require AppKit/MediaPlayer
objects with lifetimes and callbacks that are not represented by the current safe Rust/GPUI layer.

## Decision

1. Byte-budgeted text scans must clamp at a UTF-8 scalar boundary before slicing.
2. Render diagnostics add source-byte and projected-block volume; they remain opt-in and do not
   change the normal render path.
3. Spotlight keeps its input geometry stable; asynchronous result growth is presentation-only and
   uses GPUI keyed ease-in-out animation.
4. Native MediaPlayer remote controls and `NSSpellChecker` are separate macOS bridge spikes. They
   must not be simulated with `afplay`, shell heuristics, or a second editor dictionary model.

## Consequences

The indexer is robust for Unicode-heavy notes, and telemetry can correlate CPU with input/projection
volume before optimization. The two Apple integrations remain explicit follow-up work requiring
target-host validation, packaging/signing review, and UTF-16 source-range mapping for spell marks.
