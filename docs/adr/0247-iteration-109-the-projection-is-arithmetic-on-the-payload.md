# ADR-0247: The projection is arithmetic on the payload, not a search of it

- Status: Accepted
- Date: 2026-11-09
- Scope: iteration 109, item 2c

## Context

A note with one two-megabyte base64 image ran at 2 fps, and the sidebar at 10–15 fps. The render
path was already content-keyed, so the cache was not the problem: `INKVAULT_PROJECTION_TRACE=1`
showed `project_line` taking about 40 ms per call, which is two and a half frames.

Two lines were responsible, and neither was doing anything a payload of that size needed:

1. `project_line` had already located the image target with `target_start..target_close`, then ran
   `text[target_start..target_close].find(target)` **again** to find where the target began after
   leading whitespace. On a two-megabyte line that is a second pass over the payload for a number
   that is the length of the leading whitespace.
2. `split_table_cells` scanned a line byte by byte to answer "is this a pipe-table row". It is
   called for the header and the separator of every adjacent line pair on every projection, so a
   two-megabyte line paid about 2 ms per call to answer "no".

## Decision

> **The projection is O(payload), and the constant is arithmetic, not scanning.**

- `trimmed_start = target_start + (raw_target.len() - raw_target.trim_start().len())`: the leading
  whitespace is *measured*, not searched for. `trim_start` walks only the whitespace.
- `split_table_cells` returns `None` immediately when the line contains no `|`, so a payload line is
  answered in one `memchr` pass instead of a byte-at-a-time loop with escape and code-span state.
- The budget is a **test**, not a claim:
  `projecting_a_two_megabyte_payload_stays_within_one_frame` builds a 2 MB image line, takes the
  **minimum** of five runs and requires under 16 ms. It is `#[ignore]`d because `cargo test` runs
  unoptimised, where the same work costs an order of magnitude more; it is run in release.

The minimum rather than the mean is the measurement: a scheduler that takes the core away
mid-projection says nothing about the projection, and every machine has such moments.

## Consequences

- Measured on this host in release: 21–25 ms before, well under 16 ms after (the trace shows the
  remaining cost spread evenly across the phase counters rather than concentrated in one).
- A projection still walks the payload once — the content key that makes the render path cheap is
  itself O(n) — so the honest claim is "one pass, not two, and no scan for a question already
  answered".
- The table check now costs one `memchr` per line pair even for ordinary prose, which is cheaper
  than the loop it replaces on every line, not only on payloads.

## Alternatives considered

- **Cache the projection by revision.** It is already cached; the miss is what cost 40 ms, and an
  edit invalidates it by definition.
- **Skip projection for lines over some length.** A second rule about what a note may contain, and
  the reader's line was legitimate Markdown.
- **Make the budget test unconditional.** A wall-clock assertion in the debug profile fails on a
  loaded machine and teaches nobody anything; the release run is the measurement.
