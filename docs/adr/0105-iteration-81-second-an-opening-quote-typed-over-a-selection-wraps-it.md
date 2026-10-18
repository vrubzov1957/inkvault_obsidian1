# ADR-0105 — Iteration 81 second: an opening quote typed over a selection wraps it

**Status:** accepted

**Extends ADR-0073** (a markdown wrap toggles over the selection from a chord) and the editor's
platform-input contract (`EntityInputHandler::replace_text_in_range`). No rule is replaced; no
`Supersedes` is owed.

---

## Context

The reader asked:

> "когда выделяем слово и нажимаем «"» — должно не заменить выделение, а обернуть его в кавычки.
> Типа как включение жирности cmd+b делает"

`Cmd+B` already toggles a symmetric markdown marker around a selection (`toggle_markdown_wrap`). The
platform input path did not: a quote arriving from the input method went through
`replace_text_in_range`, which replaces whatever range it is given — and when the editor has a
selection, `editor_platform_replacement_range` answers with exactly that selection. So typing `"` over
a selected word deleted the word.

## Decision

**D1 — a table of opening characters, in one place.** `wrap_pair_for_typed_text(typed)` in
`crates/app/src/ui/window/typed_pairs.rs` maps a typed opening character to its closing partner:
`"`, `'`, `` ` ``, `“`, `‘`, `«`, `‹`. A closing character, a word, an empty string, or a two-character
string returns `None`, which is the ordinary replace-the-selection behaviour. The table is deliberately
short: every entry is a promise that typing it over a selection cannot surprise the writer.

**D2 — the wrap lives in the adapter, not in the window.** `EditorAdapter::wrap_selection_with_pair(open,
close)` replaces the selected range with `open + selected + close` and then re-selects the *selected
text*, so the word stays selected and a second gesture builds on the first — the same shape as `Cmd+B`.
It answers `Ok(None)` when there is no selection, and the edit is one transaction, so it is one undo
entry. A backwards selection wraps the same range, and the retained offsets are byte offsets: a
guillemet is two of them.

**D3 — a keystroke is never swallowed.** `replace_text_in_range` tries the wrap first and falls through
to the ordinary `replace` when the adapter answers `None`. That is what lets the decision live in one
`match` instead of a separate selection query, and it means a collapsed caret still types its quote.
A composition in progress is excluded: an input method's marked text is not a selection the reader made.

## Consequences

* Typing a quote over a selection surrounds it, keeps it selected, and takes one undo.
* `wrap_pair_for_typed_text`'s own tests pin the table (every entry opens with the character that was
  typed; closing characters and ordinary text do not wrap). `crates/core/tests/selection_wrap.rs` pins
  the edit: the wrap, the retained selection, the byte offsets of a two-byte opening character, a
  backwards selection, one undo entry, and that a collapsed caret changes nothing and leaves no undo
  behind.
* Not covered: a *closing* quote typed over a selection still replaces it, and smart-quote substitution
  (the OS turning `"` into `“`) is whatever the input method sends — if it sends `“`, that is the pair
  that is used.

## References

* `crates/core/src/document/editor_adapter.rs` — `wrap_selection_with_pair`, `toggle_markdown_wrap`.
* `crates/app/src/ui/window/typed_pairs.rs`, `crates/app/src/ui/window/mod.rs`
  (`replace_text_in_range`).
* `crates/core/tests/selection_wrap.rs`.
