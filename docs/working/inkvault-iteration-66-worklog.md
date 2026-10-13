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
off screen**, by default. The gesture to imitate is the existing switcher-icon click (`request_outline_center` →
`centre_outline_row`), but it must fire only when the active row is **outside the visible rows**, not on every caret
line change.

> **(4b)** (follow-up, later turn) «ты в боковой экран аутлайна добавил "следовать" кнопку чтобы можно было отключить
> - убери, функция не должна быть отключаемой тут, просто в константе некой задай что это включено. так как тут где
> добавил кнопку в будущем будут другие экраны и кнопка управления следовать или нет главами за кареткой тут не
> уместна»

Decoded: the first cut of (4) put a **toggle** in the pane's switcher strip. Remove it. Following is not a mode the
reader switches; it is what an outline *is*. Express it as a **constant** (on), not a setting, and leave the switcher
strip to the mode buttons — the strip will host other modes' controls, and a per-mode on/off control there reads as a
pane-level choice. So: no button, no element id, no `AppSettings` field, no persistence, and a guard that pins the
**absence** of all of them.

> **(5)** (follow-up, same turn) «давай в коде поправим - у нас почему-то при коммите сообщения в историю внизу в
> статус баре навсегда зависает "committing active note...". должно быть не внизу а в алерт-сообщениях
> всплывающих наших оповещение об этом, и не зависать. сообщение должно в статус баре внизу справа - слева от
> счётчика символов»

Decoded: committing a note to Git parks "Committing active note…" in the bottom status bar and **never clears it**.
The Git operation's progress and outcome must be **announcements** on the notice channel (the floating alert, which
retires itself), not a status-slot write the operation never owns back. And the status-bar message slot itself must
sit at the bottom right, **immediately left of the character counter** (it used to replace the save readout, which
sits in the same place).

> **(6)** (follow-up, later turn) «а также мы в редмие временного vault отключили дерево файлов - но там у нас было
> поведение-статуса зеркала: зеленый кружок - это файла нет в зеркале нигде; красный кружок - файл оригинальный
> отсутствует (линк есть что зеркалируем а самого файла нет); серый кружок - файл есть и есть изменения; только серый
> крестик - файл внешнего зеркала полностью соответствует внешнему. реализуй чтобы были видны - это справа сейчас
> крестик виден только при наведении, тут в редмие временного vault в режиме плоского списка должны быть эти
> обозначения. причем при наведении мышки ровно на кружочек он должен превращаться в крестик соответствующего цвета,
> и само собой спрашивать сохранить ли файл … то есть чтобы добиться поведения как в sublime text macos»

Decoded: in the managed Temporary-files workspace (the "temporary vault") the file tree is off and the flat name list
is the view. The flat row's trailing slot is the mirror's **status**, but today it is invisible until the row is
hovered and it carries no status at all — only a grey cross. The status marks must be **visible**, and the legend is
the reader's:

| Mark | Meaning | Status |
|---|---|---|
| green dot | the file is in no mirror anywhere | `Unsourced` |
| red dot | the original is gone (the mirror names it, the file is not there) | `MissingOriginal` |
| grey dot | the file exists and there are changes | `Dirty` |
| grey cross only | the mirror matches the external file exactly | `Synced` |

Hovering **the dot itself** must turn it into a **cross of the same colour**, and pressing that cross must ask
whether to save (i.e. which side is mirrored — inside the vault the mirror is always saved automatically). The
reference the reader names is Sublime's tab: a dot while there is something to report, the close cross when there is
not.

> **(7)** (follow-up, later turn; re-confirmed with the clarification «это все про режим временного ваулт»)
> «не оперативно замечается что файл удален (найди как грамотнее это) - только после заново захода в ваулт. нужно
> оптимальные алгоритмы нотифи или еще чего-то использовать или запрашивать при изменении фокуса окна приложения
> или еще как-то - то есть чтобы не перегружать диск, но при этом в условно 5 секунд или в течении пары секунд
> после фокуса на окна понимать что файл удален какой зеркалировали - когда выбрано сохранение удаленного файла -
> то нажав сохранить должно запускаться окно системное сохранить как - выбирая сохранение, и в единой транзакции
> сохранять во внешний файл; если во внешний файл не удалось сохранить или отмена на уровне системного диалога
> выбора пути и имени появилось то не удаляем зеркало - во всплывающем окошке выбора удаленный файл закрывать или
> отменять (3 кнопки внизу) эти 3 кнопки вылазят за пределы нижнего края этой модалки, чего не должно быть»

Decoded — **three** fixes, all in the managed Temporary-files workspace:

* **(7a) A deleted external source is noticed too slowly.** It shows up only after leaving and re-entering the vault.
  The vault watcher watches the **vault**, not the external originals, so a source deleted outside the vault is
  exactly the event no watcher here can see, and the only pass that re-reads the session is the content-reading
  `refresh_missing_entries` on workspace open. The reader asks for a cheaper mechanism — notify, a focus trigger, or
  "something else" — with an explicit budget: **within ~5 s, or a couple of seconds after the window is focused**,
  and **without hammering the disk**.
* **(7b) Save on a deleted source must ask where to write.** Pressing Save on a mirror whose external file is gone
  must open the system **Save As** dialog and, in **one transaction**, write to the chosen external file. If the write
  fails **or** the system path/name dialog is cancelled, the mirror must **not** be removed.
* **(7c) The three buttons overflow the modal.** In the "close the deleted file?" prompt the Save / Don't Save /
  Cancel row paints past the card's bottom edge. That must not happen.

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
| Settings | **Not used.** The first cut added `AppSettings::outline_follow_caret`; request **(4b)** removed it. The behaviour is now `right_pane::OUTLINE_FOLLOWS_CARET: bool = true`. |
| Pane mode | `crates/app/src/ui/right_pane.rs` — `RIGHT_PANE_ROW_HEIGHT = 24.0`, `RightPaneContent::Outline` | |

**Decision (item 4): follow always, move only when the row is off screen.** The outline repaints its anchor
highlight on every caret line change already; the new part is that when the *active row changes* and that row is not
among the visible rows, the list scrolls it to the middle — the same arithmetic the switcher-icon click uses. A
change whose row is already visible moves nothing (a list that re-centred on every keystroke would be unreadable).
Per **(4b)** it is a **constant**, `right_pane::OUTLINE_FOLLOWS_CARET = true`, not a setting: no button in the
switcher strip, no element id, no `AppSettings` field. The strip belongs to the pane and will host the other modes'
controls; a per-mode on/off control there would read as a pane-level choice.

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

### Item 6 — the mirror status in the flat list

| What | Location | Note |
|---|---|---|
| The statuses | `crates/core/src/external_workspace.rs` **89** `ExternalFileStatus` (`Synced`, `Dirty`, `Unsourced`, `MissingOriginal`, `MissingCache`, `Conflict`), resolved by **123** `ExternalEntry::status()` | Six variants; the reader names four. |
| Live-edit fold | `ui/window.rs` **1307** `effective_external_status` | `Synced` + unsaved edits ⇒ `Dirty`, so the bar cannot say "in step" about a file with unsaved text. |
| The status map | `ui/window.rs` **13946** `external_entry_statuses` | `path → (effective status, virtual display name)`, one map for the tree and the flat list. Non-empty **only** in the managed workspace. |
| The flat row | `ui/window.rs` `render_flat_files` — the row's trailing slot | Before: the `×` was `.invisible()` until the row was hovered and always `ICON_MUTED`; there was **no** status mark at all. |
| The tree row | `ui/window.rs` `render_tree` — `external_status_control` | Had its own inline legend (`Synced ⇒ ICON_MUTED`, `Dirty\|Unsourced ⇒ SUCCESS`, rest `⇒ ERROR`) and a dot + transparent `×`. |
| The tree is unreachable | `ui/window.rs` **19705** `show_file_tree` refuses in the managed workspace | `external_entries` is non-empty **only** there ⇒ the tree's copy can never paint. Two legends for one unreachable surface — the drift the shared function removes. |
| The press | `ui/window.rs` **22954** `request_remove_external_entry` | `Synced` ⇒ removed outright; anything else ⇒ `external_close_prompt`, the Save / Don't Save / Cancel dialog at **34085**. Already exactly what the reader asked for; only the affordance was missing. |

**Decision (item 6): one legend, one control, always visible.** The colour and the dot/no-dot rule move into
`external_status_color` and `external_status_has_dot`, and the control into `external_status_control` — the same
function for the tree and the flat list, so the two cannot drift. The reader's legend is the one implemented, which
**changes `Dirty` from green to grey**: the old inline match painted `Dirty` and `Unsourced` the same green, and the
reader's legend distinguishes them (grey = "has changes", green = "nowhere to mirror to"). No visible surface changes,
because the only previous consumer is the tree branch that can never paint. The control is always visible — in this
workspace the status is the reason the reader is there — and hovering the control's own 18 px slot swaps the dot for
the cross in the **same** colour, which is Sublime's tab.

### Item 7a — noticing a deleted external source

| What | Location | Note |
|---|---|---|
| The content-reading refresh | `crates/core/src/external_workspace.rs` **619** `refresh_missing_entries` | Reads every mirror **and** every external file; repairs a moved mirror by walking the root. Called from `prepare_external_workspace`, i.e. on workspace open — which is why the deletion was only seen on re-entry. |
| **The new stat-only pass** | `crates/core/src/external_workspace.rs` **591** `reobserve_external_existence(root, session) -> Result<bool>` | A `stat` per file, **no content read**, **add-only** (establishes "gone", never retracts). Drops `cache_fingerprint` when the mirror is missing (`MissingCache`) and sets `original_missing` + clears `observed_external_fingerprint` when the source is missing (`MissingOriginal`). |
| The two triggers | `ui/window.rs` **174** `EXTERNAL_EXISTENCE_POLL_INTERVAL = 5s`, **179** `EXTERNAL_EXISTENCE_ACTIVATION_FLOOR = 1s` | Five seconds is inside the reader's budget; one second is the anti-flap floor for activation. |
| The pump call | `ui/window.rs` **7127** in `tick` | `changed |= self.reobserve_external_existence_if_stale(EXTERNAL_EXISTENCE_POLL_INTERVAL);` |
| The activation call | `ui/window.rs` **6773** in the `observe_window_activation` closure | After the existing `revalidate_active_document_on_activation()`. |
| The gate | `ui/window.rs` **14131** `reobserve_external_existence_if_stale(floor)` | Returns `false` outside `is_temporary_workspace()`; stamps `external_existence_checked_at` **before** the pass so re-entry is impossible by construction. |
| The watcher gap | the vault watcher | Watches the vault. A source deleted outside the vault is not a vault delta, so it is not reported. |

**Mechanism (7a).** `external_workspace`'s status is a **cache of an observation**, and the observation is only
refreshed by a pass that reads every file's contents. That cost is right on workspace open and wrong on a timer. But
"does it still exist" is a different, far cheaper question, and it is the one whose answer the reader needs within
seconds. So the session gets a second, *existence-only* pass, run on the pump clock and on window activation.

**Decision (7a): observe existence cheaply, and only ever add.** `reobserve_external_existence` is add-only on
purpose. Retracting "it is gone" would mean knowing the new content — the read this pass exists to avoid — and
guessing would either claim "in step" about a file nobody has read or invent a conflict. `refresh_missing_entries`
on workspace open remains the only place news is retracted. The mirror-**filename** repair is left out too: finding a
moved mirror means walking the vault root every tick, and a moved mirror is a migration concern.

### Item 7b — Save on a deleted source

| What | Location | Note |
|---|---|---|
| The old test | `ui/window.rs` `confirm_external_close_save` — `if entry.original_path.is_some()` | Treated a *recorded* path as a *writable* path. |
| **The new test** | `ui/window.rs` **1338** `external_entry_needs_save_as(entry) -> bool` | `None => true`, `Some(path) => !path.is_file()`. The record is re-checked, not trusted. |
| The branch | `ui/window.rs` **23281** `if !external_entry_needs_save_as(&entry) { … }` | Only a live source is written in place; anything else falls through. |
| The in-place path | `ui/window.rs` **23214** `begin_external_remove_export(relative, None)` | Export then remove — one transaction. |
| The Save As path | `ui/window.rs` **23289** `cx.prompt_for_new_path(&base, Some(&suggested))` → `begin_external_remove_export(relative, Some(path))` | The chosen path goes to the **same** transaction. |
| The cancel arm | `ui/window.rs` **23307** the `_ =>` arm | Clears `active.waiting` only. Nothing written ⇒ nothing removed. |

**Mechanism (7b).** The prompt is open *because* something is wrong with the external half, and the most common
wrongness is that the file is gone. Writing back to a path nobody is looking at silently recreates a file at a path
nobody chose. The existing Save As flow is already the honest transaction; only the predicate that chose the branch
was wrong.

### Item 7c — the close-mirror modal

| What | Location | Note |
|---|---|---|
| The overlay | `ui/window.rs` **34185** `#external-close-prompt` | Full-window dim; now `.p_6()` so the margin is the overlay's, not the card's. |
| The card | `ui/window.rs` **34201** | Now `.max_h_full()` + `.overflow_hidden()` — capped by the overlay it sits in, with a clip as a backstop. |
| The title | `ui/window.rs` **34221** | `.flex_none()` — it never gives way. |
| **The body** | `ui/window.rs` **34228** `#external-close-body` | `.flex_1()` + `.min_h(rems(0.0 / 16.0))` + `.overflow_y_scroll()` — the description is what gives way. |
| The button row | `ui/window.rs` **34255** | `.flex_none()` — the three buttons stay inside the card's own background. |

**Mechanism (7c).** The card had a width but no height cap, so in a short window the flex layout squeezed it and the
button row painted below its own background. Capping the card and letting the *body* scroll is the standard fix and
it is height-independent.

---

## 2. Status board

| # | Item | Status | Where it stands |
|---|---|---|---|
| 1 | One live authority for the find bar's match set | **done** | `find_match_set_is_live` gates the counter, the stepper, the reveal and both replace paths |
| 1b | The sidebar search's result count is linked to the open document's revision | **done** | `maybe_dispatch_search` re-dispatches when the active document's revision advances |
| 2 | An edit does not move the view (content anchor) | **done** | `pending_edit_scroll_anchor` captured in `prepare_editor_surface` before the projection rebuild; `sync_editor_list` restores the top *source line* |
| 2b | The caret reveal cannot name a row from a source line | **done** | the `unwrap_or(line)` fallback is gone; an unresolvable row defers to the shaped pass |
| 3 | A tab's context menu reveals it in the file manager | **done** | a `context-tab-reveal` row calling `reveal_in_file_manager`; the menu height grew by one row |
| 4 | The outline follows the caret, always | **done** | `right_pane::OUTLINE_FOLLOWS_CARET = true` (a constant, no control, nothing persisted); `render_outline_pane` centres the active row only when it changed and is off screen |
| 5 | A Git operation announces itself and cannot hang | **done** | 24 Git writes to `status_message` moved to `show_notice`; the status message is a separate readout immediately left of the character counter |
| 6 | The mirror status is visible in the flat list, and its mark becomes the cross | **done** | one `external_status_color` / `external_status_has_dot` legend and one `external_status_control`, always visible in both surfaces; hover swaps the dot for the cross in its own colour; the press is the existing export-or-discard prompt |
| 7a | A deleted external source is noticed within seconds | **done** | `reobserve_external_existence` (stat-only, add-only) runs on the 5 s pump clock and on window activation (1 s floor), gated on the managed workspace |
| 7b | Save on a deleted source opens Save As and keeps the mirror on failure/cancel | **done** | `external_entry_needs_save_as` re-checks `path.is_file()`; a gone source falls through to `prompt_for_new_path`, and the export-then-remove transaction is unchanged |
| 7c | The close-mirror modal's three buttons cannot overflow | **done** | overlay `.p_6()`, card `.max_h_full()` + `.overflow_hidden()`, pinned title/button row, scrollable `#external-close-body` |

### 2b. Deliverables

| Deliverable | Where |
|---|---|
| Decision records | `docs/adr/0085-iteration-66-the-find-set-has-one-live-authority-an-edit-anchors-the-view-to-content-a-tab-reveals-its-file-and-the-outline-follows-the-caret.md`, `docs/adr/0086-iteration-66-the-mirror-status-is-one-legend-and-its-mark-becomes-the-cross.md`, `docs/adr/0087-iteration-66-a-mirrors-existence-is-a-cheap-observation-and-save-never-writes-to-a-path-that-is-not-there.md` (+ `docs/adr/README.md` index) |
| Guards | fifteen `Iteration 66` guards in `scripts/source-audit.sh`; two legacy guards re-pinned |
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
   `bounds_for_item` test, the reset, the constant's `true` value, and the **absence** of a control
   (`outline_follow_button`, `toggle_outline_follow`, `OUTLINE_FOLLOW_BUTTON_ID`, `outline_follow_caret`).
8. `the sidebar search count belongs to the query it answered` — `stats_generation`.
9. `decision record, worklog and report are bundled`.
10. `a Git operation announces itself through the notice channel` — every Git progress/error message is a
    `show_notice`, and no statement that writes the status bar mentions Git.
11. `a status-bar message sits immediately left of the character counter` — the save readout stays, the message is
    its own child, and the order is save < message < counter.
12. `a mirror shows its status as a dot that becomes the cross of its own colour` — the four-state legend and its
    colours, the `Synced`-has-no-dot rule, the control's always-visible chain, the dot-to-cross swap under the
    pointer, the cross wearing the status colour, the press being the export-or-discard call, both surfaces drawing
    that one function, and the absence of the old inline legend and its `external-status-dot-` id.
13. `a deleted external source is noticed by a stat-only pass on a clock and on activation` — the pass body carrying
    no `read_external_text` and no `fingerprint_if_regular_file`, its `is_file()` stat, the three mutations it may
    make, the add-only `&& !entry.original_missing` guard, the absence of `find_mirror_by_file_name`, both interval
    constants, the `is_temporary_workspace()` gate, the floor comparison, the pre-pass stamp, and both call sites.
14. `Save on a deleted source asks the system for a path and keeps the mirror if cancelled` —
    `external_entry_needs_save_as`'s two arms, the `if !external_entry_needs_save_as(&entry)` branch, the in-place
    export, the `prompt_for_new_path` fall-through, the cancel arm clearing only `waiting`, and the chosen path
    reaching the same export transaction.
15. `the close-mirror modal caps its height so its three buttons cannot escape` — the overlay's `.p_6()`, the card's
    `.max_h_full()` and `.overflow_hidden()`, the `#external-close-body` scroll container, the `>= 2` pinned
    `.flex_none()` children, and all three decision buttons still present.

Two legacy guards were **re-pinned**, not weakened:

* `newline edits preserve the editor logical top anchor` — pinned `scroll_to(anchor)`; now pins
  `scroll_to(restore)` (built from `block_index_for_source_line`). Read window widened `-A90 → -A130`
  because `sync_editor_list` grew past the old window.
* `Iteration 55 the find counter …` — pinned the ungated `count_label`; now pins the gated form.
* `Iteration 24 managed status dot is left of label and explicit discard never deletes original` — pinned the
  inline `external_status_control` local and its sizes; now pins the tree splicing the shared mark before the label.
* `Iteration 65 the managed Temporary-files workspace maps virtual names and is a flat name-only view` — pinned
  `flat-file-close-`; the flat row's control id is now `flat-file-status-`.

All intents are preserved: the view is still anchored, the counter still reads as a sentence, the mark is still left
of the label, and the flat list is still the managed workspace's view.

Probe: `cases.iteration-66.json`, `non-vacuous 39/39` (thirty-five single-guard cases plus four for the
bundling guard). Two multi-line anchors are used to prove the modal guard's body-scroll and pinned-header
assertions load-bearing. The **four re-pinned legacy** guards were not re-probed — recorded as the first item for
the next iteration.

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
* **(7a)** The existence pass can say "gone" and cannot say "back". A source that reappears stays `MissingOriginal`
  until the workspace is opened again. Deliberate — the alternative is claiming "in step" about a file nobody has
  read, or inventing a conflict. `refresh_missing_entries` on open is where it corrects.
* **(7a)** The worst-case latency is one poll interval (5 s) when the window keeps focus and is untouched; the
  activation trigger covers the reader coming back. A deletion is never noticed *instantly*, and the pass is a `stat`
  per mirror and per source, so the cost scales with the number of mirrors.
* **(7a)** The pass is add-only, so a mirror whose *filename* was moved is still reported as `MissingCache` until the
  full refresh on open repairs it — the filename repair is deliberately not part of this pass.
* **(7b)** Save on a deleted source now always costs one system dialog. There is no "remember the last folder"
  behaviour beyond what `prompt_for_new_path` already does, and the suggested name is `<display_name>.md`.
* **(7c)** The modal now scrolls its description in a short window rather than growing. Nothing else about the card
  changed, and no minimum window height is imposed.
* Items 7a/7b/7c are runtime behaviours in the managed workspace; the unit tests cover the core pass and the guards
  cover the wiring, but the visual result of 7b/7c is the reader's hand to confirm.
