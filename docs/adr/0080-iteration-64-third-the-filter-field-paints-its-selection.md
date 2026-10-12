# ADR-0080 — Iteration 64 third: the filter field paints its selection

**Status:** accepted

**Supersedes:** nothing. The field's state, its editing rules and its key routing are unchanged; this record
adds the one thing that was missing from its markup.

## Context

The reader, on the ADR-0077 build:

> "В полях инпута поиска по именам заголовка (аутлайн) и по именам файлов (дерево файлов и списка файлов) —
> нет ни выделения мышкой текста инпута, ни выделения слов-строки двойным нажатием мышки, ни cmd+c/v/a —
> нужно чтобы шорткаты грамотно перехватывались этим и обрабатывались когда активны эти поля ввода и не
> утекали в редактор и иное"

Everything the report asks for was already implemented, except one thing, and that one thing made all of it
look absent.

* The **state** (`ui::filter_field::FilterField`) has a UTF-16 selection, a reversed flag, a marked range and
  a caret, with `set_selection`, `word_utf16`, `select_all`, `selected_text`, `replace_text` and
  `delete_text`.
* The **gestures** are wired: `begin_filter_pointer` sets the selection on a press, selects a word on a double
  click and everything on a triple click; the root's `mouse_move` extends it while the button is held.
* The **keyboard** is wired: `handle_filter_key` owns Escape, Backspace, Delete, the four arrows and
  Home/End, and deliberately returns `false` for the platform's own input so that
  `cmd+c` / `cmd+x` / `cmd+v` / `cmd+a` reach `on_copy` / `on_cut` / `on_paste` / `on_select_all`, each of
  which routes to `active_filter_target()` **before** the editor.
* `editor_accepts_platform_input()` already refuses while either filter is focused, which is what stops
  typing from leaking into the note.

What was missing is that `render_filter_field` painted the query as three **plain** children —
`before`, a zero-width caret glyph, `after` — and never drew the selection at all. A field whose selection is
invisible looks like a field that has no selection, so every gesture above read as dead and the clipboard
shortcuts read as broken.

## Decision

`render_filter_field` builds both halves of the query as `StyledText` carrying the selection as a
`HighlightStyle` over `EditorSelectionBackground` — the same treatment, the same role and the same colour
`render_search_input` already uses, so the two fields cannot disagree about what a selection looks like.

The two halves are never both highlighted, and that is a property of the geometry rather than an
optimisation: a **forward** selection *ends* on the caret, so the whole span lies in the text before it; a
**reversed** selection *begins* on the caret, so it lies in the text after it. The relative offsets follow
from that.

Nothing else changes: no new state, no new key handling, no change to the routing order, and the caret is
still the zero-width glyph in the same slot (which is what keeps the field's layout independent of the
selection).

The IME marked range is deliberately **not** painted, because no single-line field in this shell paints it —
the find bar's fields hold none at all and the search field only reports one to the platform. Adding it here
would be a second, inconsistent notion of what a composition looks like.

## Consequences

* A selection in either filter is visible, so a drag, a double click, a triple click, `Cmd+A`, `Cmd+C` and
  `Cmd+X` all report themselves.
* The two filter fields and the sidebar search now paint a selection identically, because they share the
  style and the role.
* A long query in a narrow sidebar can be clipped as before; the highlight is inside the same clipped text
  run, so nothing reflows and the clear control's reserved slot is untouched.

## Verification

* `scripts/source-audit.sh`: a new `Iteration 64 a filter field paints its selection` guard pins the
  `StyledText` construction of both halves, the highlight range on each, the shared style role, and the
  absence of the old plain-string children.
* Unit tests in `ui::filter_field` already cover the state; the new tests cover the two halves' byte ranges
  (a forward selection lies wholly before the caret, a reversed one wholly after) through a small helper that
  the render path and the test both call.
* All new guards proven able to fail with `guard_probe.py` (`cases.iteration-64.json`). `cargo deny` is not
  installed and was **not run**.
