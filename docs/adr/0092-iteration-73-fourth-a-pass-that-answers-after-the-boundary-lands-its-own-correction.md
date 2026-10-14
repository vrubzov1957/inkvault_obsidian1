# ADR-0092 — Iteration 73, fourth: a pass that answers after the boundary lands its own correction

**Status:** accepted

**Supersedes:** nothing. This record makes the second and third revisions' boundary apply
*reachable at typing speed*. Every mechanism of ADR-0090/0091 stands.

---

## Context

The reader confirmed the boundary autocorrection works — "почти как надо" — with one remaining
failure: **at fast typing speed the correction does not happen**. The space lands while the system
checker is still thinking; the pass's answer arrives after the boundary and, having nowhere to
go, corrected nothing. The reader suggested an asynchronous queue-semaphore and asked what
Simplenote does.

What Simplenote does is the answer to a different question: its desktop autocorrect is a **static
local dictionary applied synchronously at the keystroke** — `teh → the` needs no checker, so it
can never miss. For arbitrary misspellings no local dictionary can exist (that is the whole reason
the platform checker runs in a worker), so the platform answer is inherently asynchronous. The
property worth stealing from Simplenote is not its queue — it is that **the correction always
lands**. Ours can land late-but-instantly: when the answer arrives and the reader is still sitting
just behind the word it was for, the plan applies right then.

Two further facts made the miss worse than necessary:

- **A result one revision behind was refused outright.** `apply_spellcheck_result` required
  `document.editor.revision() == result.revision`; the boundary keystroke that closed the word is
  precisely the edit that moves the revision one past the request, so the most useful result of
  all was the one discarded.
- **Wave-off + popup-on accepted no results at all.** The dispatcher runs the pass when *either*
  setting is on (ADR-0090), but the applier stored results only when the wave's `spellcheck` was
  on — a configuration where the plan could never exist.

## Decisions

**D1 — the deferred boundary apply.** When a pass result is drained and the caret still sits just
behind a flagged word — at most one boundary insertion of slack, and **only separators** between
the word and the caret, at least one of them **typed** — the plan derived from that result lands
immediately, through the same `accept_system` machinery: one guarded edit, one undo entry, the
word as the temporary mark. The typed-separator requirement is what separates the apply's moment
from the popup's: the caret exactly at a word's end is *typing*, where the reader may still be
writing the word, so nothing lands on its own there. The accept's read-back guard
(`slice(range) == word`) is what makes deriving from a possibly stale result safe: a range that no
longer spells its word is refused, never overwritten.

**D2 — a result older than the buffer is usable for exactly that.** A result whose revision is
behind the document's is no longer refused wholesale: the deferred apply is attempted from the
result's own ranges and suggestions, and **the ranges are not stored** — the next pass owns the
document. A result newer than the buffer remains impossible and refused. The all-separators tail
is what keeps the stale derivation honest: if the reader has typed the next word's first letter,
the tail contains it, and the missed correction is missed — the same trade Simplenote makes.

**D3 — either setting accepts a result.** The applier's gate matches the dispatcher's: the wave
setting gates the wave's paint, the popup setting gates the plan's derivation, and both are
reasons to accept what the pass answered.

**D4 — a correction keeps the reader's case.** The pass keys its suggestions by the lowercased
word; the reader — or the capitalization rule — may have capitalized the word since the pass ran.
When the read-back word begins with an uppercase letter, the suggestion's first letter is
uppercased to match (`with_initial_capital`, shared with ADR-0091's rule, which also skips leading
decoration: `«делать` capitalizes behind the quote).

## Consequences

- Fast typing now behaves like Simplenote's: the word the reader has closed is corrected the
  moment its answer exists, visibly within a frame or two of the space, with the temporary
  underline and `cmd+z` as the way back.
- The correction window is the reader's own pause: type straight through the miss and the tail
  stops being separators — the correction is missed exactly when the reader has already moved on,
  which is the only correct time to miss it.
- The deferred apply runs on every drained result whose caret condition holds; the derivation is
  an O(ranges) scan plus one map lookup, and it can only land where the synchronous boundary apply
  would have landed had the answer come in time.
- Wave-off + popup-on is a working configuration for the first time.
