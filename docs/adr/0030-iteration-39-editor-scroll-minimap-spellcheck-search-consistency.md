# ADR-0030: Iteration 39 editor scroll ownership, minimap hit geometry, platform spellcheck and search commit consistency

- Status: Accepted
- Date: 2026-09-12
- Extends: ADR-0027, ADR-0029

## Context

Iteration 39 starts from native test feedback against Iteration 38. The failures cross four surfaces,
but they share two ownership problems: delayed work was allowed to act on stale UI/index state, and
pointer/platform integrations used approximated rather than authoritative geometry/API boundaries.

Observed symptoms were:

- vertical caret movement through list/task rows could fall back to raw Markdown source columns;
- an edit-driven caret reveal could survive a later keyboard/manual scroll and reclaim the viewport;
- the editor pointer could inherit an arrow cursor from an overlay hit surface;
- the minimap gesture used editor-list bounds instead of the painted minimap bounds and relied on a
  bubbled mouse-up after stopping propagation on mouse-down;
- macOS spelling requests could fail in the JXA bridge while the GPUI decoration path itself was
  already capable of drawing wavy underlines, and Windows had no platform adapter;
- initial indexing announced completion before a writer flush, incremental indexing could lose a
  file on a transient read failure, and managed-mirror creation reconciled before its display-name
  metadata was registered, causing that path to be skipped by the indexer.

The existing architecture still has the correct high-level boundaries: one canonical editor model,
one GPUI `ListState` scroll authority, spellcheck as revision-bound decoration, and SQLite FTS as a
disposable derived index. The correction should therefore tighten those boundaries rather than add
a second scroll model, editor widget or search authority.

## Decision

### Caret and viewport ownership

- A deferred caret reveal records `DocumentId`, `Revision` and cursor offset. It is valid only while
  all three still match the active edit.
- Keyboard movement and user-owned scrolling cancel any older deferred reveal before changing the
  viewport. Deferred work may never override a newer navigation gesture.
- For list/task rows, source positions inside the separately-shaped hanging prefix map to body visual
  column zero. Raw Markdown marker bytes are not allowed to become a vertical-navigation column.
- Exact shaped caret visibility is considered successful only when a real layout position exists.
  A merely-ready viewport is not sufficient; otherwise the precise follow-up must remain pending.
- The editor interaction surface and platform-input canvas both explicitly request `IBeam`, so
  overlay hit testing cannot change a text-editing pointer into the generic arrow.

### Minimap gestures

- The minimap captures its own painted interaction `Bounds<Pixels>` and derives click/drag ratios
  from those bounds only. Editor viewport bounds are not a coordinate substitute.
- Mouse down/move/up are handled on the same minimap interaction surface. A root-level handler is
  retained only as the release-out fallback so propagation cannot strand a gesture.
- A click still animates to the retained source target; a drag still starts only from the viewport
  marker after the threshold and drives the existing editor `ListState`.
- Starting any direct scrollbar/minimap/manual scroll cancels stale edit-driven caret reveal work.

### System spellcheck

- Spellcheck remains a platform service feeding ordinary GPUI text decoration; GPUI is not treated
  as the dictionary provider. GPUI 0.2.2's wavy underline is the rendering endpoint.
- macOS uses the documented compact `NSSpellChecker` spelling selector in a debounced background JXA
  process, enables automatic language identification and terminates the documented wrap by detecting
  a returned location before the requested start.
- Windows uses the Windows Spell Checking API (`ISpellCheckerFactory` -> `ISpellChecker::Check`) via
  a small PowerShell-hosted C# COM adapter. The adapter runs off the GPUI thread and returns UTF-16
  error ranges to the same platform-neutral worker. This preserves the repository's
  `unsafe_code = "forbid"` rule without a new Cargo dependency.
- `AppSettings.spellcheck` defaults on for macOS and Windows, remains user-toggleable under
  **Settings -> Editor -> System spell checking**, and code-like documents/runs remain excluded.
- Diagnostic mode records spellcheck request/result cardinality and platform failures.

### Search index visibility and diagnostics

- `IndexFinished` is emitted only after `IndexWriter::flush()` has acknowledged the startup queue.
  Successful startup flush also emits `IndexChanged`, so an already-open search is re-dispatched
  against committed data.
- Incremental create/change indexing retries transient file-read failures with a bounded backoff,
  flushes before `IndexChanged`, and reports queue/flush failures rather than silently discarding
  them.
- Managed external mirror metadata is registered before its reconciliation event. If a watcher still
  beats metadata, the body is indexed with the cache filename instead of being skipped entirely.
- Diagnostic search requests report vault Markdown count, committed indexed-document count, query
  generation/scope, hit count and incremental indexing cardinality. These logs are diagnostic-only
  and do not alter ranking or result semantics.

## Consequences

- Caret reveal and manual navigation now have explicit recency/ownership, which removes a class of
  delayed upward viewport snaps without introducing another scroll state.
- List/task navigation uses what is actually shaped on screen rather than source-marker columns.
- Minimap click and drag use one coordinate space and one gesture lifetime, while the editor list
  remains the only scroll authority.
- Spellcheck is available on both requested desktop platforms through their system dictionaries and
  the existing GPUI decoration pipeline. Process-hosted platform adapters have nonzero startup cost;
  the bounded/debounced worker keeps that cost off the UI thread.
- Search "finished" now means reader-visible at the writer barrier, and a concrete managed-mirror
  event-order race no longer makes later-created files permanently absent from FTS.
- Diagnostic cardinality makes future missing-index reports actionable without enabling verbose logs
  in normal runs.

## Primary-source check

The platform portions were rechecked on 2026-09-12 against current primary documentation:

- Apple AppKit `NSSpellChecker` `checkSpelling(of:startingAt:)`: first misspelling is returned and the
  compact call wraps; this is why the bridge stops when a returned location is before `start`.
- Microsoft Spell Checking API: `ISpellCheckerFactory` is the client entry point; language support is
  checked with BCP47 tags and `ISpellChecker::Check` returns an `IEnumSpellingError` collection.
- GPUI 0.2.2 exposes a wavy underline style, so spelling remains a decoration rather than a second
  text input implementation.

## Verification

Source-audit guards pin the stale-reveal identity/cancellation, list-prefix column mapping, I-beam
interaction surfaces, exact minimap bounds/handlers, both platform spellcheck adapters, startup and
incremental index flush barriers, managed-mirror event ordering and diagnostic cardinality. Native
`cargo fmt/test/clippy/build`, macOS AppKit/JXA runtime, Windows Spell Checking COM runtime and visual
GPUI interaction tests remain mandatory on their target hosts because this artifact environment is
Linux and has no Rust toolchain.
