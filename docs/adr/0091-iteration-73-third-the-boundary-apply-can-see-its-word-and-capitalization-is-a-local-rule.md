# ADR-0091 — Iteration 73, third revision: the boundary apply can see its word, Tab and Enter reach the pipeline, and capitalization is a local rule

**Status:** accepted

**Supersedes:** nothing. This record repairs the *runtime reachability* of ADR-0090's second
revision and adds one rule the platform checkers do not offer. Every mechanism of ADR-0090 — the
system plan, the boundary apply as one undo entry, the marks-only link-blue underline, the
word-centred popup, the `typing_context` trigger — stands.

---

## Context

The reader tested the second revision and reported three failures: the popup sat at the editor's
left edge instead of centred on the word; typing a space, a tab or an enter applied **nothing at
all**; and in particular a word opening a sentence or a paragraph never got its capital letter.

All three have concrete causes, and none of them is in the decision tables the previous record
wrote — those are correct and tested. The causes are in what the decisions never got to see.

**1. The rebase deleted the plan's word at the boundary.** A flagged word's range survives an edit
only when the insertion lands strictly before or strictly after it
(`rebase_source_ranges_after_edit`): `old_start > end` kept a range, `old_start == end` — exactly
where the space that closes the word lands — fell through to the drop branch. The boundary apply
reads the rebased ranges *synchronously, on the keystroke*, so at the only moment it needed the
word, the word was gone. The popup still appeared during typing because a fresh pass re-flags the
word ~180 ms after each keystroke; the apply could never win that race.

**2. Enter and Tab never reached the spelling pipeline.** Only the platform-input path (printable
keys, including the space) runs `platform_edit_applied`, which is where
`after_spelling_edit` lives. The editor-command path — `Enter`, `Tab`, `Backspace`, `Delete` —
rebased the spellcheck cache and handled its own reveal, and stopped there. No plan apply, no
popup close, nothing. And Tab inserts the four-space indent unit, not `"\t"`, so even a reachable
`boundary_inserted` would not have recognized it.

**3. Capitalization is not a misspelling.** NSSpellChecker and the WinRT checker flag words and
rank corrections; sentence capitalization is a *text-input* behaviour, not a checker answer. No
pass offers it, so the system plan is structurally silent for «делать» after a sentence end. This
one needs a rule of our own.

**4. The popup's anchor geometry dropped the row-start term.** In `EditorTextLayout::
range_row_rects`'s Rich arm, a segment's rectangle was `Point::new(bounds.left(), …)` with the
segment's *width* — correct only for a segment that *starts* its row (the read-aloud band's
whole-row spans, the precedent the code cites). A word in the middle of a row paints at
`bounds.left() + (x_word − x_row_start)`: `WrappedLine::paint` resets the glyph origin to the row's
left edge and advances each glyph by its *unwrapped* x difference (`paint_line`:
`glyph_origin.x += glyph.position.x - prev_glyph_position.x`), which is also exactly how gpui's own
`WrappedLineLayout::position_for_index` answers (`x_for_index(index) - x_for_index(line_start)`).
Dropping the term pinned every mid-row rectangle — the popup's word and the find bar's outlines
alike — to the row's left edge.

## Decisions

**D1 — an insertion exactly at a flagged range's end keeps the range.** The word's own bytes are
untouched by the separator that closes it; the word stops being flagged when the next pass says
so, not when a separator lands behind it. The `>` in the insertion branch becomes `>=`. An
insertion *strictly inside* a range still drops it — there the word really changed.

**D2 — the editor-command path runs the spelling pipeline.** `Enter`, `Tab`, `Backspace` and
`Delete` call `after_spelling_edit` right after the rebase, mirroring the platform path. The
command path keeps its own reveal semantics; only the spelling step is added.

**D3 — Tab's indent unit is a boundary, and the caret window covers one boundary insertion.**
`boundary_inserted` accepts the four-space unit alongside space, newline and tab. The plan
derivation widens its caret rule from `caret <= word_end + 1` to
`caret <= word_end + BOUNDARY_SLACK_BYTES` (four — the indent unit's width), guarded by a new
condition: every byte between the word's end and the caret must be whitespace. The guard is what
makes the wider window safe — a tail with a letter in it is a *different* word, not this word's
boundary, and the plan for this word must not reach it.

**D4 — sentence capitalization is a local rule, landed through the system plan's machinery.**
`capitalization_plan` (a pure function in `models/spelling_state.rs`) examines the word the
boundary just closed and returns a `SystemPlan` — whole-word range, capitalized word — when the
word opens a sentence or paragraph: the character run behind it (after stripping closing quotes
and brackets) is empty, sentence punctuation, or separated from the word by a blank line; the
word's first *letter* (behind any leading decoration such as `«`) is lowercase; the word is not
inside a non-prose range; and a digit before the punctuation (`2.`) vetoes, because that is a list
marker or a decimal. A single `\n` is a hard-wrapped line of the same paragraph and capitalizes
nothing. The boundary order is: system plan, then capitalization, then the bundled engine — a real
misspelling wins over casing. Known narrownesses are accepted and documented with the function: an
abbreviation with a spaced period («и т. д. потом») capitalizes «потом», exactly as the platform's
own autocorrect does, and `cmd+z` plus the popup's close button remain the way back.

**D5 — a segment's rectangle carries its row-start term.** The Rich arm of `range_row_rects`
returns `bounds.left() + (x_for_index(start) − x_for_index(row_start))`, with `row_start` the
boundary byte that opens the segment's row — the same convention `match_row_segments` and the
paint already use. A segment that starts its row (the band's spans) still lands at
`bounds.left()`; a mid-row word lands where it is painted, which is what centres the popup on the
word and puts the find outlines on their matches.

## Consequences

- The boundary apply is finally *reachable*: the reader's space, tab and enter land the system
  checker's correction as one undo entry, the caret kept after the reader's own separator.
- Capitalization needs no dictionary and no checker answer; it is a rule with tests, and its
  refusals (list markers, headings, code, capitals, digits) are the common cases by construction.
- The find bar's outlines on wrapped prose rows move from the row's left edge onto the matches —
  the same defect, fixed by the same term.
- The one ambiguity left: a four-space *paste* is indistinguishable from a Tab at this layer. It
  triggers a boundary apply whose guards make it a no-op unless a flagged word sits immediately
  behind it — the same protection a paste of a single space always had.
