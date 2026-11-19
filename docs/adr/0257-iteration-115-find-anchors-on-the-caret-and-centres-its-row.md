# ADR-0257: a find hit is anchored on the caret and centred on its own row

**Status:** accepted
**Date:** 2026-11-19
**Iteration:** 115

## Context

The find bar has two navigation families: the `Find` control (`reveal_find_match`, the coarse
gesture that wraps) and the `↓`/`↑` steppers (`navigate_find_match`, one hit at a time, stopping at
the edge). Both used the stored `active_index` as their only anchor, and the `Find` control chose its
target from **source lines**.

Three defects followed.

1. **A moved caret was ignored.** After the reader pressed Find/Next/Previous and then moved the
   caret, the next press still stepped from the old active hit. Sublime Text 4 — the model the find
   bar follows — re-anchors on the caret: `↓` takes the nearest hit below it, `↑` the nearest one
   above it. Without that, a reader who places the caret in the middle of a note and presses `↓`
   is taken to a hit that may be nowhere near the caret.
2. **A hit deep inside a soft-wrapped line could stay off screen.** `centre_editor_list_on_top`
   converted the pull-up from pixels to *source lines* and asked `editor_offset_for_units` for the
   landing. That space has one unit per source line, so a single line wrapped into sixty visual rows
   is one unit: half a viewport of that line cannot be named in it. When the hit's row was below the
   middle, `pull_up` was negative and the function returned without scrolling at all, leaving the
   block top at the viewport top and the hit hundreds of pixels below it. When the row was above the
   middle, the pull-up resolved against the wrong block. This is the reported "the found text often
   never appears".
3. **The first press after a query ignored the caret's direction** (found by the reader's second
   test). The query result anchored the active index on "the first hit at/after the caret" and
   `apply_find_result` did not record that caret. Before any navigation, `navigation_caret` was
   therefore `None`, the "has the caret moved?" test was false, and the first press simply revealed
   the stored index. With the caret placed at the end of the note, `↑` revealed the first hit
   instead of the last one. The same omission made a caret moved after a query edit but before the
   first navigation invisible to both controls.
4. **The `Find` control could not tell hits apart inside one wrapped paragraph** (found by the
   reader's test of the first fix). Its rule was "the first hit whose source line is below the top
   block". A soft-wrapped paragraph is one block, one source line and arbitrarily many hits, so once
   that paragraph was the top line every hit in it was skipped; when it held the only hits the
   control kept naming the first one. Each press re-requested the same row, cancelling and restarting
   the tween — the reported "it jerks down and up and comes back without advancing". The same
   block-granularity mistake made the scroll test treat a block taller than the viewport as "off
   screen" even when the hit's row was in the middle, so the viewport re-centred the same paragraph
   forever.

## Decision

**Navigation anchor.** `FindState` records `navigation_caret`, the caret the active hit was last
anchored on: set when a query result anchors its match, and updated by every find navigation. A
press uses the **caret** as its anchor whenever the active hit has not been shown yet, or when the
recorded caret no longer matches the live one. Both controls then call
`find_match_index_from_caret`: forward is the first match at or after the caret, backward the last
match ending at or before it. A match containing the caret is skipped in both directions, because
the reader is already in that occurrence. This is what makes the first press after a query
direction-aware: with the caret at the end of the note, `↑` takes the last hit and `↓` reports the
edge. After that, repeated presses walk the index, because find navigation does not move the
document caret. Neither stepper wraps; the edge is still announced on the find strip.

**`Find` is match-index navigation**, not screen navigation (`find_control_step`). While the active
hit has not been shown since the query changed, the control reveals it; afterwards every press
advances one index and wraps at the end with a message. This is total: no press leaves the index
where it was, and no press can skip a set of hits that share a source line.

**Centring is row geometry, and the arrival never falls back to source units.** The reveal stays
animated: the tween travels from the current position to the hit's line, as every other editor
jump does. On the arrival frame `centred_offset_from_rows` answers the landing from the painted
rows when the hit's row is measurable; the distance between row tops is a property of the content,
so the snapshot's scroll position cancels out. If the block has no painted rows — it is far below
the viewport — the arrival frame leaves it at the top, which guarantees the hit is on screen, and
arms **one** refinement request (`centred_scroll_refined`). The frame after the layout has the
block's rows and centres the row exactly; if the block still has none (a collapsed construct, or a
window that never painted), the flag stops the request rather than looping. The source-unit pull-up
survives only for the tween's intermediate frames, where the viewport has not reached the hit's
block; it is never used once the arrival frame is at that block, because a wrapped block counts as
one line there and the subtraction walks above the hit. Visibility is decided on the hit's own
painted row, never on its block.

## Alternatives

- **Keep the source-line rule for `Find`** and add a tie-breaker for hits on the same line:
  rejected. A line cannot name an ordinal inside itself, and every tie-breaker reintroduces the
  "same hit again" or "skip the rest of the paragraph" behaviour.
- **Only fix `pull_up <= 0`** (the same-block pixel path): rejected. It leaves the upper half of a
  wrapped block resolving against the previous block and produces a landing that is merely visible
  rather than centred; the row geometry answers both halves with one rule.
- **Let the arrival frame keep the source-unit fallback** when the block is unpainted: rejected. In
  a multi-block note that subtraction resolves above the hit, often to offset 0 — the reported jump
  to the top of the document. Block top plus one re-armed request is bounded and cannot jump.
- **Scroll straight to the block top when the row is unmeasurable**, instead of animating: rejected.
  It fixed the landing but removed the animated transition the reader expects from a find jump —
  the second report. The tween travels, the arrival frame stays at the block top when it must, and
  the one refinement frame centres the row; the animation and the guarantee are separate.
- **Anchor the first press on the query result's index**: rejected. The index is a forward-only
  answer ("first at/after the caret"), so it cannot serve `↑`. The caret is the only anchor that
  knows the direction the reader pressed.
- **Select the found text so the caret follows the hit**: rejected for this iteration. It would make
  "caret moved" indistinguishable from "find moved the caret", and it changes the editor's selection
  contract beyond the reported defect.

## Consequences

- Easier: every press of either control changes the hit or says it reached an edge; a hit is always
  brought on screen, including in a later paragraph and on a wrapped line; the next navigation
  after a manual caret move lands where Sublime puts it.
- Harder or more costly: the find controls read the document caret before every navigation, and the
  centring code has three inputs — the hit's row, the travelled line and the block top — whose
  precedence is the rule above and must stay documented. A far hit stays animated and costs one
  extra frame before it is centred (it is visible at the arrival frame).
- Must be maintained: the `Find` decision, the stepper decision, the caret ordering and the
  row-centring helper are pure and tested, including a hit in a block no frame has painted. The
  source audit guards that the arrival path cannot call `editor_offset_for_units` and that no early
  `pull_up` return comes back.
