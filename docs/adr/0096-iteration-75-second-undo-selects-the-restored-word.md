# ADR-0096 — Iteration 75 second: an undo that takes a correction back out leaves the restored word selected

**Status:** accepted

**Extends ADR-0093** (the reader's no: undo veto, Escape dismissal). The veto's semantics stand
unchanged — the record is still dropped, the correction's words are still suppressed, no pass
re-applies what the reader took back out. What is added is the **shape of the answer**: the veto
now also says *where the restored word sits*, and the editor selects it. No rule is replaced; no
`Supersedes` is owed.

---

## Context

`cmd+z` immediately after an autocorrection took the replacement back out and left the caret
wherever the undo happened to put it. The reader then had to find the restored word by eye before
typing over it. Simplenote (whose macOS implementation the project has long used as the reference
for the substitution semantics — `/Users/user/Dev/simplenote-macos`) leaves the restored word
**selected**: the reader sees exactly what came back, and typing replaces it, an arrow key or a
click collapses the selection, and the next undo step proceeds from there. The reader asked for
that behaviour, with the boundary character that closed the correction left untouched — undo
already preserves it, and the selection must not swallow it.

## Decision

**D1 — the veto answers with a range.** `veto_taken_back_correction` returns
`Option<Range<SourceOffset>>` instead of `bool`. Everything it did before, it still does; when the
undo verbatim restored the record's `original` at the corrected window's own start, the answer is
the restored word's range.

**D2 — the word is a pure function of the record.** The restored window is
`applied.range.start .. applied.range.start + applied.original.len()` (the two lengths need not
agree — that is why the record carries the original text at all). Inside it,
`popup_state::reverted_word_range(original, suppressed_words)` returns the first alphanumeric run
whose lowercase form is one of the suppressed words — case rides along, and in a multi-word
proposal the *changed* word is selected, not the window's first word. When no run matches — a
capitalization plan's word carries leading decoration («делать, whose letter run is «делать» but
whose suppressed word is the whole decorated form) — the whole restored window is the honest
answer. The suppression set is keyed lowercase, so the match is the same comparison the
suppression itself performs.

**D3 — the selection is only for a real veto of this undo.** The range is returned only when the
editor's text over the restored window spells `applied.original` verbatim. Anything else — no
record, another document, a correction that still stands, an undo of some later keystroke — is
`None`, and no selection is yanked. `edit_history` applies the range with
`document.editor.select`, the same API select-all uses; the range was read out of that document's
own text a moment before, so the call cannot be refused.

**D4 — dismissal is free.** The selection is an ordinary editor selection. An arrow key or a
click collapses it through the editor's own cursor machinery; typing replaces the selected word;
nothing new listens or intercepts.

## Consequences

- The reader's `cmd+z` after an autocorrection now reads as *take that back and show me what it
  was* — the same gesture Simplenote taught, with the veto and suppression semantics of ADR-0093
  underneath.
- The veto is the only caller; the changed return shape breaks no other surface.
- The pure helper is testable without a window, as the subsystem's rule requires; the
  window-level selection ride is three lines in `edit_history`.
