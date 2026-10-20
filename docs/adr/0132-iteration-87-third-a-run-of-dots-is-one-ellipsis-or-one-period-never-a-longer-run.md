# ADR-0132: Iteration 87 third — a run of dots is one ellipsis or one period, never a longer run

- Status: Accepted
- Date: 2026-10-20

## Context

The reader ran the markdown-cleanup transform on a note and asked for the typographic rule every
style guide states: three or more consecutive full stops are one ellipsis, exactly two are a typo for
one period, and a single full stop is a sentence.

The wasm plugin (`crates/markdown-cleanup`) normalized punctuation but left dot runs untouched, so
`...` survived cleanup while `–` did not become `—` — the transform's own promise, applied to every
other character and not to the most common one.

## Decision

**The cleanup collapses a run of `.` characters by its length, and by nothing else about its
surroundings.**

- `.` × 1 — untouched. A sentence's full stop is the note's, not the transform's.
- `.` × 2 — one `.`. Double dots are a typing slip, not a style.
- `.` × 3 and more — one `…`. Whether four, five or nine dots were typed, the writer meant the same
  mark; counting beyond three would only preserve how impatient the typing was.
- An existing `…` is untouched, and a `…` is not split by a neighbouring rule: the transform never
  makes text worse to make it tidier.

The rule is a pure pass over the text, in the plugin's own byte walker, with the same limits as its
sibling rules (never inside a code span, never across a line break). The plugin's own gates cover the
finish line: `...`, `....`, `.....` → `…`; `..` → `.`; a single `.` and an existing `…` untouched.

One home for the thresholds: the lengths 2 and 3 are constants in the plugin, because the same
numbers would otherwise live in the walker and in its tests.
