# ADR-0187: Iteration 96 — the spelling pass adopts prose only, so the wave, the menu and the autocorrect cannot disagree

- Status: Accepted
- Date: 2026-10-25
- Amends: [ADR-0090](0090-iteration-73-autocorrect-is-the-system-checkers-plan.md) (where a plan may come from)

## Context

The reader reported that a code block inside a markdown note is still autocorrected, although its
underline is correctly suppressed: "the highlighting is off there, but we forgot to switch off the
spelling autocorrect mechanism". Both halves of that sentence are true, and the reason is that the
three consumers of one list asked three different questions.

The platform scan has no Markdown structure. `SpellcheckWorker` hands the whole source to
`NSSpellChecker` / the WinRT checker and reports every flagged word in it, fenced blocks and inline
code included. That list becomes `WorkspaceWindow::spellcheck_ranges`, and three surfaces read it:

| Surface | Where it is gated |
|---|---|
| the red wave | `editor_block.rs`, per run: `style == TextStyleId::Code` and `Link` are dropped |
| the right-click menu | `spell_suggestion_request_at`: no prose check at all |
| the autocorrect plan | `system_plan_from`: the **document's** language only (`is_code()`), never the block's |

So a fenced block in a `.md` file was painted without a wave — the run-level exclusion — and was
still corrected on the boundary, because the plan's gate answers "is this whole file a code file",
which for a note is no. The reader saw exactly that: no underline, and a word changed under the caret.

## Decision

**The non-prose set is subtracted once, where a pass becomes the window's answer.**

- `popup_state::ranges_outside_exclusions(ranges, exclusions)` drops every flagged range that touches
  the revision's non-prose set. `apply_spellcheck_result` runs it in **both** branches — the fresh
  result and the rebased stale one — before the ranges are stored and before the suggestions are
  rebuilt from them.
- The exclusion set is the one the popup already uses, from `spelling_exclusions_for`: fenced blocks,
  frontmatter, inline code, links, images, autolinks and bare URLs, computed from the exact revision
  the pass describes and cached per revision. That cache is already warm on the typing path, so the
  filter costs a scan the window was paying for anyway. `spelling_exclusions_for` became `pub(super)`
  so the two modules share the cache rather than each scanning the note.
- The paint-time exclusion stays. It is not redundant: it also covers a `Link` run, whose flagged word
  is prose by the scanner's own reckoning but must not lose its underline to a red wave.

Rejected alternatives:

- **Gating the plan only** (`system_plan_from` asks the question). It would fix the reported symptom
  and leave the right-click menu offering corrections inside a code block — a second, quieter version
  of the same bug, and the reader would have found it next.
- **Filtering in the worker.** It is where `claimed` words are already subtracted, but it is the wrong
  thread for a document scan: the worker's whole design is an incremental window so a keystroke does
  not cost an O(n) pass, and `non_prose_ranges` is O(n) over the whole note. The UI-side cache is per
  revision and already paid for.
- **Filtering at paint, per block, everywhere.** Paint is the last of the three surfaces, and it is
  where the defect lived: a decision made there cannot be seen by a menu or a plan.

## Consequences

- A word inside a fenced block, an inline code span, a link label or frontmatter is no longer offered
  as a correction by any surface: no plan, no boundary application, no context-menu entry. Prose beside
  the block is unaffected — the test asserts both in one call, because a filter that dropped
  everything would otherwise pass.
- A range that merely *touches* an exclusion is dropped too. A word the checker split across the edge
  of a code span is not a prose word, and a correction there would rewrite code.
- The exclusion set is per revision and the stored ranges are rebased across a stale pass, so a range
  that survives a rebase was already prose when it was scanned. The filter is applied after the
  rebase, which is what keeps that true.
- The wave's behaviour is unchanged: it was already refusing to paint in a `Code` run. What changed is
  that the other two surfaces now agree with it, and the agreement is one function rather than three
  predicates.
