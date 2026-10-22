# ADR-0147: Iteration 90 — a line break ends the correction radius

- Status: Accepted
- Date: 2026-10-21
- Supersedes: the byte-budget reading of ADR-0091 for line breaks
- Supplements: ADR-0092

## Context

The reader reported that a word they **rejected** was still replaced after `Enter` — even two line
breaks later, with the caret a paragraph away from the word.

ADR-0091 let the caret sit at most `BOUNDARY_SLACK_BYTES` (4) past a flagged word and still count as
closing **that** word, provided the bytes in between were all separators. The budget was measured
for same-line typing: Tab's indent unit is four spaces, and the deferred apply of ADR-0092 needs the
room. But a newline is **one** byte, so `word\n\n` — two paragraphs later — was inside the budget.
The word had already been closed by the first separator, had its chance, and could still be
corrected from the new paragraph.

The dismissal half had a second defect: `dismiss_boundary` scanned back from the boundary over
non-whitespace only, so a word dismissed *after* a space (`word |`) could not be found when the next
boundary arrived — the record was spent, no suppression was recorded, and the word stayed
correctable.

## Decision

**A line break is a terminal boundary for the word it closed, and it is terminal as a whole run.**

`closing_tail_is_one_boundary(tail)` is the rule, and it is one function used by the plan derivation
and by the dismissal:

- a single `\n` (or `\r\n`) is the boundary itself — pressing `Enter` at the end of a word closes it
  and a correction may land there;
- any tail containing a line break plus anything else (`" \n"`, `"\n\n"`, `"\n "`) is the reader
  moving on, and a new paragraph is not a place to land a correction from the previous one;
- a tail with no line break keeps the same-line budget, so punctuation and Tab's indent unit behave
  exactly as ADR-0092 measured them.

`dismiss_boundary` requires the byte at the boundary to be a separator and trims *whitespace* before
scanning back for the word, so `Escape` after a space records the word that the space closed and the
next `Enter` still suppresses it.

## Consequences

- A rejected word can no longer be replaced across a paragraph break, however many breaks the
  reader typed.
- The same-line deferred apply is unchanged: `word, ` and `word — ` still land when the pass answers
  late.
- Pinned by `a_blank_line_or_a_second_separator_ends_the_correction_radius`,
  `the_boundary_rule_keeps_same_line_punctuation_and_ends_at_a_line_break` and
  `a_dismissed_word_behind_a_separator_is_suppressed_on_the_next_boundary`.
