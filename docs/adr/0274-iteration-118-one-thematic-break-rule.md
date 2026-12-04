# ADR-0274: one thematic-break rule for the display map, separator and row renderer

**Status:** accepted
**Date:** 2026-12-04
**Iteration:** 118 (item 4)

## Context

Three pieces of code answered “is this line a horizontal rule?” differently. The display map's
paragraph join and the separator command accepted three or more markers with optional spaces; the
row renderer tested only the exact strings `---`, `***` and `___`. The minimap had a fourth exact
match. A line of `----` was therefore a block boundary in the projection but painted as ordinary
text in the editor — the reader's report.

## Decision

**`markdown::is_thematic_break` is the rule.** It trims the line, ignores whitespace between markers,
requires every marker to be the same `-`/`*`/`_`, and requires at least three. The display map keeps
its existing `reading_thematic_break` name as a thin call (the paragraph join reads better that way);
the separator command imports the shared function; the editor row renderer and the minimap use it
directly.

The cleanup keeps a small equivalent because `crates/markdown-cleanup` deliberately does not depend on
`crates/core`; its test pins the same accepted spellings.

## Consequences

- `----`, `-----`, `- - -`, `***` and `___` paint as rules, scroll as rules in the minimap, and the
  separator command refuses to add a second rule on them.
- A mixed or interrupted line (`-*-`, `--x`) stays text, as CommonMark says.
- The previous duplicated private functions are gone from `editor_adapter`; one implementation and
  one core test remain.
