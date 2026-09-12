# ADR-0025: Iteration-34 sidebar files, Git changes and playback-seam diagnostics

**Status:** Accepted  
**Date:** 2026-09-12

## Context

Iteration 34 adds a second file-navigation projection, richer file ordering, a Source Control panel,
opt-in timed Git commits, and removes a deterministic Read Aloud segment-boundary delay. The supplied
render telemetry also shows sustained 90–100% process CPU while the measured InkVault-owned render
scopes account for only a small fraction of each four-second interval, including intervals with zero
editor cache misses. Blindly rewriting editor/minimap caches would therefore optimize the wrong
boundary without evidence.

## Decision

1. The flat Files view is a projection of the same vault tree, not a second filesystem model. It
   owns independent sort/session state; its Manual order is stored in vault metadata beside, but
   separately from, the tree Manual order.
2. Filesystem creation time is observed as optional metadata. Platforms/filesystems that do not
   expose it keep `None`; UI sorting remains deterministic and tooltips display `Unknown` rather
   than inventing a timestamp.
3. Git change management is available only for an exact-vault repository (`GitRepoState::Ready`).
   The worker derives changed paths from porcelain-v2 status, serializes stage/commit operations,
   and path-limits individual commits. Automatic commits are opt-in, default off, and stage only
   paths Git reported as changed.
4. Read Aloud keeps one worker and the existing platform players. The active playback poll is
   shortened from the old 20 ms boundary wait to 2 ms (5 ms while only synthesis is active), while
   idle polling remains 20 ms. This removes InkVault's deterministic stitch delay without adding a
   second audio engine; platform process startup remains a target-host verification item.
5. Render telemetry is extended instead of applying speculative performance rewrites. Document
   size becomes an interval gauge rather than a per-frame accumulator, scroll distance is wired for
   editor/search surfaces, and tree/flat/global-search/Spotlight build + row scopes are reported.

## Consequences

Tree hierarchy remains filesystem-authoritative, while the flat view can be sorted or manually
ordered without moving files. Git automation cannot silently absorb paths outside Git status and
stays disabled unless the user opts in. Read Aloud removes the known worker-side 20 ms seam, but a
claim of physically gapless system audio still requires macOS playback measurement. The next
performance capture can distinguish application row/build work from GPUI/layout/composition work
before further optimization.
