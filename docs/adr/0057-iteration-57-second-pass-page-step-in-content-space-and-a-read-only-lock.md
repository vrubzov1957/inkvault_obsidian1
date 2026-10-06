# ADR-0057 — Iteration 57 second pass: a page step is measured in the frame's content space, and a global read-only lock joins the read-only predicate

**Status:** accepted

**Supersedes:** ADR-0056, in two places.

1. ADR-0056 decided:

   > "Down is measured from the frame and is refused at the document end, where the list would clamp a
   > request past the end rather than move."

   A page down is now measured **from the reader**, through the frame — not from the frame. "From the
   frame" is the defect this ADR exists to remove.

2. ADR-0056 decided that the target is "turned into a `ListOffset` through the rows the previous frame
   painted (`editor_page_offset_for_y`): the target names the painted block that *contains* it, plus the
   pixel offset into that block."

   The rows are still what the target is named through, and the result is still `(block, pixel offset)`.
   What changes is the **coordinate space the search runs in**: window coordinates (where the frame's own
   scroll position is part of every row top) are replaced by content offsets rebased on the first painted
   row (where it is not). The two agree only while the frame is current, which is not the normal case.

ADR-0056's rule that "a page is a screen distance in pixels, never a count of items and never a count of
source lines" is **unchanged and still binding**. So are the remembered history stack, the animated turn
that lands on the requested offset, the refusal at the document end, and the enabled state being the same
question as the target.

## Context

ADR-0056's fourth cut replaced a page counted in blocks with a pixel target plus a remembered history
stack. That fixed the half of the report it was aimed at — the overlap is now the same distance on every
page — and the reported drift survived it: *one line stays, page down again and the line is visually gone,
page back and the view is at a different offset.*

Reading the arithmetic shows why. `editor_page_offset_for_y` compared the target y against each row's
`bounds.top()` in **window** coordinates and returned `target_y - anchor_top`. Substituting the list's own
paint rule, `y(i) = viewport_top + top_of(i) - content(frame)`:

```
content(named) = top_of(anchor) + (target_y - y(anchor))
               = content(frame) + (target_y - viewport_top)
```

The anchor cancels out of the expression entirely. The result does not depend on which row was chosen — it
is `content(frame) + step`: **the page is measured from wherever the frame was captured, not from where the
reader is.** With a current frame the two are the same number and nothing is visible. With a frame one turn
behind, `content(frame) + step` is the position the reader is already at: that is no move,
`editor_page_down_target` refuses it, and the turn silently falls through to `editor_page_metric_target` —
the block-boundary line estimate. Two consecutive turns then moved by *different* distances, which is
exactly the reported drift.

The frame being one turn behind is not an edge case, and the code was treating it as one.
`editor_page_target`'s down branch gated the measured path on `editor_page_pointer_rows_are_current()`, so
the fall-through above was the designed behaviour for a stale frame rather than a bug. But the rows are
captured during prepaint and read on a later turn, and an animated turn scrolls the list to a new block
every 14 ms (`EDITOR_SCROLL_TWEEN_FRAME`) while frames land every ~16.7 ms — so the list is routinely a
block further on than the frame that describes it. The gate turned that into a mechanism switch, and a
mechanism switch is a step of a different size.

Separately, iteration 57 was asked for a **read-only mode for notes**: raised from the document context
menu beside `Reading mode` and `Show source`, global rather than per-note, and — unlike reading mode —
leaving the caret, the selection and the rendered formatting exactly as they are. The only thing it does is
refuse changes. Reading mode was the only way to protect a note from editing, and it pays for that by
changing what the reader sees, which is the wrong price for "I am reading this, do not let me type".

## Decision

**A page step is a content distance measured from the reader.** `editor_page_offset_for_y` rebases every
row top on the first painted row (`rel(row) = row.top - rows[0].top`), which is a property of the document
alone — the frame's own scroll position cancels out of it — and then:

* the reader's position is read off the row for the block the list is scrolled to (the *witness*), plus
  their pixel offset into it: `reader = rel(witness) + current.offset_in_item`;
* the target is one screen on from the reader: `target = reader + (target_y - viewport_top)`;
* the anchor is the last row whose `rel` is at or below the target, and the answer is
  `(anchor.block_index, target - rel(anchor))`.

Nothing in that chain consults where the frame was captured. Only *which blocks it painted* matters, and a
frame captured up to the viewport plus the list's overdraw above the reader still paints the reader's own
block. When it does not, the function returns `None`: the page is measured *from* the reader, so without
that row there is nothing to measure from, and naming a place the frame never showed is the failure mode
this whole ADR is about.

An anchor whose own height the target overshoots is the right answer rather than an error. The list turns
`(item, offset)` into the linear scroll position `top_of(item) + offset`, so an offset past the end of a
block names a point in a later block at exactly the content distance asked for. That is what lets a turn
land beyond the painted rows instead of being refused, and it is why the search is a comparison rather than
a containment test.

**A page down never switches mechanism.** The `editor_page_pointer_rows_are_current()` gate is removed from
the down branch, so the painted frame is the authority for every page down, current or not.
`editor_page_metric_target` remains the fallback for the one case with nothing to measure through at all —
no frame has painted yet — and never for a frame that is merely old.

**The overlap's line height comes from the frame.** `editor_page_row_height` prefers
`editor_measured_row_height` — the mode of the painted item heights, bucketed to half a pixel — and falls
back to the constant metric. In edit mode every textual source row is laid out with body metrics, so a body
block carries no vertical padding of its own and its item height *is* one line of text; the mode of that mix
is the real line height, and two of them is two lines the reader can count. The constant metric has to guess
the relationship between the configured font size, the font scale the rows are actually laid out with and
the UI zoom, and any disagreement between those three shows up as an overlap that is visibly not two lines.

**The editor gains a third lock, and it is the odd one out.** `AppSettings::read_only_mode` is a persisted,
workspace-wide flag and the third member of `editor_is_read_only()`, beside the git-history preview and
reading mode. One predicate, three locks, on purpose: every mutation site already asked that question, so a
lock added to it is added everywhere at once — which is why the two choke points that had been outside the
lock, the find bar's replace and the spelling-suggestion popup, needed no new predicate of their own.

The toggle is deliberately the smallest possible one. Reading mode rebuilds the projection and re-anchors
the scroll because it changes what is rendered; read-only mode changes nothing that is drawn, so the whole
of it is the flag plus `persist_app_settings`. Invalidating the projection there would be a presentation
change, and not changing the presentation is the one thing this mode promises.

It is raised from the document context menu (`context-document-read-only`, a `checked_row` beside the two
presentation toggles) and reported in the chrome by the same `icons::LOCK` glyph at the same 12 px that a
locked tab shows, as the breadcrumb's trailing element so the file name and modified time it qualifies read
to its left. The refusal alert names the lock that is actually on rather than the first one that could be,
because the three are lifted in different places and a message naming the wrong one sends the reader looking
in the wrong place.

The two choke points are closed at the choke point rather than at the call sites: `apply_find_replacement`
guards once for all four of the find bar's replace buttons, and `apply_spell_popup_result` refuses *before*
it takes the pending request, so the popup survives the refusal and the reader can still apply the fix once
the lock is lifted.

## Consequences

* The page step is now a pure function of the reader's position, the target y and the painted block tops —
  still testable without a window, and now testable *for a stale frame*, which the previous signature could
  not express because it did not take the reader's position at all. The lag-parameterised walk
  (`five_pages_down_and_five_pages_back_return_to_the_origin`) runs five pages down and five back at three
  frame lags, `every_page_keeps_the_same_overlap` checks the retained distance at the same three, and
  `a_page_step_is_the_same_distance_however_old_the_frame_is` asserts the invariant directly: the named
  content position is identical for a frame that has missed nothing, one that has missed a single animated
  frame (~30 % of a page, which is what the ease-out curve spends in its first step) and one a whole page
  behind. Each of the three was confirmed to fail against the window-coordinate arithmetic, with the
  reported symptoms: a step 40 px short, an overlap of 98 px where 58 was promised, and a target named 22 px
  early.
* The frame lag the step tolerates is bounded by the painted region — the viewport plus
  `EDITOR_LIST_OVERDRAW_PX` — because the reader's own block has to be among the painted rows. Beyond that
  the turn is refused rather than answered, and the pair stays live through the line metric. Refusing is the
  honest answer: a page short by an unknown amount is the drift this ADR removes.
* The step is a `ListOffset` whose `offset_in_item` may exceed the anchor block's height. That is legal and
  load-bearing, not a bug to clamp: it is how a target beyond the painted rows is expressed exactly. Code
  that assumes `offset_in_item < block height` would break the page step.
* The read-only lock is global, so it is *not* scoped to the open note: every note the reader navigates to
  is locked too. That is what makes it a reading lock rather than a per-file one, and it is why it is a
  setting rather than a field on the document.
* Its scope is editor **content** mutations, not file operations: rename, move and delete are unaffected,
  exactly as they are under reading mode. A read-only *vault* would be a different feature with a different
  set of call sites, and claiming the wider scope here would make the lock's name a lie.
* `AppSettings` is `#[serde(default)]`, so a settings file written before the field existed deserialises to
  `false`: an upgrade never locks a vault the writer was happily editing a moment earlier.
* `editor_is_read_only` now names three locks, and the predicate is what the audit pins. A fourth lock
  belongs in the predicate and in `show_read_only_edit_notice`; adding it anywhere else means it does not
  cover the mutation sites.

## Verification

* `scripts/source-audit.sh` guard `the editor page controls turn one animated page and jump to the edge on
  shift`, extended to extract the pixel target resolver and to pin the content-space arithmetic: the
  rebasing closure, the witness read, the step taken from the reader, the offset measured from the anchor,
  the refusal when the witness row is absent, and — as a negative assertion scoped to
  `editor_page_target` — that neither `editor_page_pointer_rows_are_current` nor
  `editor_pointer_rows_are_current` appears in it, so the mechanism switch cannot come back. It also pins
  that `editor_page_row_height` prefers the measured height and that `editor_measured_row_height` takes the
  mode of the painted heights.
* `scripts/source-audit.sh` guard `the read-only lock refuses every editor change and shows the lock in the
  chrome`, which pins the persisted setting and its off-by-default, the three-way predicate, the refusal
  message, the toggle (including the *absence* of `invalidate_projection`, `editor_list_document = None` and
  `pending_scroll` in it — the presentation-unchanged promise), the menu row and its checked state, the
  breadcrumb lock (extracted inside `render_document_breadcrumbs`, because the toggle tests the same setting
  and a file-wide check would be satisfied by the toggle alone), and the two choke points.
* Both guards were proven able to fail with `guard_probe.py` (`cases.iteration-57.json`, 102 cases).
* `cargo test --workspace --locked` — including
  `read_only_mode_round_trips_and_defaults_off_for_legacy_settings` in `inkvault-core`, which pins that the
  lock survives a round trip and that a `{"schema":1}` file is not read as locked.
* `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo fmt --all --check`.
