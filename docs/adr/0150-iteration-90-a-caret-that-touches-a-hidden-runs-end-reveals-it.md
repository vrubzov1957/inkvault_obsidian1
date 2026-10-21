# ADR-0150: Iteration 90 — a caret that touches a hidden run reveals it, on both edges

- Status: Accepted
- Date: 2026-10-21
- Supplements: ADR-0137, ADR-0140, ADR-0144

## Context

The reader could not place a caret after the last `*` of `**Proxy**`: the stars stay hidden there,
so the end of the line cannot be edited.

Iteration 89 made that position *reachable* — a click past the glyphs, and one on the last glyph's
right half, now resolve to `block.source.end` (ADR-0140, ADR-0144) — but `RevealMode::reveals` used
`cursor >= start && cursor < end`, so a caret exactly at a run's end did not reveal the run. A line
that ends with a hidden run has no character after it, which means the only positions that can reach
its markers are the one inside the run and the one at its end; excluding the end left the position
reachable and uneditable — exactly the report.

`inline_reveal_spans_at` had the same off-by-one independently, so even a reveal rule that accepted
the end could keep a projection that was built with the old spans.

## Decision

**A hidden run is revealed when the caret touches it at either edge.**

`RevealMode::reveals` accepts `cursor <= end`, and `inline_reveal_spans_at` uses the same comparison,
so the projection that decides which spans to reveal and the key that decides when to rebuild it
cannot disagree. A caret one byte past the run (after a separating space) is still outside it.

## Consequences

- The closing `**` of a line that ends with it can be placed, seen and edited; a `**bold** tail`
  reveals its markers from the byte right after them and not from the space beyond.
- Both halves of the rule are pinned: `a_caret_at_the_end_of_a_hidden_run_reveals_it` in the display
  map golden tests, and the two call sites are pinned by `RevealMode::reveals` being the only
  authority in the builder.
