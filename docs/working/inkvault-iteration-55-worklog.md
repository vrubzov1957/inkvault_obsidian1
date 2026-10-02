# Iteration 55 — working doc (reconnaissance map + requirements + plan + execution log)

**Date:** 2026-10-02
**Baseline:** commit `59be561` (`feat(find-bar): add width toggle, regex replacements, and non-intrusive highlighting`), audit PASS=741 FAIL=0, 587 tests, probe 63/63.
**This doc is my context-compression survival kit.** Update the status column as work lands. Do not
delete finished items — mark them done with the evidence.

---

## 0. The report, verbatim (four field requests)

### R1 — the mode rail becomes a Zed-style bottom bar

> 1
> изменить рельс режимов плагинов (слева в панели) а сделать его как в zed. берем за основу уже
> сущесбующий нижний статус-бар сейас там видим сколько слов, симврлов в файоле, сообщения
> сохарнено/несохранено - делаем его во всю ширину окна. а рельс левый вертиклаьный убираем
> полностью
> там слева направо располагаем иконки режимы - деревао, плоский список, посик, гит, аудио; они
> всегда видны а затем - плагины (типа очистки текста).
> и примечания даю
> - иконки менбше размером чем сейчас. подсветка активного как сейчас
> - вертикальынй раздеитель между системнаыми иконками и плагнинами
> - выбор vaulsпереносим из низа сайдбара в самый вверх - где сейчас папка иконка и икноа скрытия
>   садбара - папку убираем тут, и слева от скрытия сайдаара икорнки во всю ширину расподагаем выбор
>   mault c окошком вслпывающим поиском/выбора vault
> - иконку поиска теперь открывает cmd+p поиск а не боковую панель поиска. в это
> - нижняя панель теперь включающая рельс иконок занимает всю ширину окна всегда - то есть сайдбара
>   и правого и левого элемента должны быть над этим статус баром, поднять их

### R2 — the cmd+P window

> 2
> и небольшой фикс по окну поиска сmd+p
> - нужно добавить в нем спиннер когла долдно ищется (сейчас просто пауза и не понятно ищется или
>   зависло
> - по поисковой выдаче сейчас среди найденных файлов просто счетчтик порядковый файлов (1/22 и тп) в
>   правом углу выдачи кандилата выдачи. нужно доработать чтобы не порядковый номер выдавал а
>   количество поисковых совпадений каих найдено по этому в данном файле
> - нужно искать от трех символов колда введено, ло этого не искать (чтобы не перегружать не
>   подвисать систему)
> - когда найдены кандидаты в писке по имени файла - нет подсветки желтым этой области - нужно
>   подсветку этого реализовать и имени

### R3 — the empty band between the topbar and the sidebar content

> 3
> заодно сайдбар левоый поправим. сейчас когда табы видны - сайдбар начинается ниде табов, в итоге
> между верзней шапкой и контентом сайдабра имеем путое поле ни туда ни сюда. нужно убрать и
> дорабоьать праивльно

### R4 — the spell-check context menu jumps

> 4
> нужно немного доработать контекстное менб правой кнопки мышки когда жмем на слово какое с опечтками
> система определила. сейчас когда не выданы слова рекомендации пустое поле отображется а потом когда
> не т рекомнедаций - прпадает - что выглядит как скачки неприятные. нужно
> - как-то определять заранее и модет длешевый кеш будт ли рекомнедации к слову и сколько пунктов -
>   чтобы после надатяи правой кнопки мышки на слово показывать место под столько кандидатов соклько
>   надо или не ппокзаывать совсем. а уже сами значения или кешгирванные испольущем или же вычитляем
>   получаем в пути что это тяжелое - но смысле что колчиетсво долдно быть известно заранее дешевым
>   проходом-кешем найденное как-то (у нас же rust - придумай как оптимально вести этим

### The framing (unchanged across iterations)

> произволи эт ов рамках следующей (55) итерации. также перед началом проведи разведку, составь
> рабочую доку и зааняими и картой метсности и отслеживанием прогресса. и затем приступай к раьоте

---

## 1. Terrain map — where each thing lives

All paths are relative to the repository root. `window.rs` is 35 467 lines; the line numbers below are
the baseline (`59be561`) numbers and drift as work lands.

### 1.1 The shell layout (R1, R3)

| What | Where | Note |
| --- | --- | --- |
| Top-level assembly | `crates/app/src/ui/window.rs` → `impl Render for WorkspaceWindow`, `fn render` at **31606** | `div().size_full().flex().flex_col()`: topbar, tabbar, body row, then the overlays |
| Body row | same, **31661–31690** | `flex_1` row holding `sidebar`, the editor column, `right_pane` |
| **The status bar is inside the editor column** | same, **31687** `when_some(status, \|column, status\| column.child(status))` | *this is why the bar is not full width today* |
| Topbar | `fn render_topbar` at **23632** | `left_chrome` width = `RAIL_WIDTH + sidebar_width`, holds the folder button + the drag area + the sidebar toggle |
| Tab strip | `fn render_tabbar` at **23714** | `left_width = RAIL_WIDTH + sidebar_width` and an empty `BG_SIDEBAR` spacer of that width — **this is R3's "empty field"** |
| Status bar | `fn render_status` at **26465** | 24 px tall, `justify_between`: save label left, index/stats/selection right |
| Sidebar (panel + rail) | `fn render_sidebar` at **21326** | builds `rail` (`RAIL_WIDTH` wide, `BG_RAIL`, vertical, `gap_2`) then `content`; returns `div().h_full().flex().child(rail).child(content)` at **21569** |
| Rail constants | `crates/app/src/ui/sidebar.rs:1` `RAIL_WIDTH = 48.0`; `window.rs:184` `ACTIVITY_RAIL_DRAG_THRESHOLD_PX`; `window.rs:185` `ACTIVITY_RAIL_SYSTEM_DEFAULT_ORDER = ["files-tree","files-flat","search","git-changes","read-aloud"]` | the order already matches R1 |
| Rail buttons | `rail_open_vault_button` **22520**, `rail_flat_files_button` **22580**, `rail_search_button` **22071**, `rail_read_aloud_button` **22114**, `rail_git_changes_button` **22634**, `rail_plugin_button` **22688** | each `size(rems(32.0/16.0))`, icon `17.0`, active = `ACCENT`, drag insertion = `style.border_t_1().border_color(TEXT)` |
| Rail reorder | `begin/update/finish_activity_rail_drag` **21244–21296**, `reorder_activity_rail_item` **21298** | persisted in `activity_rail_system_order` / `activity_rail_plugin_order` (`crates/core/src/session.rs`) |
| Sidebar resize | `update_sidebar_resize` **17517** — `logical_x - RAIL_WIDTH` | loses the `RAIL_WIDTH` term once the rail is gone |
| Sidebar tooltip placement | **17344** — `(RAIL_WIDTH + sidebar_width) * zoom` | same |
| Vault switcher popup | `fn render_vault_switcher` **27141**, `.absolute().left(RAIL_WIDTH + 6.0).bottom(...)` at **27255–27263** | already a search/select popup; only the trigger and the anchor move |
| Vault switcher trigger | **21419–21442** (`id("vault-switcher-trigger")`) in the sidebar **footer**, next to the settings gear **21443–21457** (`id("vault-settings-trigger")`) | R1 moves the trigger to the top; the gear needs a home |
| Folder button in the topbar | `top_open_vault_button` **22815** — `id("top-open-vault")`, `show_file_tree` | R1 removes it (the rail's tree icon takes over) |
| Sidebar-hide toggle | `top_toggle_sidebar_button` **22831** | stays |
| Theme token for the rail ground | `crates/app/src/ui/shell.rs:7` `BG_RAIL` → `ThemeColorRole::RailBackground` → maps to `sidebar_background` (`theme/mod.rs:128`) | only used at `window.rs:21335` today |
| Icons already available | `crates/app/src/ui/icons.rs`: `FOLDER` (tree), `FILES_FLAT`, `SEARCH`, `GIT_BRANCH`, `TTS_SPEAKER`, `PANEL_LEFT`, `SETTINGS` | no new assets needed for the five system modes |

### 1.2 The spotlight (R2)

| What | Where | Note |
| --- | --- | --- |
| Spotlight surface | `fn render_spotlight` at **26701** | the bottom offset is `show_status_bar ? 24.0 : 0.0` at **26984** — must follow the new bar height |
| Field row | **27013–27122** | `scope badge · query text · caret · "Smart" toggle`; **no spinner** |
| Content row | `fn render_spotlight_content_row` at **26598** | `occurrence_badge` at **26622**: `format!("{current} / {total}")` from `hit.match_index`/`hit.match_count` — R2 reads this as a file ordinal |
| Plain row | `fn render_spotlight_row` at **26529** | `title` is painted as a bare `String`; no highlight support — this is the FILES & FOLDERS row |
| `match_index`/`match_count` semantics | `crates/search-index/src/lib.rs:436–437` (literal) and **551–552** (regex) | both are **per-file occurrence** index and count, already computed |
| Dispatch gate | `fn maybe_dispatch_search` at **12806** | `(SEARCH_DELAY | SPOTLIGHT_CONTENT_DELAY, scope)`, 75 ms; dedupe on query/scope/options |
| In-flight flag | `search_in_flight` set at **12910**, cleared at **12928**/**13029**/**13043** | already exists — R2's spinner needs only to read it |
| Spinner glyph | `loading_spinner_glyph()` at **450**, `SPINNER_GLYPH_STEP = 140 ms` | a pure function of the wall clock |
| Frame driver | `tick()` at **6031** — `if self.search.mode == SearchMode::Global && self.search.search_in_flight` | the comment explicitly says a Spotlight query has no spinner to turn; that must change |
| Sidebar spinner for reference | **23354** (reserve room) and **23380–23398** (the glyph) | copy this shape into the spotlight field |
| Term tokenizer | `inkvault_search_index::query::terms(&str)` — split on whitespace | |
| Highlight helper | `crates/app/src/ui/search_panel.rs:24` `snippet_highlights(text, terms) -> Vec<Range<usize>>` | already merged and sorted; reusable for a file name |
| Effective query for navigation | `search.spotlight_navigation_layout: Option<String>` | the keyboard-layout remap; the terms must come from it when set |
| Path candidates | `fn refresh_spotlight_fast` **12464–12503**, `self.search.spotlight_paths` (max 12) | `PathItem { file_name, relative_path, kind }` |
| Content candidates | `apply_search_result` **13013–13017**, `self.search.spotlight_content` (max 12 rows rendered) | |

### 1.3 Spell suggestions (R4)

| What | Where | Note |
| --- | --- | --- |
| Menu geometry | `fn spelling_block_height` at **33151** | `Some(non-empty) → n*30 + 9`, `Some(empty) → 0.0`, **`None → 39.0`** — the pending placeholder row is exactly the jump R4 reports |
| Menu block | `fn render_context_menu` at **29217–29251** | pending → a `"Checking spelling…"` row; resolved-empty → nothing |
| Request | `fn request_context_menu_spelling` at **13325** | fires the worker, sets `ContextMenuSpelling { suggestions: None }` |
| Answer | `fn apply_context_menu_spelling_result` at **13418** | replaces `suggestions` in place, `cx.notify()` |
| The word's provenance | `fn spell_suggestion_request_at` at **13248** | **only answers for an offset inside a `spellcheck_ranges` entry** — i.e. a word the completed pass already flagged. This is the lever: if the same pass also produces the suggestions, the cache is warm for every word the menu can be opened on |
| Pass worker | `crates/app/src/spellcheck.rs` — `worker_loop` **73**, `suggestion_worker_loop` **103**, `MAX_SUGGESTIONS = 10` | |
| Result shape | `SpellcheckResult { document_id, revision, ranges, error }` | would gain a suggestions map |
| Native call | `crates/app/src/platform/macos.rs:180` `spell_suggestions(word)` → one `osascript` **process launch** per word | the launch is the cost (~120 ms); the guess itself is a dictionary lookup, so batching many words into one launch is nearly free |
| Native script | `platform/macos.rs:92` `suggestionsForWord(checker, word)`, `:125` `run()` reading `INKVAULT_SPELLCHECK_WORD` | the whole-document branch reads a file path and returns `{ ranges, preferred, available, used }` |
| Cache home | `WorkspaceWindow` fields near **5378–5385** | |
| Menu height consumers | `spelling_block_height` is the only one; it is a free function so the geometry stays one screenful | |

---

## 2. Requirements → tasks (the progress board)

Status: `TODO` / `WIP` / `DONE` / `BLOCKED`. Evidence goes in the column.

| # | Requirement | Task | Status | Evidence |
| --- | --- | --- | --- | --- |
| R1a | Delete the vertical left rail | T1 | DONE | `render_activity_rail` is a strip inside the bar; `RAIL_WIDTH` gone; `sidebar renderer owns the panel and the bottom bar owns the mode rail` |
| R1b | The bottom bar spans the full window width always; sidebar and right pane sit above it | T1 | DONE | bar is a root sibling after the body row; `Iteration 55 the bottom bar is a sibling of the body row and the rail leads it` |
| R1c | Mode icons left→right in the bar: tree, flat, search, git, audio — always visible | T1 | DONE | `ordered_activity_rail_system_keys`; `Iteration 55 the mode rail is a horizontal strip inside the full-width bottom bar` |
| R1d | Plugin icons after a vertical divider | T1 | DONE | `RAIL_SECTION_DIVIDER_*`; `Iteration 30 Community Plugin rail remains after a visible section separator` |
| R1e | Icons smaller than today; active highlight unchanged | T1 | DONE | `RAIL_BUTTON_SIZE = 22.0`, `RAIL_ICON_SIZE = 14.0`, `ACCENT`/`ICON_MUTED` unchanged |
| R1f | The search icon opens cmd+P, not the sidebar search panel | T1 | DONE | `rail_search_button` calls `on_quick_open(&QuickOpen, …)`; `Iteration 55 the search rail entry opens the command palette` |
| R1g | The vault selector moves from the sidebar footer to the top-left chrome | T2 | DONE | `top_vault_selector` / `vault-switcher-trigger`; footer deleted, gear moved to the toolbar |
| R1h | The folder icon leaves the top-left chrome | T2 | DONE | `top_open_vault_button` deleted; `the top-left chrome is the vault selector and the folder button is gone` |
| R1i | The vault selector spans the width to the left of the sidebar toggle, with its search popup | T2 | DONE | selector takes the folder button's width; toggle is its right neighbour |
| R3 | No empty band between the topbar and the sidebar content | T3 | DONE | tab strip is a child of the editor column; the `BG_SIDEBAR` spacer is gone |
| R2a | A spinner in the cmd+P field while a query is outstanding | T4 | DONE | `render_spotlight` + pump gate `Global | Spotlight`; `Iteration 55 the command palette shows a busy glyph while a query is outstanding` |
| R2b | The right badge shows the matches found in that file, not an ordinal | T4 | DONE | `match_count` alone, pluralised; `Iteration 55 the palette badge counts the matches a file has, not an ordinal` |
| R2c | No indexed search below three characters | T4 | DONE | `SEARCH_MIN_INDEXED_QUERY_CHARS`; `Iteration 55 the palette does not ask the indexed search below three characters` |
| R2d | The matched part of a candidate file name is highlighted yellow | T4 | DONE | `spotlight_title_text` + `SEARCH_MATCH_BG`; `Iteration 55 a palette row marks the part of a file name that matched` |
| R4 | The spelling block's row count is known before the menu opens | T5 | DONE | `spellcheck_suggestions` cache read by `request_context_menu_spelling`; `Iteration 55 the spelling block is resolved before the menu is sized` |
| C1 | A fixed name filter at the top of the tree and the flat list | T8 | DONE | `SidebarFilterState`, `render_sidebar_filter`, `matching_rows_with_manual_order`; `Iteration 55 the sidebar name filter is a real field over the names on screen` |
| C2 | No index readout in the rail; indexing is a notice; plugin modes capped at 16 with an overflow arrow past 8 | T8 | DONE | `show_notice` on `IndexFinished`; `split_activity_rail_plugins`; `Iteration 55 the bottom bar carries no index readout…` and `…the plugin modes are capped and the surplus lives behind one arrow` |
| C3 | One uniform colour across the bar | T8 | DONE | `BG_RAIL` deleted; the bar's ground is `BG_TAB` |
| C4 | The expand/collapse-all icon shows the direction it will take | T8 | DONE | `collapse_tree_button` branches on `any_expanded`; `expand-all.svg` / `collapse-all.svg`; `Iteration 55 the sidebar expand/collapse control shows the direction it will take` |
| C5 | The vault switcher's name field moves to the top of the menu | T8 | DONE | `render_vault_switcher_search_field` is the popup's first child; `Iteration 55 the vault switcher name filter is the menu header, not its footer` |
| C6 | The sidebar filter row is the tab bar's height, with no divider and its `×` inside the field | T9 | DONE | `SIDEBAR_FILTER_HEIGHT = TABBAR_HEIGHT`; `Iteration 55 the sidebar name filter row is the tab bar's height and its clear control rides inside the field` |
| C7 | The plugin chooser fits its content and paints no fill over the editor | T9 | DONE | `max_h(relative(1.0))`, no scrim, shell skip split; `Iteration 55 the plugin command chooser is bounded by the window and paints no scrim over the editor` and `…the chooser is a dialog over a live workspace and owns the keyboard while it is open` |
| C8 | A found hit is centred; the viewport moves only when the hit is off screen | T9 | DONE | `EditorScrollRequest { centred }` + `editor_source_line_is_on_screen`; `Iteration 55 a find hit is centred and only scrolls when it is off screen` |
| C9 | The match counter leaves the bar and hangs off it, reading `1 of 72 matches` | T9 | DONE | `find-in-file-block` + `find_count_label`; `Iteration 55 the find counter is a narrow right-aligned block hung off the bar and reads as a sentence` |
| C10 | The plugin chooser's two command cards are the same height and neither is shrunk | T10 | DONE | card `.flex_none()`, chrome compacted `p_4`/`gap_3`/`py_2`; `Iteration 55 a command card is never the child that gives way` |
| C11 | A find outline is drawn in the layout that holds the range (markers, wraps, projection) | T10 | DONE | `find_match_outline_overlay` on both paths; `range_row_rects` without `text`; collapsed-run covering rule; `Iteration 55 a find outline is drawn in the layout that holds the range` |
| C12 | A find hit is centred on its own **row**, not its block | T10 | DONE | `pending_centred_scroll_offset` (a byte) + `centred_scroll_row_offset` / `editor_row_offset_in_block` / `editor_block_for_offset`; `Iteration 55 a find hit is centred on its own row and only scrolls when it is off screen` |
| F1 | The app no longer crashes on launch (the round-4 outline read its layout too early) | T11 | DONE | `find_match_outline_overlay` reads the layout in the paint closure; guard PY55W gained 2 assertions; probe `33/33`; verified by running the built binary against `/Users/user/Desktop/1212` |
| V1 | The four-command gate is green | T7 | DONE | audit `PASS=763 FAIL=0` (90 s); fmt/clippy clean; tests `595 passed / 0 failed` |
| V2 | Every new/changed guard is proven non-vacuous | T6 | DONE | second-pass probe `27/27`; third-pass probe `22/22`; fourth-pass probe `31/31`; full list `86/86` after 7 stale/vacuous cases were repaired |
| D1 | ADR-0054 + ADR-0055 + handbook 35.41/35.42 + report + archive | T7 | DONE | both ADRs Accepted and in `docs/adr/README.md`; report in `docs/iteration_reports/` |

---

## 3. Design decisions (D-numbers; the ADR quotes the ones that change a rule)

### D1 — The bar is a sibling of the body row, not a child of the editor column

Today the bar is the last child of the editor column, which is why it stops at the sidebar's right
edge. The new root is:

```
root (flex col)
├── topbar                                   (full width)
├── body row (flex_1, flex row)
│   ├── sidebar (h_full)                     ─┐ both start directly under the topbar
│   ├── editor column (flex_1, flex col)      │ and both stop at the bar
│   │   ├── tab strip                        ─┘ (the strip is now inside this column)
│   │   └── editor (flex_1)
│   └── right pane (h_full)
└── status bar (full width, flex_none)       ← the rail lives here
```

Two of R1's and R3's asks are the same edit: lifting the tab strip out of the root and into the
editor column removes the tabbar's empty left spacer (R3) *and* frees the sidebar's top edge to meet
the topbar (R1's "sidebar and right pane sit above the bar").

### D2 — The rail keeps its identity, its order and its reorder gesture

`ACTIVITY_RAIL_SYSTEM_DEFAULT_ORDER` already reads `tree, flat, search, git, audio`, which is exactly
R1c. The drag-reorder machinery (`ActivityRailItem`, the two persisted order lists, the insertion
line) is kept whole; only two things change: the insertion line becomes a **left** border (the rail
is horizontal now) and the buttons shrink. Keeping the gesture means the iteration-30/31/34/35 guards
about persisted ordering stay true rather than being deleted.

### D3 — The rail's buttons shrink to 22 px with 14 px glyphs

R1e. 32 px buttons in a 24 px bar is impossible; the bar grows to 28 px and the buttons are 22 px,
which leaves 3 px of breathing room above and below and still meets the 44 px-class hit target
loosely enough for a chrome strip. The *active* treatment is untouched: `ACCENT` for the icon and
`TEXT_MUTED` for the rest, exactly as the vertical rail had it.

### D4 — The separator is a one-pixel vertical rule, not a spacer

R1d. It is a real element (`RAIL_SECTION_DIVIDER_WIDTH = 1.0`, `BORDER.with_alpha(0.35)`) so the two
sections read as sections rather than as one run of icons.

### D5 — The search icon opens the palette, and the palette is the only search surface it opens

R1f. The button calls the same handler the `cmd-p` binding calls, so there is one entry point and one
behaviour. The sidebar search panel keeps its own entry point (the sidebar's own search field and the
`cmd-shift-f` action), so nothing becomes unreachable.

### D6 — The vault selector is a top-left control; the popup is anchored under the topbar

R1g/R1h/R1i. The selector takes the width the folder button and the drag area had, and the sidebar
toggle stays its right neighbour — which is what R1i asks for literally ("to the left of the
sidebar-hide icon"). `id("vault-switcher-trigger")` is preserved so the existing guard and the
existing tests keep meaning something. The popup moves from bottom-left to below the topbar, at the
same left edge.

The sidebar footer loses its only remaining reason to exist once the selector leaves, so the footer
is deleted and the settings gear moves into the sidebar's action toolbar — one fewer 36 px row of
chrome, and the gear sits with the other panel actions.

### D7 — The status bar keeps its readouts and gains the rail on its left

R1 says the existing bar is the base. So the readouts (save state, indexing, word/character counts,
selection) stay exactly where they are in the right group; the rail becomes the left group. The bar
height goes 24 → 28 px, and every surface that reserved room for the old height follows.

### D8 — The spotlight spinner reuses the sidebar's spinner and its frame driver

R2a. `loading_spinner_glyph()` and `search_in_flight` already exist and are already correct; the
Spotlight simply never read them. The `tick()` gate drops its `SearchMode::Global` restriction, and
the comment that justified the restriction is replaced — the restriction's premise ("a Spotlight
query runs with no spinner to turn") is exactly what R2a disproves.

### D9 — The badge reports the file's match count, so it is the same number on every row of that file

R2b. `match_index`/`match_count` are *per-file occurrence* index and count, not a file ordinal — but
`"3 / 22"` reads as "file 3 of 22" to anyone who has not read `search-index/src/lib.rs`, which is the
only place the distinction is written down. R2 asks for the count alone, and the count is the number
that does not change between two rows of the same file. The badge becomes `"22 matches"` / `"1 match"`.

### D10 — Three characters is the floor for an *indexed* query, and only for an indexed query

R2c. The gate belongs in `maybe_dispatch_search`, not in the field: the current-file highlight scope
never dispatches (it is a local scan of the open buffer, which is why it is instant), so it must stay
ungated. Dropping below three characters must also **clear** the rows a longer query left behind,
otherwise the surface keeps showing results for a query that is no longer in the field.

### D11 — A candidate file name is highlighted with the same helper as a content snippet

R2d. `snippet_highlights` already does case-insensitive, escaped, merged, sorted range finding for the
content snippet; the file name is the same problem with a different haystack. The terms come from the
effective query (`spotlight_navigation_layout` when the layout remap fired, the raw query otherwise)
so the highlight matches the rows that were actually found.

### D12 — The spelling count is warmed by the same pass that produces the misspelled ranges

R4. The lever is in §1.3: `spell_suggestion_request_at` refuses any offset that is not inside a
`spellcheck_ranges` entry, so the set of words the menu can ask about is *exactly* the set the last
completed pass flagged. If that pass also returns the suggestions for those words, then every
right-clickable word is a cache hit and the menu geometry is exact on its first paint.

The cost argument: the native path spawns one `osascript` per call and the launch dominates (~120 ms
against a dictionary lookup). So batching every flagged word into **one** launch costs roughly one
launch, not N. The batch is bounded so a pathological document cannot make the pass unbounded.

The three states the menu can be in become:

| cache | block |
| --- | --- |
| hit, non-empty | exactly `n` rows — the geometry never changes after the first paint |
| hit, empty | no block at all |
| miss | no block at all, and no placeholder row |

A miss is the cold-start case only (no pass has completed, so there is no red underline either). It
renders nothing rather than a row that will vanish, which is what R4 asks for. The cache is keyed by
the word, so the post-edit range rebase (`rebase_spellcheck_cache_after_edit`) cannot invalidate it —
words do not change when text is inserted elsewhere.

### D13 — The cache is a plain map with a generation-stamped negative entry

R4's "cheap cache". `HashMap<String, Arc<[String]>>` keyed by the lowercased word; an empty `Arc` is
the negative entry and is a hit, not a miss, so a word with no corrections is not re-asked. Bounded by
a simple size cap with the whole map dropped when it is exceeded — a spell-check cache has no useful
recency ordering, and an LRU would be more machinery than the win justifies.

---

## 4. Execution log

| Step | Status | Evidence |
| --- | --- | --- |
| Reconnaissance (§1) | DONE | this doc |
| T1 rail → bottom bar | DONE | `render_activity_rail` strip; bar is a root sibling; `RAIL_WIDTH` gone |
| T2 vault selector → top | DONE | `top_vault_selector`; folder button and sidebar footer deleted |
| T3 sidebar below the topbar | DONE | tab strip into the editor column; spacer gone |
| T4 spotlight | DONE | busy glyph, `match_count` badge, three-character floor, name highlight |
| T5 spelling count | DONE | `SpellcheckScan { ranges, suggestions }`; cache read before the menu is sized |
| T6 guards + probe | DONE | 20 new guards; second-pass probe `27/27`; third-pass probe `22/22`; full list `86/86` after repair |
| T7 gate + docs + archive | DONE | audit `PASS=761 FAIL=0`; fmt/clippy clean; tests `594 passed / 0 failed`; ADR-0054/0055 + handbook 35.41/35.42 + report |
| T8 the five corrections | DONE | C1–C5 above; ADR-0055 and handbook 35.42 |
| T9 the four third-pass corrections | DONE | C6–C9 above; ADR-0055 §12–§15 and handbook 35.42 |
| T10 the three fourth-pass corrections | DONE | C10–C12 above; ADR-0055 §16–§19 and handbook 35.42; probe `31/31` |
| T11 the launch crash fix | DONE | C13 below; the outline is built lazily; guard PY55W extended, probe `33/33`; app verified to stay up |

---

## 5. Guard impact — the guards this iteration must change

The audit's guards are the current statement of the invariants, so a rule change has to land there
too. These are the ones that pin something this iteration deliberately moves:

| Guard | Pins today | Becomes |
| --- | --- | --- |
| `sidebar renderer owns activity rail and tree as one shell` (**407**) | `render_sidebar` contains `RAIL_WIDTH` and `render_tree(cx)` | the sidebar renderer owns the panel only; the **status bar** owns the rail |
| `Iteration 31 Activity Rail still separates persisted System and Community ordering` (**1302**) | `gq -A45 "fn render_sidebar" \| grep -q "BORDER.with_alpha(0.35)"` | the divider is a one-pixel vertical rule in the rail renderer |
| `Iteration 34 preserves legacy Tree rail order and renders insertion feedback` (**1471**) | `style.border_t_1().border_color(TEXT)` | `border_l_1` — a horizontal rail inserts to the left |
| the right-pane layout guard (**~2813**) | `window.index("when_some(status, \|column, status\| column.child(status))")` then the right pane within 2000 chars | the bar is a sibling of the body row at the root, and the sidebar/right pane are inside the body row |
| `Iteration 26 status bar reports …` (**1250**) | `gq -A40 "fn render_status" \| grep -q "Selected: {count}"` | still true **iff** the rail is built in its own function, so `render_status` stays under 40 lines to that assertion |

New guards this iteration must add: the rail is horizontal and lives in the bar; the bar is a root
sibling; the sidebar renderer has no rail; the search button opens the palette; the spotlight spinner
reads `search_in_flight`; the three-character floor; the match-count badge; the name highlight; the
spelling cache is read before the menu is sized and never renders a pending row.

### What actually landed

All of the above, plus the corrections: the bar carries no index readout and its readouts are right-aligned;
the plugin modes are capped and the surplus lives behind one arrow; the expand/collapse control shows the
direction it will take; the vault switcher name filter is the menu header, not its footer; the sidebar name
filter is a real field over the names on screen. The Iteration 30 rail guard was repointed from
`plugin_rail_commands` to `inline_plugins` (the split's own variable) and the Iteration 31 guard kept its
`ordered_activity_rail_*` assertions. The third pass added five more: the sidebar filter row is the tab bar's
height and its clear control rides inside the field; the plugin command chooser is bounded by the window and
paints no scrim; the chooser is a dialog over a live workspace and owns the keyboard while it is open; a find
hit is centred and only scrolls when it is off screen; the find counter is a narrow right-aligned block hung
off the bar and reads as a sentence. The fourth pass added two more and repointed two: **PY55V** (a command
card is never the child that gives way) and **PY55W** (a find outline is drawn in the layout that holds the
range); **PY55T** was renamed to "a find hit is centred on its own row…" and now asserts the byte-based
request and the row-offset helpers, and **PY54J** dropped its `line_start_for_offset` assertions (the
function is deleted) and gained `a_rows_visible_text_never_contains_a_line_ending`. The launch-crash fix
(C13) then added two assertions to **PY55W** (the layout is read at paint time, not while the row is built)
without changing the guard count. Total: **763 guards**, all passing.

---

## 6. Design decisions — the corrections (C-numbers)

### C1 — The filter is a view of the projection, not a term in the cache key

The tree projection is cached because it is expensive to order; keying the cache on the query as well would
throw the cached tree away on the first keystroke, which is the cost the cache exists to avoid. So the
filter is applied **on top of** the cached rows, and the cache is rebuilt only on its ordinary conditions.
The projection for a filter is taken with every folder open — a filter that honoured the collapsed state
would hide the exact match it exists to rescue — and one reverse pre-order pass keeps a match's ancestors
so the match still has a path back to the root. A folder kept only by its own name shows no children.

### C2 — The overflow is derived, not stored

Only `activity_rail_plugin_overflow_open: bool` is state. The popup recomputes its entries every render from
the same `split_activity_rail_plugins` call the rail uses, so an entry is inline or in the popup and never
both, and uninstalling a plugin simply drops it from whichever list it was in. The 16 cap is the safety
bound (the user's stated maximum install count); the 8/arrow boundary is the display rule.

### C3 — A readout is not an event log

`IndexFinished` calls `show_notice` (the TTL channel that floats over the content) instead of parking a
permanent number in the bar. The strip is `.justify_end()` so the space right of the mode icons stays empty.

### C4 — The rail paints no ground; the bar owns it

`BG_RAIL` is deleted from `shell.rs`. The theme role `ThemeColorRole::RailBackground` is deliberately kept so
a theme that names it is not broken; the shell simply has no surface left that reads it. The bar's single
ground is `BG_TAB`.

### C5 — A toggling control draws the direction it will take

`collapse_tree_button` reads `any_expanded` and paints `COLLAPSE_ALL` (chevrons facing each other) or
`EXPAND_ALL` (chevrons pointing away). Two new SVGs registered in `assets.rs` and declared in `icons.rs`;
the old `COLLAPSE` constant is deleted because a glyph that means "collapse" in one state and "expand" in
the other lies in one of them.

### C6 — Claiming the keyboard means clearing the other claimants

Four surfaces want the platform input session and exactly one may hold it. `focus_sidebar_filter` clears the
search, find and vault-switcher bits; every other surface clears `sidebar_filter.focused` in return; the
editor's platform-input gate excludes the filter so a keystroke typed into it cannot reach the editor.

---

## 6b. Design decisions — the third-pass corrections (C7–C10)

### C7 — The filter row is the tab bar's height, and the `×` lives inside the field

`SIDEBAR_FILTER_HEIGHT = TABBAR_HEIGHT` — the row that meets the tab strip must be the strip's height or the
sidebar's top edge steps in under it. The row draws **no** bottom rule (a divider under it separated the field
from the list it filters, not from the chrome above it), and the field pads on the **left only** so it reaches
the panel edge instead of stopping short for a control that is not there. The clear control is painted
absolutely inside the field **last** (after the input handler, so it is what the pointer meets), claimed by the
same `!query.is_empty()` condition that reserves its slot, and it is **not** `.invisible()` — an unpainted
control that still claims layout space was the defect. Empty field: whole width. One character: reflow by
exactly the control's box.

### C8 — The chooser is bounded by the window and paints no fill

`max_h(relative(1.0))` on an overlay padded `p(px(12.0))` is "the window less one margin", and it is the
overlay's own box that the percentage resolves against, which is why the margin lives on the overlay and not
on the dialog as `mx`/`my`. `relative(0.85)` was the defect: 0.85 of a 330 px window is 280.5 px against ~298
px of header-plus-two-cards, so the last card was clipped. The grey scrim is gone because it was never a
decision — the picker had been folded into the iteration-21 "do not build fully occluded surfaces" skip, so the
skip was the only thing painting anything behind it. The skip is now the full-pane transform preview only; the
workspace is built behind the chooser, the overlay still occludes the pointer, and the two leaks opening
introduces are closed (the editor's platform-input gate and the root key handler both defer to the chooser).

### C9 — A find hit is centred, and the viewport moves only when the hit is off screen

The editor's ordinary scroll puts a line against the top edge — wrong for a search result. The hit is queued as
`EditorScrollRequest { source_line, centred: true }`, the same animation path every editor scroll takes (so no
tween is started inside a render), and lands centred by scrolling to the top and then pulling up by half the
**measured** viewport (`scroll_by(px(-half_viewport))`, which the list clamps at the document start, keeping a
hit near the top of a note on screen). `editor_source_line_is_on_screen` — a hit test of the block's measured
bounds against the viewport on screen now — skips the scroll entirely when the block is already visible, so the
canvas is not nudged on every tick. The centred request has its own field
(`pending_centred_scroll_source_line`) so the two kinds of scroll never share one slot.

### C10 — The counter is an attachment to the bar

As a row across the bottom of the bar it read as a third field and made the bar tall enough to cover a line of
the note it reported on. It is now a sibling of the bar in a positioned wrapper (`find-in-file-block`,
`items_end`) hung off the bar's bottom-right corner, so the bar shrinks by the row it vacated. The block is its
own surface (`BG_TAB`, `rounded_md`) and only as wide as the wider of its two readings (sized by an invisible
copy of both, so a message replacing the count does not resize it). `find_count_label` reads `1 of 72 matches`
— a sentence, not `1/72` — with `No matches` at a fainter alpha.

---

## 6c. Design decisions — the fourth-pass corrections (C11–C12)

### C11 — A command card is never the child that gives way

The chooser's bound (C8) is the window, so *something* must yield when the content is taller than the cap, and
with the default `flex_shrink: 1` the thing that yielded was the card: the second card of a two-command plugin
measured **50.5 px against the first card's 68.5 px**. It was not clipped — it had shrunk, which is why the
bound-widening of C8 could not fix it. The card is now `flex_none()`, so its height is its content; the scroll
viewport is the only child that may shrink, and it shrinks only when the window genuinely cannot hold the list.
The fixed chrome is one step tighter (`p_4` + `gap_3` + the card's `py_2`, measured to reclaim 32 px against the
17.5 px the content overflowed), so the content *fits* the cap (234 px in a 248.5 px box) rather than the cap
trimming the content.

### C12 — A find outline is drawn in the layout that holds the range

Three mechanisms, one pipeline:

1. **The outline was built only on the unsplit render path**, so every row whose Markdown marker hangs (a list
   item, an indented row) was shaped as two layouts and got **no outline**. One builder,
   `find_match_outline_overlay(layout, visible_offset, ranges, active)`, is now called for the prefix layout at
   offset 0 and the body layout at the prefix byte, both from the same row-relative range set; each overlay
   clamps a range to its own span, so the half that holds it draws it.
2. **The range was rebased on a line start the caller passed as a string.** `line_start_for_offset` was the
   identity on a one-layout row and wrong on a two-layout one, so `range_row_rects` lost its `text` parameter
   and now states the rule it depends on — the range is in the layout's own byte space — asserted by
   `a_rows_visible_text_never_contains_a_line_ending` over all three projections.
3. **A collapsed run answered with its label for any match that merely touched it.** A collapsed run draws one
   visible token for a whole source range, so `visible_ranges` now answers with the label only when the match
   covers the whole token — which is how a `#` or `•` came to be outlined on its own.

### C12b — A centred hit is centred on its row, not its block

C9's half-viewport rule placed the **block's first row** in the middle; a soft-wrapped line is several rows, so
a hit on the third landed low ("some are centred correctly" was exactly the unwrapped ones). The request now
carries the hit's **byte** (`pending_centred_scroll_offset`) as well as the line the tween interpolates, and the
pull-up is shortened by the row's offset inside its block — the difference of two measurements from **one
captured snapshot** (the row's y from `spoken_row_extent`, the block's top from the editor's kept geometry),
which makes it **scroll-invariant**. The byte resolves to its block through the projection, never through
`EditorAdapter::source` (that accessor materialises the whole rope and this runs once per tween frame). Anything
it cannot measure answers zero, i.e. the plain half-viewport rule.

---

## 6d. Design decision — the launch crash (C13)

### C13 — A layout is read when it is shaped, not when it is built

`find_match_outline_overlay` asked `EditorTextLayout::len()` at **build** time, and `TextLayout::len` unwraps
the *shaped* inner, which does not exist until `prepaint` — one phase after `render`. The first editor block
therefore panicked (`called Option::unwrap() on a None value` in `gpui::elements::text`), and since a
hanging-prefix row is outlined through **two** layouts the panic was reached on the very first block: the app
opened and closed immediately. The crash report reads as a deep recursion and it is one — the panic unwinding
back through GPUI's recursive `prepaint`/`layout_items` stack — which is why it was first taken for a stack
overflow.

The overlay now asks the one question that does not need the layout — *are there any ranges at all* — at build
time, and resolves the span, the clamp and the row rectangles inside the paint closure, where the layout is
shaped. That is exactly where `range_row_rects` already read it on the unsplit path before this iteration, which
is why no unit test saw the regression: it needs a real window, a real `prepaint`, and a block.

Reproduction was the lever: the built binary run against the vault that crashed it
(`/Users/user/Desktop/1212`) aborted in ~1.4 s with the panic at `window.rs:34659`; after the fix the window
stays up. Guard PY55W gained two assertions (the empty-range check is the only build-time decision;
`layout.len()` must appear after the paint closure opens) and the probe list gained two cases → `33/33`.
