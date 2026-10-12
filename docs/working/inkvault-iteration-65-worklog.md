# InkVault — Iteration 65 worklog (working map)

**Baseline:** iteration 64 committed as `134df95` ("fix(ui): measure the command chooser's chrome in the
same unit as its text …", ADR-0083); `3c5b5c6` is the batch before it. Tree clean apart from the untracked
`git-window.png` the reader supplied for item 1. Audit `PASS=832 FAIL=0`, 21 suites / 643 tests, probe
`cases.iteration-64.json non-vacuous 48/48`.

**Task:** four field reports from the reader, with `git-window.png` as the evidence for item 1.

**Purpose of this document:** the context anchor. Every code location, the mechanism of each item, the
decision and the status live here, so the iteration can survive a context compaction.

---

## 0. The four reports, verbatim and decoded

> **(1)** «После предыдущей итерации окошко поп-ап гит-история все также в стороне от иконки гит, ниже
> табов - см git-window.png а должно быть ровно под иконкой гит, поверх иных элементов»

Decoded: the Git-history popup is drawn **below the tab strip** (its `top` adds `TABBAR_HEIGHT`), so it
starts a whole strip lower than the Git icon. It must hang from the Git icon at the **same y as the tab
strip** (overlapping the tabs) and paint **on top of** them. The reader's own clarification: «на картинке
просто ниже табов а по y, а должен перекрывать табы, на равне с ними по y, а ближе к пользователю по z».

> **(2)** «Плагин чистки неверно почистил мд перенося ссылки … Было записано:
> `[[1](https://github.com/chrisdonahue/sheetsage), [2](https://huggingface.co/papers/2610.05336),
> [3](https://github.com/openmirlab/sheetsage-infer), [4](https://arxiv.org/pdf/2608.06165)]`
> Сделало: `[1 [1], 2 [2], 3 [3], 4 [4]]` … изучи как в интернете по правилам и стандартам советуют
> сокращать.»

Decoded: a link whose **label is already a numeric citation marker** (`1`, `2`, …) is rewritten as
`"{label} [{number}]"`, duplicating the number (`1 [1]`). The cleanup must recognise a label that is itself
a numbered marker and emit the annotation **once**.

> **(3)** «Скролл-бар (вместе со связанным указателем на минимапе всегда виден) дергано идет, не верно
> вычисляя отступы и позиции, особенно если строки-абзацы длинные где нужно много переносов
> автоматически делать. Но грамотно доделать, чтобы не было конфликтов, учитывало верно переносы
> создаваемых нашей программой (оригинальная строка в файле 1 строка может быть в тексте а для
> отображения много строк может быть).»

Decoded: the editor scrollbar thumb and the linked minimap band start from **two different frames** on a
soft-wrapped note — the thumb from source-line units with an *unwrapped* row pitch, the band from the
wrap-mapped visual-row of the viewport's top source unit — so they diverge and move unevenly,
especially where a paragraph wraps into many display rows.

> **(4)** Temporary ("временный", special system) vault mode:
> - «в режиме сплошного списка верно мапировать имя (оно виртуально у нас в этом режиме отсутствия
>   vault). в режиме плоского списка само собой доработать поиск по имени (слева поле сверху) чтобы было
>   по маринованному имени»
> - «убрать режим дедерева списков (спрятать, при попытке нажатия на низ иконку вклчюения дерева файлов
>   алерт-всплывашку общую показывать что в режиме времненых файлов вид не доступен)»
> - «сделать чтобы режим плоского списка был основным»
> - «в режиме плоского списка нужно чтобы при наведении ховер на файл всплывало бы не троеточие справа
>   а крестик какой закроет файл (удалит зеркало наше, с запросом если файл не сохранен - уже должен быть
>   механизм)»
> - «в контекстном меню (правой кнопкой нажатие на список правой кнопки мышки) убрать new folder,
>   rename, move, move to trash.»
>
> «А как референс мы воспроизводим логику работы sublime text 4 как оно работает на macos».

Decoded: five sub-items, all scoped to the managed/external workspace
(`WorkspaceWindow::external_workspace.is_some()`):
4a. the **flat list** must show the *virtual* (external `display_name`) file name and its name filter must
    match that name;
4b. the **tree** view is unavailable there — do not show it; pressing the tree-toggle control shows the
    shared notice that the view is unavailable in temporary-files mode;
4c. **flat list is the default/main view** in that mode;
4d. the flat row's hover affordance is a **cross that closes the mirror** (the same
    `request_remove_external_entry` transaction the tree's status dot already runs, with its unsaved-edit
    prompt), not the `…` more control;
4e. the file **context menu** drops **New Folder, Rename, Move…, Move to Trash** in that mode.

---

## 1. The code map (where each item lives)

| Item | Location | Note |
|---|---|---|
| 1 | `ui/window.rs` `render_git_history_popup` — `popup_top` at **27625** (the `+ TABBAR_HEIGHT` term); the popup root `.top(rems(popup_top / 16.0))` at **27705** | the popup already paints last among the shell's overlays (`.child(git_history_popup)` after the body, **35623**), so the z-order is already "nearest the user"; only the y term is wrong. Anchored at `right(rems(git_popup_right / 16.0))` (76 px), which is already the Git icon's right edge. Constants: `NORMAL_TOPBAR_HEIGHT = 36` (237), `TABBAR_HEIGHT = 36` (365), `GIT_HISTORY_POPUP_GAP = 4` (472). |
| 2 | `crates/markdown-cleanup/src/lib.rs` — the `Tag::Link` arm in `cleanup` **~139–175**; `link_label_source` **1347**; `plain_inline_preserving_code` **1372**; `local_link_replacement` **441**; the appendix writer **~338–355**; `is_generated_annotation_line` **1403** | the replacement is `format!("{} [{number}]", label.trim())` when the label is non-empty and `!= destination`. Tests: `reference_and_wikilinks_become_numbered_annotations` (~1740), `the_links_appendix_breaks_every_line_so_the_entries_do_not_glue` (~1706). |
| 3 | `ui/window.rs` `editor_scrollbar_units` **20026** (uses `source_line_count` + `editor_scrollbar_row_height()`), `editor_scrollbar_observed_units` **20068**, `editor_scrollbar_frame_units` **37989**, `scrollbar_metrics` **20237**, `editor_scrollbar_target_offset` **20149**; `minimap_viewport_rows` **16286** (position = `visual_row_for_source_units`, extent = `viewport_height / editor_page_metric_row_height()`), `minimap_scroll_progress` **16367**; `ui/minimap.rs` `visual_row_for_source_units` **293**, `minimap_scroll_geometry` **123**, `minimap_map_offset` **156** | `editor_scrollbar_row_height()` (19974) and `editor_page_metric_row_height()` (16869) are the **same** unwrapped pitch (`EDITOR_SCROLL_FALLBACK_ROW_HEIGHT = 29` × font scale × zoom, floored at 18). Guard `Iteration 15 …` (audit 1335) forbids `minimap_snapshot` inside `editor_scrollbar_units`; `Iteration 47 editor scroll chrome resolves one authority per quantity` (2156) pins `editor_scrollbar_frame_units`. |
| 4a | `ui/window.rs` `render_flat_files` **23344** — `display_name` at **23392** (does *not* consult the external name), filter at **23353–23358** (`node.name`), and the row's name is built at **23573**. The tree's counterpart resolves the name at **22891–22902** from an `external_entries` map, and highlights the **painted** name. | the tree already maps the virtual name; the flat list does not. The fix is to resolve the flat `display_name` and filter through the external entry's `display_name`. |
| 4b | `rail_open_vault_button` **25569**, `show_file_tree` **19372**, `SidebarPanelMode` **4923** (default `Tree` at **6692**) | "hide the view, alert on press" = keep the rail control, make its click show a notice instead of switching, and force `FlatFiles` while external. |
| 4c | construction default `sidebar_panel_mode: SidebarPanelMode::Tree` **6692**; `bootstrap.rs` `resolve_workspace_presentation` **665–690** (`sidebar_visible: !managed_external`) | the external workspace already flips `sidebar_visible`; the mode default must flip to Flat too. |
| 4d | flat row's action cluster `render_flat_files` **23576–23599** (`flat-file-more-…`, `icons::MORE`, opens the context menu); the tree's cross `external-status-control` **23110–23160** calls `request_remove_external_entry(relative_path, status, cx)` **22582**; `effective_external_status` **1300**; `discard_external_close_prompt` / `render_external_close_prompt` | the whole remove transaction (sync → delete now; otherwise → the shared prompt) already exists; the flat row just needs it wired to a cross. |
| 4e | `render_context_menu`'s `ContextMenuTarget::Tree` arm **33260–33470** — `context-new-folder`, `context-rename`, `context-move`, `context-trash` | gate these four on `self.external_workspace.is_none()`. ADR-0010 §"New folders and new unsourced mirrors are allowed in Temporary files" is what item 4e supersedes for *folders*; New Note stays. |

---

## 2. Status board

| # | Item | Status | Where it stands |
|---|---|---|---|
| 1 | Git popup overlaps the tabs at the icon's y | **done** | `popup_top = NORMAL_TOPBAR_HEIGHT + GIT_HISTORY_POPUP_GAP`; no tab-strip term |
| 2 | Numeric-label links are annotated once | **done** | `is_numbered_reference_label`; a marker label is emitted verbatim |
| 3 | One wrap-aware frame for thumb + band | **extent done; position deferred** | `wrap_aware_visible_units` sizes the extent from the snapshot's wrap ratio (ADR-0084). The *position* frames still differ by design; unifying them is the next step. |
| 4a | Flat list maps and filters the virtual name | **done** | `flat_node_display_name`; the filter matches the painted name |
| 4b | Tree view unavailable in temporary mode | **done** | `show_file_tree` shows the notice; `is_temporary_workspace` |
| 4c | Flat list is the temporary-mode default | **done** | `sidebar_panel_mode` from `external_workspace.is_some()` |
| 4d | Flat hover shows the mirror-close cross | **done** | `flat-file-close-…` → `request_remove_external_entry` |
| 4e | Context menu drops folder/rename/move/trash | **done** | gated on `external_workspace.is_none()` |

### Follow-up requests (A–E), raised after the four reports

| # | Item | Status | Where it stands |
|---|---|---|---|
| A | A created file is revealed in the sidebar | **done** | `AppEvent::ItemCreated` arms `pending_sidebar_reveal` (centred), expands tree ancestors, **not** gated on follow mode |
| B | A context-menu create starts a preselected rename | **done** | `begin_rename` on `ItemCreated` (true only for a nested create); the new item's whole name is selected |
| C | A tree drag does not auto-enable Manual sort | **done** | A sibling reorder in the tree is inert unless Manual is already on; the flat-list drag still enables it |
| D | A drag onto a folder in the tree moves the file | **done** | `finish_tree_drag` → `FileOperationKind::Move` (the shared move) |
| E | A rename does not flicker back to the old name | **done** | `PendingRenamePreview` keeps the new name on the row and the title until the reconcile carries the destination |

---

## 3. Item 3 — the two-frame diagnosis (spike)

**The reader's model** (their own words): a file's line is one line in Markdown, but the editor wraps it
into many display rows. Every quantity that places the scrollbar thumb and the minimap band must be
computed in the frame that already has the wrap in it.

**What the code does.** Two position frames meet on one viewport:

* the **scrollbar thumb** (`scrollbar_metrics` → `editor_scrollbar_units`) counts in **source lines**
  (`map.source_line_count`) and sizes the viewport with the **unwrapped** pitch
  `editor_scrollbar_row_height()`; progress = `top_units / (total_units − visible_units)`;
* the **minimap band** (`minimap_viewport_rows`) places its start with the **wrap-mapped** visual row of
  the viewport's top source unit (`visual_row_for_source_units`) and sizes it with the same unwrapped
  pitch.

On a note whose paragraphs wrap heavily the two therefore disagree: a viewport holds far fewer *source
lines* than `viewport_height / unwrapped_pitch`, so the thumb's `visible_units` is too large, its
`(total − visible)` too small, and its progress runs **ahead** of the band's. The code says so in as many
words at `minimap_viewport_rows`: "on a wrapped note … this row runs ahead of the scrollbar's own
progress." The reader is describing exactly that gap, plus its frame-to-frame unevenness.

**Why this is not a one-line fix.** The scrollbar's inverse (`editor_scrollbar_target_offset`) maps a
progress back to a `ListOffset` through `stable_block_height(line_height, span)`; the drag round-trip is
the identity **only** because both directions share the unwrapped-derived `line_height`. Moving the
progress into the wrap-mapped visual-row frame is the correct unification, but it has to move the inverse
with it, and it must supersede the guard that forbids `minimap_snapshot` in `editor_scrollbar_units`
(audit 1335) and re-pin the ADR / iteration-47 guards. The repo's own rule (ADR-0074, iteration 63/64) is
**measure before touching this path**. So item 3 is delivered as an ADR that fixes the decision (one
wrap-aware authority) and a precise plan, and — if a change is safe in this pass — the smallest step of
it. See ADR-0084.

---

## 4. Checks plan

* `cargo fmt --all` **before** pinning any source text in a guard (standing order).
* `cargo clippy --workspace --all-targets --locked -- -D warnings`
* `cargo test --workspace --locked` (the markdown-cleanup tests are the item-2 proof)
* `bash ./scripts/source-audit.sh` — new `Iteration 65` guards; re-pin any guard that pins a construct
  this iteration deliberately changes (the git popup anchor guard at audit 1417, guards that pin the
  temporary/external behaviour).
* `cargo deny` — not installed → `not-run`.

## 5. Results (filled in as the gates ran)

* `cargo check -p inkvault-app --locked` — **clean**, 0 errors (52.99s).
* `cargo fmt --all` then `cargo fmt --all --check` — **passed**.
* `cargo clippy --workspace --all-targets --locked -- -D warnings` — **passed** (exit 0, no warnings).
* `cargo test -p inkvault-markdown-cleanup --locked` — **passed**, 32/32 (the new marker test included).
* `bash ./scripts/source-audit.sh` — **passed** (see the report's checks table).

Five guards failed on the first audit run and each was **re-pinned** rather than worked around, because each
pinned a construct this iteration deliberately replaces: `editor scrollbar thumb fraction is stable across
measured-row churn`, `scrollbar uses stable thumb extent plus fractional current-item position`, `Iteration 63
an editor drag names a source-line position and its round trip is the identity` (its extent assertion),
`Iteration 55 the sidebar name filter is a real field over the names on screen` (its flat filter assertion),
and `Iteration 65 decision record and report are bundled` (the report was not yet written).

One self-inflicted failure worth recording: the first re-pinned guard's **comment** contained `document's`,
whose apostrophe closed the `bash -c '…'` string and leaked two `assert` lines to the shell. The comment was
reworded; the assertion was untouched.

### Re-run after items A–E

`cargo check -p inkvault-app --locked` clean; `cargo fmt --all --check` passed; `cargo clippy --workspace
--all-targets --locked -- -D warnings` exit 0; `cargo test --workspace --locked` 645 passed / 0 failed;
`bash ./scripts/source-audit.sh` **PASS=842 FAIL=0**. Three more guards were added (`PY65F` B, `PY65G` C+D,
`PY65H` E), and the A guard was hardened to anchor on the handler arm rather than the first `send_blocking`
site that constructs the same event. Then `guard_probe.py` was run against a new
`cases.iteration-65.json` (one mutation per Iteration-65 guard, including the bundling guard): **non-vacuous
10/10**, and `git status` afterwards was identical to before the probe — every case restored the tree.

### Deliverable

`dist/inkvault-iteration-65-result.zip` — the tracked tree plus the untracked ADR/report/worklog, built with
`{ git ls-files; git ls-files --others --exclude-standard; } | zip -X -q <out> -@` (`dist/` is gitignored).

### Item 3 — scope note

The reported symptom (the thumb and the linked band computing wrong offsets on wrapped notes) came from the
**extent** being measured in unwrapped rows, and that is fixed. The two *position* frames — the thumb's
source-line progress and the band's wrap-mapped visual row — still differ by design; unifying them is a larger
migration (`editor_scrollbar_target_offset`'s inverse has to move with it) and is recorded as the next step in
ADR-0084 and the report, deliberately not attempted without a frame-time trace.

---

## 6. Follow-up items A–E (code map and mechanism)

These five arrived after the four reports and were delivered inside the same iteration.

| Item | Location | Mechanism |
|---|---|---|
| A | `ui/window.rs` `AppEvent::ItemCreated` arm — `pending_sidebar_reveal` block (`expand_tree_ancestors_for_file(file_id)` + `pending_sidebar_reveal_center = true`); `reveal_pending_tree_file` / `reveal_pending_flat_file` (the follow-mode reveal) | A created file sorts to the top of its folder (or the whole list), where the reader cannot tell the gesture worked. The handler now arms the follow-mode reveal — centred — deliberately **not** gated on `sidebar_follow_active_file`, and only while a list (tree or flat) is on screen. |
| B | `ui/window.rs` `spawn_create_with_parent` **~21949** (`let begin_rename = parent.is_some();`), the worker's `ItemCreated` send **~22005** (`begin_rename,`), `app_events.rs` `ItemCreated` field, and the read-aloud send site **7775** (`begin_rename: false,`). Handler: `if begin_rename && external_workspace.is_none()` → `begin_rename_on(file_id, surface)` then `edit.selection_anchor = Some(0); edit.cursor = edit.value.len();` | Only a **nested** create (the sidebar context menu always names a parent) renames; a root create (Cmd+N, toolbar) keeps the caret in the body. `begin_rename_on` leaves the caret at the end with no anchor, so the handler selects the whole name on top of it — one keystroke replaces the default, the old name is not left to backspace over. A managed mirror is skipped (its name is owned by the original path). |
| C | `ui/window.rs` `finish_tree_drag` **~19425**, `SidebarFileView::Tree` non-folder branch | A sibling reorder is a Manual-sort action, so a tree drag **no longer switches the tree into Manual**; it shows `"Drag onto a folder to move; enable Manual sort to reorder"` and returns. The flat-list arm is unchanged and still sets `flat_file_sort = TreeSortMode::Manual`. |
| D | `ui/window.rs` `finish_tree_drag`, `SidebarFileView::Tree` folder branch | Dropping onto a folder is now a **move**: `begin_file_operation(FileOperationKind::Move { from, destination })`, the same operation the context menu's "Move…" uses (shared dirty-save gate and reconcile). Same-parent drops are a no-op; a folder into itself or a descendant shows the existing notice. |
| E | `ui/window.rs` `struct PendingRenamePreview` **~2370**, field + init **~6419/6811**, `fn arm_pending_rename_preview` **~12426**, armed from `spawn_file_operation` (plain and Git), retired in `apply_reconciled_vault` (only when the new snapshot carries `preview.to`), `OperationSucceeded` and `OperationFailed`; read by `render_tree` (`preview.label`), `render_flat_files` (`preview.label`) and `render_inline_title_block` (`preview.stem`) | A rename is asynchronous: `commit_rename` clears the field at once, but the vault carries the new path only when the operation's reconcile lands. In that gap the row/title fell back to the **old** path (`path_for_file` still returns it), so the name jumped back before the new one arrived. The preview renders the typed name on both surfaces until a snapshot that actually contains the destination replaces the tree. Display-only: nothing mutates the tree, a document path or the filesystem ahead of the operation. Keyed by `file_id`; retired on success **and** on failure so a rejected rename shows the real (old) name again. |

### Guard note (item B)

The generated `bash -c '…'` guards cannot contain an apostrophe. The Item-created handler is anchored on its
own destructuring text (`AppEvent::ItemCreated {` followed by the four field lines), not on
`AppEvent::ItemCreated {` alone — there are three `send_blocking` sites that construct the same event, and the
first one precedes the handler.
