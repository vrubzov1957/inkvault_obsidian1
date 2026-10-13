Теперь масштаб проблемы виден абсолютно точно. По этой карте AST:
* **Всего строк**: **41 947**
* **Главный виновник**: `impl WorkspaceWindow` занимает **27 978 строк** (66.7% файла, 669 методов).
* **Структура `WorkspaceWindow`**: **187 полей** на 393 строках (строки 6433–6825).
* **Монстр-функция**: `render_editor_block` — **937 строк**, **86 ветвлений**, вложенность **16 уровней** (строки 37232–38168).
* **Второе окно**: `impl SettingsWindow` — **2 227 строк** (строки 2855–5081).
* **Тесты внутри файла**: **2 391 строка** (3 модуля: `tests`, `iteration33`, `iteration27`).
* **Свободные функции (`fn`)**: **242 функции**, суммарно **6 568 строк**.

При таком объёме **категорически запрещено менять архитектуру и структуру данных на первом этапе**. Если одновременно начать менять типы и раскидывать код, borrow checker в связке с GPUI вызовет лавину из сотен несовместимых ссылок.

Ниже представлен **пошаговый хирургический план распила по точным номерам строк из вашего AST**.

---

### Шаг 1. Экстренная разгрузка: Вынос тестов и автономных окон
**Цель:** Срезать ~6 000 строк за 1 час без малейшего риска сломать сборку.

1. **Вынос тестов (минус 2 391 строка):**
   * Вырежьте модули `tests` (39556–41326), `iteration33_table_layout_tests` (41328–41492) и `iteration27_rename_tests` (41494–41947).
   * Создайте `crates/app/src/ui/window/tests/` (или вынесите в отдельный файл `crates/app/src/ui/window/tests.rs`).
   * В начале файла тестов достаточно сделать `use super::*;`.

2. **Вынос `LandingWindow` (минус ~665 строк):**
   * Строки **1896–2560**: структуры `LandingWindow`, `VaultManagerMenuState`, методы `impl LandingWindow` и `impl Render for LandingWindow`.
   * Перенесите в `crates/app/src/ui/landing_window.rs`.

3. **Вынос `SettingsWindow` (минус ~2 466 строк):**
   * Строки **2706–5188**: энумы `SettingsSection`, `FontSettingTarget`, структура `SettingsWindow`, `impl SettingsWindow`, `impl Render for SettingsWindow` и вспомогательные функции.
   * `section_content` (878 строк!) уйдёт вместе с ним.
   * Перенесите в `crates/app/src/ui/settings_window.rs`.

---

### Шаг 2. Вынос свободных функций (минус ~4 000 строк чистой логики)
**Цель:** Забрать чистые алгоритмы, математику геометрии и утилиты, у которых нет `&mut self`.

Создайте папку `crates/app/src/ui/window/helpers/`:

1. **`geometry_and_scroll.rs` (строки 763–970, 38955–39198):**
   * Структура `EditorPagePath` и методы.
   * Функции `editor_scroll_eased`, `editor_scroll_tween_line`, `editor_page_target_y`, `editor_page_offset_for_y`, `editor_page_down_path`, `editor_page_up_path`.
   * `EditorScrollbarFrameUnits`, `EditorPositionAuthority`, `editor_scrollbar_frame_units`, `measured_block_line_height`, `stable_block_*`.
2. **`text_and_selection.rs` (строки 1182–1216, 1566–1888, 38432–38871):**
   * `selection_highlight_halves`.
   * `trailing_ellipsis_to_width` (GPUI 0.2.2 фикс), `excerpt_around_ranges_to_width`, `match_centred_char_window`.
   * Функции переименования: `rename_word_class`, `rename_word_range`, `word_range_utf16`, `utf8_offset_for_utf16_in_str`, `clamp_char_boundary`.
3. **`caption.rs` (строки 304–414):**
   * `windows_caption_cluster`, `caption_button`, `floating_windows_caption`.

---

### Шаг 3. Распил `impl WorkspaceWindow` (27 978 строк) по модулям
**Главный тактический приём Rust:**  
Мы превращаем `window.rs` в директорию `window/` с файлом `mod.rs`. При этом `WorkspaceWindow` остаётся единой структурой, но её гигантский `impl` разделяется на несколько файлов **без изменения сигнатур методов**!

```text
crates/app/src/ui/window/
├── mod.rs               # Поля WorkspaceWindow (6433–6825), new() и lifecycle
├── input.rs             # EntityInputHandler и клавиатурные роуты
├── events.rs            # apply_event, apply_save_result, apply_git_result
├── read_aloud.rs        # Все методы с префиксом read_aloud_ и TTS UI
├── search_spotlight.rs  # Spotlight, глобальный поиск и Find in file
├── sidebar.rs           # Дерево, плоский список, фильтры, ресайз
├── editor_ops.rs        # Скролл, каретка, выделение, пейджинг
└── chrome.rs            # Топбар, табы, статусбар, activity rail, контекстные меню
```

Распределение методов по линиям из вашего AST:

#### 1. `window/input.rs` (~1 800 строк)
* **34848–35363**: `impl EntityInputHandler for WorkspaceWindow` (516 строк).
* **11552–11883**: `on_key_down` (312 строк) и сопутствующий роутинг ввода.
* **12353–12519**: `handle_rename_key` и операции с буфером переименования.
* **13069–13332**: `handle_search_key`, `handle_vault_switcher_key`.
* **13717–13766**: `handle_filter_key`.
* **15672–15727**: `handle_find_key`.

#### 2. `window/events.rs` (~2 200 строк)
* **7236–7555**: Метод `tick` (320 строк, 44 ветвления).
* **9654–10182**: Метод `apply_event` (455 строк, 58 ветвлений) и `apply_reconciled_vault`.
* **10313–10619**: `handle_external_deltas`, `reindex_vault_deltas`.
* **18337–18714**: `apply_git_result` (378 строк, 51 ветвление).
* **19099–19377**: `apply_save_result` (279 строк, 31 ветвление).

#### 3. `window/read_aloud.rs` (~3 600 строк)
* **7620–7996, 8077–9289**: Вся стейт-машина TTS, синхронизация с OS MediaSession (`sync_media_session`), таймлайны, очереди.
* **26083–26432**: `render_read_aloud_sidebar` (350 строк).
* **29958–30790**: `render_read_aloud_launch_panel` (642 строки), оверлей согласия и модалки.

#### 4. `window/search_spotlight.rs` (~3 500 строк)
* **13334–14208**: Поля и логика ввода поиска.
* **14377–15174**: Логика Spotlight, диспатч поиска, подсветка результатов.
* **15613–16436**: In-note Find & Replace (`navigate_find_match`, `replace_active_find_match`, `apply_find_replacement`).
* **26825–27524**: `render_global_search` (437 строк) и сопутствующие стрипы.
* **29426–29897**: `render_find_in_file` (472 строки).
* **31104–31768**: `render_spotlight` (483 строки) и рендеринг строк палитры.

#### 5. `window/sidebar.rs` (~3 200 строк)
* **19595–20151**: Ручная сортировка, drag & drop узлов, переключение панелей.
* **22782–23267**: Синхронизация строк дерева и плоского списка, прогрев превью.
* **23562–24580**: `render_tree` (523 строки) и `render_flat_files` (495 строк).
* **24582–24895**: `render_git_changes_sidebar` (250 строк).

#### 6. `window/chrome.rs` (~3 000 строк)
* **21403–22356**: Вкладки: закрытие, замки, цвета, перестановка (`render_tabbar`, 225 строк).
* **25396–25854**: Правая панель (`render_right_pane`, `render_outline_pane`).
* **27526–28120**: `render_document_breadcrumbs`, `render_topbar`.
* **30869–31102**: Статусная строка (`render_status`) и горизонтальный рейл режимов (`render_activity_rail`).
* **33758–34814**: Оверлеи и контекстные меню: `render_context_menu` (670 строк), `render_spell_suggestion_menu`, диалоги Git-переименования и закрытия внешних файлов.

---

### Шаг 4. Распил ядра редактора и разборка `render_editor_block`
После Шага 3 исходный монолит уже перестал быть 42k строками, но подсистема редактора всё ещё огромна.

1. **Выделение `crates/app/src/ui/editor_layout/`:**
   * Строки **5322–6205**: вынесите типы раскладки: `EditorShapedLineLayout`, `EditorTextLayout`, `EditorBlockLayout`, `EditorPointerRowLayout`, кэши `EditorPreparedBlockCache`, `EditorShapedLineCache`, `EditorTableMetricsCache`.
   * Строки **35371–35706**: функции шейпинга (`measure_table_text`, `table_column_metrics_px`, `table_cell_box_widths`, `shape_editor_*`).
2. **Выделение `EditorSurface` (строки 6099–6205 и 35766–36531):**
   * `EditorSurface` уже объявлен как сущность GPUI! Перенесите его в `crates/app/src/ui/editor_surface.rs`.
3. **Деконструкция монстра `render_editor_block` (строки 37232–38168, 937 строк):**
   Функция имеет вложенность 16 уровней и 86 ветвей, потому что рендерит всё подряд. Разделите её на подфункции:
   * `render_code_block(...)` (строки 38720–38772: `code_block_rounding`, `code_block_copy_range`, кнопка COPY).
   * `render_table_row(...)` (отрисовка ячеек таблицы по вычисленным метрикам).
   * `render_heading_block(...)`.
   * `render_text_block(...)` (базовый рендер строк со сносками и цитатами).
   * `render_inline_title_block` (уже отдельная функция на 285 строк, строки 36946–37230 — просто вынести рядом).

---

### Шаг 5. Декомпозиция полей `WorkspaceWindow` (187 полей)
Сейчас в структуре `WorkspaceWindow` (строки 6433–6825) собраны 187 полей. Они провоцируют баги, когда, например, метод скролла нечаянно затирает состояние поиска.

Объедините их в семантические структуры:

```rust
// Вместо плоских 187 полей:
pub struct WorkspaceWindow {
    pub app: AppModel,
    pub vault: VaultModel,
    pub focus_handle: FocusHandle,
    
    // Выделенные блоки состояния:
    pub search: SearchControllerState,   // ~25 полей: spotlight, workers, query, history
    pub read_aloud: ReadAloudController, // ~20 полей: workers, buffers, timing, sessions
    pub git: GitControllerState,         // ~15 полей: worker, lists, diffs, history
    pub sidebar: SidebarControllerState, // ~30 полей: tree/flat list states, drag, sort
    pub editor_view: EditorState,        // ~40 полей: scrolls, selection, caret, caches
    pub external: ExternalWorkspaceState,// ~15 полей: mirrors, prompts, existence stats
    pub plugins: PluginControllerState,  // ~10 полей: pickers, previews, transforms
}
```

---

### План действий по коммитам (Roadmap)

| Этап | Задача | Затронуто строк | Риск поломки |
|---|---|---|---|
| **PR 1** | Вынос 3 тестовых модулей в `tests.rs` | ~2 400 | **0%** (тесты просто переезжают) |
| **PR 2** | Вынос `LandingWindow` и `SettingsWindow` в отдельные файлы | ~3 100 | **0%** (полностью автономные типы) |
| **PR 3** | Вынос свободных функций (math, text helpers, caption) | ~4 000 | **0%** (чистые функции) |
| **PR 4** | Превращение `window.rs` в папку `window/` и распил `impl WorkspaceWindow` на 7 файлов | ~28 000 | **Минимальный** (сигнатуры и типы не меняются, только группировка методов) |
| **PR 5** | Распил `render_editor_block` и вынос `EditorSurface` | ~2 000 | **Низкий** (декомпозиция рендера) |
| **PR 6** | Группировка 187 полей `WorkspaceWindow` в контроллеры | ~500 | **Средний** (обновление мест обращения к полям) |

После выполнения первых **трёх PR** файл на 42k строк превратится в аккуратный модуль из файлов размером не более 1 500–3 000 строк. `rust-analyzer` оживёт мгновенно, а инкрементальная компиляция ускорится в разы.