# ADR-0158: Iteration 91 — the sentence rule runs inside the correction, not after it

- Status: Accepted
- Date: 2026-10-21
- Supplements: ADR-0091 (sentence capitalisation), ADR-0090 (a landed correction is one edit)

## Context

The reader: when the platform's autocorrect fixes the word that opens a sentence, the capital letter
is not applied; without a platform correction it works.

Both halves were behaving exactly as written. `after_spelling_edit` asks three plans in one chain —

```
apply_layout_plan || apply_system_plan || apply_capitalization_plan || accept_spelling_proposal
```

— and `||` short-circuits: a landed system correction returns `true`, so the capitalisation rule never
runs. The correction itself could not have supplied the capital either: `system_plan_from` applied
`with_initial_capital` only when the *source* word was already capitalised (`word.chars().next()
.is_some_and(char::is_uppercase)`), and the case the reader reports is the opposite — a lowercase
word at the start of a sentence whose correction comes back lowercase from a checker that does not
know about sentences.

So two rules that should compose were competing, and the loser was the reader's capital.

## Decision

**The capital is part of the correction, and "does this word open a sentence" is one predicate.**

- `models::spelling_state::word_opens_sentence(source, word_start)` is that predicate, extracted from
  `capitalization_plan` (which asked it inline) and now asked by both callers. Two copies would be two
  answers to the same question, and the reader would see one applied and the other not — which is the
  defect itself.
- `models::spelling_state::suggestion_with_owed_case(suggestion, word, opens_sentence)` decides the
  case a landed correction carries: the reader's own capitalisation, **or** the sentence's. It is one
  function so the boundary's rule and the platform's correction cannot disagree, and it is idempotent
  (an already-capitalised suggestion passes through `with_initial_capital` unchanged).
- `system_plan_from` asks it, so the correction lands capitalised in the **same** edit: one undo
  entry, no second pass, and nothing for the short-circuit to swallow.
- The word is in the checker's own prose projection (`ranges`), so a word in code, a link target or a
  fence never reaches the question — the same exclusion `capitalization_plan` states for itself.

## Consequences

- `потмо ` at the start of a sentence becomes `Потом `, in one edit. Mid-sentence it stays `потом `.
- A reader who capitalised the word themselves keeps their case, as before.
- The two rules now agree by construction rather than by luck of ordering, and `after_spelling_edit`'s
  chain keeps its shape: the short-circuit is correct once the earlier plan is complete.
- Pinned by `a_landed_correction_carries_the_capital_the_sentence_rule_owes_it` and
  `a_word_opens_a_sentence_after_a_period_a_line_or_a_marker` (the latter with the byte offsets
  spelled out, because every one of them is a word start in a two-byte-per-letter script).
