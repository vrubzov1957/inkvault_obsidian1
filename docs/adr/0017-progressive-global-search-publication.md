# ADR-0017: Persistent search publishes immediate navigation candidates before FTS

**Status:** Accepted
**Date:** 2026-09-08

## Context

Smart Search v2 kept Nucleo in Spotlight and planned the persistent Search Sidebar as FTS-only. Testing in iteration 27 showed a UX regression: after every keystroke the old list remained visible through the 75 ms debounce and SQLite work, making the search feel non-reactive even though FTS itself remained fast. The requested product behavior is immediate visible adaptation followed by asynchronous enrichment.

## Decision

- On each Search Sidebar input mutation, synchronously query the already-resident Nucleo quick-open catalog for a small Markdown-file tranche and publish it immediately.
- Clear stale FTS rows for the previous query at the same time.
- Keep the existing 75 ms debounce, generation cancellation and SQLite FTS5 as the **sole full-text authority**.
- When FTS arrives, remove duplicate provisional path rows and publish the authoritative content hits; path-only candidates that FTS did not retrieve may remain as navigation matches.
- Restore selection by stable relative path when the asynchronous tranche changes the row composition.
- This does not create a second body-search engine and does not change indexed-content correctness.
- `Loose` search is an explicit session-local mode. When disabled, both the immediate Nucleo tranche and FTS path use the literal query. When enabled, layout/typo intelligence may add bounded fallback work.

## Consequences

This intentionally narrows the Smart Search v2 statement that Sidebar has no parallel Nucleo stream: Nucleo is now a transient navigation-first tranche, not a competing relevance authority. The search panel responds on every keystroke while heavier indexed/correction work remains cancellable and asynchronous.
