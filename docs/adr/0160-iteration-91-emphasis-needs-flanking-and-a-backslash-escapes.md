# ADR-0160: Iteration 91 — emphasis needs flanking, and a backslash escapes

- Status: Accepted
- Date: 2026-10-21
- Supplements: ADR-0060 (the display map is a projection), ADR-0098 (a construct is matched by its
  end, not by the next delimiter)

## Context

Two reports about the same function, `display_map::builder`'s delimiter matching:

1. `* текст *` turns italic on. Every other editor requires the delimiter to *hug* the word: a `*`
   with whitespace on the inside is a literal asterisk, which is how a note writes a multiplication or
   a footnote mark.
2. A backslash in the editor does not escape. `\*не курсив\*` still matched as emphasis, and the
   backslash was not a character at all — it neither hid its neighbour nor made it literal, and it
   still took part in the delimiter scan.

The second is the worse one: it makes the escape the reader types to *avoid* formatting the very thing
that triggers it.

## Decision

**A delimiter must hug its text, and a backslash escapes exactly one ASCII punctuation character.**

- `delimiter_hugs_its_text(text, open, close)` is the flanking rule, and it is skipped for `` ` ``
  (a code span is delimited by matching backticks however they sit — that is what a code span is).
  It is one function used by both `project_delimited` and `construct_end_at`, so the projection and
  the cache key cannot disagree about which constructs exist — the same trap iteration 90's item 5
  closed for another pair.
- `find_closing_delimiter` replaces "the next occurrence of the delimiter": a candidate closer must
  hug *its* text and must not itself be escaped, or the span runs past the word it was opening.
- `is_escaped(text, offset)` counts the run of backslashes before `offset` and answers odd. An escaped
  character is never a delimiter, and `is_isolated_asterisk` asks the same question.
- `project_escape` hides the backslash through `push_marker_or_hidden` and emits the escaped character
  as text, so `\*` paints `*`. `next_special` learns `\\` so the scan stops at an escape, and
  `construct_end_at` treats the escape as a construct of its own — which is what makes the reveal
  rule work with no new mechanism: the backslash is a hidden run, and a caret touching a hidden run
  reveals it (ADR-0150).
- `escaped_character` is ASCII punctuation only, as CommonMark has it: a backslash before a letter is
  a backslash, which is what a Windows path in a note needs.

## Consequences

- `* текст *` is literal text; `*текст*` is emphasis; `` `a * b` `` is a code span regardless.
- `\*b\*` paints `*b*` as literal text, and putting the caret on the first star paints `\*b*` — the
  backslash becomes visible where the reader is working, and only there.
- An escaped star cannot close emphasis, so `*a\*b*` is one span from the first star to the last.
- Pinned by `a_delimiter_separated_by_spaces_is_not_emphasis`,
  `a_backslash_escapes_its_character_and_returns_on_reveal` and
  `an_escaped_star_cannot_close_emphasis` in `crates/core/tests/display_map_golden.rs`.
