# InkVault — Iteration 66 worklog (working map)

**Baseline:** iteration 65 committed as `bac227a` ("feat(ui): hang the git-history popup from its icon, annotate a
numbered-marker link label once, make the editor scrollbar extent wrap-aware, and give the temporary workspace a
flat name-only view"). Tree clean. Audit `PASS=842 FAIL=0`, 21 suites / 645 tests, probe
`cases.iteration-65.json non-vacuous 10/10`.

**Task:** three field reports from the reader plus one follow-up request raised in the same turn.

**Purpose of this document:** the context anchor. Every code location, the mechanism of each item, the decision and
the status live here, so the iteration can survive a context compaction.

---

## 0. The four items, verbatim and decoded

> **(1)** «Баги поисковика (по файлу одному который) — ввели текст, затем отредактировали файл, и затем начал на поле
> ввода (найдено в файле одно) начал сотни мест находить и листать к ним якобы, но было пусто. То есть ненадежный
> Стейт и нет нормальной связи редактора и поиска по файлу»

Decoded: the in-file find bar's **counter, stepper and active-match scroll read a match set that the note no longer
has**. The counter is not gated by the same predicate as the painted highlight, so after an edit the bar can name a
count the note cannot show, and the stepper walks a set that paints nothing — "hundreds of places, but empty". The
reader's own diagnosis is the correct one: the state is unreliable and there is no link between the editor's
revision and the search's match set.

> **(2)** «При ставке текста перенос редактора на самый низ файла, а не в место (низ) куда вставили … И вообще нужно
> изучить как редакторы делают — как стабилизируют внешний вид чтобы ощущалось бесшовным и надежным ui/ux»

Decoded: a paste moves the **viewport**, not to the insertion point. The general request is the real one: make an
edit not move the view. That is the *scroll anchor* rule every editor implements — the viewport is anchored to the
**content** across an edit, and the caret is revealed only if it would leave the viewport, and only by the minimum
amount.

> **(3)** «Правой кнопкой мышки на таб — добавить открыть в файловом менеджере ос — Finder»

Decoded: the tab context menu has no reveal verb. The file-list and vault-manager menus already have one
("Reveal in File Manager"), so this is a missing row on an existing surface, not a new capability.

> **(4)** (follow-up, same turn) «давай в outline правой панели оглавления включим автоматически по умолчанию
> "следование" каретке. то есть если меняется строка каретки, аутлайн проверяет и подсвечивает активный (уже это
> есть), но также если меняется глава где каретка и глава какая подсвечивается — список глав если вдруг активная
> оказывается глава за пределами видимости тоже должен двигаться чтобы в фокусе в видимости было (аналог действия
> типа клика на аутлайн иконку внизу, но только срабатываемое если активная глава за пределами видимости)»

Decoded: the outline already highlights the caret's heading. It must also **scroll that heading into view when it is
off screen**, by default (a persisted setting, on by default). The gesture to imitate is the existing switcher-icon
click (`request_outline_center` → `centre_outline_row`), but it must fire only when the active row is **outside the
visible rows**, not on every caret line change.

> **(5)** (follow-up, same turn) «давай в коде поправим - у нас почему-то при коммите сообщения в историю внизу в
> статус баре навсегда зависает "committing active note...". должно быть не внизу а в алерт-сообщениях
> всплывающих наших оповещение об этом, и не зависать. сообщение должно в статус баре внизу справа - слева от
> счётчика символов»

Decoded: committing a note to Git parks "Committing active note…" in the bottom status bar and **never clears it**.
The Git operation's progress and outcome must be **announcements** on the notice channel (the floating alert, which
retires itself), not a status-slot write the operation never owns back. And the status-bar message slot itself must
sit at the bottom right, **immediately left of the character counter** (it used to replace the save readout, which
sits in the same place).

---

## 1. The code map (where each item lives)

Line numbers are as of `bac227a`; they shift as the iteration edits `window.rs`.

### Item 1 — in-file search

| What | Location | Note |
|---|---|---|
| The match worker | `crates/app/src/find_in_file.rs` — `FindWorker::spawn`, `worker_loop`, `find_matches`, `MAX_FIND_MATCHES = 20_000` | Drains superseded requests, answers only the newest generation. |
| The find state | `crates/app/src/models/find_state.rs` — `FindState` (`ranges`, `active_index`, `generation`, `document`, `revision`, `result_query`, `result_options`, `revealed`, `anchor_on_result`, `reveal_on_result`, `pending_reveal`) | `ranges` is `Arc<[Range<SourceOffset>]>` — **source byte offsets**, valid only for `revision`. |
| Dispatch | `ui/window.rs` **15701** `maybe_dispatch_find` | Signature `(document_id, revision, query, options)`; re-dispatches when the revision changes. |
| Apply | `ui/window.rs` **15736** `apply_find_result` | Rejects a result whose generation / query / options / document / **revision** does not match. **So `find.ranges` is always a set that was correct for `find.revision`.** |
| **The liveness predicate** | `ui/window.rs` **35103** `find_ranges_live` | `find.open && find.document == Some(doc) && find.revision == Some(revision) && find.result_query == find.query && find.result_options == find.options`. **The highlight and the active-match outline read it; nothing else does.** |
| The counter | `ui/window.rs` **28817** `let total = self.find.ranges.len();` in `render_find_in_file` | **Ungated.** This is the "hundreds of places" number. |
| The stepper | `ui/window.rs` **15850** `navigate_find_match` (`len = self.find.ranges.len()`), **15923** `scroll_to_active_find_match`, **15989** `reveal_find_match` | **All ungated** — they walk and scroll to a superseded set. |
| Replace | `ui/window.rs` **15377** `replace_active_find_match`, **15399** `replace_active_find_match_and_navigate`, **15456** `replace_all_find_matches`, **15501** the guard in `apply_find_replacement` | `apply_find_replacement` validates the live revision (it is the one place that already does); the *index* it is handed is not. |
| Sidebar search dispatch | `ui/window.rs` **14531–14543** the signature test in `maybe_dispatch_search` | Keys on `changed_at`, `query`, `scope`, `forced_raw`, `options` — **not on the active document's revision**. |
| Sidebar stats strip | `ui/window.rs` **26310** `render_search_stats_strip` (`stats.occurrences`) | Reads the last worker result with no revision link. |
| Sidebar highlight | `ui/window.rs` **14737** `maybe_dispatch_search_highlights` / **14784** `apply_search_highlight_result` | **Correctly** revision-keyed (signature includes `revision`). This is the model the find bar should follow. |

**Mechanism (item 1).** `find.ranges` is a *snapshot for one revision*. `apply_find_result` guarantees the snapshot
is honest **at the moment it lands**. The render, the counter and the stepper then read it *forever* afterwards,
while `find_ranges_live` (the only honest answer) turns false the instant the document's revision advances. So the
sequence "type a query → 1 match → edit the note" leaves the bar painting nothing (gate false) while still
announcing and walking the old set. The stepper scrolls to offsets that the note no longer has, so it looks like it
pages to empty places.

**Decision (item 1): one authority.** A single predicate — the match set is live for this document and revision —
must gate *every* consumer: the counter, the stepper, the active-match scroll, the single replace, replace-all, and
the highlight. A set that is not live is **not shown and not walkable**; the bar says it is re-searching instead of
naming a count it cannot paint. The sidebar's `apply_search_highlight_result` is the existing precedent: the
signature carries the revision.

### Item 2 — an edit must not move the view

| What | Location | Note |
|---|---|---|
| Paste | `ui/window.rs` **21488** `paste_editor_clipboard_inner` → `document.editor.insert(&text)` → **21520** `platform_edit_applied` | |
| Core insert | `crates/core/src/document/editor_adapter.rs` **182** `insert`, **889** `replace_impl` | The caret lands at `range.start + text.len()` — **the caret is correct**; only the view is in question. |
| Post-edit hook | `ui/window.rs` **11616** `platform_edit_applied` | `invalidate_projection()` → `sync_reveal_to_active_cursor()` → `queue_active_caret_reveal_after_layout()`. |
| Caret reveal arming | `ui/window.rs` **11655** `queue_active_caret_reveal_after_layout` | Arms `pending_caret_reveal_{source_line,document,revision,cursor}` + `pending_caret_reveal_precise = CARET_REVEAL_PRECISE_FRAMES` (4). |
| List sync | `ui/window.rs` **28076** `sync_editor_list` | Captures `anchor = logical_scroll_top()` **as an item index** at **28088**; resets the list when `abs_diff > 8` (**28096**); translates the anchor by the inserted count **only on the splice path** (**28109–28133**); restores with `scroll_to(anchor)` at **28158–28163**. |
| Surface prepare | `ui/window.rs` **28293** `prepare_editor_surface` | Rebuilds the projection at **28332**, then calls `sync_editor_list` at **28349**. `current_projection()` is the *previous* revision's map until line 28332. |
| Caret reveal execution | `ui/window.rs` **11795** `reveal_active_caret` | Precise path needs the caret's row in `editor_block_layouts` (last frame's geometry). The fallback at **11847–11851** does `block_index_for_source_line(line).unwrap_or(line)` — a **source line used as a block index**. |
| The one scroll-to-end | `ui/window.rs` **28274** `scroll_editor_to_bottom` | Called from the Shift-page-down control only (**27658**), not from an edit. |
| GPUI list | `~/.cargo/registry/src/index.crates.io-*/gpui-0.2.2/src/elements/list.rs` — `reset` **244** (sets `logical_scroll_top = None`), `splice` **272** (shifts a stored offset by `spliced_count`), `scroll_to` **348** (clamps `item_ix >= count` to `count`), `scroll_by` **323**, `logical_scroll_top` **539** (None ⇒ `item_ix: 0`), `scroll` **487** (drops wheel events after a reset) | |

**Mechanism (item 2).** The viewport is restored across an edit by **item index**, which is not a content identity:
the item index of the reader's top row changes when blocks are inserted above it, and the two restore paths
disagree about that (`splice` shifts the anchor, `reset` does not). On top of that the caret reveal's coarse
fallback can name a row derived from a *source line*, and the reveal is armed with a 4-frame budget that can nudge
the view several times. Any of these moves the view for an edit that did not ask for it.

**Decision (item 2): anchor the viewport to the content.** The reader's top row is captured as a **source line**
before the projection is rebuilt, and re-resolved against the new map after it — so an insertion above the viewport
carries the view with the content, and an insertion below it cannot move the view at all. The caret is then revealed
only when it is genuinely outside the viewport, by the minimum correction. This is the standard editor scroll anchor
and it removes the whole class, not one instance.

### Item 3 — reveal a tab in the file manager

| What | Location | Note |
|---|---|---|
| Tab menu | `ui/window.rs` **33376** `ContextMenuTarget::Tab(tab_id)` arm — `label_picker`, Close, Close Others, Close to the Right, Locked, Move Left, Move Right | No reveal row. |
| Menu height | `ui/window.rs` **33195** `ContextMenuTarget::Tab(_) => 277.0 * zoom` | Must grow by one row when a row is added. |
| The existing verb | `ui/window.rs` **12717** `reveal_in_file_manager(file_id, cx)` | Already handles the managed/external mirror (reveals the *original* path) and falls back to `vault.root.resolve(&node.relative_path)`. |
| Other call sites | **1887–1923** vault-manager menu ("Reveal in File Manager"), **33740–33749** file-list menu (same label) | One shared label; a tab row must use it too. |
| Tab → file | `crates/app/src/models/vault_model.rs` **21** `NavigationTab.current_file: Option<FileId>`, **418** `tab_index`, **526** `path_for_file` | A tab's current file is the document it shows. |

**Decision (item 3): one reveal verb, one label.** The tab row calls the same `reveal_in_file_manager` the file list
does, with the same label, so a mirror reveals its original path from either surface.

### Item 4 — the outline follows the caret

| What | Location | Note |
|---|---|---|
| Active heading | `ui/window.rs` **24968** `right_pane_outline` | Resolves the caret's heading and its index **in filtered space**; `active` is already computed per frame. |
| Centring | `ui/window.rs` **25017** `centre_outline_row` | Fixed 24 px rows; `top = active - rows_visible/2`. |
| Render | `ui/window.rs` **25028** `render_outline_pane` | Splies rows first (**25036**), then consumes `pending_outline_center` (**25037–25043**). |
| The gesture to imitate | **20132** `request_outline_center` (arms `pending_outline_center`), called from **20115** `set_right_pane_visible` and **20142** `set_right_pane_mode` | "Click the outline icon" — already the reader's reference. |
| Rows | **25125** `sync_outline_list_rows` (keyed by heading offset) | |
| Visibility test | GPUI `ListState::bounds_for_item` returns `None` for an unmeasured (off-screen) row; `editor_source_line_is_on_screen` (**15984**) is the existing idiom | |
| Settings | `crates/core/src/session.rs` **298** `AppSettings` (`#[serde(default)]` on the container), `Default` at **364**, `normalize` at **417** | A new `bool` field defaulting to `true` is backward compatible: a settings file with no key takes the default. |
| Pane mode | `crates/app/src/ui/right_pane.rs` — `RIGHT_PANE_ROW_HEIGHT = 24.0`, `RightPaneContent::Outline` | |

**Decision (item 4): follow by default, move only when the row is off screen.** The outline repaints its anchor
highlight on every caret line change already; the new part is that when the *active row changes* and that row is not
among the visible rows, the list scrolls it to the middle — the same arithmetic the switcher-icon click uses. A
change whose row is already visible moves nothing (a list that re-centred on every keystroke would be unreadable).

### Item 5 — a Git operation's message

| What | Location | Note |
|---|---|---|
| The reported write | `ui/window.rs` **18465** `dispatch_git_commit` — `self.app.status_message = Some("Committing active note…".into())` | Set, then never cleared. |
| The completion arm | `ui/window.rs` **18087** `GitResult::Commit` | Sets `operation_in_flight = false`, refreshes status, drops the history cache, `show_notice("Committed active note to Git")` — and clears **nothing**. The success path has no `status_message = None`. |
| The status slot | `crates/app/src/models/app_model.rs` **66** `AppModel::status_message: Option<String>` | Write-only except for one read in the bar. |
| The only read | `ui/window.rs` **30578** the bottom bar's readouts strip | `status_message.clone().unwrap_or_else(|| save.to_owned())` — the message **replaced** the save readout, immediately left of `document_stats`. |
| The character counter | `ui/window.rs` **30529** `document_stats_label` → `"Words: {}   Characters: {}"` (`models/editor_view_state.rs` **153**) | "the character counter" the reader names. |
| The notice channel | `ui/window.rs` **7280** `show_notice` (2200 ms TTL), expiry in the tick at **7238**, render at **34367** (`.absolute().right(18px).bottom(status_bar_inset(18px))`) | The floating alert, self-retiring. |
| The same shape elsewhere | `set_git_change_staged` **17895**, `commit_git_staged` **17920**, `commit_git_all` **17941**, `commit_git_change` **17969**, the rename preflight **12374/12390/12663/12681**, the result errors **18083/18129/18169/18205/18257/18303/18375/18711**, the worker-busy messages **18424/18589/18652** | 24 sites, none cleared by a Git result arm. |

**Mechanism (item 5).** A status slot is a *status*: something true while you look at it. A Git operation's
progress is an *event*: it is true for a moment and then it is simply over. Writing an event into the status slot
made the slot the operation's to clear, and no Git result arm ever did — so the message outlived the operation for
the rest of the session.

**Decision (item 5): a Git operation announces itself.** Every Git progress and outcome message goes through
`show_notice` (floating, 2.2 s TTL) instead of `status_message`. Nothing Git writes reaches the status slot, so
nothing Git can hang there. Where a site already raised a notice beside the status write, the two collapse into one
notice carrying the detail — two consecutive `show_notice` calls share one slot, so the first would be lost. The
status slot keeps its save/vault/watcher writers and is now read as a **separate** readout placed immediately left
of the character counter, rather than replacing the save label.

---

## 2. Status board

| # | Item | Status | Where it stands |
|---|---|---|---|
| 1 | One live authority for the find bar's match set | **done** | `find_match_set_is_live` gates the counter, the stepper, the reveal and both replace paths |
| 1b | The sidebar search's result count is linked to the open document's revision | **done** | `maybe_dispatch_search` re-dispatches when the active document's revision advances |
| 2 | An edit does not move the view (content anchor) | **done** | `pending_edit_scroll_anchor` captured in `prepare_editor_surface` before the projection rebuild; `sync_editor_list` restores the top *source line* |
| 2b | The caret reveal cannot name a row from a source line | **done** | the `unwrap_or(line)` fallback is gone; an unresolvable row defers to the shaped pass |
| 3 | A tab's context menu reveals it in the file manager | **done** | a `context-tab-reveal` row calling `reveal_in_file_manager`; the menu height grew by one row |
| 4 | The outline follows the caret, on by default | **done** | `AppSettings::outline_follow_caret` (default `true`); `render_outline_pane` centres the active row only when it changed and is off screen |
| 5 | A Git operation announces itself and cannot hang | **done** | 24 Git writes to `status_message` moved to `show_notice`; the status message is a separate readout immediately left of the character counter |

### 2b. Deliverables

| Deliverable | Where |
|---|---|
| Decision record | `docs/adr/0085-iteration-66-the-find-set-has-one-live-authority-an-edit-anchors-the-view-to-content-a-tab-reveals-its-file-and-the-outline-follows-the-caret.md` (+ `docs/adr/README.md` index) |
| Guards | nine `Iteration 66` guards in `scripts/source-audit.sh`; two legacy guards re-pinned |
| Probe | `~/.workbuddy-ai/skills/inkvault-guard-probe/cases.iteration-66.json` |
| Report | `docs/iteration_reports/inkvault-iteration-66-report.md` |
| Working map | this file |

---

## 3. What was checked, and how it is proven

Nine new guards, all in `scripts/source-audit.sh` under `Iteration 66`:

1. `the in-file find match set has one live authority` — the five-part condition, `find_match_set_is_live`,
   `live_find_matches` returning `&[]` (not `None`), and the render local asking the one predicate.
2. `the find counter names only a live set and says it is searching otherwise` — `matches_live`,
   `FIND_COUNT_PENDING_LABEL`.
3. `the find stepper and both replace paths walk only the live set` — six functions read
   `live_find_matches()` and never `self.find.ranges`; `apply_find_replacement` gates on the predicate.
4. `an edit anchors the viewport to the content under its top edge` — the capture before
   `invalidate_projection`, the source-line resolution, the one-shot revision filter, the restore.
5. `the caret reveal never substitutes a source line for a row` — the absence of `unwrap_or(line)`.
6. `a tab context menu reveals its file in the file manager` — the row, the shared verb, the menu height.
7. `the outline follows the caret on by default and moves only an off-screen row` — the branch, the
   `bounds_for_item` test, the reset, the setting default, the toggle.
8. `the sidebar search count belongs to the query it answered` — `stats_generation`.
9. `decision record, worklog and report are bundled`.
10. `a Git operation announces itself through the notice channel` — every Git progress/error message is a
    `show_notice`, and no statement that writes the status bar mentions Git.
11. `a status-bar message sits immediately left of the character counter` — the save readout stays, the message is
    its own child, and the order is save < message < counter.

Two legacy guards were **re-pinned**, not weakened:

* `newline edits preserve the editor logical top anchor` — pinned `scroll_to(anchor)`; now pins
  `scroll_to(restore)` (built from `block_index_for_source_line`). Read window widened `-A90 → -A130`
  because `sync_editor_list` grew past the old window.
* `Iteration 55 the find counter …` — pinned the ungated `count_label`; now pins the gated form.

Both intents are preserved: the view is still anchored, the counter still reads as a sentence.

Probe: `cases.iteration-66.json`, `non-vacuous 14/14` (ten single-guard cases plus four for the
bundling guard). The **two re-pinned** guards were not re-probed — recorded as the first item for the
next iteration.

## 4. Known limitations of this iteration

* The find bar's staleness is *displayed* honestly, not eliminated: a superseded set is dropped from the bar rather
  than repaired against the new revision. The set itself is refreshed by the next worker result, which is the
  existing dispatch path.
* The edit anchor keeps the reader's **top source line** and its pixel offset into that row. An insertion *inside*
  the top row therefore leaves the pixel offset as it was rather than shifting it by the inserted height; the
  correction lands on the next caret reveal. This is strictly better than the previous index restore and is the
  smallest coherent step.
* The sidebar's stats strip goes blank between a keystroke and its answer, so it flickers while a query is typed.
  Deliberate — a count painted under a newer query is attributed to the newer query.
* The runtime proof for items 2 and 4 is the reader's hand: no automated test in this repo can press a key or scroll
  a list. The unit tests cover the state machines; the guards cover the wiring.
* A Git operation's alert retires after 2.2 s, so a commit that takes longer than that loses its "Committing…"
  notice before the outcome arrives. Intended: the outcome is the message that matters, and it replaces the
  progress one. A Git failure is likewise gone from the bar after 2.2 s; `GitUiState::error` still holds it for the
  Git surfaces that render it.
* The status bar now shows the save readout **and** the status message side by side rather than one replacing the
  other, so the bar carries one more readout while a message is live.
