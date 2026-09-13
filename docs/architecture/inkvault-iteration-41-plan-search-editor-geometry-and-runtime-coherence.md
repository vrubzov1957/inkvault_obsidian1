# InkVault Iteration 41 — Implementation Plan / Execution Brief

**Project:** InkVault (Obsidian-like desktop editor, Rust + GPUI)  
**Iteration:** 41  
**Planning date:** 2026-09-13  
**Planning status:** **READY**  
**Implementation status:** **NOT STARTED**  

> Этот документ — инструкция для выполнения Iteration 41 поверх `obs_v40`/Iteration 40. Он не является отчётом об уже выполненной реализации. В этой planning-итерации исходный код не меняется; в baseline добавляется только этот план.

---

## 1. Юрисдикция, входы и роли материалов

### 1.1. Фактический baseline

- `obs_v40.zip` — **основной baseline**, единственная исходная кодовая база для Iteration 41.
- Архив не смешивать с иными срезами проекта без отдельного решения.

### 1.2. Диагностика / reference

- `obs40_test.md` — **diagnostic reference**, не patch. Содержит ошибку `cargo fmt --all` в `crates/app/src/platform/windows.rs` и warning об unused `WorkspaceWindow::minimap_interaction_height`.
- `obs40_search.md` — **diagnostic reference**, не patch. Содержит индекс/search telemetry для vault из 98 Markdown-файлов и запросов `В`, `Ва`, `Вар`, `Варс`, `Варса`.
- `obs_v26_screen.png` — **visual reference only**. Не считать его точным layout baseline Iteration 40.

### 1.3. Архитектурная конституция

Перед изменениями считать обязательными:

- `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`;
- `docs/architecture/inkvault-foundation-research-v2.md`;
- `docs/adr/*`, особенно `0031-iteration-40-stable-scroll-index-health-and-system-language-input.md`;
- последние iteration reports `38`, `39`, `40`.

Если новый пользовательский запрос прямо противоречит прежнему ADR, пользовательский запрос определяет желаемое поведение, но противоречие должно быть оформлено **узким superseding decision**, а не скрытым обходом.

### 1.4. Что не делать в Iteration 41

- не вводить второй editor model;
- не вводить второй scroll authority для editor/minimap;
- не заменять SQLite FTS5 вторым полнотекстовым движком;
- не добавлять новую dependency без измеримой необходимости;
- не выполнять child-process/полный vault scan на GPUI foreground ради удобства;
- не превращать spellcheck в встроенный dictionary engine;
- не переписывать крупно `window.rs` только ради «чистоты»;
- не подавлять warnings через `allow(...)`, если их можно убрать корректировкой источника;
- не считать `cargo check`/компиляцию достаточным доказательством поведения.

---

## 2. Baseline: стек, ownership и карта данных

### 2.1. Стек и native gates

Workspace:

- Rust edition 2024;
- `rust-version = 1.98.0`;
- `unsafe_code = "forbid"`;
- GPUI `=0.2.2`;
- `floem-editor-core = 0.2.0`;
- SQLite/FTS через `rusqlite = 0.40.2` (`bundled`);
- filesystem notifications через `notify-debouncer-full = 0.7.0`;
- regex через workspace `regex`;
- workspace crates: `app`, `core`, `markdown-cleanup`, `plugin-runtime`, `search-index`.

Canonical checks из `Justfile`:

```text
just audit-source
just fmt-check
just clippy
just test
just deny
just check
just debug-dev
just perf-dev
just bench-search
```

### 2.2. Основной state flow редактора

```text
GPUI input / key / pointer
  -> WorkspaceWindow handlers
  -> core::document::EditorAdapter (canonical source + selection + Revision)
  -> DisplayMap/projection
  -> existing editor ListState
  -> completed prepaint geometry
  -> editor/minimap/scrollbar/caret/spell decorations paint
```

Инварианты:

- source bytes и `Revision` принадлежат `EditorAdapter`/Document;
- `DisplayMap` — проекция, не второй документ;
- один GPUI `ListState` остаётся scroll authority editor;
- prepaint geometry может уточнять визуальную позицию, но не становится долговременным вторым scroll state.

### 2.3. Filesystem flow

```text
notify/PollWatcher
  -> WatcherHint
  -> reconcile/full_reconcile
  -> VaultTreeSnapshot + VaultDelta
  -> app handle_external_deltas
  -> read/fingerprint loaded document
  -> ExternalObserved
  -> clean reload OR dirty conflict
```

Iteration 41 должна сохранить filesystem как durable truth, а watcher events — как hints.

### 2.4. Search flow

```text
vault/index writer
  -> SQLite files + notes_fts
  -> writer flush / health audit
  -> SearchRequest (generation, query, scope, raw/correction mode)
  -> query planner / QueryIntelligence
  -> SearchDatabase::search_scoped
  -> SearchHit(s)
  -> WorkspaceWindow SearchState + virtualized result ListState
```

SQLite FTS остаётся единственным full-text authority. Advanced matching не должен превращаться в синхронный UI-thread vault scan.

### 2.5. Spellcheck flow

```text
current DocumentId + Revision + source snapshot
  -> bounded background SpellcheckWorker
  -> platform bridge (system dictionaries)
  -> misspelling source ranges
  -> exact revision guard
  -> editor decorations
```

### 2.6. Read Aloud/TTS flow

```text
ReadAloudState / plan
  -> bounded worker requests
  -> waiting/synthesis/prepared prefetch state
  -> platform/system TTS host
  -> SpeakEvent
  -> state buffer/status/current segment
  -> floating panel
```

---

## 3. Code map Iteration 41

Line numbers ниже — ориентиры именно для baseline v40 и неизбежно сдвинутся после правок.

### 3.1. Workspace/UI orchestration

**`crates/app/src/ui/window.rs`** — основной integration surface:

- `WorkspaceWindow` state;
- `on_key_down` / editor key routing;
- `platform_edit_applied` (~8124);
- rename lifecycle:
  - `RenameSurface` (~1124),
  - `begin_rename_selected` (~8380),
  - `handle_rename_key` (~8434),
  - `commit_rename` (~8631);
- search:
  - `toggle_loose_search` (~9799),
  - `maybe_dispatch_search` (~10340),
  - `render_global_search` (~17924);
- spell:
  - `maybe_dispatch_spellcheck` (~10621),
  - `apply_spellcheck_result`;
- minimap:
  - `minimap_viewport_rows` (~11269),
  - `minimap_interaction_height` (~11416),
  - gesture helpers;
- editor scroll geometry:
  - `editor_scrollbar_units` (~13650),
  - `editor_scrollbar_observed_units` (~13693),
  - `scrollbar_metrics`;
- formatting/paste:
  - `apply_markdown_wrap` (~14228),
  - `paste_editor_clipboard` (~14495);
- Tree/Flat render:
  - `render_flat_files` (~16181),
  - `render_sidebar` / toolbar/footer composition (~168xx);
- Git history:
  - `begin_editor_selection` (~7747),
  - `render_git_history_popup` (~18771);
- Read Aloud:
  - `open_read_aloud_panel` (~5335),
  - `close_read_aloud_panel` (~5348),
  - `move_read_aloud` (~5945),
  - panel render (~197xx–200xx);
- editor surface/caret/prepaint helpers (~19xxx, ~24xxx, ~25xxx).

### 3.2. Editor/projection

- `crates/core/src/document/editor_adapter.rs`
  - `EditOutcome { revision, old_range, new_range, delta }` уже существует и должен быть переиспользован для дешёвого rebase decorations.
- `crates/core/src/document/*`
- `crates/core/src/display_map/*`
- `crates/app/src/ui/editor_block.rs`
  - `EditorBlockInput::misspellings`;
  - misspelling slicing/runs;
- `crates/app/src/ui/editor_viewport_paint.rs`
- `crates/app/src/models/editor_view_state.rs`

### 3.3. Platform spell / clipboard

- `crates/app/src/spellcheck.rs`
- `crates/app/src/platform/macos.rs`
- `crates/app/src/platform/windows.rs`
- `crates/app/src/rich_clipboard.rs`

### 3.4. Search

- `crates/app/src/models/search_state.rs`
- `crates/core/src/session.rs`
- `crates/search-index/src/model.rs`
- `crates/search-index/src/query.rs`
- `crates/search-index/src/lib.rs`
- `crates/search-index/src/reader.rs`
- `crates/search-index/src/query_intelligence.rs`
- `crates/search-index/src/schema.rs`
- `crates/search-index/src/writer.rs`

### 3.5. Sidebar/UI assets

- `crates/app/src/ui/icons.rs`
- `crates/app/assets/icons/*.svg`
- `crates/app/src/commands.rs`
- `crates/app/src/keymap.rs`

### 3.6. Filesystem/watch

- `crates/core/src/vault/watcher.rs`
- `crates/core/src/vault/reconcile.rs`
- `crates/core/src/document/file_io.rs`
- `crates/core/src/save/*`
- `crates/app/src/app_events.rs`
- watcher/app bridge near `start_watcher_service` in `window.rs` (~26646)

### 3.7. TTS

- `crates/app/src/plugins/read_aloud.rs`
- `crates/app/src/plugins/tts_host.rs`
- `plugins/read-aloud/*` — только если host/plugin contract действительно требует изменения; не трогать автоматически.

---

## 4. Что baseline уже реализует, а что нет

| # | Область | Baseline v40 | Статус перед Iteration 41 |
|---|---|---|---|
| 1 | fmt/warnings | Windows spell script есть; dead minimap helper остаётся | **broken/needs verification** |
| 2 | minimap viewport | stable source-unit span + observed editor-scroll position | **partial; height semantics wrong for requested behavior** |
| 3 | search | healthy index audit, FTS, LayoutCorrection/typo fallback, Loose UI | **index healthy, matching/result semantics broken for corpus case** |
| 4 | spell underline | system spellcheck works, exact-revision decoration | **works but blinks away after each edit** |
| 5 | caret | post-layout edge reveal, soft-wrap handling exists | **two visual correctness gaps** |
| 6 | hotkeys | Markdown wrapping helper exists; rename input; system spell ranges | **features missing** |
| 7 | sidebar toolbar | toolbar above file surface; vault footer below | **layout change required** |
| 8 | paste | rich clipboard HTML/RTF conversion on normal paste | **foreground latency + blank-line issue** |
| 9 | tooltips | `FileRowTooltip` with small offset | **still overlaps filenames** |
| 10 | flat folder label | fixed `max_w(7rem)` / clip | **not proportional; no desired trailing ellipsis** |
| 11 | external edits | watcher + reconcile + fingerprint reload/conflict | **pipeline exists but hints are discarded / metadata blind spots** |
| 12 | rename trim | only whitespace-empty check uses `.trim()` | **raw value still used for equality/duplicate/rename** |
| 13 | Git history | keyboard preview + virtualized list | **editor click close + visible scrollbar missing** |
| 14 | flat rename | rename authority is Tree/Header | **missing native Flat surface** |
| 15 | vault trigger | popup out-click + trigger click | **same pointer sequence can close/reopen** |
| 16 | TTS minimize/cache | panel close stops TTS; worker prefetch exists; move stops worker | **requested behavior missing / cache discarded** |

---

## 5. Baseline diagnostics that drive the work

### 5.1. `obs40_test`: fmt/warning discrepancy

Diagnostic log reports:

- `cargo fmt --all` cannot parse `crates/app/src/platform/windows.rs` around C# lines containing `"#preferred="`, `"#supported="`, `String.Join("\n", ...)`;
- warning: `WorkspaceWindow::minimap_interaction_height` is never used.

However **current v40 archive already contains**:

```text
const SPELLCHECK_SCRIPT: &str = r##" ... "##;
```

A two-hash raw string delimiter safely contains C# text such as `"#preferred=...` without terminating Rust raw string. Поэтому log и архив, вероятно, расходятся по точному checkout/source spelling: ошибка выглядит как результат `r#"..."#`, а archive содержит `r##"..."##`.

**Iteration 41 gate:** сначала воспроизвести `cargo fmt --all --check` именно на распакованном baseline/current. Если parse error не воспроизводится — не «чинить» уже корректный `r##` ради старого лога. Если рабочий checkout содержит `r#`, привести его к безопасному delimiter и добавить regression guard.

`minimap_interaction_height` в archive действительно unused: после minimap geometry fix либо использовать его в единой geometry authority, либо удалить метод, если он остаётся лишним.

### 5.2. `obs40_search`: индекс выглядит полным, но query behavior нет

Telemetry показывает:

- expected/source Markdown files: `98`;
- SQLite files: `98`;
- FTS paths: `98`;
- `missing=0`, `outdated=0`, `stale=0`;
- repair ничего не меняет;
- `Ва` даёт один hit через `effective_query=Df`, `LayoutCorrection`;
- `Вар`, `Варс`, `Варса` в raw path дают `0`;
- forced raw также даёт `0`.

Следовательно, Iteration 41 **не должна начинаться с ещё одного full reindex как «фикса»**. Нужна проверка реального corpus semantics (`exact token`, `prefix`, `infix`, case/word boundaries) и query/result contract.

### 5.3. Дополнительный baseline integrity finding: `source-audit` сейчас FAIL=1

При planning-inspection чистого `obs_v40` команда `INKVAULT_AUDIT_TIMING=0 bash ./scripts/source-audit.sh` завершилась как `PASS=611 FAIL=1`. Падает существующий guard Iteration 28:

```text
Iteration 28 search fixture uses real Unicode paths and covers canonical gjhn layout recovery
```

Причина видна в самом archive: вместо ожидаемого каталога/файлов `fixtures/search-eval/corpus/русский/...` присутствуют буквальные package-safe имена вида `#U0440#U0443...`, хотя `fixtures/search-eval/README.md` и audit прямо считают такие spellings packaging error. Это **baseline artifact defect**, а не изменение planning bundle.

Iteration 41 должна восстановить реальные Unicode fixture paths из canonical ожидаемых имён (как минимум `русский/порт.md`, а также другие `#U...` файлы этого каталога), затем проверить содержимое/queries и обеспечить, чтобы финальная упаковка ZIP снова не трансформировала Unicode filenames. Не обходить guard правкой `source-audit`. Это также обязательная часть пункта «проверить, что ничего лишнего не удалили/не исказили при упаковке».

---

## 6. Архитектурные решения, которые Iteration 41 должна оформить явно

### 6.1. Новый ADR

Создать, например:

`docs/adr/0032-iteration-41-search-editor-geometry-and-runtime-coherence.md`

и обновить `docs/adr/README.md`.

ADR должен зафиксировать только реально принятые изменения:

1. **Search semantics** — разрешаем ли body-prefix, occurrence-granular global results, advanced modes и их caps; SQLite FTS остаётся sole lexical index authority.
2. **Minimap viewport marker** — height/position могут использовать одну coherent observation из последнего completed prepaint, а не только nominal stable source units; selection/caret-only paint не должен менять marker.
3. **Offscreen Enter** — узко supersede ADR-0031: короткая edit-driven animation разрешена **только** когда caret уже находится далеко вне viewport и пользователь совершает Enter; обычное typing/edge-follow остаётся неанимированным.
4. **Paste latency policy** — normal plain-text paste не должен запускать platform subprocess на GPUI thread; если rich paste нельзя получить безопасно/синхронно in-process, rich-to-Markdown становится отдельным explicit action/background path.
5. **Watcher hint contract** — path hints не должны теряться до loaded-document fingerprint verification.
6. **TTS skip** — next-segment navigation сохраняет generation/prefetched successor вместо полного worker reset.

Не превращать ADR в общий пересказ всех UI tweaks.

### 6.2. Handbook amendment

Добавить §35.19 (или следующий свободный) с короткими инвариантами из ADR.

Особенно важно явно supersede два прежних ограничения, если они действительно меняются:

- §35.7: body-prefix сейчас запрещён без benchmark evidence;
- ADR-0031: edit-input caret animation сейчас отвергнута.

Если spike показывает, что body-prefix не нужен, §35.7 не менять.

---

# 7. Детальный план по каждому требованию

## 7.1. Требование 1 — исправить warnings/errors из `obs40_test`, доказать отсутствие лишних удалений

### Baseline / root cause

- Warning про `minimap_interaction_height` воспроизводим статически: метод не используется.
- Parse error Windows bridge **не совпадает с текущим archive**, где raw string уже `r##...##`.

### Где работать

- `crates/app/src/platform/windows.rs`
- `crates/app/src/ui/window.rs`
- `scripts/source-audit.sh`
- native check recipes в `Justfile` не менять без необходимости.

### Реализация

1. До любой функциональной правки:
   - `git status --short` если рабочая копия имеет `.git`;
   - зафиксировать sorted manifest файлов + SHA-256 baseline;
   - выполнить `cargo fmt --all --check` на целевой машине.
2. Если Windows parse error воспроизводится:
   - исправить raw-string delimiter на достаточно высокий уровень (`r##` уже достаточен для текущего скрипта);
   - проверить, что внутри embedded script нет delimiter-последовательности;
   - не экранировать весь C#/PowerShell вручную и не переносить скрипт в временный runtime-файл только ради formatter.
3. После minimap task удалить `minimap_interaction_height`, если он не стал частью общей geometry helper.
4. Никаких `#[allow(dead_code)]`.
5. В `source-audit` добавить guard только на архитектурно важный delimiter/отсутствие опасного `r#"` вокруг spell bridge, не на точные номера строк.

### Проверка «ничего лишнего не удалили»

Если repo предоставлен как archive без `.git`, перед реализацией создать локальный comparison baseline и после работы:

- сравнить pre/post manifests;
- отдельно перечислить removed paths;
- для всех удалений потребовать объяснение в report;
- проверить asset count/icons/docs;
- не считать regenerated formatting diff основанием для массовых удалений.

Если доступен Git checkout — дополнительно:

```text
git diff --name-status
 git diff --stat
```

Ожидаемые удаления в Iteration 41: **никаких файлов baseline**, кроме только явно заменяемых obsolete assets, если появятся; даже это лучше избегать.

### Acceptance

- `cargo fmt --all --check` passes;
- `cargo clippy ... -D warnings` не содержит dead minimap warning;
- source manifest показывает только ожидаемые changed/new files;
- `scripts/source-audit.sh` не маскирует formatter failure.

---

## 7.2. Требование 2 — корректная высота видимой области на minimap

### Baseline

`minimap_viewport_rows` сейчас специально вызывает `editor_scrollbar_units` и получает `visible_source_units` из nominal/stable row estimate. Это сохраняет стабильность, но плохо отражает фактический объём source/visual content, видимый при soft wrap, крупных блоках, изменении ширины и иных real row heights.

При этом `editor_scrollbar_observed_units` уже умеет на completed prepaint вычислять:

- фактический top source unit;
- фактически видимые source units;
- видимость конца документа;
- coherence по `ListOffset` captured/current.

### Цель

Minimap marker должен отражать **реально видимый диапазон редактора**, но не дрожать от неполного materialization и не менять высоту от простого caret/selection repaint.

### Реализация

1. Вынести/обобщить существующий observed calculation в тип наподобие:

```text
EditorViewportObservation
- document_id/revision or projection identity
- captured ListOffset
- viewport bounds/height
- top_source_units
- visible_source_units
- at_real_bottom
```

Не создавать второй scroll model: это frame observation, derived от existing ListState + completed prepaint.

2. Capture observation только после завершённого prepaint/editor pointer rows.
3. `minimap_viewport_rows`:
   - использует observation, если identity и ListOffset совпадают с текущими;
   - иначе fallback на stable `editor_scrollbar_units` на cold/start frame;
   - `top_source_units` и `visible_source_units` переводит через minimap source→visual mapping.
4. Marker `start/end` вычислять из **одного snapshot**; нельзя брать start из observed, height из другой frame authority.
5. `begin_minimap_gesture`/drag grab fraction должны использовать ту же marker geometry, что была нарисована. Иначе visual marker и hit-test снова разойдутся.
6. Editor scrollbar можно оставить с текущей stable extent policy. Не обязательно менять scrollbar thumb только потому, что меняется minimap.
7. Selection/caret-only invalidation не должна пересчитывать marker из неполного набора rows.
8. Если helper `minimap_interaction_height` больше не нужен — удалить.

### Tests

- pure helper: source-unit observation → minimap row span;
- cold fallback;
- stale captured ListOffset ignored;
- at document bottom clamps marker;
- document shorter than viewport gives full marker;
- wrapped paragraph: уменьшение editor width увеличивает visual content height и корректно уменьшает minimap viewport span;
- large heading/image/code row;
- caret blink/selection does not change marker geometry при неизменном viewport;
- marker drag после resize не прыгает.

### Manual acceptance

- открыть длинную заметку;
- менять ширину editor и zoom/font size;
- сравнивать физически видимый диапазон с rectangle minimap;
- вверх/середина/низ;
- выделять текст и мигать caret — rectangle не «дышит»;
- drag marker остаётся под pointer.

### Performance

Использовать уже имеющиеся prepaint rows; никакого `measure_all()`, полного shaping документа или второго layout pass.

---

## 7.3. Требование 3 — починить поиск + Regex / Case / Whole word / Smart Match

### 7.3.1. Что уже доказано логом

Index health в supplied run здоров. Поэтому основной debugging target — query semantics / matching / result presentation, а не writer completeness.

### 7.3.2. Обязательный corpus probe до изменения semantics

На пользовательском vault, где `Варса` «должно быть много», сделать **read-only diagnostic**:

1. посчитать по source files:
   - точное Unicode token `Варса`;
   - case-insensitive exact;
   - слова с prefix `Варса...`;
   - infix `...Варса...`;
2. вывести bounded sample путей/слов;
3. сравнить с SQLite FTS query непосредственно через существующий search-index API/test harness;
4. не логировать содержимое файлов целиком.

Без этого нельзя уверенно выбирать между exact-token bug, missing body prefix и substring expectation.

### 7.3.3. Вероятный baseline limitation

`literal_fts_query` разрешает host-generated final-token prefix только для:

- `file_name`;
- `title`;
- `rel_path`.

**body prefix запрещён** §35.7. Поэтому запрос, являющийся началом более длинных body words, закономерно даёт 0, даже при здоровом FTS.

Также global/folder `SearchDatabase::search_scoped` сейчас возвращает file-oriented rows и содержит `LIMIT 50`; это не соответствует ожиданию «около сотни выдач», если продукт должен показывать много отдельных occurrences.

### 7.3.4. Required search contract Iteration 41

Добавить typed options, не разбрасывать независимые booleans:

```text
SearchOptions
- regex
- case_sensitive
- whole_word
- smart_match
```

UI product name для прежнего `Loose`: **Smart Match**.

Tooltip:

> Smart Match — исправление раскладки и консервативных опечаток

Storage migration:

- предпочтительно переименовать persisted `loose_search` migration-safe через serde alias/default;
- допустимо оставить внутреннее поле `loose_search` для backward compatibility, но UI/API назвать `smart_match`; не хранить два расходящихся флага.

### 7.3.5. Иконки

Добавить 16×16 SVG в native InkVault style, `currentColor`, одинаковая stroke density:

- `search-regex.svg` — magnifier + path, визуально читающийся как `.*`, но без зависимости от шрифта;
- `search-match-case.svg` — stylized `A/a` strokes внутри/рядом с magnifier;
- `search-whole-word.svg` — word bars/boundaries `|ab|` как vector strokes;
- `search-smart-match.svg` — magnifier + небольшая 4-point spark / two-key motif, сигнализирующая adaptive correction.

Порядок слева от текущего Loose/Smart control:

**Regex → Match case → Whole word → Smart Match**.

Каждая кнопка: selected/hover state + tooltip + accessibility text/semantic label по существующим GPUI conventions.

### 7.3.6. Взаимодействие режимов

- Regex ON: пользовательский текст — regex, **Smart Match execution отключён** для этого запроса; сохранённая preference Smart Match не стирается.
- Case + Regex: RegexBuilder(case_insensitive = false/true).
- Whole word + Regex: оборачивать compiled user pattern в boundary semantics только если это документировано; лучше применить host boundary predicate к each match, чтобы не менять capture/group semantics.
- Smart Match OFF: никакой layout/typo reinterpretation.
- Plain mode: literal text никогда не становится raw FTS syntax.

### 7.3.7. Body prefix

Если corpus probe подтверждает, что `Варса` — prefix длинных body words:

1. сделать benchmark spike;
2. разрешить final-token body prefix от 3 Unicode chars в ADR/handbook;
3. сначала использовать functional FTS prefix expression **без** schema `prefix=` optimization;
4. прогнать `just bench-search` / high-cardinality fixture;
5. FTS `prefix=` index добавлять только если latency measurements требуют его и размер DB приемлем.

Не прыгать сразу к trigram.

Если corpus требует **infix substring**, FTS prefix недостаточен. Тогда отдельно измерить candidate scan/trigram strategy; не маскировать это body-prefix change.

### 7.3.8. Advanced literal matching

FTS остаётся candidate narrowing authority для обычных modes.

- case-sensitive: FTS candidate → host exact-range verification с case-sensitive comparison;
- whole-word: FTS candidate → Unicode boundary verification;
- case-insensitive: нынешняя case-fold behavior можно сохранить, но snippets/ranges должны соответствовать реальным bytes;
- exact occurrence ranges считать в worker/search-index layer, не в GPUI render loop.

Whole-word semantics зафиксировать единообразно: Unicode letters/digits/underscore считаются word chars либо строго повторить tokenizer semantics; обязательно Cyrillic tests.

### 7.3.9. Regex execution

Для regex:

- compile/validate в worker;
- ошибка regex — typed UI state, не panic и не старые результаты;
- generation cancellation сохраняется;
- если можно извлечь literal required token — использовать FTS для candidate narrowing;
- если нельзя — bounded scan по indexed bodies/source snapshot в worker, cancellable;
- никогда не читать весь vault body на GPUI thread;
- hard cap на occurrences + `truncated` indicator.

### 7.3.10. Result granularity / limit

Iteration 41 должна устранить скрытое несоответствие «много совпадений» vs file rows.

Рекомендуемый contract:

- global/folder search возвращает **occurrence rows**, группируемые/ранжируемые по file rank;
- внутри файла occurrences идут по source order;
- UI отдельно знает:
  - `matched_files`;
  - `occurrence_count`;
  - `truncated`;
- текущий file-scope search может переиспользовать тот же occurrence representation.

Не оставлять жёсткий `LIMIT 50` так, чтобы expected ~100 occurrences физически нельзя было показать. Candidate file cap и occurrence cap должны быть различными и документированными. Например, bounded 500 occurrence rows как первый safety cap — но точное значение выбрать по benchmark и отразить в ADR/tests.

### 7.3.11. Telemetry

В diagnostics добавить без контента:

```text
query mode/options
candidate_files
matched_files
occurrences
truncated
interpretation Raw/LayoutCorrection/Typo/...
regex compile status
```

### 7.3.12. Search tests

Добавить fixture/tests:

- Cyrillic `Варса` exact;
- `Варса...` body prefix;
- lower/upper case;
- whole word vs substring;
- regex `[Вв]арса\w*`;
- invalid regex;
- Smart Match layout correction RU↔EN;
- Smart Match OFF strict behavior;
- Regex + Smart Match interaction;
- >100 occurrences across >50 files;
- result truncation and count;
- generation cancellation;
- path/title prefix regression;
- no raw FTS injection.

### Acceptance

На supplied reproduction vault запрос `Варса` должен выдавать ожидаемый порядок величины результатов, подтверждённый independent corpus probe. Если corpus probe показывает не ~100 occurrences, report обязан показать фактические числа и разницу ожидания, а не объявлять «fixed» по одному искусственному fixture.

---

## 7.4. Требование 4 — spellcheck underline не исчезает на секунду при вводе

### Root cause

Render path применяет `spellcheck_ranges` только если:

```text
spellcheck_revision == current document revision
```

Любой edit немедленно повышает revision, старые ranges становятся невидимы. Worker имеет debounce/native latency; поэтому все подчёркивания исчезают до нового result.

Это не требует кэшировать весь shaped editor или запускать spellchecker чаще.

### Minimal coherent fix

Использовать уже существующий `EditorAdapter::EditOutcome`.

После каждого простого source edit **синхронно rebase cached misspelling ranges**:

- range целиком до `old_range` — оставить;
- range целиком после edit — сдвинуть на byte delta;
- range, пересекающий изменённый участок — удалить как potentially stale;
- новый `spellcheck_revision = outcome.revision` сразу;
- background system check всё равно запрашивается и затем заменяет cache authoritative result.

Bound: максимум misspellings уже ограничен (~2048), значит O(number of misspellings) на edit предсказуем и дешёв.

### Plumbing

1. Mutation helpers должны возвращать/передавать `EditOutcome` до `platform_edit_applied`.
2. Изменить `platform_edit_applied` или добавить helper:

```text
platform_edit_applied(document_id, edit_outcome, ...)
```

3. Для complex/batch operations:
   - если есть точный old/new span — rebase аналогично;
   - если transform слишком сложный и outcome недостаточен — conservative invalidate affected ranges, не выполнять diff всего файла.
4. Undo/redo путь проверить отдельно; не оставлять его единственным источником blink.

### Tests

- insertion before misspelling;
- insertion after;
- edit inside misspelling removes only intersected underline;
- deletion spanning multiple misspellings;
- UTF-8/Cyrillic/emoji byte boundaries;
- stale worker result old revision discarded;
- new worker result replaces rebased provisional cache;
- 2048 ranges edit cost bounded.

### Acceptance

Во время обычного набора неизменённые подчеркивания в остальных местах файла остаются видимыми; исчезает только range, который пользователь прямо редактирует, до нового system result.

---

## 7.5. Требование 5 — caret на soft-wrap boundary + offscreen Enter reveal

### 7.5.A. Caret после пробела, вызвавшего soft wrap

#### Problem

Logical source offset после пробела корректен, но `TextLayout::position_for_index` может выбирать визуальную upstream позицию на wrap boundary. Обычные редакторы для active caret предпочитают downstream affinity: caret рисуется в начале следующей visual line.

Pinned GPUI 0.2.2 предоставляет `TextLayout::line_layout_for_index`, `position_for_index`, `wrapped_text`; wrapped layout имеет wrap boundaries. Не нужно менять source bytes.

#### Реализация

1. Ввести один helper визуальной caret geometry/affinity, используемый всеми соответствующими путями:
   - caret paint;
   - reveal;
   - IME/native caret bounds, если он использует ту же position;
   - preferred X / vertical move при необходимости.
2. На exact soft-wrap boundary использовать **downstream affinity** для active collapsed caret.
3. Определять boundary по shaped `WrappedLineLayout`, без вызова `wrapped_text()` на каждый frame (он аллоцирует String).
4. Различать:
   - soft wrap;
   - hard newline;
   - boundary внутри multibyte/grapheme — запрещено;
   - Markdown hanging/list prefix mappings.
5. Source offset, selection и undo history не менять.

#### Tests

- wrap ровно после ASCII space;
- Cyrillic + space;
- multiple spaces/tabs;
- long word wrap without space;
- hard newline;
- list hanging indent;
- caret hit-test round-trip near boundary;
- soft-wrap width resize.

#### Acceptance

Caret логически справа от пробела, который визуально завершил предыдущую строку, рисуется у начала continuation visual line.

### 7.5.B. Enter при caret вне viewport

#### Baseline conflict

ADR-0031 прямо отвергает animated caret-follow для edit input и разрешает максимум bounded nudge. Пользователь теперь явно требует для far-offscreen Enter плавный переход и гарантированно видимый caret.

#### Narrow superseding rule

- ordinary typing/Enter **когда caret уже в safe viewport** — без animation/recenter;
- Enter, когда logical caret находится далеко выше/ниже текущего viewport из-за manual scroll — разрешает short coarse-to-precise animation к caret;
- destination при reveal from above — caret около **первой видимой строки editor** с небольшим top inset, не по центру.

#### Реализация

1. Перед/после Enter определить `caret visibility class` по текущему completed geometry:
   - visible/safe;
   - just outside edge;
   - far offscreen/unmaterialized.
2. Visible/edge используют existing immediate edge-follow.
3. Far offscreen:
   - coarse target: `DisplayMap.block_index_for_source_line(cursor_line)`;
   - scroll existing `editor_list` к target item/top inset;
   - короткая ease-out animation, ориентир 80–140 ms / 6–10 frames;
   - после materialization сделать одну exact shaped correction.
4. Separate `caret_reveal_generation`/token:
   - manual wheel/scrollbar/minimap/navigation/new edit cancels stale animation;
   - не переиспользовать minimap generation слепо.
5. Не показывать virtual title снова при reveal к content below title.
6. Не задерживать само insertion: source edit происходит сразу; анимация — только viewport response.

#### Tests/manual

- scroll caret далеко выше, нажать Enter;
- далеко ниже;
- target row cold/unmeasured;
- manual scroll во время animation отменяет её;
- второе Enter заменяет первый pending reveal;
- virtual title остаётся скрыт при target below;
- final caret реально в кадре и не остаётся за top clip.

---

## 7.6. Требование 6 — hotkeys: Markdown `*`, title Tab, spelling suggestions

### 7.6.A. Shift+8 wraps selected Markdown text in `*...*`

Baseline уже имеет `apply_markdown_wrap("*")`, используемый italic command.

#### Реализация

- intercept printable `*`/Shift+8 **только** когда:
  - active document;
  - non-empty editor selection;
  - editor writable;
  - `DocumentLanguage::is_markdown()`;
  - не rename/search/menu composition;
  - нет platform/control/alt modifier.
- вызвать существующий wrap helper;
- stop propagation, чтобы platform text input не вставил второй `*`.
- если selection пустая или language Python/Bash/PlainText — обычный `*` должен печататься как обычный символ.

Дополнительно сам `apply_markdown_wrap` должен иметь Markdown language guard, чтобы Cmd/Ctrl-I/B/strike/code не форматировали source как Markdown в `Code(...)` режиме.

#### Tests

Markdown selected UTF-8 text; empty selection; `Code("python")`; `Code("bash")`; PlainText; read-only; undo one transaction.

### 7.6.B. Tab из inline title rename → content start

Только `RenameSurface::Header`.

#### Desired sequence

1. Tab вызывает тот же normalized rename commit path, что Enter/click-out.
2. После успешного/no-op commit:
   - закрыть rename edit;
   - вернуть focus content editor;
   - cursor = `SourceOffset(0)`;
   - clear selection/IME marked state;
   - reveal source start.
3. Если rename rejected (duplicate/invalid/Git decision pending), не терять commit lifecycle.

Git preflight асинхронный: нужен pending intent `focus_editor_after_rename`, переносимый через `PendingGitRenameDecision`, чтобы Tab не bypass'ил Git history handling.

Tree/Flat rename Tab поведение не менять этим feature.

### 7.6.C. Spell suggestions popup

#### Platform capability

Current platform APIs это позволяют:

- macOS `NSSpellChecker` — guesses for a word range;
- Windows `ISpellChecker::Suggest` — список suggestions через `IEnumString`.

#### Выбранный hotkey

**Alt+Enter** (`Option+Enter` на macOS).

Причина: не конфликтует с Enter/Shift+Enter, соответствует «alternate action» и в baseline не должен быть занят; перед binding подтвердить `keymap.rs` conflict scan.

#### Behavior

Alt+Enter срабатывает, если:

- caret находится внутри cached misspelled range;
- либо caret стоит прямо у конца слова без пробела и предыдущий source position принадлежит range;
- document/revision совпадают;
- platform supports suggestions.

Suggestions запрашиваются **только on demand**, не при каждом spellcheck pass.

#### Worker/platform changes

- расширить spell worker отдельным request kind или отдельным bounded suggestion request;
- request: `DocumentId + Revision + exact source Range + word`;
- macOS bridge: reuse language selection and call system guesses;
- Windows bridge: добавить `Suggest` в COM declaration/bridge;
- dedupe suggestions, cap ~8–10;
- response guard проверяет тот же revision, range и что текущий source slice всё ещё равен queried word.

#### Popup state

Typed state, например:

```text
SpellSuggestionMenu
- document_id
- revision
- source_range
- suggestions
- selected_index
- anchor/caret point
```

Visual style переиспользует context-menu tokens, но state не должен конфликтовать с tree context menu.

Keys while open:

- Up/Down — selected item;
- Enter — replace whole misspelled source range;
- Escape — close, вернуть обычный editor input без source mutation;
- mouse click suggestion — same replace;
- outside click — close.

Replacement — одна `EditorAdapter` transaction/undo step, затем обычный `platform_edit_applied` + spell range rebase/background refresh.

Empty suggestions / unsupported platform: popup не показывать; можно краткое non-blocking status message.

#### Tests

- caret inside range / at end / after whitespace;
- stale revision response;
- empty suggestion list;
- arrows wrap/clamp according to context-menu convention;
- Escape no edit;
- Enter/mouse exact whole-word replacement + one undo;
- Cyrillic suggestions target-host runtime.

---

## 7.7. Требование 7 — Tree/Flat toolbar вниз + popup hit testing

### Layout

Текущий sidebar порядок условно:

```text
toolbar
file surface
optional git callout
vault footer
```

Новый порядок:

```text
file surface
optional git callout (или над toolbar, если он относится к file surface)
toolbar
vault footer
```

Toolbar должен быть **непосредственно над vault footer**. Верхний divider toolbar заменить на appropriate top border; не оставлять двойную границу.

Обе панели Tree и Flat используют тот же placement, без дублирования toolbar.

### Vault popup pass-through

Popup уже `.occlude()`, но trigger/outside close могут жить на разных pointer phases. Проблема «закрылось и снова открылось» типична для mouse-down-out → later click trigger.

#### Реализация

- выбрать один pointer phase для trigger toggle, предпочтительно `on_mouse_down(MouseButton::Left)`;
- trigger event stop propagation согласно GPUI convention;
- popup root occludes pointer events;
- click inside popup никогда не активирует toolbar/file rows под ним;
- outside close не должен в той же pointer sequence повторно открыть popup через trigger;
- добавить idempotent `close_vault_switcher()` helper вместо разношерстного state flipping.

### Acceptance

- toolbar в Tree/Flat всегда над vault;
- popup можно открыть и закрыть повторным click по имени vault;
- click по popup не проходит в toolbar;
- click outside закрывает один раз;
- popup rows/search работают;
- resizing sidebar не ломает footer.

---

## 7.8. Требование 8 — задержка paste + лишние blank lines

### Baseline root cause

`paste_editor_clipboard` делает:

1. GPUI plain text clipboard read;
2. **синхронно** вызывает `rich_clipboard::markdown_from_rich_clipboard`;
3. macOS rich path spawn'ит `/usr/bin/osascript`, fallback `pbpaste` + `textutil`;
4. Windows spawn'ит `powershell.exe`;
5. Linux может spawn `wl-paste`/`xclip`.

Это выполняется в foreground paste handler. Полсекунды на process startup/clipboard bridge — правдоподобный и устранимый hot path.

`markdown_from_rich_clipboard` ещё и `.trim()`'ит converted Markdown и выбирает rich payload, если он отличается от `plain_text.trim()`. HTML block conversion по правилам Markdown может вставлять paragraph/list blank lines даже когда пользователь ожидает буквально clipboard plain text.

### Обязательная диагностика

Перед рефакторингом добавить diagnostics-only timings:

- GPUI clipboard read;
- platform rich read;
- HTML/RTF→Markdown conversion;
- source insertion;
- total paste handler.

Не логировать clipboard content.

### Recommended Iteration 41 behavior

**Normal Cmd/Ctrl+V должен быть immediate plain-text paste.**

- читать `ClipboardItem.text()`;
- только нормализовать CRLF/CR → `\n`, если editor canonical newline policy это требует;
- не trim;
- не добавлять/удалять blank lines;
- вставлять в одном `EditorAdapter` edit.

Rich HTML→Markdown conversion вынести из normal foreground path.

Если product хочет сохранить rich paste из browser/Word:

- добавить explicit command/menu **Paste as Markdown** / **Paste Rich as Markdown**;
- platform child process/conversion выполнять off GPUI thread;
- commit результата только если target document/revision/selection intent валиден либо command freezes a clear replacement transaction;
- нельзя асинхронно вставить rich result позже поверх уже изменившегося cursor.

Предпочтение этой итерации: immediate plain paste + explicit rich action — минимально, предсказуемо и устраняет обе заявленные проблемы.

Если найден безопасный in-process rich MIME API без unsafe/new heavy dependency, можно сохранить standard rich paste, но только после измерения и ADR note. Не добавлять ad-hoc Objective-C FFI: `unsafe_code = forbid`.

### Tests

Plain paste exactness:

- `a\nb` → ровно одна newline;
- `a\n\nb` → ровно одна пустая строка;
- leading/trailing newlines preserved;
- CRLF canonicalized without extra row;
- selection replacement;
- Cyrillic/emoji;
- huge text reasonable latency.

Rich converter regression fixtures отдельно:

- paragraphs;
- ul/ol;
- Word/Pages-style payload;
- `<br>`;
- code/pre;
- tables if supported.

### Performance acceptance

Для plain clipboard normal paste:

- no `Command::new(...)` on foreground path;
- target perceived mutation ideally within one frame; diagnostic target <16–30 ms excluding OS clipboard read anomalies;
- no full projection/search/spell synchronous work beyond existing invalidation.

---

## 7.9. Требование 9 — file-name tooltip не перекрывает текст

### Baseline

`FileRowTooltip` добавляет небольшой `ml_2/mt_2`, но GPUI tooltip anchor остаётся pointer-local; длинный tooltip перекрывает имя.

### Реализация

1. Проверить API placement у pinned GPUI 0.2.2. Не полагаться на latest-only API.
2. Если native tooltip placement можно задать — единая policy:
   - preferred: **ниже row**, gap 4–6 px;
   - если снизу не помещается — **справа** от row/text;
   - затем clamp к window bounds.
3. Если API не позволяет контролировать placement:
   - реализовать bounded custom delayed tooltip overlay;
   - хранить только anchor row bounds/item id и content;
   - один overlay state, не tooltip per row.
4. Tooltip не должен перехватывать/прокидывать click в filename row.
5. Tree + Flat + search result, где используется `FileRowTooltip`, должны получить одну policy.

Не лечить большим `mt_8`: на bottom rows это снова перекроет текст.

### Acceptance

Tooltip никогда не лежит поверх имени файла, которое его вызвало; возле нижнего края корректно уходит вправо/вверх fallback.

---

## 7.10. Требование 10 — folder path в Flat Files max 1/3 ширины, trailing ellipsis

### Baseline

Folder label справа имеет фиксированный `max_w(rems(7.0))`, `overflow_hidden`, `whitespace_nowrap`; это не связано с panel width и не гарантирует `…`.

### Реализация

- использовать actual sidebar width, уже доступную/вычисляемую рядом с list rendering;
- `max_folder_label_width = max(0, sidebar_content_width / 3)` с учётом row padding/actions;
- filename остаётся flex priority и не должен ужиматься folder label'ом ниже разумного;
- trailing ellipsis через GPUI native truncate/line wrapper, если доступно; иначе shared measured truncation helper;
- не резать по числу Unicode chars вручную;
- tooltip полного folder path оставить доступным.

Лучше создать маленький shared text truncation helper, который затем можно использовать и для TTS filename (§7.16), если это не приводит к лишней абстракции.

### Tests/manual

- narrow/normal/wide sidebar;
- ASCII/Cyrillic/emoji path;
- very deep path;
- short path не получает ellipsis;
- folder label ≤ 1/3 usable row width.

---

## 7.11. Требование 11 — external edit должен обновлять editor даже visible/minimized

### Baseline

Watcher уже существует, но `start_watcher_service` сейчас делает:

```text
while watcher.hints.recv_blocking().is_ok() { ... full_reconcile ... }
```

То есть **содержимое `WatcherHint { paths, rescan }` теряется**.

`diff_snapshots` в основном видит metadata. Same-size edit с coarse/same mtime может не породить `Changed`, хотя watcher конкретно указал путь.

App rereads loaded document только по relevant deltas; fingerprint logic clean reload/conflict уже есть и его нужно сохранить.

### Реализация

1. Не выбрасывать `WatcherHint`.
2. Передавать normalized hinted paths/rescan до app side вместе с reconciliation result либо отдельным typed event.
3. После publication tree/deltas:
   - для **loaded documents**, чьи native paths входят в hint set, выполнить content reread/fingerprint даже если metadata delta отсутствует;
   - при `rescan/overflow` revalidate только loaded documents (не все vault bodies);
   - existing fingerprint сравнение решает, было ли реальное содержание изменено.
4. Atomic replace: учитывать old/new/renamed path и canonical spelling.
5. App self-save events:
   - fingerprint equals base → no false conflict/reload;
   - expected self operation window сохраняется.
6. Minimized/background safety:
   - watcher service продолжает принимать events независимо от visible frame rate;
   - при window/app re-activation сделать cheap loaded-doc fingerprint revalidation как fallback missed/coalesced events;
   - не вводить частый polling всех files.
7. Clean external change:
   - reload source;
   - preserve cursor/selection/top anchor если offsets ещё valid (clamp если нет);
   - invalidate projection/minimap/spell/search appropriately.
8. Dirty local document:
   - существующая conflict policy остаётся; не overwrite.

### Tests

- Changed delta normal;
- watcher hint с изменением content при same size/forced same mtime;
- self-save echo;
- dirty local + external edit conflict;
- atomic replace;
- rename while loaded;
- reactivation fallback;
- deleted external file.

### Manual

Редактировать открытый `.md` в VS Code/TextEdit:

- InkVault foreground;
- InkVault minimized 5–10 sec, потом вернуть;
- content должен обновиться без ручного file switch/reopen;
- dirty local state должен показать conflict, не потерять локальные байты.

---

## 7.12. Требование 12 — rename trim для Header/Tree/Flat + duplicate semantics

### Baseline bug

`commit_rename` использует `.trim()` только чтобы обнаружить полностью пустое значение. Дальше raw `edit.value` участвует в:

- equality/no-op;
- validation;
- Git target/preflight;
- `new_stem` actual filesystem operation.

### Реализация

В самом начале commit path:

1. `normalized = edit.value.trim().to_owned()`;
2. update `edit.value`, cursor/selection безопасно;
3. whitespace-only → existing collision-free fallback;
4. **normalized** использовать для:
   - equality с original;
   - validation;
   - sibling duplicate/path checks;
   - Git target;
   - filesystem rename;
   - pending Git rename state.

`trim()` должен удалить Unicode leading/trailing whitespace/newlines; internal whitespace сохранить.

Не делать trim только в UI paste handler — rename может измениться keyboard/native input и из нескольких surfaces.

### Tests

- `" foo "` → `foo`;
- `"\nfoo\t"` → `foo`;
- whitespace-only → default stem;
- `" existing "` правильно обнаруживает duplicate;
- existing original `foo` + input ` foo ` → no-op, не лишний filesystem rename;
- Markdown extension preserved;
- folder name;
- Header/Tree/Flat одинаково.

---

## 7.13. Требование 13 — click editor закрывает Git history + scrollbar в popup

### 7.13.A. Click editor closes history

#### Baseline

`on_key_down`/history flow уже использует Up/Down для `step_git_history_preview`; это сохранить.

`begin_editor_selection` при historical preview может return раньше, чем обычный caret placement; поэтому pointer click не закрывает popup/preview ожидаемым образом.

#### Реализация

1. На editor pointer-down **до historical-preview early return**:
   - если `git.history_open`, закрыть popup;
   - если активен historical preview, восстановить live editor projection/state.
2. Не использовать source offset, рассчитанный по historical preview layout, для live document вслепую.
3. Самый безопасный путь:
   - сохранить pointer window/local point + click modifiers/click count как pending intent;
   - close preview;
   - после live prepaint повторить hit-test по live geometry;
   - затем поставить caret.
4. Если popup открыт, но preview ещё не менял editor content/projection — можно закрыть и обработать click немедленно.
5. Keyboard Up/Down path не затрагивать.

### 7.13.B. Visible vertical scrollbar

`git_history_list` уже `ListState`; добавить visible track/thumb только когда `total > visible`.

Варианты:

- расширить `ScrollbarKind::GitHistory` и переиспользовать general drag/metrics;
- либо локальный fixed-row popup scrollbar, если generic extension усложняет editor/tree path.

Предпочитать reuse, если не вносит branching risk.

Track/drag pointer events occlude popup content; wheel остаётся native list scroll.

### Acceptance

- Up/Down всё ещё preview commits;
- click editor закрывает history и ставит caret в live document;
- > viewport commits показывает scrollbar;
- thumb drag/track scroll works;
- popup short list scrollbar скрыт.

---

## 7.14. Требование 14 — native rename в Flat Files

### Baseline

`RenameSurface` содержит только `Tree`, `Header`; `begin_rename_selected` всегда `Tree`. Flat row знает, что file может renaming, но не рендерит полноценный inline editor. Поэтому F2/context action фактически перескакивает в tree behavior.

### Реализация

1. Добавить `RenameSurface::Flat`.
2. `begin_rename_selected` выбирает surface по `SidebarPanelMode`:
   - Tree → Tree;
   - FlatFiles → Flat.
3. Flat row:
   - F2;
   - context menu Rename;
   - существующий rename gesture, если есть double-click semantics;
   должны вызвать `begin_rename_on(file_id, Flat)` без переключения panel mode.
4. В Flat render name slot показывать тот же single-line rename control/caret/selection/horizontal reveal semantics.
5. Не копировать десятки строк caret math: вынести маленький reusable `render_sidebar_inline_rename(...)` из tree path, если extraction локальна и не меняет architecture.
6. Пока renaming:
   - отключить drag candidate этой строки;
   - folder suffix справа скрыть/ужать;
   - row selection сохраняется;
   - Escape/Enter остаются в Flat list;
   - scroll anchor не прыгает в Tree.
7. Context-menu action должен знать origin surface. Если `ContextMenuTarget` сейчас не различает view, добавить explicit surface/view field вместо глобального «rename selected → Tree».
8. Commit использует общую trim/Git/duplicate path из §7.12.

### Tests

- F2 in Flat;
- context Rename in Flat;
- long filename caret horizontal reveal;
- Escape/no-op;
- Enter rename;
- duplicate/error stays inline Flat;
- Git preflight returns to Flat surface;
- no panel switch;
- rename preserves flat scroll/selection.

---

## 7.15. Требование 15 — повторный click по current vault закрывает menu без reopen

Эта проблема функционально связана с §7.7 popup pointer phases и должна чиниться **одним ownership change**, не отдельным timer/debounce hack.

### Реализация

- trigger click/mousedown = true toggle:
  - closed → open;
  - open → close;
- outside dismissal и trigger toggle не должны обрабатывать одну pointer sequence как два независимых события;
- запретить 50–100 ms «ignore click» таймер — это маскирует ownership bug.

### Tests

- open → same trigger close;
- rapid repeated clicks deterministic;
- click search field inside не closes/reopens;
- click toolbar behind popup не fires;
- keyboard Escape/outside click still close.

---

## 7.16. Требование 16 — TTS minimize, filename, prefetched next chunk

### 7.16.A. Minimize без stop

Baseline:

- `open_read_aloud_panel()` просто открывает panel;
- rail click уже может открыть его;
- `close_read_aloud_panel()` вызывает `state.stop` + `worker.stop` и скрывает panel.

Добавить отдельный handler:

```text
minimize_read_aloud_panel
  -> read_aloud_panel_open = false
  -> cx.notify
  -> НЕ state.stop
  -> НЕ worker.stop
  -> НЕ clear buffer/generation/status
```

Добавить top-right icon, например `read-aloud-minimize.svg`: короткая горизонтальная line в 16×16 grid, tooltip **Minimize**.

`X` оставить «Close/Stop» — не менять semantics без запроса.

Rail TTS click после minimize вызывает существующий opener и должен показать exact live state, продолжавший меняться в background.

### 7.16.B. Filename в gray status row

Источник имени — **document, который принадлежит ReadAloud plan**, а не текущий active document после user navigation.

В строке:

```text
Follow ... · chunk target ... — <file name>
```

- filename — display filename/source title consistent с vault;
- fixed status tokens не должны исчезать;
- filename container `flex_1/min_w(0)/nowrap`;
- trailing ellipsis по оставшейся ширине;
- tooltip может показывать полный relative path.

### 7.16.C. Next chunk должен использовать prefetched buffer

Baseline root cause:

- `WorkspaceWindow::move_read_aloud(...)` перед navigation вызывает `read_aloud_worker.stop()`;
- `ReadAloudState::move_sentence` увеличивает generation и `buffer.clear()`;
- worker reset очищает `waiting`, `synthesis`, `prepared`.

Это гарантированно уничтожает уже подготовленный следующий segment.

#### Required design

Для **Next sentence/chunk** добавить targeted skip/advance, не full reset.

State:

- сохранить current generation;
- current segment index → next;
- удалить/игнорировать только уже прошедший current buffer entry;
- сохранить buffer entries для target/future;
- status → Preparing/Playing в зависимости от ready state;
- follow state не сбрасывать.

Worker:

- новый request наподобие `SkipTo { generation, segment_index }`;
- остановить только текущий playback child, не `reset_worker`;
- удалить obsolete queue/prepared indices `< target`;
- **сохранить `prepared[target]`, synthesis[target], waiting[target] и future**;
- existing `request_is_known` предотвращает duplicate request;
- suppressed completion текущего killed playback не должен auto-advance второй раз.

`queue_read_aloud_window(generation)` после advance разрешено вызвать — dedup обязан увидеть cached target/future.

Для Previous/paragraph navigation можно оставить full reset в Iteration 41, если корректное cache-preserving backward seek требует значительно больше state. Не раздувать scope.

### TTS tests

- prepared next exists → Next starts it без нового synthesis request;
- next currently synthesizing → request не дублируется;
- waiting future remains;
- killed current playback late Finished не перескакивает ещё один segment;
- minimize не меняет generation/buffer/worker state;
- rail reopen отражает advanced playback while hidden;
- close X по-прежнему stop/clear;
- long Cyrillic filename ellipsized.

### TTS telemetry/manual

При diagnostics логировать segment ids/request dedup, не текст. Manual: дождаться prefetch next, нажать Next и убедиться по telemetry, что target использован из prepared/synthesis без повторного network/system render.

---

# 8. Cross-cutting implementation details

## 8.1. EditOutcome propagation — один раз, не patch-by-patch

Spell cache (§7.4), paste (§7.8), suggestion replacement (§7.6.C) и caret reveal (§7.5) затрагивают edit lifecycle. Сделать небольшой системный cleanup:

- editor mutation helper возвращает `EditOutcome`;
- `platform_edit_applied` получает outcome/intent;
- intent может различать `Typing`, `Enter`, `Paste`, `SpellReplacement`, `Formatting`, но не вводить enum, если достаточно пары флагов/typed cause уже существует.

Нужна ровно такая информация, какая нужна для range rebase и narrow Enter animation; не строить command bus.

## 8.2. Text truncation helper

Flat folder path и TTS filename требуют trailing ellipsis. Tooltip тоже может использовать bounds.

Если GPUI 0.2.2 имеет подходящий native truncation — использовать его. Иначе один app-level helper, основанный на TextSystem/shaped width, а не char count. Не делать три раздельных «обрезать N символов».

## 8.3. Popup ownership

Vault switcher, spell suggestions, Git history не должны использовать timers для устранения click-through. Общая принципиальная схема:

- owner state explicit;
- one pointer phase per toggle;
- `.occlude()`/stop propagation;
- outside dismissal separate from trigger toggle;
- keyboard priority while popup open.

Не обязательно создавать общий PopupManager в Iteration 41: это уже архитектурная переработка.

## 8.4. Async generation guards

Сохранять generation/revision guards для:

- search;
- spell suggestions;
- caret reveal animation;
- TTS;
- filesystem reconcile/reload.

Любой late result должен быть безопасно discard'нут.

---

# 9. Рекомендуемый порядок выполнения Iteration 41

## Stage 0 — Baseline integrity / reproduce

1. распаковать чистый `obs_v40`;
2. manifest/hash baseline;
3. прочитать current ADR/reports;
4. native `cargo fmt --all --check`;
5. reproduce warning/search logs;
6. target corpus probe `Варса`;
7. сохранить diagnostic measurements paste/minimap/spell.

**Gate:** не переходить к broad coding, пока не понятны Windows fmt discrepancy и search corpus semantics.

## Stage 1 — Source hygiene + small infrastructure

- fix real fmt parse issue, если воспроизводится;
- EditOutcome plumbing;
- shared viewport observation/truncation helper, если нужны;
- new icons/action declarations;
- ADR draft с measured search result.

## Stage 2 — Search first

Search — крупнейший correctness risk и уже имеет user reproduction. Выполнить:

- options model/UI;
- corpus-correct match semantics;
- occurrence results/caps;
- tests/benchmark;
- ADR/handbook final search wording.

Не откладывать search в конец, где не останется времени на benchmark.

## Stage 3 — Editor geometry/input

- minimap observation;
- soft-wrap caret downstream affinity;
- offscreen Enter animation;
- spell underline rebase;
- spell suggestions;
- Shift+8 + title Tab.

Порядок важен: geometry и edit outcome должны стабилизироваться до popup/decoration polish.

## Stage 4 — Sidebar/rename/Git/watch

- toolbar bottom + vault trigger fix;
- tooltip placement;
- flat folder ellipsis;
- unified rename trim + Flat rename;
- Git history close/scrollbar;
- watcher hint propagation/external reload.

Rename trim и Flat rename сделать одним change set, чтобы не чинить commit semantics дважды.

## Stage 5 — Paste + TTS

- убрать foreground rich clipboard subprocess path;
- exact plain newline behavior;
- TTS minimize/status filename/cache-preserving next.

## Stage 6 — Native gates / manual matrix / artifact

- full `just check`;
- target-host macOS/Windows smoke;
- debug telemetry;
- manifest diff;
- final report + archive.

---

# 10. Test strategy

## 10.1. Unit/core tests

Добавить/расширить tests рядом с ownership:

- `editor_adapter` edit outcome/rebase helper;
- `search-index` options/query/ranges/limits/Cyrillic;
- minimap source→visual observation helpers;
- rename normalization helper;
- watcher hint path normalization/loaded-doc selection;
- read_aloud worker skip/cache retention.

Не пытаться unit-test'ить всё через `WorkspaceWindow` без необходимости.

## 10.2. App-level state tests

В `window.rs`/app test helpers:

- spell range rebase;
- Markdown language guard;
- soft-wrap affinity helper;
- vault trigger state transition;
- rename surface choice;
- offscreen reveal generation cancellation;
- paste plain text normalization;
- popup key routing.

## 10.3. Search regression fixture

Расширить существующий search fixture либо добавить небольшой deterministic fixture с:

- десятками файлов;
- >100 occurrences;
- Cyrillic;
- prefix/exact/infix controls;
- mixed case;
- paths/titles collisions;
- regex special chars.

High-cardinality benchmark fixture остаётся отдельным от correctness fixture.

## 10.4. Platform tests

### macOS

- NSSpellChecker multilingual + suggestions;
- standard paste latency;
- external TextEdit/VS Code modification visible/minimized;
- GPUI tooltip/popup layering.

### Windows

- embedded PowerShell/C# spell bridge parse/runtime;
- `ISpellChecker::Suggest`;
- normal paste no PowerShell spawn;
- watcher external modification;
- UTF-16 range conversions.

Linux paths не должны регрессировать, но primary acceptance для system spell suggestions — macOS/Windows.

---

# 11. Performance budgets / anti-regression rules

### Search

- no body reading on GPUI thread;
- regex scan cancellable;
- result virtualization preserved;
- benchmark before FTS prefix index schema change;
- diagnostics reports truncation rather than silently dropping hits.

### Spellcheck

- no platform suggestions per keystroke;
- rebase O(misspellings), bounded ~2048;
- no full-document diff after each edit.

### Minimap/caret

- reuse completed prepaint geometry;
- no full document measurement;
- caret animation only far-offscreen Enter, not ordinary typing.

### Paste

- normal plain paste no child process;
- no async late source mutation race;
- exact newline preservation.

### Filesystem

- watcher `rescan` fallback revalidates loaded docs only;
- no perpetual all-vault content polling.

### TTS

- Next must not duplicate synthesis when target already waiting/synthesizing/prepared;
- minimize zero worker/state reset.

---

# 12. Exact expected checks

Все команды выполнять из repo root на supported project host.

## 12.1. Fast targeted loop

```bash
cargo fmt --all --check
cargo test -p inkvault-core --locked
cargo test -p inkvault-search-index --locked
cargo test -p inkvault-app --locked
```

Если `inkvault-app` bin test compilation слишком тяжёлый, всё равно не заменять его одним `cargo check`: перед merge нужен workspace gate.

## 12.2. Canonical full gate

```bash
just audit-source
just fmt-check
just clippy
just test
just deny
just check
```

`just check` уже повторяет составные gates; в final report можно указывать как отдельный aggregate run и не выдавать пропущенные subcommands за passed.

## 12.3. Build/run

```bash
cargo build --workspace --locked
just debug-dev
```

Performance/reference:

```bash
just perf-dev
just bench-search
```

Для search telemetry:

```bash
INKVAULT_RENDER_TELEMETRY=1 \
INKVAULT_RENDER_TELEMETRY_INTERVAL_MS=4000 \
cargo run -p inkvault-app --locked -- --diagnostics
```

## 12.4. Warning/future incompatibility diagnostic

Не является blocker Iteration 41 сам по себе для transitive crates, но зафиксировать отдельно:

```bash
cargo report future-incompatibilities --id 1
```

Не пытаться обновлять pinned dependencies только ради этого без отдельного dependency decision.

---

# 13. Manual verification matrix — обязательна перед SUCCESS

## Search

1. В supplied vault ввести `Варса`; сравнить число matches с independent corpus probe.
2. Toggle Match case и проверить mixed-case fixture.
3. Whole word исключает substring внутри длинного token.
4. Regex valid/invalid.
5. Smart Match RU→EN layout recovery и OFF strict mode.
6. >100 occurrences видны/счётчик отражает total; truncation явно указана.

## Minimap/editor

7. Resize editor width: marker height меняется только согласно фактически видимому диапазону.
8. Caret blink/selection не меняют marker.
9. Drag marker после resize не прыгает.
10. Caret после wrap-space — в начале continuation line.
11. Scroll далеко от caret, Enter — edit сразу, viewport плавно возвращается, final caret на первой видимой row/top inset.
12. Manual scroll во время reveal cancels animation.

## Spell

13. Набирать в длинном документе: underlines вне edited word не исчезают.
14. Alt+Enter на ошибке → popup; Up/Down/Enter/Escape/mouse.
15. После replacement Undo возвращает ровно предыдущее слово.

## Hotkeys/rename

16. Markdown selection + Shift+8 wraps `*...*`.
17. Python/Bash/PlainText не wrapping; `*` печатается.
18. Header rename + Tab commits/no-op and focus content byte 0.
19. Tree/Flat/Header trim spaces/newlines; duplicate uses trimmed value.
20. F2/context Rename in Flat остаётся Flat.

## Sidebar/UI

21. Tree/Flat toolbar над vault footer.
22. Vault name open/close same trigger; no reopen.
23. Popup blocks click-through to toolbar.
24. File tooltip below/right, never on top of filename.
25. Flat folder path ≤ one-third panel, trailing ellipsis.

## Git

26. Up/Down history preview works.
27. Click editor closes history/preview and places live caret.
28. Long commit history shows scrollbar; drag/wheel works.

## External edits

29. External edit while InkVault visible → reload clean document.
30. External edit while minimized → reload on event/reactivation.
31. Dirty local doc + external change → conflict, no silent overwrite.
32. Same-size external edit still detected when watcher hints path.

## Paste

33. Plain `a\nb` pasted exactly, no extra row.
34. Leading/trailing/newline sequences preserved.
35. Paste appears immediately; diagnostics shows no platform child process on normal path.
36. Explicit rich paste, если оставлен, не races with later edits.

## TTS

37. Start TTS, minimize panel: audio/render continues.
38. Rail reopens exact state.
39. Gray row shows current TTS document filename with ellipsis.
40. Wait until next chunk prefetched, press Next: no duplicate request, prefetched audio reused.
41. X still stops TTS according to baseline semantics.

---

# 14. Anticipated changed/new files

Это **ожидаемая карта**, а не требование менять каждый файл. В final report перечислить фактически изменённые.

### Likely changed

- `crates/app/src/ui/window.rs`
  - search controls/options dispatch;
  - minimap viewport observation use;
  - caret affinity/reveal;
  - edit outcome/spell rebase plumbing;
  - rename Flat/Header Tab/trim;
  - toolbar/vault popup/tooltips;
  - Git history interaction;
  - external watcher app handling;
  - TTS panel controls/status.
- `crates/app/src/models/search_state.rs`
- `crates/app/src/spellcheck.rs`
- `crates/app/src/platform/macos.rs`
- `crates/app/src/platform/windows.rs`
- `crates/app/src/rich_clipboard.rs`
- `crates/app/src/plugins/read_aloud.rs`
- `crates/app/src/app_events.rs`
- `crates/app/src/commands.rs`
- `crates/app/src/keymap.rs`
- `crates/app/src/ui/icons.rs`
- `crates/core/src/session.rs`
- `crates/core/src/vault/watcher.rs`
- `crates/core/src/vault/reconcile.rs` only if typed hint propagation belongs there;
- `crates/search-index/src/model.rs`
- `crates/search-index/src/query.rs`
- `crates/search-index/src/lib.rs`
- `crates/search-index/src/reader.rs`
- `crates/search-index/src/query_intelligence.rs` only if Smart Match behavior changes;
- `scripts/source-audit.sh`;
- `CHANGELOG.md`.

### Likely new assets

- `crates/app/assets/icons/search-regex.svg`
- `crates/app/assets/icons/search-match-case.svg`
- `crates/app/assets/icons/search-whole-word.svg`
- `crates/app/assets/icons/search-smart-match.svg`
- `crates/app/assets/icons/read-aloud-minimize.svg`

### Docs

- `docs/adr/0032-iteration-41-search-editor-geometry-and-runtime-coherence.md`
- `docs/adr/README.md`
- `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`
- `docs/iteration_reports/inkvault-iteration-41-report.md` **в конце реализации**;
- этот planning document можно оставить как historical execution brief.

### Files not to touch by default

- dependency versions/Cargo.lock — только если действительно добавляется/меняется dependency, что сейчас не планируется;
- plugin public WIT/ABI;
- packaging;
- unrelated renderer architecture.

---

# 15. Decision gates / known uncertainty

## 15.1. `Варса` exact semantics неизвестны из лога

Лог доказывает healthy index и 0 hits, но не содержит vault content. Поэтому нельзя заранее объявить root cause только body-prefix. Corpus probe обязателен.

**Gate:** exact vs prefix vs infix determines implementation/ADR.

## 15.2. Windows formatter log не совпадает с archive

Archive имеет `r##`; user log выглядит как другой delimiter/checkout.

**Gate:** reproduce formatter на фактическом Iteration 41 checkout; не вносить фиктивный diff.

## 15.3. Spell suggestions platform runtime

Primary APIs существуют, но JXA/PowerShell/COM bridge behavior и языковые providers нужно подтвердить на target hosts. Linux-only unit tests не дают SUCCESS.

## 15.4. Tooltip placement API

Проверить именно GPUI 0.2.2. Если public API не даёт placement, custom overlay допустим, но без general popup subsystem rewrite.

## 15.5. Rich paste product semantics

Если normal paste обязательно должен превращать HTML→Markdown, нужен отдельный non-blocking/in-process design. Рекомендованный default Iteration 41 — literal plain paste быстро, explicit Rich/Paste as Markdown отдельно.

## 15.6. Minimap architecture wording

Предыдущий handbook специально делал minimap height stable source-unit based. Новое требование требует actual visible extent. Не менять silently: coherent completed-prepaint observation + ADR amendment.

---

# 16. Definition of Done для Iteration 41

Iteration 41 можно объявить **SUCCESS** только если одновременно:

1. native formatting/clippy/tests/check проходят на supported machine;
2. warning/error из supplied `obs40_test` либо воспроизведён и исправлен, либо документирован как non-reproducible checkout drift с clean current run;
3. search `Варса` на reproduction vault подтверждён independent corpus count и UI выдаёт корректные matches;
4. Regex/Case/Whole word/Smart Match имеют deterministic semantics и tests;
5. minimap marker соответствует actual visible editor extent без frame flicker;
6. spell underlines не исчезают wholesale на каждом edit;
7. soft-wrap caret downstream affinity и offscreen Enter reveal manual-тестированы;
8. все три hotkey features работают с language/revision guards;
9. Tree/Flat toolbar/vault popup/tooltips/folder truncation отработаны;
10. normal paste не spawn'ит rich clipboard subprocess foreground и не добавляет blank lines;
11. external edits visible/minimized обновляют clean document и сохраняют dirty conflict protection;
12. rename trim одинаков на Header/Tree/Flat, native Flat rename не прыгает в Tree;
13. Git history pointer close + scrollbar работают, keyboard preview не сломан;
14. TTS minimize сохраняет playback/render state, status показывает правильный file, Next reuses prefetch;
15. source manifest/diff не содержит необъяснимых удалений;
16. ADR/handbook/report отражают фактически принятые architecture changes;
17. final archive не содержит `target/build/dist/node_modules`, caches, secrets, runtime logs.

Если target-host macOS/Windows checks недоступны, status должен быть **PARTIAL**, а не SUCCESS, с точными not-run commands/reasons.

---

# 17. Формат final Iteration 41 report

После реализации создать:

`docs/iteration_reports/inkvault-iteration-41-report.md`

с разделами:

- `Status: SUCCESS / PARTIAL / BLOCKED`;
- что сделано;
- изменённые/новые файлы: путь → что/зачем;
- architecture decisions/ADR;
- Checks: command → passed/failed/not-run → reason;
- exact build/run/manual verify commands;
- known limitations;
- что важно следующей итерации.

Не вставлять полный source и огромный diff.

Final result archive implementation iteration:

`inkvault-iteration-41-result.zip`

— полный repo без generated/build/cache/secret/log payloads.

---

# 18. Primary API verification for planning

Перед планом перепроверены актуальные platform/library capabilities, важные для Iteration 41:

- Apple AppKit `NSSpellChecker` имеет API guesses для указанного word range и возвращает possible substitution strings; значит on-demand suggestions возможны без нового spell library.
- Windows Spell Checking API `ISpellChecker::Suggest` возвращает suggestions через `IEnumString` и поддерживается начиная с Windows 8 desktop API; значит Windows path тоже реалистичен.
- GPUI 0.2.2 `TextLayout` предоставляет `line_layout_for_index`, `position_for_index` и wrapped layout boundaries; soft-wrap caret affinity можно реализовать в существующем shaped layout path без source mutation.

Эти primary API facts не отменяют обязательный runtime check на macOS/Windows и pinned GPUI behavior tests.

---

## 19. Итоговая цель Iteration 41

Iteration 41 — не «16 независимых UI фиксов». Она должна закрыть четыре класса second-order проблем, уже проявившихся после Iteration 38–40:

1. **coherent geometry** — minimap/caret/popup positions должны опираться на одну актуальную completed layout truth;
2. **revision-preserving responsiveness** — spell decorations и paste не должны визуально/временно обнуляться из-за тяжёлого или слишком строгого lifecycle;
3. **explicit search semantics** — healthy index не равен useful search; query modes, body matching, result granularity и caps должны стать измеримыми и видимыми;
4. **state-preserving UI transitions** — Flat rename, external reload, Git history close, vault popup и TTS minimize/next должны менять только тот state, который пользователь попросил изменить.

При соблюдении этих принципов все заявленные пункты можно реализовать локальными совместимыми изменениями без смены editor/search/TTS архитектуры и без новых тяжёлых dependencies.
