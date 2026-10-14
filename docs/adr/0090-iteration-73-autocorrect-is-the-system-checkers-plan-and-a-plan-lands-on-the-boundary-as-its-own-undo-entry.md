# ADR-0090 — Iteration 73: autocorrect is the system checker's plan, a plan lands on the boundary as its own undo entry, and the mark is the word and only the word

**Status:** accepted

**Supersedes:** two rules of ADR-0089, quoted where they are replaced. It replaces no other rule of
that record: the engine, the dictionaries, the confidence formula, the guarded transaction and the
bundled-dictionary mechanism all stand.

---

## Context

ADR-0089 delivered the spelling engine and, with it, an autocorrect whose answer arrived *after* the
boundary and was shown as an undo affordance. The reader tested it against Simplenote and reported
five concrete failures: the replacement happened worse than in Simplenote; the popup appeared only
after the space, when it was no longer wanted; it did not apply on `Enter` or `Tab`; it was not
anchored to the word; and the temporary underline covered the whole window in the accent colour, with
`cmd+z` removing the reader's space rather than the replacement.

The root cause of the first failure is a *design* fact, not a bug. ADR-0089's decision D6 says:

> without vault evidence (`F = 0`) the best possible score is `WEIGHT_UNIQUE + WEIGHT_EDIT`, so a
> threshold strictly above that makes "no evidence, no suggestion" a property of the formula rather
> than of a runtime branch.

`AUTOCORRECT_CONFIDENCE_MIN_PERMILLE` (750) is strictly above `WEIGHT_UNIQUE + WEIGHT_EDIT` (700), so
**a correction is unreachable for any word whose candidate is not already in the reader's vault**, and
`Ambiguity::from_candidate_count` refuses every word with three or more candidates outright. That is
the right calibration for *suggesting from the bundled engine*; it cannot be the mechanism for
*autocorrect*, because the reader's example — «Или чьл делаь совеьуебе» — fails all three ways: the
right answers are common words, the typos have many edit-distance-1 neighbours, and «совеьуебе» has no
edit-distance-1 neighbour at all. Simplenote does not have this problem because it has no autocorrect
code of its own: it delegates to `NSTextView`'s system autocorrection, whose corrections come from the
platform's language model.

The repository already runs that platform. `SpellcheckWorker` scans every revision with
`NSSpellChecker` (macOS) or the WinRT checker (Windows), and — since iteration 50 — carries the
platform's **ranked corrections** for every flagged word back with the ranges. That list *is* what
Simplenote's autocorrect is made of. The plan therefore comes from there.

## Decisions

**1. The plan popup shows the system checker's top correction for the flagged word under the caret,
live, while the reader types.** The pass that paints the red wave already asked the platform for the
corrections; deriving the plan from that answer costs no new platform call and no new worker. The plan
is *derived*, not stored: the word is the flagged range the caret sits in or has just closed
(`caret <= end + 1` covers both), it is read back from the document and matched against the pass's own
key, and a word the pass answered with "no corrections" silences the plan entirely. The bundled engine
still runs and its proposal still shows — as the fallback for a reader without a system pass, and for
the case-only fixes (brand spelling, sentence-start capitals) the system checker does not make. Where
the system pass has spoken, it wins; there is never a second popup to argue with the first.

**2. A plan lands on the boundary — space, `Enter`, `Tab` — as its own undo entry, and the popup goes
with it.** This replaces ADR-0089's post-boundary undo affordance: the popup is a *plan* while the
reader types and is gone the moment the correction lands, which is what the reader asked for twice
("it stays even when the space is pressed" was a bug, not a feature). The application is one guarded
transaction through `apply_ranged_edits_as_transaction`, which preserves the caret: the reader's space
stays theirs, the caret stays after it, and `cmd+z` removes the replacement and nothing else. `⌥↩`
applies the plan now — the same act, available before the boundary — and `Escape` (or the close
button) means *not that word*: suppress it for the session, and take back out whatever was already
applied.

**3. The temporary mark is the changed word, and only it, in the theme's link blue.** The applied
record now carries `marks` — the post-edit ranges of the tokens that actually changed — and the
editor's underline is drawn from those, not from the transaction's span; a whole-window underline was
the visible symptom of reusing the revert's range for the mark. The colour is the `Link` role, which
is the blue the reader already knows, rather than the accent the list markers take; both stay theme
roles.

**4. The popup is centred on the word.** `place_popup` centres horizontally on its anchor, and the
anchor is now the word's own rectangle — resolved from the painted block layout's run structure
(`source_byte_to_visible`, the mirror of the core's `visible_byte_to_source`) and
`EditorTextLayout::range_row_rects`, the same wrap-aware geometry the find bar's outlines are drawn
from. No second layout pass, no second source of truth for where a word is.

**5. The engine's request trigger moves from the boundary into the word.** ADR-0089 asked the engine
when the caret sat *just after* a boundary; the plan must be live *while typing*, so the trigger
inverts (`typing_context`): a request is sent while the caret sits immediately after a letter, and a
boundary requests nothing because a boundary is where a plan is applied. This does not touch
decision D6 or the threshold — the engine's answer is a fallback plan now, not the autocorrect
mechanism, and re-calibrating it is the evaluation harness's job, not this record's.

## Consequences

The per-word behaviour the reader asked for follows from decision 1 rather than from new correction
logic: every word the system checker flags gets its plan while it is typed and its correction at its
own boundary, exactly as in Simplenote. `«чьл»` keeps Simplenote's behaviour too — the system flags it
and offers no confident top correction, so nothing happens.

A plan is only as fresh as the pass behind it: the pass debounces 180 ms and the plan is validated
against the pass's own key, so a reader who types faster than the pass catches up sees the plan
arrive slightly late rather than see a wrong one. The spellcheck pass now runs when either the wave or
the autocorrect is enabled; the wave still paints only under its own setting.
