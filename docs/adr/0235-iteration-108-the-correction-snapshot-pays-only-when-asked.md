# ADR-0235: The correction snapshot pays for its delete index only when a typo query asks

- Status: Accepted
- Date: 2026-11-08
- Scope: iteration 108, from `docs/working/inkvault-iteration-108-worklog-leak-audit.md` §5

## Context

`CorrectionSnapshot` held three copies of the vocabulary and rebuilt all of them on every index
version change:

```rust
pub struct CorrectionSnapshot {
    terms: Vec<CorrectionTerm>,           // one String per term
    exact: HashMap<String, usize>,        // a clone of every one of those Strings
    deletes: HashMap<String, Vec<usize>>, // up to 750 000 keys, each a String and a Vec
    stats: CorrectionBuildStats,
}
```

Measured on the reader's vault: **122 517 distinct terms** (70 334 with `docfreq ≥ 2`). So one
snapshot was ~122 k duplicated strings plus a delete table that can reach 750 k keys and 2 M postings
— tens of megabytes and hundreds of thousands of allocations, built eagerly, and rebuilt whenever
`data_version` moved. With the index rewriting all 550 notes every few seconds (ADR-0234), that was a
rebuild storm on top of the reindex storm.

The reader's snapshot channel was `std::sync::mpsc::channel` — unbounded — and its consumer only
drains it when a search request arrives, so a storm could queue snapshot after snapshot with nobody to
take them.

## Decision

**One copy of each term, and the expensive half is built on demand.**

* `exact` is gone. `terms` is already sorted by text, so `binary_search_by` answers the same question
  (`evidence(token)`) from the one copy. The sort was already there for `dedup_by`; the map was a second
  index over a structure that is its own index.
* The delete index lives in a `OnceLock<DeleteIndex>` and is built by the first `best_candidate` call.
  `query_intelligence::plan` only reaches that call when a query has exactly one unknown natural word
  of four characters or more, so "the first typo query" is a real trigger and not "the first search".
  A session that never asks a typo question never pays for the table.
* `CorrectionBuildStats::deletes_built` says whether the numbers describe a built table. Without it,
  `delete_keys = 0` before the build would read in the log as "the corpus has no delete keys", which is
  the opposite of the truth.
* The reader's snapshot channel is `sync_channel(1)`: at most one snapshot waits while another is
  built. The builder blocks instead of queueing, and the refresh signal that arrived while it was
  blocked is drained on the next loop, so no update is lost.

## Consequences

* A snapshot's steady-state memory is one `Vec<CorrectionTerm>` — the corpus itself — instead of three
  copies of it.
* The first typo query of a session pays the table build. That is a one-off cost on a path the reader
  is already waiting on (a search), and it replaces a cost that was paid on *every* rebuild whether or
  not anyone searched.
* `stats()` now returns by value (it is computed from the `OnceLock`), and it is `Copy` — no caller
  holds a reference across a build.
* The key/posting caps are unchanged. They are what typo correction on a 122 k-term vault depends on,
  and shrinking them to a byte budget would silently disable typo correction on the reader's own
  vault — a behaviour change the task did not ask for (see the iteration 108 report, "not done").

## Alternatives considered

* **Cap `deletes` at a 16 MiB budget instead of 750 k keys** (the report's suggestion). Rejected for
  this iteration: on this corpus a 16 MiB budget is reached well before the 750 k keys, so it would
  disable typo correction rather than make it cheaper. Laziness removes the cost that mattered — the
  rebuild storm — without changing when typos stop working.
* **Keep `exact` and drop the sort.** Rejected: the sort is required by `dedup_by` regardless, and a
  `HashMap` over 122 k short strings is both bigger and slower than a binary search over an array that
  is already sorted.
* **Build the delete index on a background thread ahead of the first query.** Rejected: it puts the
  cost back on a timer, which is the arrangement this ADR removes, and it would build a table for
  sessions that never ask.
* **`Arc`-share the delete table across snapshots.** Rejected as a later optimisation: the table is a
  function of the whole term list, so it cannot be shared across two different corpora, and the
  rebuild is what makes it expensive, not the copy.
