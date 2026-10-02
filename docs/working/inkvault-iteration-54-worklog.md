# Iteration 54 — working doc (reconnaissance map + requirements + plan + execution log)

**Date:** 2026-10-02
**Baseline:** commit `ad6a8eb` (`fix(read-aloud): add mp3 cuts and fix tab labels`), audit PASS=721 FAIL=0.
**This doc is my context-compression survival kit.** Update the status column as work lands. Do not
delete finished items — mark them done with the evidence.

---

## 0. The report, verbatim (four field requests)

### R1 — the regex error inflates the find bar

> В окошко поиска по файла если ошибка в regex - сообщение раздувается раздувая окошко поиска по
> файлу. Нужно доработать - убрать это сообщение (хотя бы закоментим), а когда regex включена и
> неверный синтаксис то иконку regex включения просто делаем красной - а если изменится на
> нормальное то обычной синей становится если включена (а белое обычное когда выключено).
> Для отладки временно можно ... если regex не распознан - можно показывать попап всплывающий
> системный с ошибкой в синтаксисе.

### R2 — real regex capture-group replacement

> Также проверить и доработать нормальный полноценный механизм замены — замену regex что
> организована: то что в скобочках, то по всем правилам regex могло копироваться при нажатии
> заменить и вставляться/подставляться по `$1` `$2` и т.п. — с правильным уровнем вложенности.

### R3 — a width-state toggle button on the left

> На левой кнопке добавить иконку, какая будет управлять состоянием ширины окошка поиска — во всю
> ширину редактора её сделать (влево) и вернуть к стандартной ширине (вправо) — отцентровано по
> вертикали, сама иконка маленькая.

### R4 — bring the find/replace bar up to Sublime Text level

> - иконки regex/полное слово/регистр — перенести слева от поля поиска, и чуть поближе друг к другу
> - нужно отключить автоматический переход к найденному; автоматическая работает только подсветка
>   найденного жёлтым у нас
> - чтобы перейти к найденному, справа от поля ввода добавляем кнопку **Find** текстом. Она по сути
>   дублирует кнопку-иконку поиска «вниз», за исключением того что имеет циклический эффект (если
>   найдено последнее и нажато Find — переходит к начальному пункту, в то время как «вниз» и
>   «заменить и вниз» не могут перейти далее — а если нажаты «вниз» или «заменить и вниз» и внизу,
>   то показывать всплывашку, что достигли низа, нажмите Find чтобы перейти к первому
> - ширина одна, уметь растягиваться до ширины экрана если широкое окно, просто не меньше
>   определённого абсолютного значения — ограничитель — имея ширину минимальную
> - иконка включения режима расширенного (замены) сделать иконкой кастомной подходящей (сейчас
>   стрелка вниз просто)
> - в расширенном режиме (со второй видимой строкой) ровно под иконками вверх/вниз кастомные иконки
>   добавить замены (иконки «заменить и перейти вверх» и «заменить и перейти вниз»)
> - сколько найдено из скольки — перенести в нижнюю невысокую строку, какая будет внизу окна поиска,
>   и в обычном и в расширенном режиме — невысокая, но во всю ширину этого блока поиска, с фоном как
>   у него — единый блок, просто текст «сколько из скольки найдено» видим. Если не найдено ничего,
>   то счётчик 1/20 → 0/0 как сейчас, но теперь становится бледным и еле видным
> - в поле ввода поиска по файлу символы открытия и закрытия (скобочки — обычные `()` и квадратные
>   `[]`, и что там в regex ещё) делаем чуть более бледного цвета
> - и вообще подумать, как грамотно организовать это, чтобы отличный удобный поиск и замену иметь,
>   не уступающий по удобству Sublime Text

---

## 0.1 The second pass, verbatim (the user's `search.png` review)

Pass 1 shipped and was rejected as "кривовато" with a screenshot. Six numbered items; they are tracked in
§2.5 and answered in §3.7–§3.12.

> поулоучилось мненго кривовавато - см search.png в корне / что заметилои и что надо / 1 /
> - не одинаковое размеры и располодени инпутов ("заменить" текст должен быть под тем что ищем и
>   идентичные размеры), а такде заменить и кследующему/предыдщушем по высоте не назодятся с
>   следующий/предыдущий
> - стрелка развернуть во всю ширину - не по середине окна а вверху, а должен буть тут шеврон влева-вправо
>   а не стрелка и поменьше, но высота области полная во всесь блок , но узкая - подумай как лучше
> - Небольшой арефакт (и раньше был) - курсор каретки мигабщий сдвигает текст плейсхолжера - починииь
> - нижнее поле (шже сколько из сокльки найдено, сделать поменьше повысоте (меньше отступы от текста;
>   выровня ть надо не по левому краю а по правому; а также превратить в полосу эвентов (ошибки о regex
>   или что уперлись в край - писать там, изменяя текст и евент пропадае тчерез 5 секунд, сотавляя
>   матчингу сектчику) - куда писать локланыйе поиск-события а не в общие всплывашки
> - кнопки-иконки спрпава от инпута ты сделал побольше, а слева наоборот не оставил - нужно наоборот
>   слева (переклбчатели редимов) слегка поджать размер а справа чуть поболше иконки (так как чаще на
>   них кликаем).
> - долно быть так: Find - иконка вниз, иконка вверх; ровно под ними (выровнены в сеточном режиме по
>   максимальнйо ширине элемнетов) Replace - иконка замен-низ, иконка замен-верх; правее во второй
>   строке replace all (визуально ровно под кнопками крестика и включения режима поиска должны быть).
>   в однострочном редиме надо чтобы иконки упрадвления режимом (regex и т.п.) быть слева от поля
>   ввода, а срелка-шеврон полной ширины узкая очень; в двухстрочном полном режиме - на первой строке
>   регистр и regex иконки, а иконка полного слова переехдает вниз и должно быть ровно под иконкой
>   учета регистра / 2 / Подсветка найденных - сделать как в Sublime text контуром, с прозрачным
>   фоном, и единым внешним для блока найденного. Только текущий активный блок на чем фокус-поиск и
>   ожидает действие по сути - только он желтый / У блоков поиска минимальное скругление углов
>   добавить в 1-2 пикселя как в sublime text / 3 / Мы на макос закрыли по крестику приложение, оно
>   осталось в нижней панели (верно), снова жмем на него - окно не открывается (не верно). Нудно
>   доработать верно, убрав баги открытия/закрытия на всех платформах / --- / реализуй все это в
>   рамках текущей 54 йитерации, имзенения идоррабаотавви доки дорабаотв в конце после проверки

---

## 0.2 The third pass, verbatim (the user's second review)

Eight corrections, raised after running the second-pass build. Nothing here is a new feature: seven are
polish on surfaces the first two passes created, and one — the wrapped-match outline — is a wrong answer
rather than a matter of taste.

> каретка когда видна все также визуально сдвигает текст плейсхолдера на пару пикселей — не должно
> такого быть

> вид внизу сколько из скольки найдено нужно выровнять по левому краю а не по правому

> оповещения снизу и сколько найдено — более серым/бледным текстом пишем. время таймера эвентов
> поиска внизу панели уменьшаем с 5 до 3х секунд. желательно с fade переключением между счетчиком и
> евентом

> боковая кнопка расширения все также не выровнена по высоте блока (находится вверху а не в середине).
> и сейчас шевроны двойные а должны быть шеврон влево чтобы расширить, а шеврон вправо чтобы уменьшить
> ширину

> немного модифицируем действия find и replace написанные текстом — они не должны переключение-скрол к
> следующему проводить а просто заменять и оставаться, внизу в евентах поискового блока пишем заменено
> X символов на Y символов. скроллами должны заниматься кнопки наши. find нажатие переходит к
> следующему если мы старый изменили и теперь не находит

> regex нужна полная реализация (сейчас не находит области типа ^слово (где ^ — начало строки)). изучи
> в интернете все правила и верное использование rust библиотек и дореализовать

> давай реализуем подсветку regex активных элементов — например в regex ^.[]() и всё иное должны быть
> бледными как скобки сейчас, но если мы ставим перед этим символом экран \ то становятся обычным
> цветом а экран \ становится системным бледным — проработай эти кейсы и стейты по всему regex

> подсветка блоков не до конца верно работает — например длинная строка перенесена визуально на 4
> строки а мы вводим `.*` — то есть все символы в строке — у нас неверно блок выделяется — только
> визуально первая строка, а на второй строке из четырех неверно вообще выделение — пустое поле справа
> от второй строки выделяется, а должны быть выделены контуром найденного все 4 визуальные строки так
> как это одна текстовая строка и подходит под `.*`

---

## 1. Repo map — where everything actually lives

### The find-in-file feature (the whole surface this iteration touches)

| Concern | File | Lines / symbol |
| --- | --- | --- |
| Match engine + worker thread | `crates/app/src/find_in_file.rs` | `FindWorker::spawn`, `find_matches`, `has_word_boundaries`, `MAX_FIND_MATCHES = 20_000` |
| Find request/result types | `crates/app/src/find_in_file.rs` | `FindRequest`, `FindResult` |
| Find state (query, options, ranges, carets, error) | `crates/app/src/models/find_state.rs` | `FindState`, `FindOptions`, `FindField`, `floor_char_boundary` & friends |
| Bar actions (open/close/navigate/replace) | `crates/app/src/ui/window.rs` | `open_find_in_file` 13258, `open_find_replace` 13269, `toggle_find_replace_row` 13280, `close_find_in_file` 13288, `find_query_mutated` 13302, `handle_find_key` 13311, `replace_active_find_match` 13375, `replace_all_find_matches` 13386, `apply_find_replacement` 13412, `set_find_options` 13544, `maybe_dispatch_find` 13556, `apply_find_result` 13591, `clear_find_results` 13638, `navigate_find_match` 13651, `scroll_to_active_find_match` 13666 |
| Bar UI (fields, buttons, rows) | `crates/app/src/ui/window.rs` | `render_find_field` 24470, `render_find_in_file` 24571 |
| Bar call site (inside the editor body) | `crates/app/src/ui/window.rs` | 24327–24335 (`base_right` = minimap-aware right inset) |
| Pointer hit-test for the fields | `crates/app/src/ui/window.rs` | `find_input_byte_for_point` 24376, `begin_find_field_pointer` 24410, `update_find_field_drag` 24440, `find_field_slot` 261 |
| Field bounds storage | `crates/app/src/ui/window.rs` | `find_input_bounds: Rc<RefCell<[Option<Bounds>; 2]>>` 5225 |
| Editor highlight of matches | `crates/app/src/ui/window.rs` | 30124–30145 (builds `search_matches`), passed as `BlockDecorations` 30274 |
| Highlight painting | `crates/app/src/ui/editor_block.rs` | `BlockDecorations` 16, `search_matches: Arc<[Range<SourceOffset>]>` 20, painted with `SEARCH_MATCH_BG` at 558 |
| Toast / transient notice | `crates/app/src/ui/window.rs` | `show_notice` 5970, `render_notice` 29176, `TransientNotice` in `models/app_model.rs` |
| Semantic colours | `crates/app/src/ui/shell.rs` | `LINK`, `ACCENT`, `ERROR`, `TEXT_MUTED`, `ICON_MUTED`, `BG_TAB`, `BG_SELECTED`, `BG_HOVER`, `BORDER`, `BG_ROOT`, `EDITOR_SELECTION_BG`, `SEARCH_MATCH_BG` |
| Colour roles / palettes | `crates/app/src/theme/mod.rs` (enum + `color()` + test list), `crates/app/src/theme/model.rs` (`ThemeColors` struct + `classic_dark()` + `light()`) | |
| Icon constants | `crates/app/src/ui/icons.rs` (`ALL` array is a test-only whitelist check) | |
| Icon assets | `crates/app/assets/icons/*.svg` | `assets.rs` has a **whitelist** — a path not registered paints nothing |
| Key bindings | `crates/app/src/keymap.rs` | `cmd-f`/`ctrl-f` → `FindInFile`; `cmd-alt-f`/`ctrl-alt-f` → `ToggleFindReplace` |
| Actions | `crates/app/src/commands.rs` | `FindInFile`, `ToggleFindReplace` |

### Guards that pin this surface today (must not silently rot)

- `source-audit.sh:545` — "file find has bounded worker and stale revision guards"
  (`MAX_FIND_MATCHES`, thread name, `apply_find_result` reads `revision`).
- `source-audit.sh:546` — "file find exposes case word regex next previous and close controls"
  asserts the **ids** `find-case`, `find-word`, `find-regex`, `find-previous`, `find-next`, `find-close`.
  → **Keep every one of these ids.**
- `source-audit.sh:547` — `Cmd/Ctrl+F` binding.
- `source-audit.sh:1845` — find paste routed to the focused field (`find_accepts_platform_input`).
- `source-audit.sh:1907` — **"Iteration 49 the find bar only moves the viewport when the query asks for
  it"**. Asserts `pub navigate_on_result: bool`, `navigate_on_result: false,`, the exact
  `let navigate = std::mem::take(&mut self.find.navigate_on_result);` line, and that the `else` branch
  contains no `scroll_to`. **R4 reverses this rule** (a query edit must now NOT move the viewport), so
  this guard must be rewritten to the new invariant — see §3.1.
- `source-audit.sh:1932` — the UTF-16 selection model (`query_anchor`, `replace_anchor`, …).
- `source-audit.sh:1987` — editing chords follow the focused search field.

### History that constrains the design

- **ADR-0041** (iter 48) added the replace row, the focus model and the paste routing.
- **ADR-0042** (iter 49) §1 established *"the find bar only moves the viewport when the query asks for
  it"* — i.e. a query edit **does** scroll. R4 reverses exactly this. → new ADR with `Supersedes:`.
- ADR-0041 §1 also states, in code comments at `replace_active_find_match`:
  *"The replacement is inserted literally, never as a regex expansion: `$1` in the replacement field is
  text a writer typed, not a capture reference, and this bar has no capture UI to explain the
  difference."* → **R2 reverses this too.** Same new ADR covers it.

### Build / verify facts

- `just` and `cargo` are **not** on the agent PATH. Export
  `/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin` first.
- `just` is not installed at all → run the underlying commands directly.
- The gate is four commands: `bash ./scripts/source-audit.sh`, `cargo clippy --workspace --all-targets
  --locked -- -D warnings`, `cargo fmt --all --check`, `cargo test --workspace --locked`.
- `target/` had only `release` + `flycheck0` at the start of this iteration → the first debug build is
  cold and slow.
- `cargo deny` is not installed → report `not-run`.
- New icons must be added to `icons.rs` **and** the `assets.rs` whitelist, or they paint nothing.

---

## 2. Status board

Legend: ☐ not started · ◐ in progress · ☑ done (with evidence) · ⊘ deliberately dropped (with reason)

### R1 — regex error must not inflate the bar
| # | Item | Status |
| --- | --- | --- |
| 1.1 | Remove the `Regex: <error>` text from the bar's query row | ☑ `render_find_in_file` no longer formats the error into any label |
| 1.2 | Regex toggle icon: red when `options.regex && error.is_some()` | ☑ `regex_error` → `ERROR` |
| 1.3 | Regex toggle icon: blue (`LINK`) when on + valid, muted when off | ☑ |
| 1.4 | Surface the syntax error without widening the bar | ☑ `apply_find_result` → `show_find_event` (pass 2 moved it from the window notice to the bar's own strip), deduped by `FindState::reported_error` |

### R2 — regex capture-group replacement
| # | Item | Status |
| --- | --- | --- |
| 2.1 | Share one regex builder between matching and replacement | ☑ `build_find_regex`; `find_matches` now calls it |
| 2.2 | `$1`/`$2`/`${name}`/`$$`/`$0` expansion on a single replace, regex mode only | ☑ `expand_replacement` via `Captures::expand` |
| 2.3 | Same expansion for Replace All | ☑ `replacement_edits` maps every range |
| 2.4 | Literal (non-regex) mode stays literal | ☑ early return in `replacement_edits` |
| 2.5 | Fall back to the literal replacement when a range is not a match of the rebuilt regex | ☑ span-equality check in `expand_replacement` |
| 2.6 | Unit tests: nested groups, named groups, `$$`, missing group, non-regex literal `$1` | ☑ 7 tests in `find_in_file.rs` |

### R3 — width-state toggle on the left
| # | Item | Status |
| --- | --- | --- |
| 3.1 | `FindState` gains the width mode; default = standard | ☑ `FindBarWidth`, `FindState::width` |
| 3.2 | Small control, far left of the bar | ☑ `find-width-toggle`; **pass 2**: a narrow full-height gutter rather than a square button, chevron inset from the top (§5.3) |
| 3.3 | Standard width = a fixed comfortable width, independent of content | ☑ `FIND_BAR_STANDARD_WIDTH = 560` |
| 3.4 | Full width = spans the editor, never below `MIN` | ☑ `.left(inset).right(right).min_w(MIN)` |
| 3.5 | Two custom SVGs: widen / narrow, registered | ☑ `find-widen.svg`, `find-narrow.svg`; **pass 2**: redrawn as outward/inward chevron pairs, not arrows |

### R4 — Sublime-level bar
| # | Item | Status |
| --- | --- | --- |
| 4.1 | `Aa` / `W` / `.*` move to the **left** of the query field, tighter gap | ☑ `FIND_BAR_OPTION_GAP = 2` |
| 4.2 | A query edit highlights but never scrolls (replaces ADR-0042 §1) | ☑ `anchor_on_result` vs `reveal_on_result` |
| 4.3 | `Find` text button right of the query field; cycles | ☑ `reveal_find_match` |
| 4.4 | `↓` / `replace ↓` clamp at the end + notice | ☑ `navigate_find_match` / `..._and_navigate` |
| 4.5 | `↑` clamps at the start + notice | ☑ |
| 4.6 | Custom replace-mode toggle icon | ☑ `find-replace-toggle.svg` |
| 4.7 | Replace row: `replace ↑` / `replace ↓` aligned under `↑` / `↓` | ☑ shared `FIND_BAR_COLUMNS` + a Rust test; **pass 2**: seven columns with `All` spanning two (§5.1) |
| 4.8 | `X/Y` moves to a full-width bottom strip; `0/0` faint | ☑ `find-count` strip; **pass 2**: right-aligned, 12 px tall, and now the bar's event line (§5.2) |
| 4.9 | Bracket chars in the query field render dimmer (regex mode) | ☑ `find_field_text_run` + `StyledText` |
| 4.10 | Active match is visually distinct | ☑ new `ActiveSearchMatchBackground` role |

### Second pass — the six items from the user's `search.png` review
| # | Item | Status |
| --- | --- | --- |
| 5.1 | The two fields identical in size and position; `Replace`/`r↓`/`r↑` exactly under `Find`/`↓`/`↑`; `All` under `⇄ ×` | ☑ `FIND_BAR_COLUMNS: [f32; 7]`, `FIND_BAR_ALL_WIDTH`, field `flex_1` + `flex_none` everywhere else; test rewritten to resolve each row's field width from its own child list |
| 5.2 | The counter strip shorter, right-aligned, and turned into a find-local event line (5 s, then the counter returns) | ☑ `FindEvent`, `show_find_event`, `FIND_EVENT_TTL`, expiry in `tick`, `justify_end`, 12 px, 9 pt |
| 5.3 | The width control: chevron left/right, smaller, pinned to the top, full block height but narrow | ☑ `FIND_BAR_WIDEN_STRIP_WIDTH/_INSET`, `.flex_col().pt(...)`, chevron SVGs redrawn |
| 5.4 | Mode toggles slightly smaller, action controls slightly bigger | ☑ `FIND_BAR_OPTION_SIZE = 20`, `FIND_BAR_CONTROL_SIZE = 28` |
| 5.5 | Single-line: mode toggles left of the field, chevron strip very narrow. Two-line: row 1 = case + regex, `W` moves down under case | ☑ the option column splits per mode; `option_column` is one fixed width so `W` lands under `Aa` |
| 5.6 | The blinking caret must not shift the placeholder | ☑ the caret slot is keyed off `focused`, not off `show_caret` |
| 5.7 | Match highlighting as a Sublime-style outline: transparent fill, one outer stroke, 1–2 px corners, only the current match yellow | ☑ `SEARCH_MATCH_OUTLINE`, `range_row_rects`, `match_row_segments`, a dilated `outline()` quad in a `canvas` after the text child; `find_matches` is its own decoration field |
| 5.8 | Closing the window on macOS leaves the app in the Dock, and a Dock click must reopen it — on all platforms | ☑ `Application::on_reopen` → `bootstrap::reopen_main_window` → `open_main_window_with`; `cx.windows().is_empty()` guard. **Known limitation:** gpui 0.2.2 never invokes the callback on Linux or Windows, so the Dock/taskbar path is macOS-only at this layer (§3.12) |

### Third pass — the eight items from the second review (§0.2)
| # | Item | Status |
| --- | --- | --- |
| 6.1 | The caret must not shift the placeholder when it is visible | ☑ the slot is now **unconditional** — keying it off `focused` still moved the placeholder once, on the click that focused the field. Only the colour is conditional (§3.13) |
| 6.2 | The `found X of Y` counter left-aligned, not right | ☑ the strip is `relative` with two absolutely positioned left-edge layers; `justify_end` is gone |
| 6.3 | Counter and notices in a paler/greyer text | ☑ `FIND_STRIP_COUNTER_ALPHA` 0.65, `FIND_STRIP_EMPTY_ALPHA` 0.35, `FIND_STRIP_EVENT_ALPHA` 0.85; the info message is `TEXT_MUTED`, not `TEXT_CHROME` |
| 6.4 | Event timer 5 s → 3 s, with a fade between counter and event | ☑ `FIND_EVENT_TTL = 3 s`, `FIND_EVENT_FADE = 160 ms`, `FindState::event_fade` driven from `tick`, two layers whose alphas sum to one (§3.14) |
| 6.5 | The width control vertically centred, single chevrons (left = widen, right = narrow) | ☑ `.justify_center()` instead of `.pt(...)`; `FIND_BAR_WIDEN_STRIP_INSET` deleted; both SVGs redrawn as one chevron each, with a new guard |
| 6.6 | `Find`/`Replace` must not step or scroll; report `заменено X на Y` on the strip; the arrows do the stepping; `Find` lands on the next match after an edit | ☑ `reveal_find_match` no longer touches `active_index`; `replace_active_find_match` clears both intents; `apply_find_replacement` returns `replacement_summary(...)` — `Replaced 5 characters with 3` (§3.15) |
| 6.7 | Full regex: `^слово` (start of line) must match | ☑ `.multi_line(true)` in `build_find_regex`, with `dot_matches_new_line` and `crlf` deliberately off; 3 new tests (§3.16) |
| 6.8 | Shade the pattern's active elements, with `\` protecting the next character and taking the shading itself | ☑ `FIND_REGEX_METACHARACTERS` = `^ $ . * + ? ( ) [ ] { } \|`; `find_regex_shaded_ranges` consumes an escaped character (§3.17) |
| 6.9 | A wrapped match must be outlined on **every** visual row, not just the first | ☑ three coordinate bugs fixed: the range is rebased on its source line, the row's x is `bounds.left()` and not the unwrapped glyph x, and the top is the row's own y (§3.18) |

### Deliverables
| # | Item | Status |
| --- | --- | --- |
| D1 | `docs/adr/0050-iteration-54-*.md` | ☑ written |
| D2 | `docs/adr/README.md` — append ADR-0050 | ☑ |
| D3 | handbook amendment `35.37. Iteration 54` | ☑ |
| D4 | new guards in `scripts/source-audit.sh` (+ rewrite the Iteration 49 find-viewport guard) | ☑ 8 new guards + the rewritten one + the repaired tab-lock guard |
| D5 | guard probe proving the new guards are non-vacuous | ☑ `cases.iteration-54.json`, **49 cases → `non-vacuous 49/49`**, exit 0. First run was 44/49; five cases were re-aimed and two guards strengthened (§4/T6) |
| D6 | `docs/iteration_reports/inkvault-iteration-54-report.md` | ☑ updated for the second pass |
| D7 | four-command verification gate green | ☑ pass 2 (final): `PASS=738 FAIL=0`, clippy clean, fmt clean, **582 tests passed / 0 failed**, probe `49/49`. Pass 1 was `PASS=731 FAIL=0`, 581 tests |
| D8 | *(found by the gate, not asked for)* ADR-0051 + `35.38` + the tab-lock guard repair | ☑ |
| D9 | *(second pass)* ADR-0052 + `35.39` + PY54F rewritten + PY54D repaired + six new guards | ☑ |
| D10 | *(third pass)* ADR-0053 + `35.40` + four guards renamed, four rewritten, two strengthened, three added | ☑ 741 guards |
| D11 | *(third pass)* probe case list extended to the renamed and new guards | ☑ `cases.iteration-54.json`, **63 cases → `non-vacuous 63/63`**; the first run was 62/63 (§4/T9) |
| D12 | *(third pass)* four-command gate green again | ☑ `PASS=741 FAIL=0`, clippy clean, fmt clean, **587 tests / 0 failed**, probe `63/63` |
| D13 | *(found by the gate, not asked for)* a pre-existing guard that searched for the wrong pattern because a second shell parse ate its backticks | ☑ escaped; the audit is now silent (§4/T11, report §10) |

---

## 3. Design decisions (and why)

### 3.1 Two independent result flags instead of one `navigate_on_result`

`navigate_on_result` today conflates two questions: *re-anchor the index on the caret?* and *move the
viewport?* ADR-0042 §1 made a query edit answer **yes** to both. R4 wants **yes** to the first and **no**
to the second.

They are genuinely independent, and they can both be pending at once (type `foo`, then hit `Find`
before the worker answers). So: **two flags**, both consumed in `apply_find_result`.

- `anchor_on_result` — set by a query edit and by an option change. Re-anchors `active_index` to the
  first match at/after the caret. Never scrolls.
- `reveal_on_result` — set by `Find`, `↑`, `↓`, `replace ↑`, `replace ↓` and any replacement.
  Scrolls to `active_index`.

Composition in `apply_find_result`: anchor first, then clamp, then reveal. A document-revision
re-dispatch sets neither, so the viewport stays put — that is ADR-0042 §1's *other* half and it is kept.

### 3.2 The two rows are a grid, so `replace ↑/↓` can land under `↑/↓`

R4.7 asks for exact vertical alignment. A spacer cannot do it, because the query field is `flex_1` in
full-width mode and the replace field must stretch by exactly the same amount. A shared column template
is the only way two rows can be guaranteed to agree — the same argument the repo already made for
`wrapped_row_index`.

Columns: `[width] [options] [field] [Find] [↑] [↓] [mode] [close]`

| Row | width | options | field | Find | ↑ | ↓ | mode | close |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| query | toggle | Aa W .* | query | **Find** | ↑ | ↓ | replace-mode | × |
| replace | ∅ | ∅ | replace | Replace | replace ↑ | replace ↓ | All | ∅ |

`Replace` under `Find` keeps the two primary actions in one column; `All` sits under the mode toggle,
which is the other replace-scoped control. Both are still reachable by keyboard (`Enter` in the replace
field replaces the active match).

*Fallback if gpui's grid misbehaves in this bar:* keep the flex rows and give both rows a **fixed**
field width (drop `flex_1`), so the two rows cannot drift. Decide by trying the grid first.

### 3.3 Width model

- `FindBarWidth::{ Standard, Full }` on `FindState`, default `Standard`.
- `Standard`: the bar is `w(px(FIND_BAR_STANDARD_WIDTH * zoom))` — a fixed width, content-independent,
  so the counter strip and the grid columns are stable.
- `Full`: the bar is `.left(px(FIND_BAR_EDGE_INSET * zoom)).right(px(right))` — it spans the editor
  minus the minimap-aware right inset. `.min_w(px(FIND_BAR_MIN_WIDTH * zoom))` is the limiter R4 asks
  for: on a narrow window the bar stops shrinking at `MIN` rather than collapsing.
- `FIND_BAR_MIN_WIDTH` < `FIND_BAR_STANDARD_WIDTH`, so `Standard` is always satisfiable.

### 3.4 Capture-group replacement

`find_in_file.rs` gains:

- `build_find_regex(query, options) -> Result<Regex, String>` — the **single** place the query becomes a
  regex (literal escape vs raw, `case_insensitive`). `find_matches` is rewritten to call it, so matching
  and replacement cannot disagree about what a pattern means.
- `expand_replacement(regex, source, range, replacement) -> String` — `regex.captures_at(source,
  range.start)`; if the capture's span equals `range`, `Captures::expand` writes `$1`, `${name}`, `$$`;
  otherwise the replacement is inserted literally. The equality check is what keeps the expansion honest
  for a range that came from a *filtered* match set (whole-word) or from a stale revision.

Non-regex mode never calls `expand_replacement` — `$1` stays the two characters the user typed. That is
the behaviour ADR-0041 §1 chose deliberately, and the only part of it R2 changes is *regex mode*.

`Captures::expand` is the `regex` crate's own implementation of the substitution grammar, so nesting
(`$1` whose group itself contains `$2`-like text is *not* re-expanded — expansion is one pass over the
template, which is what every regex engine does) is correct by construction. A test pins that.

### 3.5 Dimming the bracket characters

`StyledText::with_highlights` is already used across this file (e.g. `inline_title_styled_text` 31015),
so the field's `head` / `selected` / `tail` become three `StyledText`s instead of three `div`s, each
carrying a highlight over its own bracket characters. This keeps the existing caret `div` and selection
`div` structure, and keeps whitespace inside one shaped text run (splitting into per-character `div`s
would risk collapsing a space).

**Conditioned on `options.regex`.** The dimming marks *regex metacharacters*; with regex off, `[` is a
literal `[` and dimming it would imply a meaning it does not have. Flagged in the report so it is easy
to change.

### 3.6 A distinct active match

R4.2 removes the only automatic cue for "which match am I on" (the scroll), and R4.8 moves the counter
to a quiet strip. Without a distinct active highlight, `↓` scrolls to a match the eye cannot pick out of
its neighbours.

So: `BlockDecorations` gains `active_search_match: Option<Range<SourceOffset>>`, painted with a **new
theme role** `ActiveSearchMatchBackground` (both palettes), not by borrowing `SEARCH_MATCH_BG` — the
same reasoning the `ReadAloudLineBackground` doc comment already records for why borrowing is wrong.
Populated only when the painted ranges are the *find* ranges, never for the sidebar search highlight.

*Scope guard:* if this turns out to need more than the decorations struct, the two call sites that build
`BlockDecorations`, and the two palettes, drop it to a follow-up rather than widening the iteration.

---

## 3b. Second-pass design decisions (and why)

Pass 1's decisions are above and stand except where noted. These are the six corrections.

### 3.7 The rows are a grid only if the trailing runs are reconciled

§3.2 said "one child per column on each row" and that is false: the query row has five children after the
field, the replace row four. The template is now **seven** columns and `All` is one child that spans the
last two — one gap wider than the columns it covers, which is exactly the difference in child *and* gap
counts. The test was rewritten to resolve each row's field width from its own child list, because the old
test encoded the false premise and therefore could not catch the drift it existed to catch.

The second half of the bug was `w_full()` on the field. gpui's `flex_shrink` defaults to `1.0`, so a
percentage-width field makes the row overflow by construction and the shrink lands on the fixed columns
too. The field is `flex_1` (`flex-basis: 0`) and every fixed column is `flex_none`.

### 3.8 The bar's own events belong on the bar

§3.3 of pass 1 sent the regex error to the window notice. That is the wrong surface: the notice is a toast
over the note being searched, and a regex error is a statement about the search. `FindEvent` lives on
`FindState`, is raised by `show_find_event`, and is expired by `tick()` — the same frame tick that already
drives the caret blink, so there is no second timer and no dismissal step. All five find-local messages
moved with it. The strip keeps `justify_end`, drops to 12 px, and shows the event in `ERROR` or
`TEXT_CHROME` until it expires, at which point the counter returns on its own.

### 3.9 An outline is geometry, so it is a quad and not a highlight

`HighlightStyle` has no border field. The match set is therefore painted by a `canvas` sibling placed
*after* the text child, from `EditorTextLayout::range_row_rects`. Three things make it honest:

- `match_row_segments` is a **pure function** over the wrap boundaries, so the row split is unit-testable
  without a shaped layout. The closing row comes from `end - 1`, not `end` — a range ending exactly on a
  wrap boundary ends on the row above it.
- The quad is **dilated by its own stroke width**, because gpui paints a border inside the bounds and the
  bounds are the text's own extent.
- `BlockDecorations::find_matches` is a **separate field** from `search_matches`. The Read Aloud chunk is
  appended to `search_matches` for the duration of playback, so sharing one field would have taken the
  chunk's fill away whenever the find bar was open. `find_matches` is also added to
  `editor_block_has_dynamic_decorations`, or a match-only row takes the cached static path and every
  outline on it vanishes.

### 3.10 A blink may change a colour and nothing else

The caret element was rendered only during the "on" phase, so the placeholder after it moved twice a
second. The slot is now reserved for as long as the field owns the keyboard (`focused`), and only the
background colour blinks. Keyed off `focused` rather than `show_caret` so an unfocused field still shows
its placeholder flush against the padding.

### 3.11 Pointer traffic decides control sizes

Steppers and close are 28 px because the pointer travels to them while searching; the mode toggles are
20 px because they are set once and left alone. The option column stays one fixed width on both rows even
though the rows carry different toggles, which is what puts `W` under `Aa` and starts both fields at the
same x.

### 3.12 One function answers "what does the app show when it has no window"

`open_main_window_with` is called by both the cold start's no-paths branch and `reopen_main_window`. That
is the whole point: a reopened vault must get the same instance lock, scan and session as a freshly
launched one, and in particular must re-acquire the `VaultInstanceLock` that closing the window dropped.
A reopen that reimplemented window creation would be a second place for the lock to be set up
differently. `--diagnostics` is a process-level `OnceLock` because the closure is registered before any
window exists but the window it recreates is created later.

*Known limitation, recorded rather than papered over:* gpui 0.2.2's Linux and Windows backends store the
`on_reopen` callback and never invoke it — there is no call site in either. So the Dock/taskbar-click path
is macOS-only at this layer. Registering the handler is the complete fix available here; a
platform-complete fix needs a gpui change. The handler still checks `cx.windows().is_empty()` itself,
because the "no windows" promise belongs to the backend.

---

## 3c. Third-pass design decisions (and why)

### 3.13 A caret whose *presence* is conditional is a caret that moves the text

§3.10 stopped at the blink. The user's report says the shift is still there, and it is — once per click
instead of twice a second, because the slot appeared the moment the field took focus and the placeholder
sits after the caret in the same flex row. The general statement is the one §3.10 was reaching for: *the
only condition a layout-positioned element may have is one on its paint.* The slot is now unconditional
and an unfocused field's placeholder sits one caret-width in — a constant offset, which is not a movement.

### 3.14 A readout is not a control

Three changes with one argument behind them. Left-aligned, because the row above starts at the left and a
right-aligned reading looked detached from what it reports on. Pale, because at control weight `3/20`
competed with the query it describes. And cross-faded, because an instantaneous swap between two strings
reads as a glitch rather than as a change.

The fade is driven from `tick` and not from the render: a render-driven fade animates at whatever rate the
view happens to repaint at, which is exactly when the strip is *not* moving. The message outlives its own
expiry by one fade, so the strip fades back to the counter instead of cutting to it. `show_find_event`
deliberately does not reset the fade, so a second message replaces the text in place rather than flashing
the counter back between the two.

### 3.15 `Find` shows, `Replace` replaces, the arrows move

The user's sentence has two halves and the second one is the interesting one: "find нажатие переходит к
следующему если мы старый изменили и теперь не находит". That behaviour is already what the bar does —
`apply_find_result` re-anchors the active match on the document caret whenever the query changes, so the
counter names a *different* match the moment the old one stops matching. So the implementation is a
control that does strictly less: `reveal_find_match` reveals the match the counter names and never touches
`active_index`. Nothing detects a stale match, because nothing has to.

`Replace` clears both result intents. Scrolling to the text just rewritten would move the note under the
writer's eyes; re-anchoring would make a second press replace a match they never saw. Because the replaced
match leaves the next match set and everything after it shifts down, the untouched index lands on the
*next* match by arithmetic — which is the behaviour wanted from "replace and stay", for free.

The report goes on the strip in characters, measured on the **pre-edit** source: the matched text is gone
by the time the message is read, so its length is the only evidence left. `apply_find_replacement` returns
the sentence rather than raising it, because the two steppers append which edge they ran into.

### 3.16 An option is turned on because it changes an answer the writer can see

`multi_line(true)`, and the three options beside it checked and left alone: `dot_matches_new_line` off
(because `.` not matching a line ending is what makes `.*` a line pattern), `crlf` off (because the
document source is normalised to `\n` on load, so it is a flag that changes nothing), `unicode` at its
default of on (because that is what makes `\w` and case-insensitive matching work on non-Latin text).
Checked against the crate's own documentation for 1.13.1 rather than from memory.

### 3.17 Shade what can be recognised locally

The escape is the one piece of regex syntax that can be recognised without understanding the pattern
around it, because it always consumes exactly the next character. Group matching cannot: a half-finished
group would make a real parser disagree with itself between two keystrokes, which is the ADR-0050 §8
argument and is unchanged. So the scan gains one character of lookahead and nothing else — `\.` shades the
backslash and leaves the full stop as text, and a trailing `\` is shaded because the next character typed
is the one it will apply to.

### 3.18 A rectangle over wrapped text is (left edge, the row's own y, the glyph difference, the line height)

The user's report is a wrong *answer*, not a matter of taste, and it has three causes stacked on top of
each other. The visible one: `range_row_rects` used `line.x_for_index(start)` — the x of that byte in the
**unwrapped** layout — as the row's left edge. For row 0 that is zero, so the first row was right; for
every continuation row it is the x of a byte that is off to the right of the visible row, so the outline
landed over the empty space past the text. The width was already the glyph difference, which is why the
boxes had the right size and the wrong place. This is the shape `spoken_row_extent` uses for the Read
Aloud band, and the reason is the same: gpui paints every wrapped row from `origin.x`.

Behind it, two more: the wrap boundaries are offsets into **one source line** (`shape_text` splits on `\n`
and shapes each line from its own text) while the match range is block-relative, so every match on a line
but the block's first was compared against the wrong bytes; and `bounds.top() + line_height * row` is the
row's top only for the block's first source line, because a block is several lines and any of them may
wrap. Both are fixed by construction rather than by care — `line_start_for_offset` rebases the range, and
`caret_position_for_index` gives the row's real y.

---

## 4. Execution log

- **T0** Reconnaissance done (files, guards, ADRs, theme, icons, build facts). This doc written.
- **T1** Pass 1 (R1–R4) landed and gated green: `PASS=731 FAIL=0`, clippy clean, fmt clean, 581 tests.
- **T2** User ran the packaged build and rejected the result as "кривовато", with `search.png`. Second
  pass opened inside the same iteration. The six numbered items are transcribed in §0.1 and tracked in
  §2.5. Nothing from pass 1 was reverted wholesale; what changed is recorded per item in §3.7–§3.12.
- **T3** Second-pass implementation landed (see §2.5 for the per-item evidence).
- **T4** Guard work: PY54F rewritten for the seven-column template; PY54D repaired to the event-strip
  invariant it now pins; PY54J/PY54K/PY54L/PY54M/PY54N/PY54G added. All eight bodies were run standalone
  against the tree before the full audit, so a failure would name its own assertion instead of costing a
  77-second run. The `body()` helper in every new guard was replaced with a version that also stops at a
  nested `    fn `, `    pub fn ` and a column-0 `}`: the old `rest.index("\n    fn ")` version silently
  ran past the end of a method whose neighbour is not a method, which is what made the first draft of
  PY54J assert against the whole `impl` block.
- **T5** Docs: ADR-0052 (supersedes three rules from ADR-0050), ADR index, handbook `35.39`, this doc,
  the iteration report, and the probe case list.
- **T6** Verification. `bash ./scripts/source-audit.sh` → **`PASS=738 FAIL=0`** (76 s), `cargo clippy
  --workspace --all-targets --locked -- -D warnings` clean, `cargo fmt --all --check` clean,
  `cargo test --workspace --locked` → **582 passed / 0 failed** (21 suites), guard probe → **`non-vacuous
  49/49`**, exit 0. The probe was run on its own, never concurrently with the audit, and its log was
  written to a file rather than piped through `tail` (which is how the pass-1 log was lost).

  The first probe run was **44/49**: five cases reported `VACUOUS`. All five were the *case's* fault, and
  they split into three distinct mistakes — worth keeping, because each is a different way a probe can
  lie:

  1. **The mutation only extended the asserted string.** Two cases did this. The icons case replaced
     `"icons/find-narrow.svg" =>` with `"icons/find-narrow.svg" => Some(None),` while the guard greps for
     the bare `icons/find-narrow.svg`; the ADR case appended ` (unlisted)` to a line the guard greps for
     `ADR-0052`. Both mutations *add* to the asserted text, so the grep still matched. Re-aimed to
     `icons/find-narrow.svg` → `icons/find-narrow-renamed.svg` (with `"all": true`, because the string
     occurs twice on that line: once as the match arm, once inside the `include_bytes!` path — mutating
     only the arm would have left the substring alive) and `[ADR-0052: ` → `[ADR-9052: `.
  2. **The case was filed under a construct the guard does not read.** The colour case changed the
     *value* (`rgba(0xc3ccd8a6)` → `rgba(0x1c2127ff)`) while the guard asserts the *declaration*
     `pub search_match_outline: Rgba,`. Re-aimed at the declaration.
  3. **The guard's assertion was weaker than the invariant it claimed.** Two of these, and they are the
     real find of the run:
     - PY54J asserted `"bounds.left()" in rects` with the message *"each wrapped row starts at the layout
       left edge"*, but the rule `range_row_rects`'s own doc comment states is `bounds.left() + x0` — the
       left edge **plus the in-row glyph offset**. Dropping `+ x0` (the mutation) is a real bug: a
       continuation row's outline would be drawn out past the empty space at the wrap point, which is
       exactly what the comment says the convention prevents. The assertion now names `bounds.left() + x0`.
     - PY54F asserted `".flex_1()" in body("render_find_field")` — but `render_find_field` contains a
       **second**, unrelated `.flex_1()` on the tail text run (line ~25041), so replacing the field's own
       `.flex_1()` with `.w_full()` left the assertion satisfied. This is the pass-1 bug (the field
       shrinking the fixed columns) surviving in the guard that was written to prevent it. The assertion
       now pins the field's chain, `.flex_1()\n            .min_w(rems(0.0 / 16.0))\n            .px_2()`.

  Both strengthened guards still pass on the clean tree — the probe's own first step (`BROKEN (fails on
  the clean tree)`) checks that, and no case reported it — and the full audit was re-run afterwards to
  confirm the two new assertions hold across all 738 guards.
- **T7** Third pass opened inside the same iteration, from the user's second review (§0.2). The eight
  items are tracked in §2.6 and the decisions behind them in §3.13–§3.18. Nothing from the first two
  passes was reverted wholesale.
- **T8** Third-pass implementation landed. Code: the unconditional caret slot; the cross-faded
  left-aligned pale strip; the centred single-chevron gutter; `Find`/`Replace` reduced to "show" and
  "replace"; `replacement_summary`; `multi_line`; the metacharacter + escape shading; and the three
  coordinate fixes in `range_row_rects`. Five new tests (587 total), all in source. Guards: four renamed,
  four rewritten, two strengthened, three added (740), plus one for the chevron direction (741). Docs:
  ADR-0053, the ADR index, handbook
  `35.40`, this doc, the report.
- **T9** Verification. `bash ./scripts/source-audit.sh` → **`PASS=740 FAIL=0`** (85 s), clippy clean,
  fmt clean, `cargo test --workspace --locked` → **587 passed / 0 failed** (21 suites), guard probe →
  **`non-vacuous 63/63`**.

  The first probe run was killed by a shell timeout at **exit 137 (SIGTERM)** with an empty log, which is
  the documented hazard: *a signal does not run a `finally`*, so the last mutation may be left on disk.
  The tree was checked before anything else — `find . -name "*.probebak"` (empty) and a re-check that all
  63 anchors still had `count == 1` (63/63) — and it was clean. The re-run writes with `python3 -u` so a
  partial log survives a kill.

  The second run was **62/63**, with one `VACUOUS` — and it was the seventh class from SKILL.md §5, the
  one this iteration had just added: `assert "justify_center()" in render` was satisfied by the *other*
  centred elements in the same function (the option toggles, the two text actions, `All`), so removing
  the gutter's own `.justify_center()` left the assertion passing. The assertion now pins the gutter's
  chain (`.flex_col()` / `.items_center()` / `.justify_center()`), which only that element has.

  A third audit run in the middle of this was **not trustworthy** and is not reported as one: a probe left
  running from the previous session was still mutating `window.rs` and `source-audit.sh` when this pass
  started. It was found with `pgrep -fl guard_probe` and waited out, because killing a probe mid-case can
  leave a mutation on disk. Two consecutive audits disagreed with each other before that — `FAIL=1` and
  `FAIL=2`, with *different* guards — and nothing about the tree was wrong: the tree was moving. **The
  lesson: check for a running probe before trusting any audit result.**
- **T10** The chevron guard was added (`find-widen` / `find-narrow` are one `<path>` each and point the way
  the edge moves), taking the audit to **741 guards**, and the final run is
  **`PASS=741 FAIL=0`** (79 s) with **zero stderr**.
- **T11** *(found by the gate, not asked for)* A **pre-existing** guard was passing for the wrong reason.
  Every audit run printed `bash: body: command not found` between two PASS lines. The guard
  *"search final-token body prefix is host generated and literal-safe"* passes its body through `bash -c`,
  so the body is parsed a second time — and on that pass the backticks in `gq -q "branch in \`body\`"`
  sit inside double quotes, where they **are** command substitution. The inner shell ran `body`, failed,
  substituted nothing, and the guard searched for `branch in ` instead of the literal text it names. It
  matched anyway (the comment is `/// branch in \`body\` as well as navigation fields…`), so it would
  have passed against any text containing `branch in `. Escaping the backticks fixed it; the guard still
  passes and the audit is silent. Reported as §10 of the report, next to §9's broken guard — the same
  failure mode reached a different way.
