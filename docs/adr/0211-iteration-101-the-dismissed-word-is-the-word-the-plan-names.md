# ADR-0211: The dismissed word is the word the plan names

- Status: Accepted
- Date: 2026-10-28
- Scope: iteration 101

## Context

`Escape` sometimes left the correction plan on screen instead of cancelling it. The plan is keyed by
its word, lowercased: dismissing inserts that key into the suppression set, and the plan is only
cancelled when the key the dismissal computes is the key the plan carries.

The dismissal computed its word with `char::is_whitespace` as the separator. The plan — and
`closed_word_range`, which decides whether a plan belongs to the caret — uses `is_word_separator`,
which is *every character that is not a letter or a digit* (ADR-0095). The two disagreed on
punctuation:

* `(teh` with the caret after the `h`: the dismissal named `(teh`, the plan named `teh`;
* `ab ,cd` with the caret just past the comma: the dismissal grew the run across the separators into
  `ab ,cd`, which is neither word.

Neither key matched, so `Escape` suppressed something no plan asked about and the plan stayed.

## Decision

One rule for the run, in one function. `word_run_ending_at(source, end)` returns the alphanumeric run
that ends at or before `end`, skipping separators immediately before it. `dismiss_boundary` (the
completed-form suppression) and `word_run_at` (the word the caret is at) both go through it.

`word_run_at` grows the run past the caret **only when the caret sits on the run's end** (`run.end ==
caret`). A caret separated from the run by punctuation is at the word that punctuation opened, and
the word it is at is the one the punctuation closed; growing across the gap produced a third string
that is neither.

The plan, the dismissal and the boundary now name the same word for the same caret, and a test holds
the two against each other (`a_plan_behind_punctuation_is_dismissed_by_the_word_it_names`) rather than
asserting each in isolation.

## Consequences

`Escape` cancels the plan the reader is looking at, whatever punctuation the caret has crossed, and
the same key is what a completed form suppresses on the next space.

`word_run_at` returns `None` for a caret behind punctuation with no word before it, which is the
state the reader described as "Escape does nothing here" and is correct: there is no word to dismiss.

Pinned by the audit guard *Iteration 101 one predicate names the surface above the editor and the
correction popup asks it*, and by the two tests above.
