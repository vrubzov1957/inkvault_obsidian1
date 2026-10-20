# ADR-0128: Iteration 86 — the incremental scan window is widened to the margin *and then* to word boundaries, in that order

- Status: Accepted
- Date: 2026-10-20
- Supersedes: nothing. It restates, and makes true, the doc comment
  `SpellcheckMemory::changed_window` already carried:

  > The span is the difference between the remembered text and the new one — common prefix and
  > common suffix — widened to word boundaries and by `WINDOW_MARGIN_BYTES`, because a window that
  > cuts a word in half asks the checker about a word that does not exist.

  The comment described the intent; the code performed the two widenings in the order that cancels
  them.

## Context

The reader reports red waves under **part of a word**, seemingly at random, on words ten or more words
back from the cursor:

> `Подсветка` → `етка`, `Механизме` → `ханизме`, `Вопрос` → `прос`, `Зашить` → `ть`.

Every one of those is a **suffix**. That is the signature of a cut, not of a dictionary: the checker
was being handed a word that begins in the middle of a real one.

`changed_window` computes the changed span as the difference between the remembered text and the new
one, then widened it:

```rust
let mut start = expand_left_to_word(new, prefix);
let mut end = expand_right_to_word(new, new.len() - suffix);
start = start.saturating_sub(WINDOW_MARGIN_BYTES);   // ← undoes the expansion
…
end = end.saturating_add(WINDOW_MARGIN_BYTES).min(new.len());
```

`WINDOW_MARGIN_BYTES` is 96. Subtracting it *after* snapping to a word boundary moves the edge 96
bytes to the left — into whatever word happens to sit there. The margin is meant to widen the window
past the edit so the language-run logic sees context; applied in this order it also widens it past the
word the expansion had just protected.

Measured: on a 13 141-byte note, inserting one space at the midpoint produced a window starting inside
`Подсветка`, and the checker was handed `ветку`. The cut moves with every keystroke, and only the
fragments that are not themselves words are flagged — which is exactly "at random".

The reason it went unnoticed is that the invariant was **untested at the boundary**. The existing
incremental tests asserted that the window *contains* the edit, which a window that also starts
mid-word satisfies.

## Decision

**Widen by the margin first, step to a character boundary, and only then expand to a word boundary.**

```rust
let mut start = expand_left_to_word(new, prefix).saturating_sub(WINDOW_MARGIN_BYTES);
let mut end = expand_right_to_word(new, new.len() - suffix)
    .saturating_add(WINDOW_MARGIN_BYTES)
    .min(new.len());
// char-boundary snap first: `expand_*_to_word` slices at that index, and a non-boundary index is a
// panic rather than a wrong answer
while start > 0 && !new.is_char_boundary(start) { start -= 1; }
while end < new.len() && !new.is_char_boundary(end) { end += 1; }
// and now the invariant: the window begins and ends where a word begins and ends
start = expand_left_to_word(new, start);
end = expand_right_to_word(new, end);
```

- **The order is the rule.** Margin, then character boundary, then word boundary. The margin is a
  byte count and can land inside a character; `expand_*_to_word` slices the text at the index it is
  given, so a non-boundary index is a panic. The character snap has to happen before the word
  expansion, and the word expansion has to happen last, because it is the one that carries the
  guarantee.
- **The window's edges are word edges, and that is the invariant to test** — not "the window contains
  the edit". A window that contains the edit and starts mid-word is the defect.

## Consequences

- **Every token the checker sees is a token of the note.** The fragments cannot be produced by a
  window edge any more; a red wave is now always under a word the reader typed.
- **The window is a little larger.** Up to one word on each side — tens of bytes on a Cyrillic note.
  The pass is already coalesced at a floor (ADR-0112), so the extra bytes are free at the rate the
  pass runs.
- **The `None` shortcut is unchanged.** No memory, another document, a small note, an unchanged text,
  an edit too large to be worth a window — all still answer `None` and the whole document is scanned.
  This ADR only changes where the edges of the shortcut's window land.
- **The same ordering rule applies to any future widening.** A margin that is added before a
  semantic snap, or after it, is a different function; the doc comment now says which one is correct
  and why, so the next widening does not have to rediscover it.

## Verification

- `an_incremental_window_starts_and_ends_on_word_boundaries` — a 13 141-byte note, a space inserted
  every 11 bytes, and both edges asserted to be word edges for every window the shortcut produces
  (`checked > 100`, so the probe cannot pass by producing no windows). The failure message prints the
  eight bytes on each side of the offending edge, so a regression names the fragment.
- `a_window_pass_never_reports_a_fragment_of_a_word` (macOS) — the same invariant one level up,
  through the real system checker: no range the app can hold may begin or end inside a word.
- Both are in `crates/app/src/spellcheck.rs::window_boundary_tests`, beside the function, because the
  claim is about that function's arithmetic and the note it is measured on is the reader's own text.
