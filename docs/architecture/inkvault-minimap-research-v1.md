# InkVault Minimap Research v1

**Дата:** 2026-09-04
**Статус:** research / implementation plan, функционал minimap в Iteration 7 не включён
**Baseline:** `inkvault-iteration-7` после стабилизации virtual editor / scrollbar
**Архитектурный authority:** `inkvault-implementation-foundation-handbook-v1.md`

## 1. Задача

Нужен правый мини-вьювер документа в духе VS Code: очень сильно уменьшенное визуальное представление текущего файла рядом с вертикальным scroll affordance, по которому можно быстро понимать структуру заметки и переходить в другую область файла.

Для InkVault это не должно превращаться во второй редактор или второй full-document layout. Главный критерий — minimap не имеет права ухудшать latency печати/скролла и не должен ломать текущую виртуализацию GPUI `ListState`.

## 2. Что важно в существующей архитектуре InkVault

Текущий editor уже построен вокруг следующих контрактов handbook:

- source Markdown остаётся координатной истиной;
- `DisplayMap` — производная projection-модель;
- UI рендерит variable-height `LayoutUnit`/visual rows через GPUI `ListState`;
- полный документ не должен layout/shaping-иться при обычном scroll;
- позиция viewport должна жить в логических/source координатах, а не зависеть от нестабильной оценки полной pixel-height виртуального списка;
- font/width/reveal могут менять фактическую высоту строк и блоков.

Поэтому minimap нельзя строить через `measure_all()`, нельзя заново shape-ить весь текст tiny-font'ом и нельзя использовать `max_offset_for_scrollbar()` как источник полной геометрии документа.

## 3. Что делает VS Code / Monaco

### 3.1. Minimap — отдельная editor view-part

VS Code держит minimap отдельной частью редактора, а не просто уменьшенной копией DOM/editor surface. В актуальном `minimap.ts` есть собственная модель, layout, выбор диапазона строк, sampling и отдельная отрисовка viewport slider.

Важный для нас момент: когда все строки не помещаются в доступную высоту, VS Code использует sampling line mapping. При insert/delete mapping корректируется, а viewport position считается отдельно от самой отрисовки miniature-строк. Это правильная модель и для InkVault: minimap mapping должен быть устойчив к виртуализации основного editor.

### 3.2. Пользовательские настройки

Monaco публично отделяет параметры minimap от обычного scrollbar и даёт, среди прочего:

- enable/disable;
- left/right side;
- `showSlider`;
- `size` (`proportional` / `fill` / `fit`);
- `renderCharacters`;
- `maxColumn`;
- `scale`.

Это подтверждает, что «рисовать реальные уменьшенные glyphs» — опция, а не обязательное свойство minimap.

### 3.3. Overview ruler — отдельная идея

VS Code отдельно поддерживает overview-ruler decorations. Это важно не смешивать с minimap: search/Git/diagnostic marks можно накладывать на minimap или scrollbar, но сама miniature-карта документа должна оставаться отдельной моделью.

## 4. Практический опыт Zed / GPUI

Zed уже имеет minimap-настройки (`show`, `display_in`, `thumb`, `thumb_border`, `max_width_columns`) и построен на GPUI. Это подтверждает, что подход хорошо ложится на стек.

При этом в 2026 году у Zed отдельно фиксировались жалобы на typing/scroll stutter при включённом minimap на файлах от сотен строк. Для InkVault это полезный анти-пример: даже если tiny-text визуально красив, нельзя позволять minimap повторно запускать дорогой text/layout pipeline на каждом edit/frame.

Для pinned `gpui = 0.2.2` есть подходящий низкоуровневый путь:

- `canvas(prepaint, paint)` — элемент для custom drawing;
- `Window::paint_quad` — дешёвая отрисовка прямоугольников;
- `Window::paint_layer` — группировка non-overlapping geometry;
- `ListState` уже даёт `logical_scroll_top()`, `bounds_for_item()` и `viewport_bounds()` без требования измерить весь документ.

Следовательно, для InkVault лучше рисовать minimap как набор цветных quads, а не как тысячи tiny glyph layouts.

## 5. Рассмотренные варианты

### Вариант A — второй editor с очень маленьким font size

**Плюсы:** максимально похож на буквальный preview текста.
**Минусы:** повторное shaping/layout, повторные font runs, сильная зависимость от Live Preview/soft-wrap, дорогая invalidation при каждом edit; риск повторить известный класс minimap-stutter.
**Решение:** **отклонить**.

### Вариант B — offscreen bitmap всего документа

**Плюсы:** дешёвый paint после построения bitmap.
**Минусы:** дорогое и сложное обновление bitmap, texture lifecycle, partial invalidation, DPI/theme handling; не решает саму цену первоначального full-document rasterization.
**Решение:** **не брать в MVP**, возможен только как отдельный measured spike позднее.

### Вариант C — source-derived block minimap через GPUI Canvas

**Плюсы:** нет font shaping; хорошо кешируется по `(DocumentId, Revision)`; можно ограничить количество сегментов/строк; удобно добавить viewport/search/Git marks; работает поверх текущей виртуализации.
**Минусы:** это визуальная абстракция документа, а не читаемый tiny-text.
**Решение:** **рекомендуемый MVP**.

## 6. Рекомендуемая архитектура

### 6.1. Отдельная compact-модель

Предлагаемый новый модуль:

```text
crates/app/src/minimap/
  mod.rs
  model.rs
  worker.rs
crates/app/src/ui/minimap.rs
```

Минимальная модель:

```rust
struct MinimapSnapshot {
    document_id: DocumentId,
    revision: Revision,
    source_line_count: u32,
    sampled_rows: Arc<[MinimapRow]>,
}

struct MinimapRow {
    source_line_start: u32,
    source_line_end: u32,
    segments: Arc<[MinimapSegment]>,
}

struct MinimapSegment {
    start_column: u16,
    end_column: u16,
    kind: MinimapSegmentKind,
}
```

`kind` на первом этапе достаточно ограничить несколькими стабильными классами:

- normal text;
- heading;
- list/task marker;
- code/fence;
- link/emphasis/accent;
- blank/structural gap.

Не нужно пытаться воспроизвести всю syntax theme.

### 6.2. Никаких glyphs в MVP

Каждый segment рисуется маленьким горизонтальным прямоугольником высотой 1–2 device-aware px. Длина соответствует приблизительной длине source run, ограниченной `max_columns` (например 80–100).

Whitespace можно превращать в x-offset, а не рисовать. Несколько соседних одинаковых классов сливаются. На одну sampled-row устанавливается жёсткий лимит сегментов, например 8. Это даёт предсказуемое число draw calls.

### 6.3. Background worker

Построение `MinimapSnapshot` не выполняется из GPUI render/input callback.

Один coalescing worker принимает:

```text
(document_id, revision, Arc<str> source)
```

и публикует только самый свежий snapshot. UI применяет результат только если совпадают `document_id + revision + generation`.

Для частого typing:

- dispatch debounce: ориентировочно 80–120 ms;
- очередь bounded, старые запросы схлопываются;
- worker никогда не блокирует foreground ожиданием результата;
- при отсутствии свежего snapshot старый minimap остаётся видимым с последним revision либо временно приглушается — editor не ждёт его.

После первого MVP можно добавить edit-aware partial rebuild, но не раньше профилирования.

### 6.4. Bounded sampling

Полный source line count может быть очень большим, поэтому нельзя гарантировать «одна Rust-структура на каждую строку» без верхнего лимита.

Предлагается:

- до примерно 4k logical lines — одна source line → одна minimap row;
- выше лимита — deterministic sampling/bucketing до максимум 4096 compact rows;
- bucket хранит диапазон source lines и агрегированные наиболее заметные segments;
- mapping `y -> source line` всегда считается через полный `source_line_count`, а не через количество materialized rows.

Высота minimap не входит в content snapshot. UI при paint масштабирует/samples compact rows под текущую высоту. Resize editor не запускает новый source scan.

### 6.5. Viewport thumb

Viewport overlay — полупрозрачный rounded rectangle поверх minimap.

Его позиция должна вычисляться в **source-line координатах**:

```text
start = top_visible_source_line / total_source_lines
end   = bottom_visible_source_line / total_source_lines
```

Для текущего InkVault top source line можно получить из `ListState::logical_scroll_top().item_ix` → `DisplayMap.blocks[item_ix].line_index`. Bottom — из реально измеренных visible items (`bounds_for_item`) в пределах viewport, без `measure_all()`.

Это лучше текущей pixel-height оценки: wrapped paragraph может быть высоким, но navigation map всё равно остаётся стабильным относительно source.

### 6.6. Click / drag navigation

- single click по minimap: переводит y в target source line и делает `scroll_to` ближайшего `DisplayMap` block с `line_index >= target`;
- drag viewport overlay: тот же mapping непрерывно;
- drag должен использовать один foreground state (`minimap_drag`) и не запускать worker;
- wheel/trackpad над minimap можно передавать тому же editor `ListState`.

Переход должен сохранять существующий session/top-line contract и не менять caret автоматически.

### 6.7. Search / Git overlays

После появления базовой карты можно добавить дешёвые overlay marks без перестройки base snapshot:

- Global Search matches — жёлтые 1–2 px ticks по source line;
- current line/caret — акцентная линия;
- Git modified hunks — синие/зелёные ticks **только после появления line-level diff данных**;
- diagnostics — позже, если появится соответствующая модель.

Важно: текущий Iteration 7 Git MVP знает file-level dirty status и commit history, но ещё не имеет line-hunk model. Поэтому не надо выдумывать Git minimap marks на основе `git status`.

## 7. UI-предложение для InkVault

Для первого product slice:

- расположение: справа от editor content, непосредственно перед текущим 7 px scrollbar/thumb;
- ширина: 88 px default, clamp 64–120 px;
- фон: чуть темнее `BG_ROOT`, без отдельной тяжёлой рамки;
- text-blocks: muted `TEXT_MUTED`/`CODE`/`LINK` tones;
- viewport overlay: полупрозрачный `BG_SELECTED` + лёгкая outline;
- видимость: настройка `Off / Auto / Always`, default `Off` до завершения performance gate;
- `Auto`: показывать для заметок выше условного порога (например > 200 logical lines) и только при достаточной ширине editor;
- обычный vertical scrollbar оставить на крайнем правом краю в первой версии. Не объединять две механики до ручного UX теста.

## 8. Изменения settings/session

Предлагаемые additive settings:

```json
{
  "minimap_mode": "off",
  "minimap_width": 88.0,
  "minimap_max_columns": 90
}
```

`minimap_mode`: `off | auto | always`.

Это app setting, не per-vault metadata. Никаких новых файлов внутри пользовательского vault.

## 9. План реализации

### M0 — paint spike

1. Добавить `ui/minimap.rs` с `canvas()` и synthetic rows.
2. Проверить на pinned GPUI 0.2.2 `paint_quad`/`paint_layer` и hit testing.
3. Измерить frame time на 500/5k synthetic rows после sampling.
4. Если canvas/quads дают заметный stutter — остановиться и оформить ADR/spike result до функциональной реализации.

### M1 — real source snapshot

1. Добавить `MinimapWorker` с bounded/coalescing queue.
2. Построить compact rows из immutable source snapshot без text shaping.
3. Добавить `document + revision + generation` stale guards.
4. Добавить unit tests на UTF-8, очень длинные строки, empty file и sampling boundaries.

### M2 — viewport + navigation

1. Связать top/bottom visible source lines с `DisplayMap`/`ListState`.
2. Нарисовать viewport rectangle.
3. Click-to-scroll и drag-to-scroll.
4. Проверить insert/delete над viewport: minimap/scroll не должны прыгать к другому source region.

### M3 — product settings

1. `Off / Auto / Always`.
2. Width/max-column controls в Settings → Editor.
3. Persist через существующий app settings path.
4. `Auto` не показывать на коротких файлах/узких editor widths.

### M4 — overlays

1. Global Search ticks из уже вычисленных Iteration 7 search ranges.
2. Current-line mark.
3. Позднее Git hunks только после появления line-diff model.

### M5 — performance gate

На реальном macOS reference host проверить:

- idle minimap не вызывает постоянные redraw/work;
- typing в 5 MiB заметке не блокирует foreground;
- worker queue bounded и stale results suppressed;
- no `measure_all()`;
- no full-document text shaping;
- resize minimap/editor не пересканирует source;
- scroll остаётся плавным с minimap on/off;
- память snapshot bounded для очень длинных документов.

Численные thresholds надо зафиксировать после M0 benchmark на том же reference host, а не придумывать в CI без измерений.

## 10. Что не делать

- не рендерить второй GPUI editor/list целиком;
- не использовать tiny system fonts для каждой source line;
- не вызывать `all_font_names`/font loading из minimap;
- не измерять все editor rows ради точного scrollbar/minimap pixel ratio;
- не строить minimap на каждом frame;
- не выполнять source scan из mouse-move/drag callback;
- не добавлять новую graphics/text dependency без spike/ADR;
- не смешивать minimap с future backlinks/graph/plugin surface.

## 11. Итоговое решение

Для InkVault наиболее прагматичный путь — **source-derived block minimap, отрисованный GPUI Canvas/quads, с отдельным bounded background snapshot и source-line viewport mapping**.

Это даёт визуально знакомый VS Code-подобный miniature overview, но сохраняет главное свойство текущей архитектуры: главный editor остаётся единственным местом, где происходит дорогой text shaping/layout. Minimap становится дешёвой навигационной картой, а не вторым renderer'ом документа.

## 12. Первичные/актуальные источники

Проверено 2026-09-04:

1. VS Code — editor minimap source (`minimap.ts`):
   https://github.com/microsoft/vscode/blob/main/src/vs/editor/browser/viewParts/minimap/minimap.ts
2. VS Code — decorations overview ruler:
   https://github.com/microsoft/vscode/blob/main/src/vs/editor/browser/viewParts/overviewRuler/decorationsOverviewRuler.ts
3. Monaco Editor — `IEditorMinimapOptions`:
   https://microsoft.github.io/monaco-editor/typedoc/interfaces/editor_editor_api.editor.IEditorMinimapOptions.html
4. VS Code documentation — editor minimap as visual overview:
   https://code.visualstudio.com/docs/configure/custom-layout
5. Zed — current minimap settings/documentation:
   https://github.com/zed-industries/zed/blob/main/docs/src/visual-customization.md
6. Zed — default minimap settings:
   https://github.com/zed-industries/zed/blob/main/assets/settings/default.json
7. Zed — reported typing/scroll stutter with minimap enabled (performance caution, not architectural authority):
   https://github.com/zed-industries/zed/issues/58810
8. GPUI 0.2.2 — `canvas()` API:
   https://docs.rs/gpui/0.2.2/gpui/fn.canvas.html
9. GPUI 0.2.2 — `ListState` APIs used by InkVault viewport mapping:
   https://docs.rs/gpui/0.2.2/gpui/struct.ListState.html
10. GPUI 0.2.2 — low-level `Window::paint_quad` / paint layer primitives:
    https://docs.rs/gpui/0.2.2/gpui/struct.Window.html
