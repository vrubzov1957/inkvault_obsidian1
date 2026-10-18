# ADR-0112 — Iteration 82 third: the spelling pass coalesces at a floor, and a wrong-layout conversion outranks the system pass

**Status:** accepted

**Extends:** ADR-0090/0091 (the spelling subsystem and its boundary chain) and ADR-0096 (an applied
correction selects its word for undo).

---

## Context

The reader on macOS:

> "в начале правки быстро, но при быстром наборе ранее набранные слова подчёркиваются через 1–3 секунды"

The first half is the debounce's shape: a trailing debounce answers *late by construction* — the
first keystroke after a pause waits for the full delay. The second half is process spam: one pass per
keystroke under a held key, each an `osascript` launch, so earlier words waited in a queue behind
newer requests.

## Decision

**D1 — coalesce at a floor, do not debounce.** The worker blocks until a request exists, folds
everything that queued behind it into the newest, and enforces `MIN_PASS_INTERVAL` (140 ms) between
two passes. The first keystroke after a pause is scanned immediately — that is the whole of "fast at
the start" — and a held key costs one pass per floor, not one per character. A pass costs the same
whether the note is 2 KB or 100 KB, because the scan is a window over what changed, merged into the
remembered answer.

**D2 — a stale answer is rebased, not discarded.** An answer computed for text that has since been
edited is rebased by the edit's length change before it is applied, so underlines do not flicker away
and return. A range that straddles the edit is dropped: the new scan is its authority.

**D3 — a layout conversion is scored at its own level and jumps the queue.** `ghbdtn` must become
`привет`. The system checker also has an opinion — a same-script edit-distance neighbour — and used
to win. `wrong_layout_word` answers only when the word as typed is *rejected* by its own script's
dictionary and the remapped form is *accepted* by the other's; the change is scored
`LAYOUT_SCORE_PERMILLE = 990`, a level no other rule uses, and the boundary chain asks for it before
the system plan. What is deliberately not solved: a word that is a word in both scripts (`hello`
stays `hello`), because nothing in the text distinguishes the two and guessing would corrupt real
prose.
