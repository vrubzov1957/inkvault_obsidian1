# ADR-0276: typing `*` or `_` over a selection toggles emphasis

**Status:** accepted
**Date:** 2026-12-04
**Iteration:** 118 (item 7)

## Context

Only Shift+8 (`*`) was intercepted when Markdown text was selected. Pressing it used the existing
`toggle_markdown_wrap` command, so the selection was wrapped or unwrapped instead of being replaced.
`_` was not intercepted: typing it over a selection destroyed the selected words, even though it is
the other CommonMark emphasis delimiter and iteration 117 made it render.

The editor already owns the toggle semantics: `toggle_markdown_wrap(marker)` wraps a selection,
removes the same marker when the selection or its surroundings already carry it, and keeps the inner
text selected. The fix is the key rule, not a second formatting engine.

## Decision

**Read the typed character from `key_char` first, falling back to `key`, and intercept both `*` and
`_`.** The check runs only when the document is Markdown, the selection is non-empty, and no
platform/control/alt modifier is held; then it calls `apply_markdown_wrap(marker)` with the marker
that was typed. Code and plain-text documents keep ordinary input semantics.

`key_char` is first because on several layouts Shift+8 and Shift+minus report the shifted character
there while `key` still names `8` / `-`.

## Alternatives

- **A `**`/`__` gesture for bold.** Rejected for this item: one key event cannot know whether the
  reader will type a second marker, and a delayed sequence would make the plain toggle unpredictable.
  `Cmd+B` and `Cmd+I` remain the canonical bold/italic chords.
- **Intercept `*`/`_` in every document.** Rejected: an asterisk in a `.rs` or `.txt` file is text, not
  formatting.

## Consequences

- Selecting `word` and pressing `*` or `_` produces `*word*` / `_word_`; pressing the same key again
  removes it, with the selection preserved.
- Bold remains `Cmd+B`; the single-marker keys express the emphasis family, which is what the
  Markdown delimiters themselves mean.
