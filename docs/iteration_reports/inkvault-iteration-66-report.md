# InkVault — Iteration 66 report

**Date:** 2026-10-13
**Status:** SUCCESS

Baseline: iteration 65 committed as `bac227a` ("feat(ui): hang the git-history popup from its icon,
annotate a numbered-marker link label once, make the editor scrollbar extent wrap-aware, and give the
temporary workspace a flat name-only view"). Tree clean. Audit `PASS=842 FAIL=0`, 21 suites / 645
tests.

Five field reports, three of them the same failure shape. One decision record records them:
**ADR-0085** ("the find set has one live authority, an edit anchors the view to content, a tab
reveals its file, the outline follows the caret, and a Git operation announces itself"). It supersedes
four implicit rules: the iteration-7 rule that an edit restores the viewport by the **logical top item
index**; the implicit rule that the find bar's counter, stepper and replace paths may read
`find.ranges` regardless of the revision it was computed for; the implicit rule that the outline moves
**only** on an explicit request; and the implicit rule that a Git operation's progress is a
**status-bar message** the operation never has to clear. The working map — every code location, the
mechanism of each item, the status board — is `docs/working/inkvault-iteration-66-worklog.md`.

## Что сделано

### 1. One live authority for the in-file find bar's match set — reader item 1

The reader: «ввели текст, затем отредактировали файл, и затем начал на поле ввода (найдено в файле
одно) начал сотни мест находить и листать к ним якобы, но было пусто. То есть ненадежный стейт и нет
нормальной связи редактора и поиска по файлу».

`find.ranges` is a snapshot of **source byte offsets** and is only meaningful for `find.revision`.
`apply_find_result` validates a worker result against generation, query, options, document **and
revision**, so the stored set is always honest *at the moment it lands* — but the render's
active-match outline was the only consumer that asked whether it was still honest. The **counter**
(`let total = self.find.ranges.len()`), the **stepper** (`navigate_find_match`,
`scroll_to_active_find_match`, `reveal_find_match`) and the **replace index** read it unconditionally.
So "type a query → 1 match → edit the note" left the bar painting nothing while still announcing a
count and stepping to offsets the note no longer has: the reported "hundreds of places, but empty".
The reader's own diagnosis was correct — the state was unreliable and nothing linked the editor's
revision to the search's match set.

One predicate now answers that question and every consumer asks it:

* `find_match_set_is_live_for(document_id, revision)` — the single place the five-part condition
  (open, document, revision, `result_query == query`, `result_options == options`) is written;
* `find_match_set_is_live()` — the same question against the live document and revision;
* `live_find_matches()` — the set, or an **empty slice** when it is not live (not `None`: a
  superseded set and an empty one call for identical behaviour, and `None` would invite a caller to
  treat one as data).

It gates the render's `find_ranges_live`, the counter, `navigate_find_match`,
`scroll_to_active_find_match`, `reveal_find_match`, `replace_active_find_match`,
`replace_active_find_match_and_navigate`, `replace_all_find_matches`, and `apply_find_replacement`'s
guard. A superseded set is neither named, nor walked, nor replaced — replace-all on a stale set now
says "Nothing to replace" instead of overwriting whatever text has since moved into those bytes. The
counter gained a **third state**: `FIND_COUNT_PENDING_LABEL` ("Searching…"), because "no matches" is
a claim about the note and a re-search in flight is not that claim.

**1b. The sidebar's count belongs to the query it answered.** `SearchState::stats_generation` is
written in the same statement as `stats`, and `render_search_stats_strip` paints only while it matches
`generation` — the find-bar rule, in the unit the sidebar has for it.

### 2. An edit anchors the viewport to the content under its top edge — reader item 2

The reader: «при вставке текста перенос редактора на самый низ файла, а не в место (низ) куда
вставили … И вообще нужно изучить как редакторы делают — как стабилизируют внешний вид чтобы
ощущалось бесшовным и надежным ui/ux».

The caret was already correct (the core insert leaves it at `range.start + text.len()`); only the
view moved. `sync_editor_list` captured the viewport's top as a **list item index** and restored it by
that index — but an index is not a content identity: inserting blocks above the top row renumbers it,
and the two restore paths disagreed about that (`splice` shifts a stored offset by the inserted count,
`reset` does not). Two smaller faults compounded it: `reveal_active_caret`'s coarse fallback named a
row by **substituting a source line for a block index**
(`block_index_for_source_line(line).unwrap_or(line)`), and the reveal is armed with a four-frame budget
that can nudge the view more than once.

The fix is the standard editor **scroll anchor**, which handbook §9.4 already prescribes
(`anchor = (top_visible_source_offset, y_offset_inside_unit)`, "pixel scroll position alone is not
stable across Live Preview reflow"):

* `platform_edit_applied` calls `capture_edit_scroll_anchor(document_id, outcome.revision)` **before**
  `invalidate_projection()`, recording the top row's **source line** and the pixel offset into it —
  read from the projection that is still on screen, because after the invalidation there is no map to
  ask;
* the anchor is **one-shot**: `prepare_editor_surface` takes it with `.take()` and filters it to the
  revision the edit produced, so an anchor from a superseded edit is dropped rather than applied late;
* `sync_editor_list` re-resolves that source line through the **new** map
  (`block_index_for_source_line`) and restores it.

An insertion above the viewport therefore carries the view with the content, and an insertion below it
cannot move the view at all. The index restore remains the **scroll** path, where the reader edited
nothing and the row under the top edge is still the same row. The `unwrap_or(line)` substitution is
gone: an unresolvable row leaves the viewport alone and defers to the shaped pass, which has a frame
budget for exactly that.

### 3. A tab's context menu reveals its file in the file manager — reader item 3

The reader: «правой кнопкой мышки на таб — добавить открыть в файловом менеджере ос — Finder».

The `ContextMenuTarget::Tab(tab_id)` arm gained a `context-tab-reveal` row, "Reveal in File Manager",
calling the same `reveal_in_file_manager(file_id, cx)` the file list and the vault manager use — so a
managed mirror reveals its **original** path from all three surfaces. The row stays visible and dims
when the tab shows no file (the same visible-but-inert shape the two Move rows already have), and the
menu's height estimate grew by one row (`277.0 → 316.0`).

### 4. The outline follows the caret, on by default — reader item 4

The reader: «давай в outline правой панели оглавления включим автоматически по умолчанию "следование"
каретке … если активная оказывается глава за пределами видимости тоже должен двигаться чтобы в фокусе
в видимости было (аналог действия типа клика на аутлайн иконку внизу, но только срабатываемое если
активная глава за пределами видимости)».

The pane already painted the caret's heading; it never moved the list, so once the caret left the
visible rows the highlight was off screen and the pane stopped answering "where am I". A new persisted
`AppSettings::outline_follow_caret` (**on by default**) gates a branch in `render_outline_pane` that
fires only when the active heading **changed** *and* its row is **not** among the visible rows
(`bounds_for_item` answers `None` for an unmeasured row; `viewport_bounds` gives the window). It then
runs the same `centre_outline_row` arithmetic the switcher-icon click runs, so the two gestures land
identically. Following is a *transition* rule, not a position rule: a list that re-centred on every
repaint would fight the reader's own scroll of the heading list, and one that re-centred on every
caret line would move while they were reading it. `outline_last_active_row` is cleared when the list
is reset, because a reset list is a different list and "the active row changed" must be answered
afresh. A switcher-strip toggle (`OUTLINE_FOLLOW_BUTTON_ID`, the sidebar's follow control in a
different pane) turns it off; a trailing spacer keeps the mode group centred.

### 5. A Git operation announces itself instead of parking a status message — reader item 5

The reader: «при коммите сообщения в историю внизу в статус баре навсегда зависает "committing active
note...". должно быть не внизу а в алерт-сообщениях всплывающих наших оповещение об этом, и не
зависать. сообщение должно в статус баре внизу справа - слева от счетчика символов».

`dispatch_git_commit` parked "Committing active note…" in `AppModel::status_message`, and the
`GitResult::Commit` arm — which sets `operation_in_flight = false`, refreshes the status, drops the
history cache and announces "Committed active note to Git" — never cleared it. The bottom bar reads
that slot on every frame, so the message outlived the operation for the rest of the session. The same
shape held for **every** Git message: `set_git_change_staged`, `commit_git_staged`, `commit_git_all`,
`commit_git_change`, the Git-rename preflight and dispatch, the restore messages, the worker-busy
messages and every Git result arm's error all wrote the slot, and no Git result arm ever cleared it.
A status slot written by an operation that has already finished is a message with no owner.

A status slot is a *status* — something true while you look at it. A Git operation's progress is an
*event* — true for a moment and then simply over. So Git no longer writes the status slot at all:
every Git progress and outcome message now goes through `show_notice`, the floating alert channel,
which anchors bottom-right above the bar and retires itself after 2.2 s. **Twenty-four sites** were
converted. Where a site already raised a notice beside the status write (the commit failure, the
rename failure, the rename preflight), the two collapsed into one notice that carries the detail —
two consecutive `show_notice` calls share one slot, so the first would be lost.

`status_message` is unchanged as a *status* slot and keeps its save/vault/watcher writers. It is now
read as a **separate** readout placed immediately left of the character counter, instead of replacing
the save label: the two answer different questions ("what is happening" and "is my note on disk"), and
a message that hid the save state made the bar say less the more it had to report. So the bar's
right-hand readouts are, in order: the save state, the status message, `Words: N   Characters: M`,
and any selection count.

## Изменённые/новые файлы

| Path | What and why |
|---|---|
| `crates/app/src/ui/window.rs` | Item 1: `find_match_set_is_live_for` / `find_match_set_is_live` / `live_find_matches`, `FIND_COUNT_PENDING_LABEL`, and the gating of the render local, the counter, the stepper, the reveal and both replace paths. Item 2: `capture_edit_scroll_anchor` + the call in `platform_edit_applied`; `sync_editor_list`'s new `edit_anchor` parameter and its source-line restore; the `unwrap_or(line)` removal in `reveal_active_caret`. Item 3: the `context-tab-reveal` row and the menu height. Item 4: the follow branch in `render_outline_pane`, `outline_last_active_row`, `outline_follow_button`, `toggle_outline_follow`, and the switcher's trailing spacer. Item 1b: `stats_generation` write and the stats-strip gate. Item 5: 24 Git writes to `status_message` converted to `show_notice`, and the status message rendered as its own readout immediately left of the character counter. |
| `crates/app/src/models/editor_view_state.rs` | Item 2: `EditScrollAnchor` (document, revision, `top_source_line`, `offset_in_item`) and `pending_edit_scroll_anchor`. |
| `crates/app/src/models/mod.rs` | Re-export `EditScrollAnchor` alongside `EditorViewState`. |
| `crates/app/src/models/search_state.rs` | Item 1b: `stats_generation` + its `Default`. |
| `crates/app/src/ui/right_pane.rs` | Item 4: `OUTLINE_FOLLOW_BUTTON_ID`. |
| `crates/core/src/session.rs` | Item 4: `AppSettings::outline_follow_caret` (default `true`), and the round-trip test extended to assert both the explicit value and the legacy-default. |
| `scripts/source-audit.sh` | Two legacy guards **re-pinned** (see below) and **nine** new `Iteration 66` guards. |
| `docs/adr/0085-*.md`, `docs/adr/README.md` | The decision record and its index entry. |
| `docs/working/inkvault-iteration-66-worklog.md` | The working map (new). |
| `docs/iteration_reports/inkvault-iteration-66-report.md` | This report. |

No dependency was added, removed or upgraded; `Cargo.lock` is untouched.

## Важные архитектурные решения

1. **One authority, asked by every consumer.** A match set is a statement about one revision of one
   document. The five-part liveness question is written **once** and asked by the paint, the counter,
   the stepper and every replace path. A set that is not live is not shown and not walkable, and the
   bar says it is searching instead of naming a count it cannot paint. `live_find_matches()` returns
   an empty slice rather than `None`, so "superseded" and "empty" are not distinguishable to a caller.
2. **A viewport is anchored to content, not to a row index.** An edit names the reader's place by the
   **source line** under the top edge and re-resolves it against the new map, which is what makes an
   insertion above the viewport carry the view and an insertion below it inert. This is handbook §9.4,
   and the index path contradicted it. The anchor is one-shot and filtered to the revision it
   produced, so a superseded anchor is dropped rather than applied late.
3. **A source line is not a block index.** The reveal's coarse fallback used to substitute one for the
   other, which scrolls to whatever row happens to wear that number. An unresolvable row now leaves
   the viewport alone and defers to the shaped pass.
4. **A tab is a view of a file, so the file's own verb belongs in its menu.** Reveal goes through the
   same helper and carries the same label as the file list and the vault manager, so a mirror reveals
   its original path from all three. The row stays visible and dims rather than disappearing, because
   a menu that grows and shrinks makes the reader re-read it.
5. **Following is a transition, not a position.** The outline moves the active heading into view only
   when the active row *changes* and the new row is off screen — never on a repaint, never on every
   caret line. It is on by default because an outline that stops answering "where am I" as soon as the
   reader scrolls the note is only half a map.
6. **A count belongs to the query it was computed for.** The sidebar's stats strip paints only while
   `stats_generation` matches `generation`, the same pairing the find bar makes with `result_query`.
7. **A status slot is a status; an operation's progress is an event.** A status slot holds something
   true while you look at it, so it must not be written by an operation that has to remember to clear
   it — that is exactly how "Committing active note…" outlived its commit. A Git operation's progress
   and outcome are announcements: they go through the notice channel, which floats and retires itself.
   Nothing Git writes reaches the status slot, so nothing Git can hang there.

## Checks

| Command | Result |
|---|---|
| `cargo check -p inkvault-app --locked` | **passed** — 0 errors |
| `cargo fmt --all --check` | **passed** — EXIT=0, no diff |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **passed** — EXIT=0, no warnings |
| `cargo test --workspace --locked` | **passed** — EXIT=0, 21 suites, **645 passed / 0 failed** (unchanged: no new test; the item-4 setting test was extended in place) |
| `bash ./scripts/source-audit.sh` | **passed** — `PASS=853 FAIL=0` (EXIT=0) |
| `python3 guard_probe.py scripts/source-audit.sh ~/.workbuddy-ai/skills/inkvault-guard-probe/cases.iteration-66.json --root .` | **passed** — `non-vacuous 14/14` (EXIT=0) |
| `cargo deny check` | **not-run** — `cargo deny` is not installed in this environment |

`cargo deny` is reported as `not-run`, never as passing, because the binary is absent — the standing
rule for this repo. The guard probe **was** run this pass: fourteen cases cover the eleven new guards —
ten single-guard cases plus four mutations of the bundling guard (the README entry, the ADR renamed
aside, its `Supersedes:` header, and the report renamed aside) — and every case failed on its own
mutation and passed again after the tree was restored, so the new guards are proven non-vacuous rather
than assumed.

**Re-pinned guards** (not weakened). Two legacy guards pinned a line this iteration deliberately
changes, so each was re-pinned to the new truth while its *intent* was preserved:

| Guard | Was | Now |
|---|---|---|
| `newline edits preserve the editor logical top anchor` | `scroll_to(anchor)` — the item-index restore | `scroll_to(restore)`, where `restore` is built from `block_index_for_source_line`; the `logical_scroll_top` half stands. The read window was widened `-A90 → -A130` because `sync_editor_list` grew past it. |
| `Iteration 55 the find counter is a narrow right-aligned block hung off the bar and reads as a sentence` | `let count_label = find_count_label(self.find.active_index, total);` | `let count_label = if matches_live {` plus `find_count_label(self.find.active_index, total)`; the sentence/clamping asserts in the same guard stand. |

Both rules' intent is intact: the view is still anchored, and the counter still reads as a sentence.

**Eleven new guards** (`Iteration 66`): the one live authority and its five-part condition; the
counter's third state and `FIND_COUNT_PENDING_LABEL`; the stepper and both replace paths reading only
the live set (and `apply_find_replacement`'s live-predicate gate); the edit anchor captured **before**
the projection is thrown away, re-resolved through the new map, and one-shot for its revision; the
absence of the line-for-index substitution in `reveal_active_caret`; the tab's reveal row and the menu
height; the outline's follow branch, its off-screen test, its reset, its setting default and its
toggle; the sidebar's `stats_generation` pairing; every Git progress and error message going through
the notice channel with **no** statement that writes the status bar mentioning Git; the status message
rendered immediately left of the character counter and no longer replacing the save readout; and the
bundling of ADR-0085, the worklog and this report.

## Точные команды build / run / manual verify

```sh
cargo build --release -p inkvault-app          # build the app
cargo run  -p inkvault-app                     # run it against a vault

# The gates
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
bash ./scripts/source-audit.sh
python3 ~/.workbuddy-ai/skills/inkvault-guard-probe/guard_probe.py \
    scripts/source-audit.sh \
    ~/.workbuddy-ai/skills/inkvault-guard-probe/cases.iteration-66.json --root .
```

Manual verification of the four items:

1. **Find liveness** — open a note, press Cmd/Ctrl+F, type a query that matches once (the bar says
   "1 of 1 match"). Now edit the note. The counter must not keep naming a count it cannot paint: it
   reads "Searching…" until the worker answers for the new revision, then repopulates. Step with the
   arrows: the bar must never scroll to an empty place. Type a query, then replace-all after editing —
   it must say "Nothing to replace" rather than rewrite the wrong text.
2. **Edit does not move the view** — open a long note, scroll so the top of the screen is in the middle
   of the document, and paste a large block. The viewport must stay over the same text; only if the
   caret would leave the screen does the view move, and then by the minimum amount. Repeat with the
   paste above the viewport: the text you were reading must stay put.
3. **Tab reveal** — right-click a tab. The menu has **Reveal in File Manager**; clicking it opens
   Finder with that file selected. For a managed mirror (Temporary files) it reveals the **original**
   path. A tab showing no file shows the row dimmed.
4. **Outline follow** — open a note with headings and the right pane on Outline. Scroll the note far
   enough that the caret's heading leaves the visible rows: the heading list scrolls so the active
   heading is visible, and it does **not** move while the active heading is already on screen. Click
   the follow control in the switcher strip: it turns off (and the list stops following). Reopen the
   app: following is still on by default.
5. **Git commit does not hang** — commit the active note to Git. "Committing active note…" appears as
   a **floating alert** above the bottom bar (bottom-right), not as a status-bar item, and it goes away
   on its own within ~2 s; "Committed active note to Git" then floats in the same place. The status bar
   never keeps a "Committing…" line. Repeat with the Git-changes panel's stage/commit buttons, and with
   a rename-with-Git: each shows a floating alert and leaves no residue in the bar. Force a failure
   (e.g. commit with no changes from the panel) and confirm the failure is a floating alert, not a
   sticky status line. Finally, while a *save* message is showing, confirm it sits at the bottom right
   **immediately left of** `Words: N   Characters: M`, with the save readout still visible beside it.

## Известные ограничения

* The find bar's staleness is **displayed** honestly, not eliminated: a superseded set is dropped from
  the bar rather than repaired against the new revision. The set itself is refreshed by the next
  worker result, which is the existing dispatch path. **The runtime proof is the reader's hand** — no
  automated test in this repo can press a key.
* The edit anchor keeps the reader's **top source line** and its pixel offset into that row. An
  insertion *inside* the top row therefore leaves the pixel offset as it was rather than shifting it by
  the inserted height; the correction lands on the next caret reveal. This is strictly better than the
  previous index restore and is the smallest coherent step.
* The sidebar's stats strip goes blank for the moment between a keystroke and its answer. That is
  deliberate (a count painted under a newer query is attributed to the newer query), but it does mean
  the strip flickers off and on while typing a query.
* The outline's follow is a transition rule, so a reader who scrolls the *heading list* by hand keeps
  their place until the active heading changes and lands off screen; at that point the list takes over.
  A reader who wants to browse headings freely turns the toggle off.
* No automated test covers items 2 and 4 at runtime — the unit tests cover the state machines (the
  setting round trip) and the guards cover the wiring; pressing a key or scrolling a list needs a real
  window this repo's test harness does not build.
* A Git operation's alert retires after 2.2 s, so a commit that takes longer than that loses its
  "Committing…" notice before the outcome arrives. Intended — the outcome is the message that matters,
  and it replaces the progress one. A Git failure is likewise gone from the bar after 2.2 s;
  `GitUiState::error` still holds it for the Git surfaces that render it, so nothing is lost from the
  state, only from the bar.
* The status bar now shows the save readout **and** the status message side by side rather than one
  replacing the other, so the bar carries one more readout while a message is live. This is the
  reader's requested placement (immediately left of the character counter); it was previously the same
  position but at the cost of hiding the save state.
* `cargo deny` was **not run** in this environment.

## Что важно следующей итерации

1. **A guard probe for the two re-pinned guards.** They were re-pinned this pass but not re-probed
   after the re-pin (the nine *new* guards were). Add cases for `newline edits preserve the editor
   logical top anchor` and `Iteration 55 the find counter …` before the next change to the same code —
   this is the second iteration in a row to leave a re-pin unprobed (iteration 65 left four).
2. **The edit anchor's in-row offset.** An insertion inside the top row does not shift the stored pixel
   offset. If a trace shows it matters in practice, carry the inserted height with the anchor rather
   than waiting for the caret reveal — but do not change the position path without a frame-time trace
   of a paste over a scrolled note, the same measurement ADR-0074 and iterations 64–65 asked for.
3. **The find bar's superseded state is still a dropped set.** A cheaper honest option than re-running
   the whole query would be to *rebase* the ranges by the edit's delta when the edit is a pure
   insertion outside every range; that is a real optimisation but a new source of truth, so it needs
   its own decision record.
4. **Audit the remaining `status_message` writers.** The Git class is gone, but the slot still has
   ~35 writers (file operations, vault switch, watcher/index, persistence). Each is cleared by some
   other path — but "cleared somewhere else" is the same shape that produced this report. Give the
   slot an owner (a TTL, or a token the writer must present to clear) or move the event-shaped ones to
   the notice channel, and add a guard that no message can be left set across a completed operation.
5. **`cargo deny`** remains not-run; install it or record the host limitation again next iteration.
6. The same revision-liveness shape may exist elsewhere: any surface that stores a set computed for one
   revision and reads it in a later frame. The spellcheck and search-highlight decorations are
   revision-keyed; the minimap snapshot is gated on a matching source-line count. Worth an audit of the
   remaining caches (git-history annotations, the cleanup preview) against the same rule.
