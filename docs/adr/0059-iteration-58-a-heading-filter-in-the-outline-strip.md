# ADR-0059 — Iteration 58: the outline strip is a heading filter, the two list filters are one control, and the topbar is shorter again

**Status:** accepted

**Supersedes:** ADR-0056, in one place.

ADR-0056 decided that

> "The bar is 40 px tall and every control in it is 32×28 with a 15 px glyph (`TOPBAR_CONTROL_WIDTH/HEIGHT`,
> `TOPBAR_ICON_SIZE`); `EDITOR_TOOLBAR_CONTROL_SIZE` is retired."

Only the **height** is replaced, and only by one step: the bar is now **36 px** tall. The control box (32×28),
the single glyph size (15 px) and the retirement of `EDITOR_TOOLBAR_CONTROL_SIZE` are **unchanged and still
binding**. Nothing else in ADR-0056 moves: the git popup's top offset and the document context menu's anchor
still derive from `NORMAL_TOPBAR_HEIGHT`, so they follow the constant down by four pixels with no edit.

## Context

Four requests arrived together, three of them about the right pane's outline and one about the topbar.

1. **The strip above the outline was a label.** It read `Outline`, one word, in the place a reader looks to
   narrow a list. Every other list in the shell that a reader narrows by typing — the sidebar's file tree and
   its flat-files view — already had a filter field above it, and the outline did not. The label also said
   nothing the mode glyph's own hover tooltip did not already say, so it was a caption for a caption.
2. **The label was redundant with the switcher.** The bottom-bar control that turns the pane into an outline
   carries the word "Outline" in its tooltip. A second "Outline" printed inside the pane is the same word
   twice on one screen, and the strip it occupied is the most valuable row in the pane.
3. **Clicking the outline icon did not bring the caret's heading into view.** The active heading was already
   highlighted, and the outline was already scrolled to it at some point — but clicking the mode icon (or
   opening the pane) left the pane showing whatever the list happened to be scrolled to, so a reader who
   pressed the icon to answer "where am I" was answered with a highlight that might be off-screen.
4. **`Cmd+§` did not convert on every document it should have.** The fenced-code-block command, its key
   bindings (`cmd-§`, `ctrl-§`, and the `cmd-\`` / `ctrl-\`` aliases for ANSI layouts), and the editor's
   `toggle_markdown_code_block` all existed. What was missing was the guard its three siblings have: the
   command would run on a document that is not Markdown.

## Decision

**The outline strip is a heading filter, not a label.** `render_right_pane_header` returns
`render_filter_field(FilterTarget::Outline, right_pane::RIGHT_PANE_HEADER_HEIGHT, cx)`; `right_pane::header`
is deleted. The strip is the *same* row the sidebar's file filter is, at the pane's own row height, and it
carries the same clear cross. The word "Outline" is gone from the pane; the mode glyph's tooltip carries it.

**The two list filters are one control in one module.** `ui::filter_field` owns the state
(`FilterField`), the text editing, and the one matcher; `FilterTarget` names *which* field a pointer, a key,
a drag or a command is addressed to. A `bool` would compile and would be unreadable at seventeen call sites,
so the target is an enum. Each target owns a distinct cell slot (the painted bounds and the drag anchor are
per-field arrays, because the two fields are painted in the same frame) and four static element ids. The ids
are static strings rather than a `format!` at the call site: GPUI keys element state by id, and a formatted
id is both an allocation and a chance for the two fields to collide.

**The filter narrows the heading list, and the caret's heading is resolved against the filtered rows.** The
caret's heading is found in the *raw* heading list (that is a fact about the note), then mapped to a row by
its offset in the *filtered* list. The highlight and the centring both address rows, so a heading the filter
removed must have no row to point at — and it does not. When the filter excludes every heading the pane shows
an empty list rather than "No headings in this note", because the second is a statement about the note and
the first is a statement about the filter.

**Centring is a request, consumed on the frame that has the rows and the viewport.** `request_outline_center`
sets a flag; `render_outline_pane` consumes it *after* `sync_outline_list_rows`, because `scroll_to` clamps
against the list's item count and a request consumed before the splice would be clamped against the previous
frame's rows. The centring picks the row that should sit at the **top** — `active.saturating_sub(rows_visible
/ 2)` — so `offset_in_item` stays zero and the index is never negative, which is the ADR-0058 non-negative
anchor rule applied to the outline list. When the pane has not been laid out yet the measured height is zero,
the target lands at the top, and the heading is visible rather than centred: the honest answer for a frame
that cannot measure itself.

The request is raised in two places. `set_right_pane_visible(true)` raises it — showing the pane is a request
to *use* the outline. `set_right_pane_mode` raises it **before** its own early return, so a second click on
the already-selected mode icon re-centres rather than doing nothing: the control is the one the reader
reaches for to find "where am I", and a second click that did nothing would be a dead control.

**All four Markdown commands ask one shared predicate.** `markdown_formatting_document()` returns the active
document only when the editor is the formatting target *and* the document's language is Markdown. The four
commands (`apply_markdown_wrap`, `apply_markdown_separator`, `apply_markdown_heading`,
`apply_markdown_code_block`) each begin with it. The code-block command was the one that had been written
without it; extracting the predicate the other three already spelled out is what removes the *shape* of the
defect rather than the one instance.

## Consequences

* The heading filter is not a search. It narrows the names already on screen — it asks the index, the disk
  and the file contents nothing — and it is the same fold (`folded`) and the same comparison (`matches`) the
  sidebar's two views use, so two surfaces cannot disagree about whether a heading matches.
* The pane's header strip and the sidebar's filter row are now the same code. A change to the field's caret,
  selection, IME handling or clear control lands on both, and the two cannot drift.
* The active-row resolution is a two-step lookup (raw index, then filtered position) rather than one index
  arithmetic. That is deliberate: it makes "a filtered-out heading has no row" true by construction instead
  of by an offset correction that would have to be re-derived whenever the filter changed.
* Centring never scrolls when the caret's heading is filtered out. That is the correct no-op, but it means a
  reader who has filtered the list and then clicks the icon sees no motion. The filter is visible in the
  strip, so the reason is on screen.
* The topbar is 36 px: 28 px of control with 4 px either side. Every control is still 32×28 with a 15 px
  glyph, and the git popup's top and the document context menu's anchor still read `NORMAL_TOPBAR_HEIGHT`,
  so they move with it and are not re-derived.
* The `cmd-§` binding was verified against gpui 0.2.2's keystroke parsing rather than assumed:
  `Keystroke::parse` splits on `-` and only converts a following `shift-` for a **one-character** component,
  and `§` is two UTF-8 bytes, so the key stays `§`; macOS reads `charactersIgnoringModifiers` and, under
  `command`, uses `charactersByApplyingModifiers(CMD)`, which is `§` on the ISO key above Tab. The command is
  reachable and this iteration's change to it is the predicate, not the chord.

## Verification

* `scripts/source-audit.sh` guard `Iteration 58 the outline strip is a heading filter and not a label` (new):
  pins that the strip renders `render_filter_field(FilterTarget::Outline, right_pane::RIGHT_PANE_HEADER_HEIGHT,
  …)`; that `pub fn header` is gone from `right_pane.rs` and that nothing calls `right_pane::header(`; and
  that the strip paints no literal `"Outline"` label.
* `scripts/source-audit.sh` guard `Iteration 58 one filter builder serves both list surfaces with distinct ids
  and slots` (new): pins the sidebar delegate's exact call string; the four `target.*_id()` ids, the pointer
  entry and the clear call in `render_filter_field`; and the `FilterTarget` enum, its `ALL` array and the
  module declaration.
* `scripts/source-audit.sh` guard `Iteration 58 the heading filter narrows the outline and the active row is
  resolved in filtered space` (new): pins the shared matcher call, the offset-keyed `.position(...)` lookup,
  and — as an index comparison — that the rows are filtered **before** the active row is resolved.
* `scripts/source-audit.sh` guard `Iteration 58 the outline centre is a request consumed after the row splice`
  (new): pins that the request is raised on show and not on hide, that the mode switch re-centres before its
  early return, the splice → consume → centre order (index comparison), the `if let Some(active)` no-op for a
  filtered-out heading, and the top-row arithmetic (`offset_in_item: px(0.0)`, `rows_visible / 2`).
* `scripts/source-audit.sh` guard `Iteration 58 every markdown command asks one shared formatting predicate`
  (new): pins `markdown_formatting_document`'s two conditions and that all four commands call it.
* `scripts/source-audit.sh` guard `Iteration 58 the two list filters are one control in one module` (new):
  pins the module declaration and the one text size, one fold and one matcher.
* `scripts/source-audit.sh` guard `the top command bar is shorter with one control box and one glyph size`
  (extended): the height pin moves from 40 to 36; the control box and the single glyph size are unchanged.
* All new guards were proven able to fail with `guard_probe.py` (`cases.iteration-58.json`).
* `cargo test --workspace --locked`, including new `filter_field` unit tests
  (`select_all_takes_the_whole_query_and_the_caret_lands_at_its_end`, `both_targets_share_one_text_size`, and
  the id/slot uniqueness assertions in `every_target_has_a_distinct_prefix_placeholder_and_tooltip`).
* `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo fmt --all --check`.
