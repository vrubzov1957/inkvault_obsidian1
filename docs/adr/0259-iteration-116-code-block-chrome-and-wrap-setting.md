# ADR-0259: code-block chrome belongs to the block, and code wrapping is a setting

**Status:** accepted
**Date:** 2026-11-22
**Iteration:** 116

## Context

Iteration 112 added a per-block `−` / `+` zoom and a code-font point offset. The reader's test found
three defects in the first and one in the second:

- the buttons changed only the row they sit on (the opening fence), so a block grew one line and its
  body stayed at the old size;
- the buttons were visible on every code block all the time, while the fence markers around them
  appear only for the block the caret is in;
- the default offset was `0`, which the reader reported as code that reads louder than the prose it
  illustrates; they asked for `−2` points;
- there was no way to stop a long code line from wrapping. Wrapping is right for prose but wrong for
  a minified JSON line or a long shell command, where the reader wants to pan to the end.

The zoom key was `(document_id, visual row index)`, and every row was rendered with
`code_block_zoom[(document, row)]`. A fenced block is a contiguous run of rows but its identity is
not the row: the opening fence is the row that carries the language chip and COPY, and it is stable
while the caret moves through the body.

## Decision

**One zoom per fenced block, addressed by its opening fence row.** `code_block_group_anchor` walks
back from any row of the run to its opening fence; that index is the key. The render loop resolves
the key once per row and passes the same `code_zoom` to every row of the block. The `−` / `+`
handlers are attached to the opening row, which is already the only row that carries the copy range.

**The `−` / `+` controls follow the caret.** They are drawn only when `code_block_is_active`, which
asks the same question the display-map builder asks to reveal the ``` fences (`active_code_group`).
COPY stays visible: copying a block while merely reading is useful, and it was not part of the
report.

**The code-font offset defaults to `−2` points.** `DEFAULT_CODE_FONT_SIZE_OFFSET` is the one
constant; a stored explicit value is kept, a settings file without the field reads the default, and
the reset button returns to the default rather than to zero.

**Wrapping is a persisted setting, on by default.** `code_block_wrap` adds one boolean to
`AppSettings` (no schema bump: a missing field reads as `true`). With it off, a code row is shaped
with `whitespace_nowrap` and keeps its natural width; the row clips, and the block pans horizontally.

**Horizontal panning reuses the wide-table rule.** The offset lives on the window keyed by
`(document, opening fence)`, clamped on read by `clamp_table_scroll` against the row's own overflow,
and the wheel gesture is decided by `table_wheel_claim` — dominance, a tie to the page, and a
gesture the block cannot obey handed back. The reader asked for "the same as wide tables", and a
second gesture rule would be a second answer to the same question.

## Alternatives

- **Key the zoom by the projection's internal code-group number.** Rejected: the number is not
  exposed on `VisualBlock`, and adding a field for it would put block-internal identity into every
  row and every struct literal. The opening row is derivable in one scan and is already the row that
  owns the block's chrome.
- **Persist the per-block zoom.** Rejected; it is a reading aid for the block in front of the reader,
  not a document property, and persisting it would make a note look different on every machine.
- **A separate horizontal-scroll implementation for code.** Rejected: the table already solved
  clamp, capture-phase wheel and page hand-off, and the reader named the table as the model.
- **Hide the wrap control when a block is short.** Rejected; the setting is global, a short block
  simply never overflows, and a control that comes and goes with content is harder to find.

## Consequences

- A block with wrapping off is taller than the narrow column and must be panned; the row captures
  horizontal wheel gestures in the capture phase, the same seam a wide table uses.
- A panic or a NaN offset cannot move a block: both the clamp and the claim refuse non-finite input.
- The visuals of a code block now depend on the caret being inside it. That is the same rule the
  fence markers already follow, so the two no longer disagree.
