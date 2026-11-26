# ADR-0270: underscore emphasis follows CommonMark's intraword rule

**Status:** accepted
**Date:** 2026-11-26
**Iteration:** 117 (item 6)

## Context

The display map's inline projection knew `**`, `~~`, a backtick and `*`. `_italic_` and `__strong__`
were ordinary text: the reader who wrote them got visible underscores, even though every Markdown
renderer and the speech preparation already treat both spellings as emphasis. The request is parity
with the asterisk forms.

The reason the two spellings cannot share one rule is intraword use. `*` may open inside a word
(`foo*bar*baz` is emphasis in CommonMark), while `_` may not: `snake_case_name` is an identifier, not
two nested emphasis runs.

## Decision

**Add `__` and `_` to the projection, with the underscore-specific flanking rule.** `__` is checked
before `_` exactly as `**` is checked before `*`, so a single underscore never consumes half of a
double. The delimiters carry `TextStyleId::Strong` and `Emphasis` like their asterisk counterparts and
keep the existing hug, escape, nesting and caret-reveal contracts.

`underscore_delimiter_can_open` and `underscore_delimiter_can_close` state the extra rule:

- a single `_` must not be adjacent to another `_`, and `__` must not be adjacent to a third `_`;
- the character **outside** the delimiter may not be alphanumeric. `snake_case_name` therefore stays
  literal, while `_italic_`, `word _italic_ word` and `__strong__` project normally.

The cache-key opener set (`next_special`, `is_construct_opener`) and `construct_end_at` know `_`, so
the caret crossing an underscore invalidates the projection and reveals the markers exactly as it
does for `*`.

Cross-line underscore emphasis is deliberately not added. The existing paragraph pass is `**`-only,
and extending it would be a second cross-line rule with no reported case.

## Alternatives

- **Treat `_` exactly like `*`.** Rejected: it would italicize the middle of `snake_case_name` and
  change how ordinary code identifiers read.
- **Add `_` only to the projection table and not to the cache-key opener set.** Rejected: the caret
  could then cross a delimiter without invalidating the projection, leaving hidden markers on the
  active line.
- **Rewrite every `_` run as `*` in the source.** Rejected: the reader's spelling is source text and
  the document must keep it.

## Consequences

- `_italic_` renders like `*italic*`, and `__strong__` like `**strong**`, including nested constructs
  and the caret reveal.
- `snake_case`, `a_b_c` and other intraword runs stay literal.
- Golden tests: `underscore_emphasis_and_strong_match_their_asterisk_spellings` and
  `underscore_markers_reveal_when_the_caret_touches_them`.
