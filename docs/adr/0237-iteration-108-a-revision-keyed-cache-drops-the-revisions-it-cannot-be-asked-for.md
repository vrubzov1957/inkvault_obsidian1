# ADR-0237: A revision-keyed cache drops the revisions it can no longer be asked for

- Status: Accepted
- Date: 2026-11-08
- Scope: iteration 108, from `docs/working/inkvault-iteration-108-worklog-leak-audit.md` §6

## Context

Two editor caches key on `Revision`:

```rust
struct EditorPreparedBlockKey {
    document_id: DocumentId,
    revision: Revision,        // <- a new value on every keystroke
    projection_generation: u64,
    block_index: usize,
    theme_generation: u64,
}
```

with `EDITOR_PREPARED_BLOCK_CACHE_LIMIT = 2048` and `EDITOR_SHAPED_LINE_CACHE_LIMIT = 1024` entries.
A revision is what every edit produces, and a cached block of a past revision can never be hit again —
the next render asks for the *new* revision. So the two limits were filled with history: on the 1.9 MB
note in the reader's vault, 2048 prepared blocks and 1024 shaped lines of text that no longer exists,
retained until LRU eviction pushed them out one keystroke at a time.

The report also lists two things to check, which this iteration checked and did not change:

* `EditorNumberShapeKey` already keys on `(value, typography_generation, theme_generation)` — no
  revision — so a line number is shaped once per typography, which is what it should be.
* `theme::generation` bumps only when the resolved theme's name or colours actually change
  (`update_active` compares before incrementing), and `EditorSurface::typography_generation` bumps only
  when the font/size/zoom/reading-mode signature changes. Neither moves per frame, so the caches hit.

## Decision

`EditorSurface` remembers the `(document_id, revision)` pair it last swept for. When the pair moves, it
sweeps the prepared-block and shaped-line caches with `retain_current_revision`, keeping only entries
of the **active document at the current revision**. Every other document is left alone: it sits at its
own last revision, which is still its current one.

* One comparison per frame; the sweep runs once per edit, not once per frame.
* The sweep is a `HashMap::retain` over at most 2048 + 1024 entries — a few tens of microseconds on the
  frame that takes a keystroke, against re-preparing a screenful.
* A git preview is skipped: it renders a different source under the same document id and reports
  `Revision(u64::MAX)`, so sweeping to that value would throw the live document's blocks away and
  re-prepare them when the preview closes.
* Stale `lru` entries are harmless — `prune` checks that an entry still exists and still carries the
  stamp before honouring a deque entry — and `compact_lru_if_needed` drops them past its threshold.

## Consequences

* The two caches hold what the current frame can ask for, and the limits bound *distinct blocks* rather
  than *edits*. Memory no longer scales with how long the reader has been typing.
* A document that is edited and then left keeps its last revision's entries; that is one revision, not
  a history of them.
* The number-shape cache and the table-metrics cache are unchanged: neither keys on a revision.

## Alternatives considered

* **Remove `revision` from `EditorPreparedBlockKey`.** Rejected: it is what makes a stale block
  unservable. Without it, a block prepared for the old text would be handed to the new revision.
* **Lower the limits.** Rejected: it makes the *working* set thrash (a screenful plus overdraw is what
  the limits are for) to bound the *dead* set, which is the one to drop.
* **Sweep on the edit path instead of in render.** Rejected: the render is the one place that knows the
  revision being painted, and the edit path would need the same bookkeeping in a dozen handlers.
* **Sweep every document in the cache.** Rejected: the other documents' revisions are not known here,
  so it would either keep everything or throw away everything — and throwing away a background
  document's blocks costs a re-prepare on the next switch for no gain.
