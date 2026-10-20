# ADR-0134: Iteration 87 fifth — every spelling threshold lives in `policy.rs`, exactly once

- Status: Accepted
- Date: 2026-10-20

## Context

The reader asked whether the platform spelling-autocorrect "confidence" can be controlled, and for
the thresholds to be gathered where they can be tuned.

The investigation found no knob to turn: `objc2-app-kit 0.3.2` exposes `NSSpellChecker` as
`checkSpellingOfString…`, `guessesForWordRange…` (an ordered `NSArray<NSString>` — **no scores**) and
`correctionForWordRange…` (one string); a grep over the whole binding for `confidence`, `threshold`
or automation keys finds nothing. The platform's confidence is expressed as **position in a ranked
list**, and the only control InkVault has is how deep into that list the plan reads. The engine takes
the first guess — the platform's own confidence ordering, consumed at depth 1.

But while verifying that, the sweep found the real defect the request pointed at: five call sites
carried their own copies of the same three numbers — scan-range caps, guess depth, all-caps letter
minimums — each with its own comment, each free to drift.

## Decision

**`core/src/spelling/policy.rs` is the one home of every threshold the subsystem consults (handbook
§8.1), and a call site that needs a number imports it.** The iteration swept the strays:

- `SCAN_MAX_RANGES` — the per-pass cap on flagged ranges (was inlined in the worker and the
  platform bridge).
- `PLATFORM_GUESS_DEPTH` — how deep into `guessesForWordRange`'s ranked list the system plan reads.
  Shipped value **1**, unchanged behaviour; the constant exists so the depth is a decision rather
  than a literal.
- `ORDERED_MARKER_MAX_DIGITS`, `ALL_CAPS_MIN_LETTERS` — the case rules' boundaries.
- The abbreviation table's bounds and score (`ABBREVIATION_*`, ADR-0135).

- **The shipped values are pinned by tests** (`the_shipped_thresholds_are_the_ones_that_were_measured`),
  because a sweep that is not pinned is a sweep that quietly re-tunes.
- **`PLATFORM_GUESS_DEPTH` is documented by its failure mode** (`a_guess_depth_beyond_the_ranked_list_would_silence_the_plan`):
  reading deeper than the platform ranks returns nothing, so the plan would go silent — the reason
  the depth is 1 and the reason it is named.
- **Behaviour is unchanged.** This ADR changes where numbers live, not what they are; the item was
  an investigation, and its outcome is the home, not a new value.
