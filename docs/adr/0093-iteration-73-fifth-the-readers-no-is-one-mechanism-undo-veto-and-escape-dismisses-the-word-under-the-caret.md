# ADR-0093 — Iteration 73 fifth: the reader's no is one mechanism — an undo that takes a correction back out vetoes its words, and Escape dismisses the word under the caret

**Status:** accepted

**Supersedes:** nothing. Every mechanism of ADR-0090/0091/0092 stands. This record adds the
answer to the reader's last two complaints, which turn out to be one mechanism seen from two
sides.

---

## Context

Two failures, one root:

- **`cmd+z` after a replacement looped forever.** The undo runs through `edit_history`, outside
  the ordinary edit pipeline — `editor.undo()` answers a `bool` over whole-rope snapshots, not an
  `EditOutcome`, so `popup_state::on_edit` never heard about it. The applied correction's record
  survived its own undo; the next pass saw the misspelling again, the deferred boundary apply
  (ADR-0092) saw the reader still sitting behind the word, and the correction went straight back
  in. The reader could not type past it.
- **Escape only worked over what was on screen.** A plan or a correction showing — suppressed or
  reverted. But the reader typing a word the pass has not flagged yet — a short word, a custom
  name — had no way to say "this one is mine": the moment the word grew long enough to be flagged,
  the recommendation appeared.

What Simplenote does confirms the shape. `SPTextView` in `/Users/user/Dev/simplenote-macos` is a
plain `NSTextView` with no custom autocorrect layer at all; AppKit owns the semantics, and its
semantics are: **a reverted substitution is a rejected one** — `cmd+z` out of an autocorrection
and AppKit records the rejection, so the same substitution is not re-applied; and Escape rejects.
Both complaints are the same reader's no: *take it back out, and do not put it back in*.

## Decisions

**D1 — the veto is read off the record's own guard.** `edit_history` now calls
`veto_taken_back_correction` after every successful undo. The function asks the applied record's
own question — does the text under the record's range still spell `applied.corrected`? If not, the
correction is gone, `cmd+z` above all, and its words join the suppression set for the session; no
pass can re-apply what the reader took back out. A redo that puts the correction back leaves the
text spelling it, and the record stands. The same judgement runs inside `on_edit` for edits the
pipeline *does* hear about: an edit that reaches into the applied range is the reader rewriting the
corrected word by hand — the same veto, the same suppression. (The caret merely *leaving* the
correction is still not a veto; that stays ADR-0090's drop-without-suppression.)

**D2 — Escape over nothing dismisses the word under the caret.** `dismiss` returning `None` — no
plan, no correction on screen — now falls to `dismiss_word_under_caret`. The word is the run the
caret is **at**: behind it while the word is being typed, extending *past* the caret mid-word (the
exact case the reader described), and before the caret when a separator has just closed it —
never including the separator itself, so the suppression key always matches. The run's **current**
form is suppressed at once, and a record of the word's **start** goes with it.

**D3 — the record guards the word while it grows.** `DismissedWord { document_id, word_start }`
answers one question: is a plan for the word starting here wanted? `system_plan_from` drops a plan
whose range starts at a dismissed start, so the word that was too short to flag gets no
recommendation as it grows. When the word's boundary lands, `dismiss_boundary` compares the
boundary's own word run against the record's start: matching means the dismissed word just
finished, and its **completed** form takes the string suppression before anything may apply. The
record is about one word being typed, and ends when that word ends: its boundary (either
document's — the typing session is over either way), the caret moving back before its start, a
removal (a rewrite is a new word), or `reset`.

**D4 — the veto's suppression is session-shaped, not document-shaped.** Both paths feed the same
`suppressed` set the plan dismissal has always used (handbook §5.2.3), keyed by
`(document_id, lowercased word)`. Undo-vetoed and Escape-dismissed words come back only through
the same door as every suppression: the session ends, or the reader retypes into a fresh session.

## Consequences

- `cmd+z` after an autocorrection is final for the session: the misspelling stays as the reader
  left it, the typing continues, and no pass re-applies behind the reader's back.
- Escape is a complete "not this word" in every state: over a plan (suppression), over a
  correction (suppression + revert), over nothing at all (dismissal by the caret's word). The
  popup need not exist for the reader to say no.
- The veto costs one `slice` of at most a word per undo, and the dismissal a `HashMap` insert per
  Escape — both on paths that already touched the subsystem.
- A side effect taken deliberately: `word_run_at`'s after-separator shape ends at the word's end,
  not the caret's — a suppression key that carried the separator would never have matched.
- The window-level veto (`edit_history` → `veto_taken_back_correction`) shares its invariant with
  the pipeline veto proven in `popup_state`'s tests; the window function itself is two guards and
  one read-back, and carries no state of its own.

## Second revision — the gesture rides the key-down path

The first build scoped the popup's key context to `SpellingState::is_shown` — the engine proposal
in `shown` — and bound `escape` to `SpellingDismiss` under it. The reader's test found the gesture
dead, and the reading is plain: **the popup the reader meets almost always is the system plan**
(ADR-0090/0092), which is derived at render time from the pass's ranges and never sets `shown` at
all — so the context the binding demanded did not exist exactly when a hint was on screen, and the
nothing-shown word dismissal of this record's D2 could never dispatch through the keymap in any
state, by construction.

The fix keeps the record's semantics and moves the dispatch to where its sibling gesture already
lives. `⌥↩` has always been consumed in the editor's `on_key_down` — unconditionally, because a
correction chord must never insert a line break — and that path is the one that works. So:

- **D5 — `Escape` is a key-down branch, the last Escape consumer.** The editor's `on_key_down`
  gains, next to `⌥↩`'s branch and *after* every other Escape consumer — the rename prompt, the
  find bar, the context menu, the pickers, the switchers — a branch that calls
  `dismiss_spelling_proposal` and consumes the key only when it returns true. The topmost-surface
  rule is preserved by ordering alone: a keystroke that reaches the branch is the editor's own key.
- **D6 — the key context is the armed state, not the visible state.** `spelling_keys_armed` —
  a plan on screen, **or** an applied correction under the caret, **or** the subsystem live
  (popup setting on, editable, not composing) with a word under the caret — is what the editor
  carries `SpellingPopup` under now. The bindings keep meaning what they have always meant
  everywhere else, and the `⌥↩` binding stops being dead over the system plan too. The dead
  `SpellingState::is_shown` goes with it.
- The word dismissal's own gates gain read-only mode (`editor_is_read_only` replaces the pair of
  reading-mode and historical-preview checks it duplicated).
