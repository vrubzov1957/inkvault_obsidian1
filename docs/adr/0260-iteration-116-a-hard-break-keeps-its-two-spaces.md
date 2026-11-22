# ADR-0260: a hard break keeps its two spaces

**Status:** accepted
**Date:** 2026-11-22
**Iteration:** 116

## Context

The Markdown cleanup example ran MD009 (`no-trailing-spaces`) with `br_spaces = 0`, and handled the
one exception CommonMark allows by rewriting a parser-recognised hard break to the backslash form
(`kept  \n` → `kept\\\n`). Its generated Links appendix used the same spelling.

The reader asked for the ordinary spelling instead: when a break is needed, write the two trailing
spaces a Markdown author normally types, not a backslash — and do not add a blank line, which would
turn the appendix into separate paragraphs.

The reading projection already understands both spellings. `reading_hard_break_marker` counts two
or more trailing spaces or an odd trailing backslash, `reading_line_break` classifies the break, and
`reading_line_runs` hides the marker and leaves the next source line as its own visual row. The
golden test `reading_mode_preserves_commonmark_hard_line_breaks_without_markers` pins it for both
forms.

## Decision

`collect_trailing_whitespace_edits` writes **exactly two spaces** where the parser reported a hard
break, and `APPENDIX_LINE_BREAK` is `"  \n"`. Every other trailing run is still removed. The cleanup
stays a fixed point: a second pass finds the two spaces already in the canonical form and makes no
edit.

Reading mode is **verified, not changed**. The existing projection already produces two visual blocks
for `alpha  \nbeta` and hides the spaces; the iteration adds no second rule there.

## Alternatives

- **Keep both spellings and choose per document.** Rejected: a formatter whose output depends on the
  input's spelling is not a formatter, and the reader asked for one output.
- **Write a blank line instead.** Rejected explicitly by the reader: it changes the block structure
  and turns a one-paragraph appendix into a column of paragraphs.
- **Rewrite the cleanup to preserve the trailing whitespace rule as-is.** Rejected: MD009 would then
  delete the break, which is the silent join this exception exists to prevent.

## Consequences

- The plugin's output contains trailing spaces again, but only where they are semantically a break.
  An editor that trims trailing whitespace on save will remove the break; that is the trade the
  reader chose over the backslash spelling, and it is an edit made outside InkVault.
- The committed sample plugin's `dist/markdown-cleanup.wasm` has to be rebuilt for an installed copy
  to see the new spelling; the engine and its tests are the source of truth.
