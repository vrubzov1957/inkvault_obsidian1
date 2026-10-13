# ADR-0085 — Iteration 66: the find bar's match set has one live authority, an edit anchors the viewport to the content under it, a tab reveals its file in the file manager, the outline follows the caret by default, and a Git operation announces itself through the notice channel

**Status:** accepted

**Supersedes:** four implicit rules, quoted.

1. The iteration-7 rule that an edit restores the viewport by the **logical top item index**, pinned
   by the guard `newline edits preserve the editor logical top anchor`:

   > `gq -A90 "fn sync_editor_list" crates/app/src/ui/window.rs | grep -q "scroll_to(anchor)"`

   What stands: a newline edit must not move the view, and the reader's top row must be preserved
   across it. What is superseded is *what names that row* — a list index, which the edit renumbers.
   It is now the **source line** under the top edge, re-resolved against the new projection. This is
   what handbook §9.4 ("Scroll anchoring") already prescribed —
   `anchor = (top_visible_source_offset, y_offset_inside_unit)`, "pixel scroll position alone is not
   stable across Live Preview reflow" — and the index path contradicted.

2. The implicit rule that the find bar's **counter, stepper and replace paths may read
   `self.find.ranges` regardless of the revision it was computed for**, pinned by the iteration-55
   guard's line

   > `let count_label = find_count_label(self.find.active_index, total);`

   `find.ranges` is a snapshot of source byte offsets that is only meaningful for `find.revision`.
   What is superseded is that the stored set is always usable; it is now read only through the live
   predicate, and a set that is not live is neither named, nor walked, nor replaced.

3. The implicit rule that the right pane's outline moves **only** in response to an explicit request
   (`request_outline_center`, armed by a switcher-icon click and by showing the pane). The outline now
   also follows the caret, unconditionally: it is a constant, not a preference, and it has no control.

4. The implicit rule that a **Git operation's progress is a status-bar message**, stated only in the
   code and pinned by nothing:

   > `self.app.status_message = Some("Committing active note…".into());`

   What stands: the reader is told what the Git operation is doing. What is superseded is *where* it
   is told — a status slot the operation never cleared. Git progress and outcomes are **announcements**,
   and they go through the notice channel, which floats and retires itself.

## Context

Five field reports after iteration 65. Three are failures of the same shape: a piece of state that is
only valid for one revision — or for the duration of one operation — is read as if it were valid
forever.

**1. The in-file find bar announces and walks a match set the note no longer has.** The reader:
«ввели текст, затем отредактировали файл, и затем начал на поле ввода (найдено в файле одно) начал
сотни мест находить и листать к ним якобы, но было пусто». `apply_find_result` validates a worker
result against generation, query, options, document **and revision**, so `find.ranges` is always a
set that was correct for `find.revision`. The paint and the active-match outline already asked the
five-part liveness question (`find_ranges_live`), but the **counter** (`let total =
self.find.ranges.len()`), the **stepper** (`navigate_find_match`, `scroll_to_active_find_match`,
`reveal_find_match`) and the **replace index** did not. So the sequence "type a query → 1 match → edit
the note" left the bar painting nothing while still announcing a count and stepping to offsets the
note no longer has — which is exactly "hundreds of places, but empty". The reader's own diagnosis is
correct: the state is unreliable and there is no link between the editor's revision and the search's
match set. The sidebar's search had the same shape in miniature: its stats strip read the last worker
result with no link to the query the field was showing.

**2. A paste moves the viewport.** The reader: «при вставке текста перенос редактора на самый низ
файла, а не в место (низ) куда вставили … нужно изучить как редакторы делают — как стабилизируют
внешний вид чтобы ощущалось бесшовным и надежным ui/ux». The caret is correct (the core insert leaves
it at `range.start + text.len()`); only the view is in question. `sync_editor_list` captured the
viewport's top as a **list item index** and restored it by that index, but an index is not a content
identity: inserting blocks above the top row renumbers it, and the two restore paths disagreed about
that (`splice` shifts a stored offset by the inserted count, `reset` does not). On top of that,
`reveal_active_caret`'s coarse fallback named a row by *substituting a source line for a block index*
(`block_index_for_source_line(line).unwrap_or(line)`), and the reveal is armed with a four-frame budget
that can nudge the view more than once. Any of these moves the view for an edit that did not ask for
it. The general request — "study how editors stabilise the view" — is the real one, and the answer is
the scroll anchor handbook §9.4 already names.

**3. A tab's context menu has no reveal verb.** The reader: «правой кнопкой мышки на таб — добавить
открыть в файловом менеджере ос — Finder». The file list and the vault manager already have "Reveal
in File Manager"; the tab menu does not.

**4. The outline highlights the caret's heading but does not scroll it into view.** The reader:
«давай в outline правой панели оглавления включим автоматически по умолчанию "следование" каретке …
если активная оказывается глава за пределами видимости тоже должен двигаться чтобы в фокусе в
видимости было (аналог действия типа клика на аутлайн иконку внизу, но только срабатываемое если
активная глава за пределами видимости)». The pane already paints the active heading; it never moves
the list, so once the caret leaves the visible rows the highlight is off screen and the pane stops
answering "where am I".

**5. "Committing active note…" hangs in the status bar forever.** The reader: «при коммите сообщения
в историю внизу в статус баре навсегда зависает "committing active note…"». `dispatch_git_commit`
parked the message in `AppModel::status_message`, and the `GitResult::Commit` arm — which sets
`operation_in_flight = false`, refreshes the status, drops the history cache and announces
"Committed active note to Git" — never cleared it. The status bar reads that slot on every frame, so
the message outlived the operation for the rest of the session. The same shape held for every other
Git message: `set_git_change_staged`, `commit_git_staged`, `commit_git_all`, `commit_git_change`, the
rename preflight and the Git-rename dispatch all wrote the slot, and no Git result arm ever cleared it.
A status slot written by an operation that has already finished is a message with no owner.

## Decision

**1. One authority for the find bar's match set.** A single predicate,
`find_match_set_is_live_for(document_id, revision)` — open, document, revision, `result_query ==
query`, `result_options == options` — is the only place the five-part question is written, with
`find_match_set_is_live()` resolving it against the live document and `live_find_matches()` returning
the set or an empty slice. Every consumer asks it: the paint's local `find_ranges_live`, the counter,
`navigate_find_match`, `scroll_to_active_find_match`, `reveal_find_match`,
`replace_active_find_match`, `replace_active_find_match_and_navigate`, `replace_all_find_matches`, and
`apply_find_replacement`'s guard. A superseded set is not *shown* and not *walkable*; the counter reads
a third state — `FIND_COUNT_PENDING_LABEL` ("Searching…") — rather than naming a count it cannot paint,
because "no matches" is a claim about the note and a re-search in flight is not that claim.
`live_find_matches()` returns an empty slice rather than `None`, so the two states are not
distinguishable to a caller and cannot be mistaken for data.

**1b. The sidebar's count belongs to the query it answered.** `SearchState::stats_generation` is
written in the same statement as `stats`, and `render_search_stats_strip` paints only while it matches
`generation` — the same pairing, in the unit the sidebar has for it.

**2. The viewport is anchored to the content under its top edge.** `platform_edit_applied` calls
`capture_edit_scroll_anchor(document_id, outcome.revision)` **before** `invalidate_projection()`, which
records the top row's **source line** and the pixel offset into it. `prepare_editor_surface` takes the
anchor (one-shot: `.take()` filtered to the revision it produced) and hands it to `sync_editor_list`,
which re-resolves the source line through the **new** map (`block_index_for_source_line`) and restores
that. An insertion above the viewport therefore carries the view with the content, and an insertion
below it cannot move the view at all. The index restore remains the *scroll* path (a frame where the
reader edited nothing and the row under the top edge is still the same row).

**2b. The caret reveal cannot name a row from a source line.** The `unwrap_or(line)` substitution is
gone: an unresolvable block index leaves the viewport alone and defers to the shaped pass, which has a
frame budget for exactly that and answers with the real geometry.

**3. One reveal verb, one label.** The tab's context menu gains a `context-tab-reveal` row, "Reveal in
File Manager", calling the same `reveal_in_file_manager(file_id, cx)` the file list and the vault
manager use, so a managed mirror reveals its original path from all three surfaces. The row stays
visible and dims when the tab shows no file, like the two Move rows above it, and the menu's height
estimate grows by one row.

**4. The outline follows the caret, and moves only when the active row is off screen.** A constant,
`right_pane::OUTLINE_FOLLOWS_CARET` — **`true`, with no control and no settings key** — gates a branch
in `render_outline_pane` that fires only when the active heading **changed** *and* its row is not among
the visible rows (`bounds_for_item` answers `None` for an unmeasured row; `viewport_bounds` gives the
window). It then runs the same `centre_outline_row` arithmetic the switcher-icon click runs, so the
two gestures land identically. `outline_last_active_row` is cleared when the list is reset, because a
reset list is a different list and "the active row changed" must be answered afresh.

Following the caret is what an outline *is*, not a mode the reader enters, so it is **not** a
preference and deliberately has no off switch: the switcher strip is the pane's chrome and will host
the controls of the modes that come after this one, and a per-mode on/off control there would make one
mode's reading behaviour read as a pane-level choice. The constant exists so the decision is one
greppable line rather than a literal buried in a branch. (An earlier draft of this iteration added a
`OUTLINE_FOLLOW_BUTTON_ID` toggle to the strip; the reader rejected it, and the guard pins its
absence.)

**5. A Git operation announces itself; it does not park a status message.** Every Git progress and
outcome message goes through `show_notice` — the floating alert channel, which anchors bottom-right
above the bar and retires itself after 2.2 s — instead of `status_message`. Twenty-four sites were
converted: the five commit/stage dispatches, the Git-rename preflight and dispatch, the restore
messages, the worker-busy messages, and every Git result arm's error. Where a site already raised a
notice beside the status message (the commit failure, the rename failure, the rename preflight), the
two collapsed into one notice that carries the detail, because two consecutive notices share one slot
and the first would be lost.

`status_message` is unchanged as a *status* slot, and it keeps its save/vault/watcher writers. It is
now read as a **separate** readout placed immediately left of the character counter, rather than
replacing the save label: the two answer different questions ("what is happening" and "is my note on
disk"), and a message that hid the save state made the bar say less the more it had to report.

## Consequences

* The find bar no longer names a count it cannot paint; while a re-search is in flight it says
  "Searching…". A reader who edits a note with the bar open sees the count reset to that state and
  then repopulate, rather than a stale number that steps into empty places.
* Replace-all on a superseded set says "Nothing to replace" instead of rewriting whatever text has
  since moved into those byte ranges — the edit-safety half of the same rule.
* The sidebar's stats strip goes blank for the moment between a keystroke and its answer. That is
  deliberate: a count painted under a newer query is attributed to the newer query.
* An edit no longer moves the view. An insertion *inside* the top row leaves that row's pixel offset
  as it was rather than shifting it by the inserted height; the correction lands on the next caret
  reveal. This is strictly better than the index restore and is the smallest coherent step.
* A superseded find set is dropped from the bar rather than repaired against the new revision; the
  set itself is refreshed by the next worker result, which is the existing dispatch path.
* The outline moves under the reader only when the caret crosses into a heading that is off screen.
  A change whose row is already visible moves nothing, so the pane does not fight the reader's own
  scroll of the heading list.
* The outline's following cannot be turned off from the UI. That is the intent, not an omission: it
  is behaviour of the outline, not a mode, and it is a named constant rather than a literal so a
  future reader can find and change the one line. Nothing about it is persisted.
* A tab menu one row taller; a dimmed reveal row for a tab with no file, which is the same
  visible-but-inert shape the Move rows already have.
* No Git message can hang any more, because none of them owns the status slot: a Git operation's
  progress and outcome are announcements, and the notice retires itself after 2.2 s. A commit that
  takes longer than that loses its "Committing…" alert before the outcome arrives, which is the
  intended trade — the outcome is the message that matters, and it replaces the progress one.
* A Git operation's failure is now a notice rather than a status line, so a failure the reader
  looked away from is gone after 2.2 s instead of staying on the bar. `GitUiState::error` still holds
  it for the Git surfaces that render it, so nothing is lost from the state, only from the bar.
* The bar carries the save readout and the status message side by side instead of one replacing the
  other, so the two rightmost readouts are now the message and the character counter, in that order.
* No dependency was added, removed or upgraded.

## Verification

* The outline's follow branch is covered by `Iteration 66 the outline follows the caret on by default
  and moves only an off-screen row`, which pins the constant's `true` value and asserts the **absence**
  of every piece of a control: no `outline_follow_button`, no `toggle_outline_follow`, no
  `OUTLINE_FOLLOW_BUTTON_ID`, and no `outline_follow_caret` key in `session.rs`.
* New guards `Iteration 66 …`: the one live authority and its five-part condition; the counter's
  third state and `FIND_COUNT_PENDING_LABEL`; the stepper and replace paths reading only the live set;
  the sidebar's `stats_generation` pairing; the edit anchor captured before the projection is thrown
  away and re-resolved through the new map; the anchor's one-shot revision filter; the absence of the
  line-for-index substitution in `reveal_active_caret`; the tab's reveal row and the menu height; the
  outline's follow branch, its off-screen test, its reset and its constant; every
  Git progress and error message going through the notice channel with **no** statement that writes the
  status bar mentioning Git; the status message rendered immediately left of the character counter and
  no longer replacing the save readout; and the bundling of this record.
* Two legacy guards were **re-pinned**, not weakened: `newline edits preserve the editor logical top
  anchor` (it pinned `scroll_to(anchor)`; it now pins `scroll_to(restore)` and the source-line
  resolution) and `Iteration 55 the find counter …` (it pinned the ungated `count_label`; it now pins
  the gated form and the pending label). Both rules' *intent* is preserved — the view is still
  anchored, the counter still reads as a sentence.
