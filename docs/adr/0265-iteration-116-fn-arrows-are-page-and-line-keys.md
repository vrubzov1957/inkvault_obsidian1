# ADR-0265: the Mac's Fn+arrows are the platform's named page and line keys

**Status:** accepted
**Date:** 2026-11-22
**Iteration:** 116 (added task)

## Context

The reader asked for the two navigation chords macOS users expect on a laptop keyboard:

- `Fn+↑` / `Fn+↓` — Page Up / Page Down: move what is on screen, leave the caret alone.
- `Fn+←` / `Fn+→` — move the caret to the start / end of its line.

The window already had both operations as *actions*: `page_editor_viewport` is the full-screen step
the on-screen page controls use (a measured screenful, less a two-line overlap, animated), and the
editor adapter can move the caret by any offset. What it did not have was a key that reaches them.

On macOS, `Fn` is not delivered as a modifier on the arrow keys: AppKit turns the chord into the
corresponding **function key** code point, so `Fn+↑` arrives at GPUI as `pageup`, `Fn+↓` as
`pagedown`, `Fn+←` as `home` and `Fn+→` as `end`. GPUI's macOS event translation maps those code
points to exactly those key names. Binding the arrows with a `fn` modifier would therefore never
fire; the keys to handle are the named ones.

## Decision

**The named keys are handled where the editor already handles navigation, and they call the
existing operations.** `pageup`/`pagedown` call `page_editor_viewport(∓1)` and stop propagation
before the modifier-guarded block, so no caret movement, no table-cell handling and no text input
sees them. `home`/`end` are arms of the editor's own key match, next to `left`/`right`/`up`/`down`, so
they inherit the whole existing navigation contract: the reveal budget, the caret reveal travel, the
preferred-column reset and the "a moved caret takes over the viewport" rule.

**Home/End move to the edge of the source line.** The editor edits Markdown source and a soft-wrapped
paragraph is still one line, so the line is the logical one. The terminator is not a column: `End`
lands after the last character, where typing appends; `Home` is the first byte of the line. `Shift`
extends the selection to that edge instead of collapsing it. The adapter gains
`EditorAdapter::move_line_edge`, built on the existing `line_span`, which is O(log n) rather than a
copy of the note.

**Page keys are genuine page turns.** They reuse the button's path, including the remembered page
anchors: a `Fn+↑` after a `Fn+↓` returns to the exact previous position, which is what the button
pair already promises (ADR history in `page_editor_viewport`).

## Alternatives

- **Bind `fn-up` / `fn-down` in the keymap.** Rejected: the platform never produces that chord for
  these keys; the binding would be a dead entry on macOS.
- **Implement `home`/`end` as visual-row edges of the soft wrap.** Rejected: the caret and the
  clipboard both speak source offsets, `End` on a wrapped paragraph would then land mid-paragraph,
  and the next typed character would split the wrap rather than the line.
- **Move the caret with the page keys (the old Windows editor convention).** Rejected by the reader
  explicitly: the on-screen page controls are a viewport gesture and the keys must match them.

## Consequences

- On macOS, `Fn+↑`/`Fn+↓` page the note without touching the caret, and `Fn+←`/`Fn+→` move the caret
  to the line edges; on keyboards with real Page Up/Page Down/Home/End keys the same handlers apply.
- The debug probe confirms the caret is unchanged by the page keys (`caret 2702` before and after,
  `scroll_top` moving one screenful and returning exactly on the page up), and that Home/End move it
  to the line edges with `Shift` extending.
- Home/End are added to the IME-finishing key list and to the keys whose propagation is stopped, so
  their function-key code point never reaches the text input as a character.
