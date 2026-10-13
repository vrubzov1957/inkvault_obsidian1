# InkVault — Iteration 66 report

**Date:** 2026-10-13
**Status:** SUCCESS

Baseline: iteration 65 committed as `bac227a` ("feat(ui): hang the git-history popup from its icon,
annotate a numbered-marker link label once, make the editor scrollbar extent wrap-aware, and give the
temporary workspace a flat name-only view"). Tree clean. Audit `PASS=842 FAIL=0`, 21 suites / 645
tests.

Nine field reports, three of them the same failure shape. Three decision records record them.
**ADR-0085** ("the find set has one live authority, an edit anchors the view to content, a tab reveals
its file, the outline follows the caret, and a Git operation announces itself") supersedes four
implicit rules: the iteration-7 rule that an edit restores the viewport by the **logical top item
index**; the implicit rule that the find bar's counter, stepper and replace paths may read
`find.ranges` regardless of the revision it was computed for; the implicit rule that the outline moves
**only** on an explicit request; and the implicit rule that a Git operation's progress is a
**status-bar message** the operation never has to clear. **ADR-0086** ("a mirror's status is one
legend, and its mark becomes the cross of its own colour") supersedes two more: that the status legend
is written inline wherever it is painted (the tree and the flat list each had their own, and the tree's
could never paint), and that the flat row's mirror control is an invisible-until-hover grey cross
rather than a visible status mark. **ADR-0087** ("a mirror's existence is a cheap observation, and Save
never writes to a path that is not there") supersedes three more, all in the same workspace: that the
external association is re-checked **only** on workspace open; that a *recorded* path is a *writable*
path; and that the close-mirror card sizes itself to its content with nothing capping its height. The
working map — every code location, the mechanism of each item, the status board — is
`docs/working/inkvault-iteration-66-worklog.md`.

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

### 4. The outline follows the caret — reader item 4, then 4b

The reader: «давай в outline правой панели оглавления включим автоматически по умолчанию "следование"
каретке … если активная оказывается глава за пределами видимости тоже должен двигаться чтобы в фокусе
в видимости было (аналог действия типа клика на аутлайн иконку внизу, но только срабатываемое если
активная глава за пределами видимости)».

The pane already painted the caret's heading; it never moved the list, so once the caret left the
visible rows the highlight was off screen and the pane stopped answering "where am I". A branch in
`render_outline_pane` now fires only when the active heading **changed** *and* its row is **not**
among the visible rows (`bounds_for_item` answers `None` for an unmeasured row; `viewport_bounds`
gives the window). It then runs the same `centre_outline_row` arithmetic the switcher-icon click runs,
so the two gestures land identically. Following is a *transition* rule, not a position rule: a list
that re-centred on every repaint would fight the reader's own scroll of the heading list, and one that
re-centred on every caret line would move while they were reading it. `outline_last_active_row` is
cleared when the list is reset, because a reset list is a different list and "the active row changed"
must be answered afresh.

The first cut made this a **persisted setting** with a toggle in the pane's switcher strip. The reader
rejected that (item **4b**): «убери, функция не должна быть отключаемой тут, просто в константе некой
задай что это включено. так как тут где добавил кнопку в будущем будут другие экраны и кнопка
управления следовать или нет главами за кареткой тут не уместна». Following the caret is what an
outline *is*, not a mode the reader enters. It is now `right_pane::OUTLINE_FOLLOWS_CARET: bool = true`
— a named constant, **no** control, **no** element id, **no** `AppSettings` field, nothing persisted —
and the switcher strip keeps its mode buttons and nothing else. The guard pins the constant's `true`
value **and the absence of every piece of a control**.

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

### 6. The mirror's status is visible in the flat list — reader item 6

The reader: «мы в редмие временного vault отключили дерево файлов — но там у нас было
поведение-статуса зеркала: зелёный кружок — файла нет в зеркале нигде; красный кружок — файл
оригинальный отсутствует; серый кружок — файл есть и есть изменения; только серый крестик — файл
внешнего зеркала полностью соответствует внешнему. реализуй чтобы были видны … при наведении мышки
ровно на кружочек он должен превращаться в крестик соответствующего цвета, и само собой спрашивать
сохранить ли файл … чтобы добиться поведения как в sublime text macos».

The managed Temporary-files workspace has no file tree (ADR-0084), so the flat name list is the only
view that maps the reader's virtual names — and it was the one surface that said nothing about a
mirror's health. Its trailing slot held a `×` that was `.invisible()` until the row was hovered and
always `ICON_MUTED`: no status at all, and a grey cross on a broken row.

Now **one legend** and **one control**, shared by the tree and the flat list so the two cannot drift:

| Status | Mark | Meaning |
|---|---|---|
| `Unsourced` | green dot | the mirror has no external source anywhere |
| `Dirty` | grey dot | the mirror holds changes the external file has not seen |
| `MissingOriginal`, `MissingCache`, `Conflict` | red dot | something the mirror names is gone, or both sides moved |
| `Synced` | grey cross, no dot | the mirror matches the external file exactly |

`external_status_color` is the only place a colour is written, `external_status_has_dot` the only
place the dot/no-dot rule is (`Synced` is the absence of news), and `external_status_control` the only
place the mark is drawn. The control is **always visible** and declares its own hover group over its
own 18 px slot, so the pointer must be on the mark for the mark to change: under it the dot fades out
and the cross fades in **in the status colour**, so the mark the reader is looking at is the mark they
are about to press. That is Sublime's tab. The press is the existing
`request_remove_external_entry` — a `Synced` mirror is removed outright (nothing to lose), anything
else opens the Save / Don't Save / Cancel prompt that already asks which side is being mirrored.

**One colour changes**: `Dirty` was green (the old inline legend lumped it with `Unsourced`) and is
now grey, per the reader's legend. Nothing visible changes today, because the only previous consumer
was the tree's own inline copy — and the tree is refused in the one workspace where mirrors exist, so
that copy could never paint. Two legends for an unreachable surface is precisely the drift the shared
function removes.

### 7. The managed workspace's external half — reader items 7a, 7b, 7c

The reader: «не оперативно замечается что файл удален … только после заново захода в ваулт … в условно
5 секунд или в течении пары секунд после фокуса на окна понимать что файл удален … когда выбрано
сохранение удаленного файла — то нажав сохранить должно запускаться окно системное сохранить как … если
во внешний файл не удалось сохранить или отмена на уровне системного диалога … появилось то не удаляем
зеркало … (3 кнопки внизу) эти 3 кнопки вылазят за пределы нижнего края этой модалки, чего не должно
быть». Three fixes, one theme: InkVault does not own the external half of a mirror, so every assumption
that it is still there has to be re-checked, and the one place that asks the reader about it has to be
able to draw its own question.

**7a. Existence is a cheap observation.** `refresh_missing_entries` reads every mirror **and** every
external file, and it runs from `prepare_external_workspace` — i.e. on workspace open. The vault
watcher watches the **vault**, so a source deleted outside the vault is not a vault delta and no
watcher here can report it; the reader's "only after re-entering the vault" was exactly that. A new
pass in core, `reobserve_external_existence(root, session)`, answers only *does it still exist*: a
`stat` per file, **no content read**, and deliberately **add-only** — it can establish that something is
gone and can never un-say it. Retracting would mean knowing the new content, which is the read the pass
exists to avoid; guessing would either claim "in step" about a file nobody has read or invent a
conflict. It drops the stored fingerprint when a **mirror** is missing (`MissingCache`) and sets
`original_missing` + clears the stale observation when a **source** is missing (`MissingOriginal`).
`WorkspaceWindow::reobserve_external_existence_if_stale(floor)` runs it from the pump at
`EXTERNAL_EXISTENCE_POLL_INTERVAL` (5 s — inside the reader's budget, two orders of magnitude cheaper
than the content refresh) and from window activation at `EXTERNAL_EXISTENCE_ACTIVATION_FLOOR` (1 s —
the reader's own gesture, answered at once, with a floor so a focus flap cannot become a stat storm).
The check stamp is written **before** the pass, so re-entry is impossible by construction.

**7b. Save never writes to a path that is not there.** `confirm_external_close_save` treated any
`original_path.is_some()` as writable, and the prompt is open *because* something is wrong with the
external half — most often that the file is gone. Writing there recreates a file at a path nobody
chose. `external_entry_needs_save_as(entry)` re-checks the record instead of trusting it
(`None => true`, `Some(path) => !path.is_file()`), and the in-place branch is now
`if !external_entry_needs_save_as(&entry)`. A deleted source falls through to the existing
`cx.prompt_for_new_path` Save As flow, and the chosen path goes to the **same** export transaction
(`begin_external_remove_export(relative, Some(path))`) — the external write, then the mirror removal.
A cancelled dialog takes the `_ =>` arm, which only clears `waiting`: nothing has been written, so
nothing is removed.

**7c. The card is capped by its overlay.** The overlay owns the margin (`.p_6()`), so the card's
`.max_h_full()` is a height that already leaves the window edges clear. The title and the button row
are `.flex_none()`; the description lives in `#external-close-body` with `.flex_1()` +
`.min_h(rems(0.0 / 16.0))` + `.overflow_y_scroll()`. The **body** is what gives way, and the three
buttons stay inside the card's own background at any window height, with `.overflow_hidden()` as a
backstop if a future child forgets its own sizing.

## Изменённые/новые файлы

| Path | What and why |
|---|---|
| `crates/app/src/ui/window.rs` | Item 1: `find_match_set_is_live_for` / `find_match_set_is_live` / `live_find_matches`, `FIND_COUNT_PENDING_LABEL`, and the gating of the render local, the counter, the stepper, the reveal and both replace paths. Item 2: `capture_edit_scroll_anchor` + the call in `platform_edit_applied`; `sync_editor_list`'s new `edit_anchor` parameter and its source-line restore; the `unwrap_or(line)` removal in `reveal_active_caret`. Item 3: the `context-tab-reveal` row and the menu height. Item 4: the follow branch in `render_outline_pane` and `outline_last_active_row`. Item 1b: `stats_generation` write and the stats-strip gate. Item 5: 24 Git writes to `status_message` converted to `show_notice`, and the status message rendered as its own readout immediately left of the character counter. Item 6: `external_status_color`, `external_status_has_dot`, `external_status_control`; the tree and the flat list both call it; the tree's inline legend and its `external-status-dot-` control are gone. Item 7a: `EXTERNAL_EXISTENCE_POLL_INTERVAL` / `EXTERNAL_EXISTENCE_ACTIVATION_FLOOR`, the `external_existence_checked_at` field, `reobserve_external_existence_if_stale`, and its two call sites (the pump and the activation observer). Item 7b: `external_entry_needs_save_as` and the `if !external_entry_needs_save_as(&entry)` branch. Item 7c: the modal's overlay padding, card cap and clip, the `#external-close-body` scroll container, and the pinned title/button row. |
| `crates/core/src/external_workspace.rs` | Item 7a: `reobserve_external_existence` — the stat-only, add-only existence pass — plus three unit tests for it. |
| `crates/app/src/models/editor_view_state.rs` | Item 2: `EditScrollAnchor` (document, revision, `top_source_line`, `offset_in_item`) and `pending_edit_scroll_anchor`. |
| `crates/app/src/models/mod.rs` | Re-export `EditScrollAnchor` alongside `EditorViewState`. |
| `crates/app/src/models/search_state.rs` | Item 1b: `stats_generation` + its `Default`. |
| `crates/app/src/ui/right_pane.rs` | Item 4/4b: `OUTLINE_FOLLOWS_CARET: bool = true` — a constant, replacing the `OUTLINE_FOLLOW_BUTTON_ID` the first cut added. |
| `crates/core/src/session.rs` | Item 4/4b: **no** settings field — `outline_follow_caret` was added and then removed at the reader's request, and the round-trip test was restored to its pre-iteration shape. |
| `scripts/source-audit.sh` | Four legacy guards **re-pinned** (see below) and **fifteen** new `Iteration 66` guards. |
| `docs/adr/0085-*.md`, `docs/adr/0086-*.md`, `docs/adr/0087-*.md`, `docs/adr/README.md` | The three decision records and their index entries. |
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
   caret line. It is not a setting and has no control: following is what an outline *is*, so it is a
   named constant, and the pane's switcher strip is left to the modes.
6. **A count belongs to the query it was computed for.** The sidebar's stats strip paints only while
   `stats_generation` matches `generation`, the same pairing the find bar makes with `result_query`.
7. **A status slot is a status; an operation's progress is an event.** A status slot holds something
   true while you look at it, so it must not be written by an operation that has to remember to clear
   it — that is exactly how "Committing active note…" outlived its commit. A Git operation's progress
   and outcome are announcements: they go through the notice channel, which floats and retires itself.
   Nothing Git writes reaches the status slot, so nothing Git can hang there.
8. **A mirror's status is one legend, drawn by one control, always visible.** The colour and the
   dot/no-dot rule are one function each and the mark is one function, so the tree and the flat list
   cannot disagree — and the status is *painted*, not hidden behind a row hover, because in the
   managed workspace the status is the information the reader came for. Under the pointer the dot
   becomes the cross **in its own colour**, so the mark being read is the mark about to be pressed;
   the press is the existing export-or-discard prompt, which is where "save it first?" is asked.
9. **Existence is a question you can ask cheaply, and the answer is add-only.** "Is it still there" is
   a `stat`; "is it still in step" is a content read. Separating them lets the cheap question be asked
   on a clock and on window focus, which is where the reader notices a deletion, and keeps the
   expensive question on workspace open, which is where the cost is affordable. The cheap pass may
   **establish** that something is gone and may never **retract** it, because retracting needs the
   content read it exists to avoid — so the only honest direction is one way.
10. **A recorded path is not a writable path.** The prompt that asks "save it first?" is open because
    the external half is in question; the record is therefore re-checked rather than trusted
    (`path.is_file()`), and a source that is gone routes to the system Save As dialog. The write and
    the mirror removal stay one transaction, and a cancelled dialog or a failed write removes nothing —
    so the reader can always back out with no cost.
11. **A card that asks a question must be able to draw its own question.** The close-mirror card had a
    width but no height cap, so a short window squeezed it and its buttons painted outside its own
    background. The overlay owns the margin, the card is capped by the overlay, the header and the
    buttons are pinned, and the **body** is the part that gives way — a height-independent rule rather
    than a tuned one.

## Checks

| Command | Result |
|---|---|
| `cargo check -p inkvault-app --locked` | **passed** — 0 errors |
| `cargo fmt --all --check` | **passed** — EXIT=0, no diff |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **passed** — EXIT=0, no warnings |
| `cargo test --workspace --locked` | **passed** — EXIT=0, 21 suites, **648 passed / 0 failed** (up three from the baseline: the three new `reobserve_external_existence` unit tests) |
| `bash ./scripts/source-audit.sh` | **passed** — `PASS=853 FAIL=0` (EXIT=0) |
| `python3 guard_probe.py scripts/source-audit.sh ~/.workbuddy-ai/skills/inkvault-guard-probe/cases.iteration-66.json --root .` | **passed** — `non-vacuous 14/14` (EXIT=0) |
| `cargo deny check` | **not-run** — `cargo deny` is not installed in this environment |

`cargo deny` is reported as `not-run`, never as passing, because the binary is absent — the standing
rule for this repo. The guard probe **was** run this pass: thirty-nine cases cover the fifteen new
guards and the four re-pinned ones — thirty-five single-guard cases plus four mutations of the
bundling guard (the README entry, the ADR renamed aside, its `Supersedes:` header, and the report
renamed aside) — and every case failed on its own mutation and passed again after the tree was
restored, so the new guards are proven non-vacuous rather than assumed. Two of the cases use
multi-line anchors on purpose, to prove that the modal guard's body-scroll and pinned-header
assertions are load-bearing rather than incidental.

**Re-pinned guards** (not weakened). Four legacy guards pinned a line this iteration deliberately
changes, so each was re-pinned to the new truth while its *intent* was preserved:

| Guard | Was | Now |
|---|---|---|
| `newline edits preserve the editor logical top anchor` | `scroll_to(anchor)` — the item-index restore | `scroll_to(restore)`, where `restore` is built from `block_index_for_source_line`; the `logical_scroll_top` half stands. The read window was widened `-A90 → -A130` because `sync_editor_list` grew past it. |
| `Iteration 55 the find counter is a narrow right-aligned block hung off the bar and reads as a sentence` | `let count_label = find_count_label(self.find.active_index, total);` | `let count_label = if matches_live {` plus `find_count_label(self.find.active_index, total)`; the sentence/clamping asserts in the same guard stand. |
| `Iteration 24 managed status dot is left of label and explicit discard never deletes original` | the inline `let external_status_control = external_status.map` local, its 6 px-in-18 px sizes, and a **conditional** `.child(label)` check that never fired (the tree writes `.child(label.flex_1())`) | the tree splicing the shared mark **before** `.child(label.flex_1())`, and the sizes inside `external_status_control`. The vacuous conditional is replaced by a real assertion. |
| `Iteration 65 the managed Temporary-files workspace maps virtual names and is a flat name-only view` | `flat-file-close-` | `flat-file-status-` — the flat row's control id. The rule it protects (the flat list is the managed workspace's view and its rows carry the mirror control) is unchanged. |

All four rules' intent is intact: the view is still anchored, the counter still reads as a sentence,
the status mark is still left of the label, and the flat list is still the managed workspace's view.

**Fifteen new guards** (`Iteration 66`): the one live authority and its five-part condition; the
counter's third state and `FIND_COUNT_PENDING_LABEL`; the stepper and both replace paths reading only
the live set (and `apply_find_replacement`'s live-predicate gate); the edit anchor captured **before**
the projection is thrown away, re-resolved through the new map, and one-shot for its revision; the
absence of the line-for-index substitution in `reveal_active_caret`; the tab's reveal row and the menu
height; the outline's follow branch, its off-screen test, its reset, its constant and the **absence**
of any control for it; the sidebar's `stats_generation` pairing; every Git progress and error message
going through the notice channel with **no** statement that writes the status bar mentioning Git; the
status message rendered immediately left of the character counter and no longer replacing the save
readout; the mirror legend, its dot/no-dot rule, the always-visible control, the dot-to-cross swap and
the shared legend across both surfaces; the stat-only existence pass (no content read, the add-only
guard, the absence of the mirror-filename walk, both interval constants, the workspace gate, the
pre-pass stamp and both call sites); Save on a deleted source (the `is_file()` re-check, the branch,
the in-place export, the Save As fall-through, the cancel arm and the shared transaction); the
close-mirror modal's height cap (the overlay's margin, the card's cap and clip, the scrollable body,
the pinned children and all three buttons); and the bundling of ADR-0085, ADR-0086, ADR-0087, the
worklog and this report.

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

Manual verification of the nine items:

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
   heading is visible, and it does **not** move while the active heading is already on screen. There is
   **no** follow button in the switcher strip — the strip shows only the mode buttons.
5. **Git commit does not hang** — commit the active note to Git. "Committing active note…" appears as
   a **floating alert** above the bottom bar (bottom-right), not as a status-bar item, and it goes away
   on its own within ~2 s; "Committed active note to Git" then floats in the same place. The status bar
   never keeps a "Committing…" line. Repeat with the Git-changes panel's stage/commit buttons, and with
   a rename-with-Git: each shows a floating alert and leaves no residue in the bar. Force a failure
   (e.g. commit with no changes from the panel) and confirm the failure is a floating alert, not a
   sticky status line. Finally, while a *save* message is showing, confirm it sits at the bottom right
   **immediately left of** `Words: N   Characters: M`, with the save readout still visible beside it.
6. **Mirror status in Temporary files** — open the Temporary-files workspace. Its flat list is the
   view. Every mirror row now shows a mark at its right **at rest**, no hover needed:
   * a mirror with no external source → **green dot**;
   * a mirror whose external file has been deleted outside InkVault → **red dot**;
   * a mirror with unsaved edits → **grey dot**;
   * a mirror in step → **grey cross**, no dot.
   Put the pointer **on the mark** (not merely on the row): the dot gives way to a **cross in that
   same colour**. Press it: for a synced mirror it is removed with no question; for any other it asks
   **Save / Don't Save / Cancel**, where Save writes the mirror out to its external source (asking
   where, if there is none yet) and Don't Save drops only the managed mirror. Confirm the ordinary
   vault's flat list is unchanged (no mark, the `…` menu as before).
7. **A deleted source is noticed quickly** — with the Temporary-files workspace open, delete one of the
   mirrored files **outside** InkVault (in Finder). Leave the window focused: within about five seconds
   the row's mark must turn **red** on its own, with no vault switch. Then re-create the file, switch
   away and back (or reopen the workspace) and confirm the mark clears — the cheap pass only ever adds
   news, and the full refresh on open is what retracts it.
8. **Save on a deleted source** — with a mirror whose external file is deleted, press its mark and
   choose **Save**. The system **Save As** dialog must open; pick a name and confirm the file is written
   there and the mirror is then gone. Repeat and **cancel** the dialog: the mirror must still be there,
   with the prompt closed and nothing written. Repeat with a path you cannot write to: the mirror must
   survive and a failure must be reported.
9. **The close prompt fits** — resize the window to be short (about 400 px tall) and press a mirror's
   mark to open the Save / Don't Save / Cancel prompt. All three buttons must stay **inside** the card's
   background; if the description does not fit, the description scrolls, and the buttons do not move.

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
  There is no way to switch it off — that is the intent of item 4b, not a gap.
* No automated test covers items 2, 4 and 6 at runtime — the unit tests cover the state machines and
  the guards cover the wiring; pressing a key, hovering a mark or scrolling a list needs a real window
  this repo's test harness does not build.
* The mirror legend is now shared, and `Dirty` is **grey** where the tree's old inline legend painted
  it green. No surface changes today (that legend could never paint — the tree is refused in the one
  workspace where mirrors exist), but it *is* a colour decision the reader should sanity-check: if
  "has changes" should read green rather than grey, that is one line in `external_status_color`.
* A `Synced` mirror now shows a dimmed grey cross **at rest**, because there is no dot to show and the
  cross is the only thing the slot can hold. It is the same press target the row already had, no
  longer hidden behind a row hover — but it is visible without the pointer, which is a change in how
  loud the flat list looks.
* `MissingCache` and `Conflict` are not in the reader's four-state legend and are painted **red**, the
  same family as `MissingOriginal`. If either deserves its own mark, it is one arm of the same match.
* A Git operation's alert retires after 2.2 s, so a commit that takes longer than that loses its
  "Committing…" notice before the outcome arrives. Intended — the outcome is the message that matters,
  and it replaces the progress one. A Git failure is likewise gone from the bar after 2.2 s;
  `GitUiState::error` still holds it for the Git surfaces that render it, so nothing is lost from the
  state, only from the bar.
* The status bar now shows the save readout **and** the status message side by side rather than one
  replacing the other, so the bar carries one more readout while a message is live. This is the
  reader's requested placement (immediately left of the character counter); it was previously the same
  position but at the cost of hiding the save state.
* **7a — the cheap pass can say "gone" and cannot say "back".** A source that reappears stays
  `MissingOriginal` until the workspace is opened again. Deliberate: retracting needs a content read,
  and the alternatives are claiming "in step" about a file nobody has read or inventing a conflict.
  `refresh_missing_entries` on open is where it corrects. The worst-case latency is one poll interval
  (5 s) when the window keeps focus and is untouched, and the activation trigger covers the reader
  coming back; a deletion is never noticed *instantly*.
* **7a — the pass costs one `stat` per mirror and per source**, so it scales with the number of
  mirrors. That is negligible at the sizes this workspace is used at, but it is not free, and the 1 s
  activation floor is what stops a focus flap from turning into a stat storm.
* **7a — the mirror-filename repair is deliberately not part of this pass.** A mirror whose *file* was
  moved is reported `MissingCache` until the full refresh on open repairs it, because finding a moved
  mirror means walking the vault root on every tick.
* **7b — Save on a deleted source now always costs one system dialog.** There is no "remember the last
  folder" behaviour beyond what `prompt_for_new_path` already provides, and the suggested name is
  `<display_name>.md`.
* **7c — the modal scrolls its description in a short window rather than growing.** Nothing else about
  the card changed, and no minimum window height is imposed.
* **Items 7a/7b/7c are runtime behaviours in the managed workspace.** The unit tests cover the core
  existence pass (three tests, including its idempotence and its add-only rule) and the guards cover the
  wiring, but the visible result of 7b and 7c is the reader's hand to confirm.
* `cargo deny` was **not run** in this environment.

## Что важно следующей итерации

1. **The last two re-pinned guards still have no probe.** `Iteration 24 …` and `Iteration 65 …` were
   probed this pass (cases added), but `newline edits preserve the editor logical top anchor` and
   `Iteration 55 the find counter …` still have none — this is the third iteration in a row to leave a
   re-pin unprobed. Both are one `cases.json` entry each.
2. **The mirror legend is a decision the reader should confirm.** `Dirty` is grey per the reader's
   legend, where the old inline legend painted it green; `MissingCache` and `Conflict` are red. If a
   trace of the four marks in the real workspace shows a mismatch with what the reader expects, the
   fix is one arm of `external_status_color` — and the guard pins the current arms, so the change has
   to be deliberate.
3. **The edit anchor's in-row offset.** An insertion inside the top row does not shift the stored pixel
   offset. If a trace shows it matters in practice, carry the inserted height with the anchor rather
   than waiting for the caret reveal — but do not change the position path without a frame-time trace
   of a paste over a scrolled note, the same measurement ADR-0074 and iterations 64–65 asked for.
4. **The find bar's superseded state is still a dropped set.** A cheaper honest option than re-running
   the whole query would be to *rebase* the ranges by the edit's delta when the edit is a pure
   insertion outside every range; that is a real optimisation but a new source of truth, so it needs
   its own decision record.
5. **Audit the remaining `status_message` writers.** The Git class is gone, but the slot still has
   ~35 writers (file operations, vault switch, watcher/index, persistence). Each is cleared by some
   other path — but "cleared somewhere else" is the same shape that produced this report. Give the
   slot an owner (a TTL, or a token the writer must present to clear) or move the event-shaped ones to
   the notice channel, and add a guard that no message can be left set across a completed operation.
6. **`cargo deny`** remains not-run; install it or record the host limitation again next iteration.
7. The same revision-liveness shape may exist elsewhere: any surface that stores a set computed for one
   revision and reads it in a later frame. The spellcheck and search-highlight decorations are
   revision-keyed; the minimap snapshot is gated on a matching source-line count. Worth an audit of the
   remaining caches (git-history annotations, the cleanup preview) against the same rule.
8. **Two legends for one concept is a recurring shape.** This pass found the mirror legend duplicated
   in a surface that could never paint. Worth a sweep for other inline colour/status matches that
   should be one function — the tab-colour and decoration paths are the next places to look.
9. **The existence pass could grow a real watcher.** The 5 s poll plus the activation trigger is
   correct and cheap, but it is still polling. A `notify` watch on the *parent directories* of the
   external sources (not the vault) would make it event-driven, at the cost of one watcher per
   directory and a new class of lifecycle to manage. Do not do this without a measurement showing the
   poll is actually felt.
10. **The existence pass is add-only by design, so a source that comes back is stale until reopen.**
    If the reader notices this in practice, the honest fix is to compare the *file's* fingerprint when
    the full refresh next runs, not to let the cheap pass guess.
11. **Save As on a deleted source always asks.** A "remember the last export folder" convenience would
    reduce the friction, but it introduces persisted state for a rare path — decide deliberately.
12. **The close-mirror modal is one of several overlays.** If any other prompt card has the same
    uncapped-height shape (grep for cards with `.w(` and no `.max_h`), the same three-part rule —
    overlay owns the margin, card capped, body gives way — applies. The guard for this card is the
    template.
