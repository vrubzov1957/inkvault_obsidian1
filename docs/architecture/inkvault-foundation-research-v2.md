# InkVault — Foundation Research & Architecture v2

**Дата:** 2026-09-03  
**Статус:** основной согласованный foundation research; заменяет `inkvault-foundation-research-v1.md` как архитектурную базу проекта  
**Рабочее имя:** InkVault  
**Целевая команда:** 1–2 разработчика  
**Приоритет платформ:** macOS → Windows → Linux  
**Базовая продуктовая гипотеза:** локальный Markdown-vault с UX, близким к Obsidian, но с нативным редактором и системно низкой задержкой на больших vault'ах.

> **Баннер (2026-11-10, итерация 111).** GPUI-часть этого документа обновлена: вместо
> `gpui = 0.2.2` проект использует `gpui-pre = 0.3.9` и `gpui-pre-platform = 0.3.9` (exact pins), см.
> [ADR-0253](../adr/0253-iteration-111-gpui-is-the-pinned-pre-snapshot.md). `floem-editor-core`, rope,
> tree-sitter, SQLite, watcher и остальной стек не менялись. Строки с `0.2.2` ниже — запись
> исходного решения и источников на 2026-09-03, а не текущая версия.

> Основа v2: исходная постановка/problem pack, `inkvault-novice-research-v1.md`, `inkvault-foundation-research-v1.md` и независимый `inkvault-foundation-research-review-v1.md`. Review не принят автоматически: каждое существенное изменение ниже либо подтверждено первичным источником, либо разрешено через исходные продуктовые ограничения и стоимость поддержки для команды 1–2 человека.

## Changelog v1 → v2

### Оставлено

- **GPUI остаётся основным UI-кандидатом**, но только через Phase 0 feasibility gate;
  ~~использовать опубликованный `gpui 0.2.2`~~ — с итерации 111 используется `gpui-pre 0.3.9`
  (ADR-0253), exact pin и committed `Cargo.lock` сохранены.
- **Не писать buffer/cursor/selection/undo с нуля:** `floem-editor-core 0.2.0` остаётся базой editor semantics за собственным адаптером.
- **`DisplayMap` остаётся ключевой собственной подсистемой** для source↔visual mapping, hidden delimiters, replacement objects, caret/selection/hit-testing.
- **Canonical document coordinate = UTF-8 byte offset.** UTF-16 и tree-sitter `Point` — адаптерные/производные координаты.
- **Viewport/block virtualization**, bounded invalidation и отсутствие O(document) layout на вводе остаются обязательными.
- **Filesystem = durable source of truth**, индекс/кэши = disposable derived state вне vault.
- **Watcher events = hints; filesystem reconciliation = truth.**
- **SQLite FTS5 + отдельный Quick Open matcher** остаются самым простым поисковым профилем для маленькой команды; Tantivy не добавляется без benchmark evidence.
- **Без Tokio по умолчанию:** GPUI executor для orchestration, blocking ownership SQLite/watcher — отдельные threads/actors.
- **Raw frontmatter в MVP**, без YAML round-trip.
- **Atomic replacement + explicit dirty conflict state**, macOS-first release и benchmark-first development остаются фундаментальными решениями.

### Изменено

- **Rope dependency исправлена:** published `floem-editor-core 0.2.0` зависит от `lapce-xi-rope 0.3.2`, а не `0.4.0`. В Phase 0 прямую dependency на rope не добавляем; используем `floem_editor_core::xi_rope`.
- **Tree-sitter pin обновлён до `0.26.13`:** review фиксировал `0.26.11`, но на 2026-09-03 опубликован более новый stable `0.26.13`. `tree-sitter-md 0.5.3` остаётся текущим и допускает `tree-sitter = "0.26"`.
- **Markdown parsing:** default path — `tree_sitter_md::MarkdownParser` + `MarkdownTree` с feature `parser`, а не собственная orchestration двух parser'ов.
- **Save protocol усилен:** перед commit требуется optimistic base-fingerprint check; watcher больше не является единственным guard от lost update.
- **File identity разделена:** `DocumentId/FileId` стабилен для tracked object, `CurrentPath` — изменяемое свойство.
- **Non-UTF8 paths:** не считаются полноценно поддержанными в MVP. FS boundary остаётся `PathBuf`, но редактируемые/индексируемые note paths должны round-trip как UTF-8; unsupported entries нельзя lossy-переименовывать или перезаписывать.
- **SQLite cancellation:** `InterruptHandle` хранится у coordinator, который может вызвать `interrupt()` с другого thread/context; один blocking worker не должен пытаться отменить сам себя через свою же очередь.
- **Search input:** default UI не передаёт raw FTS5 expression; используется literal-safe query builder. Jump-to-match вычисляется по актуальному source snapshot, а не доверяет старому offset/snippet.
- **GPUI built-ins first:** `InputHandler`, variable-height `List`, `prompt_for_paths`, `prompt_for_new_path`, `reveal_path`, `open_with_system` проверяются до собственного platform/layout кода.
- **Ранние crate boundaries упрощены:** Phase 0 начинается с `app + core + search-index`; дальнейший split editor/markdown/vault — только после стабилизации реальных интерфейсов.
- **Reveal semantics уточнены:** в MVP raw Markdown раскрывается в текущем edit context — обычно текущая logical line, а для многострочных конструкций содержащий logical block. Exact element-level parity с Obsidian не является blocker первой версии.
- **Scope очищен от гипотез source synthesis:** backlinks panel, language-aware fenced-code highlighting и true typo-tolerant body search не считаются обязательным MVP, потому что исходная problem statement их не фиксировала как requirement.
- **iCloud:** обычные iCloud Drive folders поддерживаются best-effort через общий filesystem/conflict protocol. `NSFileCoordinator/NSFilePresenter` не добавляются в cross-platform core без отдельного first-class iCloud requirement.

### Почему

Изменения v2 следуют трём правилам: фактическая совместимость published dependency graph важнее документационных предположений; data-safety важнее удобства watcher-driven реализации; для команды 1–2 человека platform-native и mature reusable components предпочтительнее собственных абстракций, если они закрывают тот же контракт.

### Что всё ещё требует supplement / spike

1. **Phase 0 dependency lock supplement:** реальный minimal workspace, `cargo metadata`, `cargo tree -d`, `cargo deny check`, MSRV/toolchain и release builds на трёх ОС. Документ не заменяет lockfile.
2. **Exact reveal UX supplement:** только если понадобится более точная element-level parity с Obsidian, чем выбранная line/block rule.
3. **iCloud coordination spike:** только если продукт обещает first-class concurrent shared-file semantics, а не best-effort обычной папки.
4. **Performance envelope calibration:** 20k notes / 500 MB / 5 MB note остаётся engineering fixture, пока не собран реальный representative corpus.
5. **Accessibility/text-services spike:** screen-reader exposure, keyboard-only navigation, dictation/system text services и IME geometry должны быть проверены на реальном GPUI editor prototype.
6. **Advanced filesystem semantics:** hard links, сохранение ACL/xattrs/SELinux metadata и полноценные non-UTF8 paths — отдельный supplement, если они становятся продуктовым требованием.

## 0. Executive summary

### Рекомендованная архитектура

Для MVP оставить **GPUI как основной UI-фреймворк**, но не строить базовую editor semantics самостоятельно.

Согласованный stack:

- **UI / windowing / GPU rendering / text shaping / platform input:** `gpui-pre = 0.3.9` из crates.io (ADR-0253; изначально было `gpui = 0.2.2`), exact pin.
- **Editor semantics:** `floem-editor-core = 0.2.0` за тонким InkVault adapter: buffer, revisions/deltas, undo/redo, cursor/selection, movement, line endings.
- **Rope:** transitive `lapce-xi-rope = 0.3.2`, доступный через `floem_editor_core::xi_rope`; не добавлять direct `0.4.0` рядом.
- **Markdown syntax model:** `tree-sitter = 0.26.13` + `tree-sitter-md = 0.5.3` с feature `parser`; default API — `MarkdownParser` + `MarkdownTree`.
- **Собственная продуктовая подсистема:** `DisplayMap` / `VisualBlock` для source→visual projection, hidden delimiters, replacements, caret/selection/hit-testing.
- **Coordinate bridge:** canonical UTF-8 byte offsets + bounded UTF-8↔UTF-16 mapping для GPUI `InputHandler` + line/point mapping для tree-sitter.
- **Vault / watcher:** filesystem scan + `notify-debouncer-full = 0.7.0` (`notify 8.2.0`), events как hints, reconcile как authoritative observation.
- **Document identity:** stable in-process `DocumentId/FileId`; текущий path — mutable property, не identity объекта.
- **Safe save:** `atomic-write-file = 0.3.1` + expected-base fingerprint check перед commit + explicit conflict state; symlinked notes не редактируются в MVP.
- **Full-text:** bundled SQLite через `rusqlite = 0.40.2` (bundled SQLite 3.53.2), FTS5 `unicode61` + BM25; raw FTS syntax пользователю по умолчанию не expose.
- **Quick Open:** `nucleo = 0.5.0`, если MPL-2.0 разрешена license policy; matcher boundary остаётся заменяемым.
- **Concurrency:** GPUI executor для координации; blocking SQLite — dedicated worker ownership; query cancellation вызывается извне worker thread через `InterruptHandle`.
- **Derived cache:** только OS cache/application-support location, keyed by vault root; никакой обязательной `.inkvault` metadata в пользовательском vault.
- **Repository на старте:** `app`, `core`, `search-index`; split `core` на более мелкие crates позже, если реальные interfaces это оправдают.
- **Packaging:** `cargo-packager 0.11.8`; `cargo-dist 0.32.0` optional после стабилизации raw packaging pipeline; updater не MVP.

### Что является product contract, а что engineering hypothesis

Из исходной постановки считаются твёрдыми:

- vault = обычная папка с Markdown и изображениями;
- дерево файлов слева;
- основной Markdown editor справа;
- live preview с раскрытием Markdown syntax около текущего edit context;
- быстрый startup/navigation/search на больших vault'ах и длинных notes;
- Rust + GPUI как исходный технологический курс;
- plugin ecosystem не приоритет.

Не считаются твёрдыми без отдельного решения:

- backlinks panel day one;
- true edit-distance typo search;
- top-N language syntax highlighting в fenced blocks;
- exact Obsidian element-level reveal parity;
- конкретные числа 20k/500MB/5MB как пользовательская гарантия;
- first-class iCloud file coordination.

### Главный архитектурный риск

Главный риск проекта — **не SQLite и не watcher**, а editor projection, где source Markdown и visual representation имеют разную геометрию, но должны вести себя как один документ для caret, selection, IME, mouse hit-testing, vertical movement и undo.

Поэтому до feature-heavy UI обязателен Phase 0:

1. GPUI `InputHandler` + `floem-editor-core` + bounded UTF-16 coordinate mapping.
2. `MarkdownParser/MarkdownTree` + `DisplayMap` на large note.
3. GPUI variable-height `List` как первый virtualization primitive; собственный height index только если он провалит spike.
4. 20k-file tree + Quick Open + SQLite FTS с literal-safe query path.
5. Data-safety spike: delayed watcher + external write + autosave не должен давать silent overwrite.
6. Exact dependency/license graph через реальный Cargo workspace.

Если A/B/C требуют чрезмерного собственного platform/editor plumbing, fallback — full Floem. Vault/search/document contracts при этом сохраняются.

# 1. Продуктовая постановка

## 1.1. Проблема

Референсный workflow — Obsidian:

- vault как обычная папка;
- Markdown-файлы и attachments принадлежат пользователю, а не приложению;
- дерево файлов слева;
- основной редактор справа;
- Live Preview — форматирование видно прямо при редактировании, а Markdown syntax проявляется около текущего cursor/edit context;
- quick-open и полнотекстовый поиск;
- внутренние ссылки между заметками.

Боль, которую должен решать InkVault: при росте vault и отдельных заметок пользователь начинает замечать задержки в старте, навигации, длинных документах и поиске. В InkVault производительность — не оптимизация «после MVP», а часть product contract.

## 1.2. Основная ценность

InkVault не должен пытаться стать «Obsidian с другим UI». Первая версия должна быть:

> **очень быстрым локальным Markdown notebook для больших vault'ов с качественным Live Preview, быстрым tree/quick-open/search и без web runtime.**

Если функция заметно расширяет поверхность продукта, но не помогает этому обещанию, она по умолчанию deferred.

## 1.3. Принципы продукта

1. **Local files first.** `.md` и attachments на диске — единственный durable source of truth пользовательского контента.
2. **No lock-in.** Закрытие InkVault не должно оставлять заметки в собственном формате.
3. **UI thread is sacred.** Ни один filesystem call, SQLite query, полный parse, image decode или массовый scan не выполняется синхронно на foreground path.
4. **Derived data is disposable.** Индекс, link cache, session acceleration можно удалить и пересобрать.
5. **Incremental everywhere.** Edit → маленький buffer delta → incremental syntax update → dirty visual blocks → repaint only viewport.
6. **Measure, не предполагать.** Производительность закрепляется benchmark corpus и SLO, а не ощущением разработчика.
7. **Маленькая команда важнее архитектурной красоты.** Не вводить сервисы, runtimes, базы и абстракции без измеримой причины.
8. **Не исполнять содержимое заметки.** Raw HTML, scripts, remote embeds и плагины не входят в MVP.

---

# 2. Success criteria и performance SLO

Ниже — **предлагаемые engineering targets**, а не утверждение об уже достигнутых цифрах. Их нужно превратить в бенчмарки до feature work.

## 2.1. Benchmark corpus

Базовая машина для воспроизводимых замеров:

- Apple Silicon M2-class;
- 16 GB RAM;
- актуальная поддерживаемая macOS;
- release build;
- vault на локальном SSD.

Стандартный synthetic vault:

- **20,000 Markdown files**;
- **5,000 local images**;
- около **500 MB Markdown text** суммарно;
- смешанная глубина директорий;
- имена и содержимое: ASCII + Cyrillic + CJK + emoji;
- часть файлов содержит ссылки и большие code blocks.

Large-note fixture:

- один `.md` файл **5 MB**;
- либо минимум **100,000 logical lines**;
- заголовки, списки, ссылки, inline formatting, images, fenced code.

## 2.2. Foreground budget

Обязательное требование:

- **никаких FS/SQLite/full-scan операций на UI thread**;
- p95 собственного CPU work в обработчике типичного key event — **≤ 4 ms**;
- keypress должен попадать в ближайший доступный frame; на 60 Hz полный budget кадра 16.7 ms, на 120 Hz — 8.3 ms;
- parse/layout, который не укладывается в локальный budget, переходит в background и публикуется только при совпадении document revision.

## 2.3. UX performance targets

На benchmark corpus после warm-up:

| Операция | Target |
|---|---:|
| Quick Open, первые результаты | p95 < 20 ms |
| Global FTS, первые 50 результатов, warm index | p95 < 60 ms |
| Переключение на уже открытый tab | визуально в следующий frame |
| Открытие небольшого файла с warm metadata | p95 < 50 ms до editable state |
| Ввод в 5 MB note | без foreground long tasks > 8 ms |
| Скролл large note | без построения layout всего документа |
| Первичный full-vault scan | background; UI остаётся usable |
| Initial indexing | background; поиск по уже проиндексированной части разрешён |

Дополнительно логировать p50/p95/p99 для:

- edit command;
- incremental syntax parse;
- visual block rebuild;
- text shaping visible viewport;
- SQLite query;
- file tree reconcile;
- image decode.

**Не делать hard pass/fail benchmark на shared GitHub runners:** latency там шумная. CI может ловить крупные регрессии по throughput; строгие latency gates — на фиксированном local/self-hosted benchmark host.

---

# 3. Scope

## 3.1. MVP

### Vault

- Открыть произвольную локальную папку как vault.
- Последний vault запоминается.
- Никакой миграции формата: `.md` и attachments остаются обычными пользовательскими файлами.
- Tree слева:
  - folders;
  - Markdown files;
  - supported local images по имени;
  - create / rename / delete / move через команды/context actions.
- Drag-and-drop tree polish не обязателен.
- External changes обнаруживаются watcher + reconciliation.
- `.git`, `.obsidian` и системный мусор не индексируются; `.obsidian` по умолчанию скрыт, но не модифицируется.
- FS boundary использует `PathBuf`; **редактируемые и индексируемые relative note paths в MVP должны быть valid UTF-8**. Non-UTF8 entries не конвертируются lossy для последующей записи и помечаются unsupported/skipped.
- Symlink recursion выключен; symlinked Markdown note как editable target не поддерживается в MVP.

### Editor

- Несколько tabs, один active editor на pane.
- Plain Markdown editing с:
  - undo/redo;
  - multi-byte Unicode;
  - grapheme-safe cursor movement;
  - clipboard;
  - mouse/keyboard selection;
  - macOS IME composition;
  - Russian input, Japanese IME и emoji как обязательные fixtures.
- Live Preview MVP:
  - headings;
  - bold / italic / strikethrough;
  - inline code;
  - fenced code block как корректно оформленный monospaced block;
  - unordered/ordered lists;
  - task lists;
  - blockquotes;
  - Markdown links;
  - basic `[[wikilink]]`;
  - local inline images.
- **Reveal rule:** текущий edit context показывается raw Markdown. Обычно это current logical line; для многострочных конструкций, где локальное раскрытие ломает геометрию/семантику, раскрывается containing logical block. Exact element-level reveal — post-MVP improvement, не foundation blocker.
- Language-aware highlighting fenced-code blocks не нужен для первой product loop; code block rendering должен быть архитектурно готов к будущим injections/highlighters.
- Local image loading только из разрешённого vault path.
- Raw HTML не исполняется и не превращается в web content.

### Save / conflict safety

- Debounced autosave.
- Atomic replace вместо truncate-in-place.
- Dirty/saving/saved/error/conflict state видим приложению.
- Каждый save job несёт immutable snapshot revision и expected disk/base fingerprint.
- Непосредственно перед commit выполняется base check; mismatch переводит document в external conflict и отменяет commit.
- Если диск изменился извне:
  - clean buffer → safe reload;
  - dirty buffer → conflict state, autosave paused;
  - минимум `Keep Mine`, `Reload Disk`, `Save Copy`.
- Close/quit не может объявить document saved, пока outcome outstanding durable save неизвестен.
- Никакого silent overwrite внешней правки.

### Navigation

- Quick Open по filename/path.
- `[[wikilink]]` click/command → переход к заметке.
- Markdown link к local `.md` → переход в vault.
- Дубликаты basename разрешаются детерминированно; если однозначности нет — picker.

### Search

- Global full-text search по Markdown contents.
- BM25 ranking.
- Filename/title weighted выше body.
- Snippet + jump-to-match.
- Default query mode — literal-safe/token search; raw FTS5 expression не принимается напрямую из UI.
- Stale-result suppression; длинный текущий SQLite query может быть physically interrupted с coordinator thread/context.
- Jump-to-match перепроверяет текущий source snapshot, потому что файл мог измениться после выдачи результата.
- Incremental reindex после успешного сохранения/подтверждённого external change.
- Индексация не блокирует editing.
- True typo-tolerant edit-distance body search не является MVP requirement. Body substring/trigram режим добавляется только после UX+size benchmark.

### App state

- Theme light/dark/system.
- Font size.
- Recent vault.
- Open tabs / active tab.
- Cursor и scroll для недавних файлов.
- Expanded tree folders.

## 3.2. Deferred scope

Не включать в MVP:

- plugin API;
- Obsidian plugin compatibility;
- пользовательский CSS/theme ecosystem;
- graph view;
- backlinks panel;
- tags browser;
- Properties/frontmatter editor;
- Dataview/Templater;
- Canvas/Excalidraw;
- PDF annotations;
- Mermaid;
- MathJax/LaTeX rendering;
- WYSIWYG tables;
- polished nested embeds / block refs;
- mobile;
- sync;
- collaboration/CRDT;
- encryption layer;
- semantic/embedding search;
- true typo-tolerant global full-text search;
- body trigram index by default;
- remote image fetch;
- raw HTML execution;
- auto updater;
- Mac App Store;
- multiple simultaneous vault windows;
- drag-and-drop tree polish;
- language-aware highlighting для десятков fenced-code languages;
- exact element-level Obsidian reveal parity;
- full non-UTF8 editable-path support;
- symlink/hard-link preserving edit semantics;
- first-class iCloud coordinated shared-file semantics.

Эти пункты deferred не потому, что «не нужны вообще», а потому что исходная постановка не делает их частью главной ценности: быстрый vault/tree/editor/search. Для команды 1–2 человека они не должны вытеснять editor latency и data safety.

# 4. Framework decision: GPUI vs Floem vs webview

## 4.1. Вариант A — GPUI (`gpui-pre` 0.3.9) + floem-editor-core — **рекомендован**

### Почему

- GPUI создан для GPU-accelerated desktop UI и проверен классом приложения Zed: большой editor, file tree, много state, низкая latency.
- Он предоставляет low-level control, необходимый для нестандартного `DisplayMap`.
- На 2026-09-03 официальный crate `gpui 0.2.2` опубликован на crates.io; с итерации 111 используется maintained-снимок `gpui-pre 0.3.9` (ADR-0253).
- Не нужно переиспользовать GPL application/editor code Zed.
- `floem-editor-core` позволяет не писать самый скучный и багогенный кусок text editor semantics самостоятельно.

### Цена

- GPUI остаётся pre-1.0 и быстро меняется.
- Документация слабее, чем у mainstream GUI frameworks.
- Live-preview viewport, hit-testing и IME bridge всё равно наши.
- Смешение GPUI view layer + Floem editor core требует чёткой boundary; нельзя протащить Floem UI types в app.

### Условие выбора

GPUI считается финально утверждённым **только после Phase 0 feasibility gate**.

## 4.2. Вариант B — полный Floem 0.2.0

### Плюсы

- Native Rust UI.
- Уже встроен editor view того же семейства, что используется Lapce.
- Меньше glue вокруг editor semantics/layout.
- MIT.
- Может существенно сократить количество собственного editor plumbing.

### Минусы

- Obsidian-style source hiding/replacement всё равно требует custom display/layout work.
- UI/editor API тоже не является «застывшим».
- Есть смысл переходить только если GPUI spike показывает, что мы слишком много переписываем вокруг input/layout.

### Роль

**Основной fallback**, а не параллельный второй UI implementation.

## 4.3. Вариант C — Tauri 2 + CodeMirror 6

### Плюсы

- Самый быстрый путь к функционально богатому Markdown editor.
- Готовая зрелая web editor ecosystem.
- IME/selection/accessibility сильно дешевле инженерно.

### Минусы

- Возвращает webview/DOM/JS boundary именно в тот слой, где проект хочет доказать latency advantage.
- Возникает Rust ↔ JS state split.
- Performance thesis становится слабее и сложнее отличить продукт от существующих Electron/WebView решений.

### Вывод

Не выбирать, пока native path проходит Phase 0.

## 4.4. Почему не «просто взять Zed editor»

`gpui` лицензирован Apache-2.0, но application crates Zed лицензируются отдельно; основной Zed codebase преимущественно GPL-3.0-or-later. В частности editor/multi-buffer application code нельзя автоматически считать permissive только потому, что UI framework permissive.

Для InkVault логика простая:

- использовать официально опубликованные permissive GPUI crates;
- не копировать/подключать Zed editor implementation;
- license policy проверять по **реальному `cargo metadata` graph**, а не по репозиторию верхнего уровня.

---

# 5. Dependency policy и проверенный stack

Изменчивые факты ниже перепроверены по upstream/registry sources на 2026-09-03. Exact Cargo graph всё равно считается подтверждённым только после создания minimal workspace и committed lockfile.

| Подсистема | Рекомендация | Зафиксированная версия | License / замечание |
|---|---|---:|---|
| UI | `gpui-pre` (lib `gpui`) + `gpui-pre-platform` | `=0.3.9` | Apache-2.0; registry-снимок `zed/main`, не `zed/main` напрямую (ADR-0253) |
| Editor semantics | `floem-editor-core` | `=0.2.0` | MIT |
| Rope | через `floem_editor_core::xi_rope` | transitive `0.3.2` | **не** добавлять direct `0.4.0` в Phase 0 |
| Incremental parser | `tree-sitter` | `=0.26.13` | MIT; current stable checked 2026-09-03 |
| Markdown grammar/wrapper | `tree-sitter-md` + `parser` feature | `=0.5.3` | MIT; `MarkdownParser`/`MarkdownTree` |
| SQLite wrapper | `rusqlite` + `bundled` | `=0.40.2` | MIT; bundles SQLite 3.53.2 |
| Quick Open | `nucleo` | `=0.5.0` | MPL-2.0; explicit policy decision |
| Watcher | `notify-debouncer-full` | `=0.7.0` | stable release; depends on `notify ^8.2.0` |
| Atomic save | `atomic-write-file` | `=0.3.1` | BSD-3-Clause; symlink/metadata limitations must be handled |
| Packaging | `cargo-packager` | `0.11.8` | MIT/Apache-2.0 |
| Release orchestration | `cargo-dist` | `0.32.0` | optional |
| Dependency audit | `cargo-deny` | tool version pinned in CI | licenses/advisories/sources/bans |

Утилитарные dependencies (`serde`, hashing, tempdir, file-lock helper и т.д.) добавлять только по реальной потребности. Не превращать foundation table в shopping list crates.

## 5.1. GPUI registry vs current Zed main

Опубликованный `gpui 0.2.2` существует на crates.io и объявляет `sum_tree = gpui_sum_tree 0.2.2`. Опубликованный `gpui_sum_tree 0.2.2` имеет runtime dependencies `arrayvec`, `log`, `rayon` и не содержит `ztracing`.

Текущий `zed/main` — **другой graph**: current `crates/gpui/Cargo.toml` прямо объявляет `ztracing.workspace = true`; current `ztracing` лицензирован `GPL-3.0-or-later`. Поэтому нельзя делать вывод о registry release по current monorepo и наоборот.

Foundation policy:

```toml
gpui = { package = "gpui-pre", version = "=0.3.9" }
gpui-platform = { package = "gpui-pre-platform", version = "=0.3.9" }
```

- committed `Cargo.lock`;
- `cargo deny check` в CI;
- unknown/git sources denied by default;
- MPL-2.0 только как осознанное исключение для Nucleo, если принято;
- любой переход на git GPUI — новый graph/license audit;
- это engineering policy, не юридическое заключение.

## 5.2. `floem-editor-core` и rope: исправленный контракт

Published `floem-editor-core 0.2.0` зависит от:

```toml
[dependencies.lapce-xi-rope]
version = "0.3.2"
features = ["serde"]
```

и re-export'ит его как:

```rust
pub use lapce_xi_rope as xi_rope;
```

Следовательно, foundation v1 был фактически неверен в формулировке «`lapce-xi-rope 0.4.0`, уже используемый editor core».

**Решение v2:**

- direct `lapce-xi-rope` dependency в Phase 0 не добавлять;
- использовать типы через `floem_editor_core::xi_rope` или через собственный adapter API;
- не смешивать 0.3.x и 0.4.x rope types в одном editor contract;
- переход на 0.4.x возможен только вместе с проверенным editor-core fork/release и отдельным migration benchmark.

Причина выбора `floem-editor-core` не меняется: он уже даёт buffer/cursor/selection/movement/editor/line-ending semantics, которые не являются уникальной ценностью InkVault.

## 5.3. Tree-sitter: версия и wrapper

На 2026-09-03 current stable `tree-sitter` — `0.26.13`, опубликованный 2026-08-23. `tree-sitter-md 0.5.3` остаётся latest release и в Rust manifest допускает `tree-sitter = "0.26"` за optional feature `parser`.

Использовать:

```toml
tree-sitter = "=0.26.13"
tree-sitter-md = { version = "=0.5.3", features = ["parser"] }
```

`tree-sitter-md` уже предоставляет `MarkdownParser`, `MarkdownTree`, `MarkdownCursor` и `MarkdownTree::edit()`, который синхронно обновляет block tree и inline trees. Писать собственную dual-parser lifecycle orchestration до доказанного gap — лишняя сложность.

Важно: maintainers grammar по-прежнему предупреждают о parse inaccuracies и позиционируют её прежде всего как syntax information source. Поэтому tree-sitter используется для editor projection/highlighting, но не как authority для destructive Markdown rewrite.

## 5.4. Реальный graph — обязательный Phase 0 artifact

Markdown-список версий не доказывает, что стек одновременно:

- resolves без нежелательных duplicate type versions;
- проходит выбранный stable Rust toolchain/MSRV;
- собирается с нужными features на macOS/Windows/Linux;
- проходит license/source policy.

До durable-core implementation нужен минимальный workspace и свежие результаты:

```text
cargo metadata
cargo tree -d
cargo deny check
cargo build --release
```

Если actual resolution расходится с таблицей, authority имеет lockfile/metadata, а research документ обновляется отдельно.

# 6. Repository / module architecture

Для команды 1–2 человека architectural boundaries нужны, но пять public-ish internal crates до Phase 0 создают лишнюю API/trait бюрократию. Поэтому v2 различает **initial physical layout** и **target logical boundaries**.

## 6.1. Initial physical layout

```text
inkvault/
├─ Cargo.toml
├─ Cargo.lock
├─ rust-toolchain.toml
├─ deny.toml
├─ crates/
│  ├─ app/                    # GPUI binary/views/platform glue
│  ├─ core/                   # editor, markdown projection, vault/domain modules
│  └─ search-index/           # SQLite schema + blocking writer/search worker
├─ fixtures/
│  ├─ markdown/
│  └─ benchmark-vault/
└─ benches/
```

`core` содержит обычные modules, не giant god-object:

```text
core::document
core::editor
core::coordinates
core::markdown
core::display_map
core::vault
core::paths
core::save
core::links
```

## 6.2. Dependency direction

```text
             ┌──────────────┐
             │     app      │
             │     GPUI     │
             └──────┬───────┘
                    │
           ┌────────┴────────┐
           ▼                 ▼
    ┌─────────────┐   ┌──────────────┐
    │    core     │◄──│ search-index │
    │ no GPUI     │   │ no GPUI      │
    └─────────────┘   └──────────────┘
```

`search-index` может зависеть от маленьких domain DTO/IDs из `core`; `core` не зависит от SQLite/search-index. `app` склеивает оба слоя.

Главный invariant:

> **Только `app` зависит от GPUI.**

Editor adapter внутри `core::editor` — единственное место, которое должно знать прямой API `floem-editor-core`.

## 6.3. Когда split делать позже

После Phase 0 можно физически выделить `editor-core`, `markdown-engine`, `vault-core`, если это даёт конкретный выигрыш:

- независимые compile/test boundaries;
- dependency/license isolation;
- реально стабильные interfaces;
- предотвращение нежелательной dependency direction.

Не split ради эстетики. Если trait существует только потому, что два локальных module оказались в разных crate, boundary выбран слишком рано.

# 7. Runtime state architecture

## 7.1. UI entities

В `app` держать небольшое количество GPUI Entities:

### `AppModel`

- current `VaultId`;
- current window/layout;
- global command state;
- recent vaults/settings.

### `VaultModel`

- immutable-ish tree snapshot/version;
- mapping `rel_path → NodeId`;
- open documents registry;
- watcher/reconcile status;
- indexing status.

### `EditorViewState`

- active `DocumentId`;
- cursor/selection view state;
- viewport;
- scroll anchor;
- current reveal block/line;
- composition/IME transient state;
- `DisplayMap` cache handle.

### `SearchState`

- query string;
- query generation;
- results;
- selected result;
- search in-flight state.

## 7.2. Не использовать глобальный `Arc<RwLock<AppState>>`

Такой объект быстро превращается в:

- contention;
- сложно объяснимые lock-order bugs;
- background code, который случайно мутирует UI state;
- трудно тестируемые гонки.

Правило:

- mutable document/editor state принадлежит foreground model;
- background jobs получают **immutable snapshots + revision**;
- результат background job содержит revision;
- если revision устарел — результат выбрасывается.

Для persistent rope snapshot дешёвый clone особенно полезен.

---

# 8. Editor architecture

## 8.1. Source model

Canonical document state:

```text
Document
├─ DocumentId                 # stable while tracked
├─ CurrentPath(PathBuf)       # mutable on rename/move
├─ TextBuffer                 # adapter around floem-editor-core
│  ├─ Rope (xi_rope 0.3.2 through editor-core)
│  ├─ revision
│  ├─ undo/redo
│  ├─ cursor/selection transforms
│  └─ line ending mode
├─ CoordinateIndex
│  ├─ byte ↔ UTF-16 mapping
│  └─ line starts / tree-sitter Point support
├─ DiskState
│  ├─ last_saved_revision
│  ├─ base_disk_fingerprint
│  ├─ last_seen_fingerprint
│  └─ conflict_state
└─ SyntaxState
   ├─ syntax_revision
   └─ MarkdownTree
```

`MarkdownParser` принадлежит parser worker/owner, а не обязательно каждому immutable snapshot.

### Canonical offset

**`SourceOffset = usize` в UTF-8 bytes.**

Почему:

- editor rope APIs и deltas естественно работают с byte ranges;
- tree-sitter `InputEdit` требует byte positions;
- source `.md` в поддержанном editing path — UTF-8;
- visual mapping привязывается к source bytes, а не к platform text units.

UTF-16 нельзя делать canonical только потому, что его требует IME. Он остаётся platform adapter coordinate.

## 8.2. Coordinate conversion contract

GPUI `InputHandler` принимает/возвращает ranges в UTF-16 units для всего document. Tree-sitter `InputEdit` дополнительно требует row/column `Point`, где column выражен byte offset внутри строки.

На large note запрещён линейный пересчёт от начала документа на каждый IME callback.

Foundation contract:

- UTF-8 byte ↔ UTF-16 document offset: **O(log n) + bounded local scan** или эквивалентная стратегия;
- byte ↔ `(row, byte_column)` для tree-sitter: O(log n) или лучше через rope/line index;
- edit инвалидирует только затронутые line/metric regions;
- combining marks, surrogate pairs, emoji ZWJ, Cyrillic, Japanese IME — обязательные tests;
- source→visual mapping никогда не округляет внутрь invalid UTF-8 boundary;
- coordinate caches versioned document revision.

Точный data structure выбирается в Phase 0 по benchmark. Requirement — complexity и correctness, не конкретный container.

## 8.3. GPUI ↔ editor input bridge

Начать с GPUI `InputHandler`, не с собственного macOS/Windows IME layer.

Обязанности InkVault adapter:

- key/command → editor-core edit command;
- mouse hit-test → source byte offset через `DisplayMap`;
- source selection → UTF-16 selection для platform input;
- UTF-16 replacement/marked ranges → source byte ranges;
- IME composition state;
- bounds for range / candidate-window geometry;
- committed composition как единая логическая edit transaction, а не шумный undo sequence.

Test matrix:

- ASCII;
- Cyrillic;
- combining marks;
- emoji + ZWJ;
- Japanese IME;
- Korean IME, если доступен QA;
- mixed-script selection;
- composition рядом со hidden Markdown delimiters и replacement objects.

IME — release blocker.

## 8.4. Incremental Markdown parse

Использовать `tree_sitter_md::MarkdownParser` + `MarkdownTree` как default path.

После edit:

1. editor adapter формирует source delta и `InputEdit`;
2. current `MarkdownTree` получает `edit(&InputEdit)`;
3. parser запускает `parse`/`parse_with_options` с old tree;
4. результат публикуется как `SyntaxSnapshot { revision, tree }`;
5. stale revision не может стать current syntax state.

`MarkdownTree` уже содержит block tree и inline trees. Опускаться к двум raw `tree_sitter::Parser` instances только если benchmark или необходимая extension lifecycle докажет реальный gap wrapper API.

### Foreground или background?

Не вводить догму «всегда background»:

- маленький incremental parse, доказанно укладывающийся в foreground budget, может выполняться inline;
- при превышении порога — background snapshot task;
- threshold определяется benchmark;
- пока новый syntax snapshot не готов, editor продолжает работать на предыдущей projection, а current edit context можно временно показывать raw.

## 8.5. Text encoding и line endings

MVP editing contract:

- source note должен декодироваться как UTF-8;
- invalid UTF-8 никогда не проходит через lossy decode → overwrite path;
- invalid UTF-8 note открывается как unsupported/read-only/error state, пока не появится отдельная encoding feature;
- UTF-8 BOM detection/preservation policy фиксируется в implementation handbook и покрывается fixtures;
- LF/CRLF mode отслеживается editor core/adapter и сохраняется предсказуемо;
- mixed line endings не нормализуются молча «для красоты»;
- final newline не добавляется/удаляется неявно.

## 8.6. Tree-sitter не меняет source

Tree-sitter используется для:

- syntax ranges;
- block boundaries;
- inline style ranges;
- code fence boundaries;
- visual projection hints.

Он **не используется** как authority для:

- переписывания Markdown;
- normalization;
- semantic migration;
- destructive AST transformations.

Это сознательная граница, потому что upstream `tree-sitter-markdown` прямо предупреждает о неточностях parse output и ориентируется прежде всего на syntax/highlighting use cases.

# 9. Live Preview: ключевая собственная подсистема

## 9.1. Почему одного syntax tree недостаточно

При source:

```md
Это **жирный** текст и ![[image.png]].
```

неактивная строка визуально может стать:

```text
Это жирный текст и [IMAGE].
```

Значит:

- часть source bytes скрыта;
- часть bytes имеет другой font weight;
- image syntax заменяется объектом другой ширины/высоты;
- caret всё равно должен адресовать исходный Markdown;
- selection/copy работает по source;
- mouse click по визуальному text должен вернуться в source offset.

Нужен отдельный mapping layer.

## 9.2. `DisplayMap`

Рекомендуемая модель:

```rust
// Псевдо-типы, не обязательный точный API.
enum VisualRun {
    Text {
        source: Range<SourceOffset>,
        style: TextStyleId,
    },
    Hidden {
        source: Range<SourceOffset>,
    },
    Replacement {
        source: Range<SourceOffset>,
        object: VisualObjectId,
    },
    Break,
}

struct VisualBlock {
    source: Range<SourceOffset>,
    runs: Vec<VisualRun>,
    estimated_height: f32,
}
```

`DisplayMap` обязан поддерживать:

- `source_offset -> visual position`;
- `visual x/y -> source_offset`;
- source selection → visual highlight rects;
- hidden delimiter mapping;
- replacement object mapping;
- reflow после изменения width;
- cache invalidation по revision + reveal state.

## 9.3. MVP reveal semantics

Исходный product requirement — Markdown syntax должен проявляться около текущего focus/edit context, а не постоянно занимать визуальное место.

Для MVP фиксируется bounded rule:

> **Обычно current logical line с primary caret показывается raw. Для многострочной конструкции, где line-only reveal делает структуру двусмысленной или ломает replacement/layout semantics, raw показывается containing logical block.**

Это ближе к исходной формулировке «строка/элемент», чем blanket «весь active block всегда raw», но не заставляет первую версию повторять все edge cases Obsidian Live Preview.

Дополнительные правила:

- selection через несколько blocks раскрывает затронутые editing blocks по одному детерминированному rule;
- переход caret обычно инвалидирует старый и новый reveal region, не весь document;
- source остаётся неизменным;
- exact nested element reveal может быть добавлен после стабилизации mapping/IME и не должен менять document model.

## 9.4. Projection pipeline

```text
Rope snapshot
   │
   ├──> tree-sitter block/inline ranges
   │
   ├──> InkVault extension overlay ([[wikilinks]], ![[embeds]])
   │
   ▼
Projection builder
   │
   ├── styles
   ├── hidden delimiters
   ├── local image replacements
   └── block boundaries
   ▼
DisplayMap / VisualBlocks
   │
   ▼
Viewport layout + GPUI TextSystem
   │
   ▼
GPU paint
```

## 9.5. Не форкать Markdown grammar для InkVault syntax в MVP

`[[wikilink]]`, `![[embed]]` и подобные Obsidian extensions лучше сначала обрабатывать небольшим **linear overlay scanner** по релевантным syntax ranges.

Fork grammar означает:

- собственные conflicts при каждом upstream update;
- генерацию parser artifacts;
- более сложный fuzz/testing surface;
- большой maintenance cost ради нескольких extensions.

Fork оправдан только если overlay scanner объективно не может обеспечить корректную projection.

---

# 10. Viewport, layout и большие документы

## 10.1. Никогда не layout'ить весь note

Для 5 MB / 100k lines нельзя на каждый edit:

- строить AST → rich spans для всего файла;
- shape все glyphs;
- вычислять все image sizes;
- создавать GPUI element на каждую строку.

Держать:

- block index;
- approximate/known block heights;
- visible range;
- overscan;
- layout cache только рядом с viewport.

## 10.2. Block-level virtualization

Viewport работает с logical Markdown blocks:

- paragraph;
- heading;
- list item/group;
- fenced code;
- image/embed block;
- quote.

Для простых lines возможна 1:1 granularity, но модель не предполагает fixed row height.

**Default Phase 0 primitive — GPUI `List`.** В `gpui 0.2.2` он предназначен для большого количества differently-sized elements и по умолчанию может измерять только visible items. Upstream требует вызвать `ListState::splice` или `reset`, если offscreen item height изменился.

Это напрямую важно для InkVault: reveal state, image decode и width/font change могут менять block height. Поэтому spike должен доказать:

- корректное уведомление list state о height changes;
- отсутствие scroll jumps при reveal/image reflow;
- bounded work при offscreen changes;
- точный editor hit-testing поверх list item geometry.

Собственный `BlockLayoutIndex`/prefix-height tree писать только если GPUI `List` не выполняет эти критерии.

## 10.3. Cache keys

Projection/layout cache должен зависеть минимум от:

```text
(document_revision,
 syntax_revision,
 source_block_range,
 reveal_state,
 viewport_width,
 theme/font metrics)
```

Изменение caret обычно инвалидирует **два блока**: старый reveal block и новый reveal block, а не весь document.

---

# 11. Local images

## 11.1. MVP policy

Поддерживать local:

- PNG;
- JPEG;
- WebP;
- GIF как static first frame допустим в MVP;
- SVG только если выбранный GPUI path безопасно и предсказуемо декодирует его; иначе deferred.

## 11.2. Path security

Markdown image reference сначала разрешается относительно note/root policy, затем:

1. normalize path;
2. resolve symlink/canonical target, где это возможно;
3. проверить, что target разрешён внутри vault root;
4. только затем читать/декодировать.

`../../outside.png` не должен становиться автоматическим произвольным file reader.

Remote `http://`/`https://` images в MVP **не загружаются**. Это сохраняет offline contract и не допускает tracking beacon из заметки.

## 11.3. Decode

Image decode:

- background;
- keyed cache `(canonical path, mtime/size)`;
- publish to UI only after decode;
- limit decoded dimensions/memory, чтобы случайный giant image не убил process.

---

# 12. Vault / filesystem architecture

## 12.1. Identity model

Path не должен одновременно быть object identity, display string и storage locator.

Минимальная модель:

```text
DocumentId / FileId          # stable while tracked
CurrentPath: PathBuf         # mutable
DisplayPath: String          # UI/search only
```

DB `files.id` является derived-cache identity. Runtime `DocumentId` не обязан быть вечным UUID на диске, но open document/tab должен переживать rename/move без превращения в «новый документ».

## 12.2. UTF-8 path policy

FS boundary хранит `PathBuf`/`OsString`, чтобы scan/watch code не падал на необычном filesystem entry.

Но MVP **не обещает round-trippable editing non-UTF8 note paths**:

- editable/indexed Markdown relative path должен быть valid UTF-8;
- unsupported path нельзя превращать в lossy string и затем писать/rename обратно;
- UI может показать lossy diagnostic label только как display aid;
- такой entry помечается unsupported/skipped и не попадает в `rel_path TEXT UNIQUE` как ложная identity.

Это сознательное упрощение для macOS-first приложения и маленькой команды. Полный Unix byte-path support — отдельный supplement.

## 12.3. Initial scan

Background scan:

- iterative `std::fs::read_dir` или `walkdir` после benchmark;
- не следовать symlink recursion по умолчанию;
- ignored dirs фильтровать рано;
- публиковать tree snapshot/batches без блокировки UI;
- unsupported paths/encodings учитывать в scan status, а не silently rewrite.

Для 20k entries parallel walker не нужен без измеренного bottleneck.

## 12.4. Watcher

Использовать `notify-debouncer-full 0.7.0`, который строится на `notify 8.2.0` и умеет нормализовать часть rename/noisy sequences.

Ключевой принцип:

> **Watcher event = hint; filesystem observation/reconciliation = truth.**

После batch events:

- reconcile affected path/dir;
- overflow/rescan flag → subtree/root rescan;
- storm events (`git checkout`, sync) → coalesce latest state;
- при app focus допустим дешёвый health reconcile;
- PollWatcher fallback — только для FS/backend, где native events ненадёжны/недоступны.

## 12.5. Rename/delete state transitions

Handbook должен реализовать и тестировать явно:

- external rename clean open file → тот же `DocumentId`, новый `CurrentPath`;
- external rename dirty open file → сохранить object identity, перейти в state, где save target не меняется молча без reconciliation;
- external delete clean → deleted/missing state, без phantom save;
- external delete dirty → conflict/missing state, local buffer сохраняется в памяти;
- case-only rename на case-insensitive filesystem;
- InkVault-initiated rename и его watcher echo;
- rename while save job in flight.

## 12.6. Self-write suppression

Atomic save сам создаёт watcher events. Нельзя «ignore next event».

Хранить bounded `RecentWrite` record:

- `DocumentId`/path;
- expected post-save fingerprint;
- save generation;
- short lifetime.

Watcher reconciliation сравнивает disk state с ожидаемым и не создаёт ложный external conflict. Этот механизм **не заменяет pre-commit base check** из save protocol.

# 13. Save model и data safety

## 13.1. Atomic replacement — необходим, но недостаточен

`truncate + write` может оставить partial file. `atomic-write-file 0.3.1` пишет replacement и делает новые contents видимыми при commit/replace.

Но atomic replace решает crash/partial-write problem, **не logical lost-update problem**. Если другой процесс изменил note, InkVault не должен поверх него commit'ить stale dirty snapshot только потому, что watcher event ещё не пришёл.

## 13.2. Save request и optimistic base check

Каждый save job:

```text
SaveRequest {
  document_id,
  snapshot_revision,
  snapshot_text,
  target_path,
  expected_base_fingerprint,
}
```

`expected_base_fingerprint` происходит из disk version, на которой основан текущий local buffer. Практическая fingerprint policy может комбинировать metadata и content hash; safety-sensitive path не должен полагаться только на watcher ordering.

Перед replacement commit:

1. проверить, что `DocumentId` всё ещё соответствует ожидаемому target;
2. получить current disk fingerprint;
3. mismatch → **не commit**, вернуть `ExternalConflict`;
4. match → commit atomic replacement;
5. получить post-save fingerprint;
6. publish success только с `snapshot_revision` и post-save fingerprint;
7. если current buffer уже новее snapshot — document остаётся Dirty.

Это optimistic concurrency guard. Он значительно сужает lost-update race, но обычная cross-platform filesystem API не даёт универсальной transactional compare-and-swap для произвольного файла; последний TOCTOU window нужно честно считать residual risk. Если first-class coordinated iCloud/shared-file semantics становятся requirement, нужен platform-specific coordination spike.

## 13.3. State machine

```text
Clean(base=F0)
  │ edit
  ▼
Dirty(rev=N, base=F0)
  │ debounce
  ▼
Saving(snapshot=N, expected=F0)
  │ precondition mismatch
  ├──────────────────────────► Conflict
  │
  │ commit success
  ▼
Saved(snapshot=N, disk=F1)
  │ current_rev == N
  ├──────────────► Clean(base=F1)
  │ current_rev > N
  └──────────────► Dirty(current_rev, base=F1)
```

Save error (permission/disk full/etc.) никогда не очищает dirty state.

## 13.4. External conflict actions

Минимум:

- **Keep Mine** — повторное сохранение только после явного user action и новой проверки target state;
- **Reload Disk** — destructive discard local dirty buffer после подтверждения;
- **Save Copy** — local buffer в другой path, используя platform path prompt.

Автоматический 3-way merge не MVP.

## 13.5. Close / quit contract

Нужны явные transitions:

- close while save in flight;
- close with dirty unsaved error;
- conflict during shutdown;
- user cancels close;
- save rev N completed, while buffer already N+1.

Window/process не закрывается «как будто всё сохранено», пока outcome обязательного durable save неизвестен.

## 13.6. Symlink, hard link и metadata policy

Upstream `atomic-write-file 0.3.1` документирует важные ограничения:

- target path, являющийся symlink, будет заменён как symlink entry, а не изменит его target;
- Unix может пытаться сохранять permissions/ownership, но ownership preservation ограничен правами процесса;
- non-Unix crate не обещает preservation permissions/ownership;
- timestamps, ACLs, xattrs и SELinux contexts не сохраняются на всех платформах.

Поэтому MVP policy:

- symlinked Markdown note как editable file **не поддерживается**; scan не следует symlink recursion;
- hard-link preserving semantics не обещаются; если hard-link condition удаётся обнаружить, autosave должен безопасно отказаться/потребовать explicit path copy, а не молча менять topology;
- Unix mode bits сохранять там, где выбранный API это поддерживает и тесты подтверждают;
- ACL/xattr/SELinux preservation не обещать без отдельной реализации;
- platform release tests фиксируют фактическое поведение APFS/NTFS/ext4.

# 14. Search architecture

Поиск разделён на две задачи: Quick Open и body full-text. Это разные UX/algorithms и не должны быть одним индексом «потому что поиск».

## 14.1. Quick Open

Corpus in-memory:

```text
(file_id, rel_path, file_name, title)
```

Default candidate — `nucleo 0.5.0` high-level matcher, потому что он рассчитан на interactive fuzzy filtering большого item set. MPL-2.0 должна быть явно разрешена product/license policy.

Matcher boundary остаётся узким, чтобы заменить implementation без изменения UI/domain.

## 14.2. Global full-text search

Default — SQLite FTS5 через `rusqlite 0.40.2` с `bundled` SQLite 3.53.2.

Почему не Tantivy:

- один derived DB;
- простой incremental CRUD;
- BM25/snippet/highlight primitives уже есть;
- target scale не доказал необходимость второго search engine;
- recovery = delete/rebuild cache.

Tantivy пересматривается только после benchmark failure SQLite, не как speculative architecture.

## 14.3. Schema

Для поддержанного UTF-8 path set:

```sql
CREATE TABLE files (
    id           INTEGER PRIMARY KEY,
    rel_path     TEXT NOT NULL UNIQUE,
    file_name    TEXT NOT NULL,
    title        TEXT,
    mtime_ns     INTEGER NOT NULL,
    size_bytes   INTEGER NOT NULL,
    content_hash BLOB
);

CREATE VIRTUAL TABLE notes_fts USING fts5(
    file_name,
    title,
    body,
    tokenize = 'unicode61 remove_diacritics 2'
);
```

`notes_fts.rowid == files.id`.

`files.id` — primary DB identity; rename обновляет `rel_path`, а не создаёт новый row без необходимости. Runtime document identity остаётся отдельным object concept.

Для маленькой команды сначала допустимо явно дублировать searchable text в FTS table вместо external-content/contentless optimization.

### Title definition

MVP title вычисляется детерминированно:

1. first Markdown H1, если он доступен из current syntax snapshot/cheap source scan;
2. иначе filename stem.

Title не зависит от YAML parser до Properties feature.

## 14.4. Query contract

UI query по умолчанию считается **literal user search**, а не FTS5 programming language.

Requirements:

- parameter binding для SQL values;
- user punctuation/quotes/operators не должны превращаться в случайный FTS syntax;
- query builder безопасно quote/tokenize literal terms/phrases;
- empty/whitespace-only input не запускает бессмысленный full scan;
- raw advanced FTS syntax не expose до отдельного UX decision;
- malformed input не превращается в modal DB error.

Golden tests обязательны для quotes, `-`, `*`, `:`, parentheses, Cyrillic, CJK, emoji/punctuation, long input.

## 14.5. Ranking и snippets

- `bm25()`/`rank`, lower score = better match;
- filename/title получают больший weight, чем body;
- top-N first batch (например 50) без долгой read transaction;
- `snippet()` — presentation aid, не source coordinate authority.

### Jump-to-match

Search result хранит минимум:

```text
file_id
query_generation
snippet/context
normalized query terms/intent
```

При открытии результата InkVault ищет совпадение на **актуальном source snapshot**. Если file изменился после query, старый offset не используется как истина; local match recomputed и выбирается ближайший context-compatible occurrence.

## 14.6. Trigram

Official SQLite FTS5 trigram — substring matching, не Levenshtein/edit-distance typo tolerance.

Policy:

- не строить body trigram index по умолчанию;
- Quick Open fuzzy уже закрывает filename/path typo-ish navigation;
- если реальный UX требует body substring, добавить отдельный measured index/mode;
- true typo-tolerant body search — отдельное feature study.

## 14.7. DB location

Index/cache не хранить в vault:

```text
macOS:   ~/Library/Caches/<bundle-id>/vaults/<vault-key>/index.sqlite
Windows: LocalAppData/<app>/cache/vaults/<vault-key>/index.sqlite
Linux:   $XDG_CACHE_HOME/<app>/vaults/<vault-key>/index.sqlite
```

`vault-key` = stable hash canonical root path. Cache можно удалить без потери user data.

## 14.8. SQLite ownership и cancellation

### `IndexWriter`

Один dedicated thread/actor:

- owns write connection;
- batched upserts/deletes;
- короткие transactions;
- WAL;
- no UI-thread SQLite calls.

### `SearchWorker`

Один dedicated thread owns read connection и выполняет blocking query.

### `SearchCoordinator`

Coordinator/UI-side state хранит:

```text
current_generation
current_interrupt: Option<InterruptHandle>
```

При новом query:

1. increment generation;
2. вызвать previous `InterruptHandle::interrupt()` **с другого thread/context**, если previous query ещё active;
3. enqueue latest query;
4. worker трактует `SQLITE_INTERRUPT` как cancellation, а не user-facing DB failure;
5. generation check остаётся последней защитой от stale publish.

Это исправляет противоречие v1, где один blocking actor якобы мог dequeue cancel while он уже заблокирован внутри SQLite.

## 14.9. Schema version, rebuild и multi-process policy

Derived DB всё равно нуждается в lifecycle contract:

- schema version через `PRAGMA user_version` или эквивалент;
- incompatible schema/corruption → rebuild, не migration ради preservation derived data;
- rebuild по возможности в fresh temp DB с publish/swap после готовности, чтобы поиск не оставался полусломанным;
- one writable cache owner per vault.

MVP допускает **один writable InkVault process на конкретный vault cache**. При невозможности получить cache lock приложение не должно запускать второго independent writer поверх того же cache. Конкретный cross-platform lock helper выбирается в implementation handbook; поведение UI — явная ошибка/hand-off, не silent concurrent ownership.

# 15. Indexing pipeline

## 15.1. Initial index

```text
vault scan
   │
   ├─ metadata manifest
   │    ├─ path
   │    ├─ mtime
   │    └─ size
   │
   ├─ compare with cached files table
   │
   ├─ unchanged → skip
   └─ changed/new → read md → batch IndexWriter
```

Для filesystem с ненадёжным mtime можно использовать content hash. Не хэшировать весь vault на каждый startup без необходимости.

## 15.2. Save-time index

Autosave success → enqueue latest content snapshot для index update.

Не индексировать каждый keystroke.

Пользователь после ввода может видеть current note search с небольшой задержкой; это нормальный trade-off ради latency.

## 15.3. External update

Watcher reconcile подтвердил новый disk content → update index.

Delete/rename → соответствующий delete/path update в metadata + FTS.

## 15.4. Backpressure

При `git checkout` на тысячи файлов:

- не создавать 10k independent DB transactions;
- batch/coalesce queue по path;
- latest event wins;
- IndexWriter обрабатывает chunks transactionally;
- UI показывает «indexing» без блокировки.

---

# 16. Wikilinks и link resolution

В MVP поддержка минимальна, но архитектура должна не закрыть путь к backlinks.

## 16.1. Parse

Для `[[target|alias]]` overlay scanner отдаёт:

```text
source_range
target_text
optional_alias
optional_heading
optional_block_ref
```

Heading/block refs можно распознать, но полный переход к block ref deferred.

## 16.2. Resolve

Для `[[Foo]]`:

1. точный relative path, если path указан;
2. exact filename stem match;
3. при нескольких кандидатах — deterministic ranking + picker;
4. не выбирать молча случайный файл.

## 16.3. Backlinks later

Когда backlinks войдут в scope, derived table:

```sql
CREATE TABLE links (
    src_file_id INTEGER NOT NULL,
    raw_target  TEXT NOT NULL,
    resolved_file_id INTEGER,
    kind        INTEGER NOT NULL
);
```

Её можно пересобрать так же, как FTS. В MVP panel не нужен.

---

# 17. Frontmatter / properties

MVP:

- frontmatter остаётся обычными source lines;
- редактор может визуально стилить delimiter `---` как Markdown-ish block;
- не парсить и не переписывать YAML;
- search индексирует body целиком либо отделяет frontmatter только после отдельного решения.

Это сознательно избегает ненужной dependency и data-roundtrip риска.

Если позже понадобится typed Properties:

- `serde_yaml` не брать: текущий crate помечен deprecated/unmaintained;
- заново проверить maintained YAML ecosystem;
- на 2026-09-03 один из живых вариантов — `serde-saphyr 1.2.0`;
- **никакой YAML serializer не должен автоматически переписывать пользовательский frontmatter**, пока не доказано preservation comments/order/style. Для properties UI лучше точечно изменять source ranges.

---

# 18. Concurrency model

## 18.1. Foreground responsibilities

Только:

- input dispatch;
- small editor-core mutation;
- cursor/selection state;
- bounded coordinate/display invalidation;
- visible paint/layout;
- apply already-produced background result;
- command routing.

Никаких blocking filesystem/SQLite/full-vault operations.

## 18.2. GPUI executor

Использовать для:

- orchestration;
- timers/debounce;
- short async tasks;
- publication coordination;
- parse/image dispatch, пока benchmark не показывает starvation.

## 18.3. Dedicated blocking ownership

### SQLite writer

Dedicated thread owns write connection.

### SQLite search

Dedicated worker owns read connection; `InterruptHandle` доступен coordinator'у вне worker, чтобы реальная cancellation не зависела от dequeue того же blocked actor.

### Watcher

Watcher callback только сериализует/coalesces event into application channel; он не мутирует GPUI state напрямую.

### Potential heavy CPU work

Если parse/image/projection benchmark показывает starvation shared executor, добавить маленький bounded CPU pool. Не добавлять generic runtime заранее.

## 18.4. Tokio

**Не добавлять в foundation.**

Tokio появляется только если обязательная будущая dependency/feature делает adapter cost хуже, чем второй runtime. Привычка экосистемы — не requirement.

# 19. Cancellation и stale work

Каждая user-driven background operation имеет generation/revision semantics. Physical cancellation — optimization; stale publish prevention — correctness requirement.

## Search

```text
query generation 41: "obs"
query generation 42: "obsi"
```

- coordinator interrupts long-running generation 41 when possible;
- worker may still finish/error racefully;
- generation 41 никогда не публикуется поверх 42.

## Parse

```text
parse revision 100
buffer revision 101
```

Result 100 не становится current syntax snapshot. Его можно лишь отбросить/использовать как internal fallback, если это явно безопасно.

## Save

Save snapshot rev N может успешно commit'иться, пока buffer уже N+1. Это не означает Clean: post-save disk fingerprint становится новой base для dirty N+1.

Precondition mismatch возвращает conflict, а не stale success.

## Image

Offscreen decode может завершиться и попасть в cache, но не должен заставлять layout всего hidden document.

## File tree

Reconcile публикует versioned tree snapshot/delta; stale batch не откатывает более новое состояние.

# 20. Platform-specific strategy

## 20.1. macOS — first-class MVP

- Основной development/QA target.
- Vault chooser/Save Copy через GPUI platform path prompt сначала.
- FSEvents path через notify/debouncer.
- Developer ID signing + notarization для outside-Mac-App-Store distribution.
- DMG.
- Проверить:
  - Retina/ProMotion;
  - `InputHandler` IME geometry;
  - Cmd shortcuts;
  - fullscreen;
  - APFS atomic replace;
  - iCloud Drive folder behavior;
  - accessibility/text services minimum.

### iCloud policy

MVP promise: **обычная папка, включая iCloud Drive, best-effort через общий filesystem + conflict-safe save protocol**. InkVault не заявляет coordinated multi-writer document semantics.

Apple `NSFileCoordinator` действительно существует для coordination reads/writes/moves между file presenters/processes. Но тащить `NSFileCoordinator/NSFilePresenter` в cross-platform foundation без first-class iCloud requirement — лишняя platform-specific сложность.

Если release testing покажет, что best-effort contract недостаточен, сделать отдельный macOS spike и только затем выбрать coordination layer.

Mac App Store deferred: sandbox/security-scoped bookmarks для произвольных vault paths увеличивают scope без пользы для первого release.

## 20.2. Windows

Build health с первого дня, release после macOS MVP.

Проверить:

- GPUI Windows backend на pinned version;
- ReadDirectoryChangesW batching;
- NTFS case-insensitivity;
- rename/open-file edge cases;
- IME;
- long paths;
- signed installer (NSIS или MSI);
- atomic replacement/file metadata.

Не фиксировать в ТЗ непроверенные требования вида «пользователю обязательно нужен Vulkan driver» — реальный system requirement должен быть подтверждён на выбранном GPUI release при Windows release pass.

## 20.3. Linux

CI compile/test с первого дня, пользовательский beta позже.

Проверить отдельно:

- Wayland;
- X11;
- font fallback;
- clipboard;
- IME/input methods;
- inotify limits;
- AppImage/deb packaging;
- non-UTF8 paths.

Linux нельзя считать «автоматически работает, потому что Rust cross-platform».

---

# 21. Security / privacy baseline

Offline-first продукт должен быть скучным в хорошем смысле.

## MVP policy

- никаких сетевых запросов для обычной работы;
- никакой telemetry по умолчанию;
- remote images не fetch'ятся;
- raw HTML не исполняется;
- JavaScript engine отсутствует;
- plugin code отсутствует;
- external URL открывается только после явного user action;
- local embeds проходят path containment check;
- cache не содержит «секретную вторую копию» пользовательского content вне понимания пользователя без необходимости: FTS cache содержит text, поэтому это нужно явно указать в privacy docs и дать `Rebuild/Clear index`;
- cache permissions — user-only где platform это предоставляет;
- не следовать symlink наружу из vault автоматически.

Если позже появится update checker — он должен быть явным и не превращать offline app в background network client.

---

# 22. Error handling UX

Ошибки filesystem/index не должны превращаться в modal-dialog storm.

## Категории

### Recoverable derived-state errors

Примеры:

- corrupt SQLite index;
- schema mismatch;
- stale cache.

Действие:

- закрыть/переименовать broken cache;
- пересоздать;
- показать unobtrusive status «Rebuilding search index».

### User-data write errors

Примеры:

- permission denied;
- disk full;
- readonly filesystem.

Действие:

- buffer остаётся dirty;
- autosave не притворяется successful;
- persistent visible error badge/banner;
- retry / Save As.

### External conflict

Никогда не auto-resolve destructive способом.

### Unsupported/corrupt image

Показать placeholder в document; редактор текста продолжает работать.

---

# 23. Session/settings persistence

Хранить отдельно от vault.

## Application Support / config

- recent vaults;
- theme;
- font size;
- window geometry;
- last open vault;
- tab session;
- expanded folders;
- recent per-file cursor/scroll (bounded LRU).

Формат: простой versioned JSON/TOML через serde.

Пример:

```json
{
  "schema": 1,
  "last_vault": "/Users/me/Notes",
  "theme": "system",
  "font_size": 15.0
}
```

Сам settings file также писать atomic replacement.

## Cache

- SQLite FTS/index;
- image thumbnails/decoded cache, если понадобится disk cache;
- transient scan manifests.

Cache можно удалить без потери пользовательских данных.

---

# 24. Build, CI, dependency hygiene

## 24.1. Toolchain

- `rust-toolchain.toml` committed;
- стабильный Rust release, который удовлетворяет pinned GPUI + Floem core;
- toolchain bump отдельным PR;
- `Cargo.lock` committed.

## 24.2. PR CI

Matrix:

- macOS arm64/native runner where available;
- Windows x86_64 MSVC;
- Ubuntu x86_64.

Checks:

```text
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
release build (platform matrix)
```

Добавить tests с relevant features, а не слепой `--all-features`, если all-features включает mutually exclusive/platform features.

## 24.3. Dependency security

`cargo-deny` в CI:

- advisories;
- licenses;
- unknown sources;
- git sources;
- duplicate versions/bans по выбранной policy.

Отдельно генерировать third-party notices через `cargo-about` или эквивалент.

Dependency update PR:

- compile;
- tests;
- license diff;
- benchmark smoke;
- GPUI/Floem обновления не auto-merge.

## 24.4. Fuzzing

Fuzz targets полезны для boundaries, куда приходит пользовательский content:

- wikilink overlay scanner;
- path resolver;
- DisplayMap mapping invariants;
- edit sequences / source↔visual mapping.

Markdown grammar/tree-sitter сами по себе не освобождают наш mapping code от fuzz/property tests.

---

# 25. Test strategy

## 25.1. `core::editor`

Property/random edit tests:

- insert/delete/replace;
- undo/redo;
- mixed Unicode;
- selection/cursor boundaries;
- composition transaction boundaries.

Invariants:

- source совпадает с reference model;
- cursor/selection не попадает внутрь invalid UTF-8 boundary;
- undo round-trip;
- revision/save-base semantics корректны.

## 25.2. `core::coordinates`

Fixtures/property tests:

- UTF-8 byte ↔ UTF-16 document offsets;
- line/byte-column mapping для tree-sitter Point;
- combining marks;
- surrogate pairs;
- ZWJ emoji;
- Cyrillic/CJK;
- edits near line boundaries;
- no O(document)-from-start implementation path in benchmark fixture.

## 25.3. `core::markdown` / `DisplayMap`

Golden fixtures:

```text
source.md
cursor.json
expected_projection.json
```

Проверять:

- hidden ranges;
- styles;
- replacement source ranges;
- source→visual;
- visual→source;
- reveal line/block rule;
- height invalidation.

Property invariant: source→visual→source остаётся на семантически ближайшей допустимой source boundary.

## 25.4. `core::vault`

Temp-dir integration tests:

- create/rename/move/delete;
- external edit;
- missed event → reconcile recovery;
- event storm;
- case-only rename;
- rename/delete open clean/dirty document;
- symlink entries not followed/edited;
- non-UTF8 Unix entry не проходит через lossy writable identity.

## 25.5. Encoding/line ending tests

- UTF-8 with/without BOM;
- invalid UTF-8 rejected without overwrite;
- LF;
- CRLF;
- mixed line endings;
- final newline preservation.

## 25.6. Save tests

- save revision race;
- delayed watcher + external writer before autosave commit;
- expected fingerprint mismatch → no commit;
- self-write watcher event;
- disk full/permission error;
- close/quit while save in flight;
- conflict during shutdown;
- symlink target refusal;
- hard-link detection path where platform test permits;
- metadata behavior documented per APFS/NTFS/ext4.

## 25.7. `search-index`

- initial index/update/delete/rename;
- corrupt DB rebuild;
- schema mismatch rebuild;
- cache lock policy;
- physical interrupt from coordinator;
- stale generation suppression;
- ranking fixtures;
- literal-safe query builder: quotes/operators/punctuation/Cyrillic/CJK;
- snippet + re-resolve jump against changed source;
- title H1/fallback rule.

## 25.8. GUI/platform smoke

Минимум:

- window boots;
- platform path prompt;
- open vault/file;
- typing/save;
- IME composition;
- search/open result;
- keyboard-only navigation baseline;
- accessibility exposure smoke where platform tooling allows.

Полный GUI automation framework не должен стать отдельным проектом. Correctness остаётся максимально в headless core tests.

# 26. Benchmark strategy

Отдельный benchmark executable/tool, который можно запускать на fixture vault.

## Measurements

### Editor

- 1-char insert в 50 KB / 1 MB / 5 MB notes;
- incremental parse;
- projection rebuild одного block;
- projection rebuild после width change;
- source↔visual hit-test;
- scroll viewport layout.

### Vault

- scan 1k / 20k / 100k paths;
- mass rename/change reconcile;
- tree snapshot publication.

### Search

- index build throughput;
- incremental update;
- common term;
- rare term;
- 2/3/10-char query;
- Cyrillic query;
- Quick Open 20k paths.

### Memory

Следить минимум за:

- cold app;
- 20k tree loaded;
- three medium notes open;
- 5 MB note open;
- image-heavy note;
- indexer active.

Не обещать конкретный RAM ceiling до первого spike. Тренд и regression важнее красивого числа.

---

# 27. Release / packaging

## 27.1. Packaging

`cargo-packager 0.11.8` поддерживает:

- macOS `.app` / `.dmg`;
- Windows NSIS / MSI;
- Linux `.deb` / AppImage.

Использовать его вместо самописных shell packaging scripts.

`cargo-dist 0.32.0` можно использовать для GitHub release orchestration / artifacts / attestations. Подключать после того, как raw `cargo-packager` pipeline стабилен.

## 27.2. macOS MVP release

Pipeline:

```text
cargo build --release
→ app bundle
→ Developer ID sign
→ notarize
→ staple ticket
→ DMG
→ checksum / release artifact
```

Apple прямо рекомендует Developer ID + notarization для software, распространяемого вне Mac App Store.

## 27.3. Windows

После macOS product validation:

- signed NSIS или MSI;
- SmartScreen/code-signing operational work закладывать как release requirement;
- clean install/update/uninstall tests.

## 27.4. Linux

- AppImage как первый portable artifact;
- `.deb` следующий;
- package repositories/Flatpak deferred.

## 27.5. Auto-update

**Не MVP.**

Причины:

- supply-chain/security surface;
- code-signing edge cases;
- rollback;
- update while app has dirty notes;
- platform differences.

MVP:

- manual release download;
- optional explicit `Check for Updates` later может открыть release page;
- никакой обязательной background network polling.

---

# 28. Phase plan без time-estimates

## Phase 0 — feasibility and safety gate

Цель — доказать опасные assumptions до UI polish.

### Spike A — GPUI + editor semantics + coordinates

- published `floem-editor-core 0.2.0`;
- rope только через его `xi_rope` re-export;
- GPUI `InputHandler`;
- typing/selection/clipboard/undo/redo;
- UTF-8↔UTF-16 coordinate index;
- Cyrillic/Japanese/emoji;
- basic accessibility/text-service check.

**Pass:** не требуется писать собственную platform text-input subsystem; coordinate conversion не сканирует весь document на callback.

### Spike B — Markdown wrapper + Live Preview

- `tree-sitter 0.26.13`;
- `tree-sitter-md 0.5.3` + `parser` feature;
- `MarkdownParser`/`MarkdownTree`;
- heading/bold/inline code/link/image placeholder;
- reveal line/block rule;
- bidirectional DisplayMap.

На 5 MB fixture.

**Pass:** bounded invalidation, stable caret/hit-testing, acceptable latency.

### Spike C — Variable-height document

- GPUI `List` first;
- 100k lines / variable-height blocks;
- reveal/image height changes через `splice/reset` contract.

**Pass:** no full-document layout, no pathological scroll jumps/unbounded remeasure.

### Spike D — 20k vault + search

- background scan/tree;
- Nucleo Quick Open if license accepted;
- SQLite FTS unicode61/BM25;
- literal query builder;
- coordinator-driven interrupt.

**Pass:** UI responsive; engineering targets из §2 достижимы или gap измерен.

### Spike E — save race/data safety

- delayed/coalesced watcher;
- external edit immediately before autosave;
- expected-base fingerprint mismatch;
- atomic replace success/failure;
- dirty close.

**Pass:** no silent overwrite in tested race scenarios; failures keep local buffer recoverable.

### Spike F — dependency/license graph

Minimal compilable workspace:

```text
gpui = =0.2.2
floem-editor-core = =0.2.0
# no direct lapce-xi-rope
# tree-sitter = =0.26.13
tree-sitter-md = =0.5.3 + parser
rusqlite = =0.40.2 + bundled
notify-debouncer-full = =0.7.0
atomic-write-file = =0.3.1
nucleo = =0.5.0 if approved
```

Run `cargo metadata`, `cargo tree -d`, `cargo deny check`, release builds.

**Pass:** actual graph/toolchain/license policy reproducible.

### Gate decision

Если A/B/C проваливаются именно из-за GPUI integration cost, перейти на full Floem и повторить editor/layout spikes. Не менять vault/search/save model без соответствующего measured failure.

## Phase 1 — durable core

- document/file identity;
- vault scan/reconcile;
- save/conflict/close state machines;
- search schema/actors/query builder;
- session persistence;
- benchmark harness;
- cache schema/rebuild/lock policy.

## Phase 2 — MVP product loop

- tree UI;
- tabs;
- editor projection subset;
- local images;
- Quick Open;
- global search;
- wikilink navigation;
- settings;
- macOS package.

## Phase 3 — hardening

- sync/git event storms;
- corruption/rebuild;
- crash/data-safety tests;
- Windows QA;
- Linux QA;
- accessibility baseline;
- performance regression suite.

# 29. Risk register

| Риск | Impact | Probability | Митигация |
|---|---|---|---|
| DisplayMap/source-hidden geometry | Very High | High | Phase 0 mapping spike; bounded reveal; golden/property tests |
| UTF-16 IME mapping on large note | Very High | Medium/High | dedicated coordinate index; GPUI InputHandler; Unicode/IME fixtures |
| External writer lost update | Very High | Medium | pre-commit base fingerprint + conflict state + watcher reconcile |
| GPUI API/upstream instability | High | High | exact registry pin; only app depends on GPUI; controlled upgrades |
| Registry/main license graph confusion | High | Medium | lockfile + cargo-deny; no git GPUI without audit |
| Floem editor-core/pre-1.0 integration drift | High | Medium | adapter; use published rope 0.3.2; minimal workspace first |
| Tree-sitter Markdown inaccuracies | Medium | High | syntax hints only; source never destructively transformed |
| Variable-height reveal/image reflow | High | Medium | GPUI List spike; splice/reset; fallback custom height index only if needed |
| Watcher missed/noisy events | High | High | debouncer + reconciliation; events not truth |
| Path/object identity bugs on rename | High | Medium | stable DocumentId/FileId + mutable CurrentPath + explicit transitions |
| Non-UTF8/case/symlink filesystem edge cases | Medium/High | Medium | narrow MVP path policy; no lossy writes; symlink notes unsupported |
| Atomic replacement metadata changes | High for affected users | Low/Medium | explicit metadata policy/tests; no false preservation promise |
| Search UX mismatch with tokenizer semantics | Medium | Medium | separate Quick Open/full-text; literal query contract; trigram/typo deferred |
| SQLite cancellation topology bugs | Medium | Low after design | external InterruptHandle + generation suppression |
| iCloud first-class expectations exceed generic FS model | High | Unknown | best-effort MVP promise; NSFileCoordinator spike only if required |
| Cross-platform polish overwhelms team | High | High | macOS product first; build health other OS; staged QA |
| Scope creep toward Obsidian ecosystem | Very High | High | explicit deferred list tied to original product value |

# 30. Questions that remain supplement/spike work

v2 deliberately resolves most review disputes instead of leaving them as ambiguous TODOs. Ниже только вопросы, которые нельзя честно закрыть research-only reasoning.

## 30.1. Actual dependency/MSRV graph

Нужен реальный Cargo workspace/lockfile. Registry manifests подтверждают отдельные claims, но только resolver/build докажет совместность выбранного feature set на трёх платформах.

## 30.2. Performance envelope calibration

20k notes / 500 MB Markdown / 5 MB single note — **engineering benchmark fixture**, не обещание пользователю и не восстановленный факт из problem statement.

До release acceptance нужно собрать representative corpus и уточнить:

- median/max vault size;
- long-note distribution;
- image-heavy notes;
- hardware floor;
- cold/warm definitions.

Архитектура не должна меняться только потому, что synthetic target красивый.

## 30.3. Exact element-level reveal parity

MVP line/block rule зафиксирован. Отдельный supplement нужен только если product owner требует nested element-level parity с Obsidian в конкретных конструкциях. Такой requirement напрямую увеличит mapping/layout state space и должен иметь screenshots/interaction fixtures.

## 30.4. First-class iCloud coordination

Best-effort iCloud Drive как обычная folder path — текущий contract. Если продукт обещает coordinated concurrent editing with other presenters/processes, нужен macOS-specific spike с `NSFileCoordinator/NSFilePresenter` и отдельная оценка cost.

## 30.5. Accessibility depth

Нужно проверить реальным prototype, какой минимум GPUI даёт для screen readers/focus/text services и сколько custom editor semantics нужно expose. Это release-readiness question, а не повод заранее менять framework.

## 30.6. Advanced filesystem semantics

Полные non-UTF8 editable paths, symlink-following edits, hard-link preservation, ACL/xattr/SELinux preservation не входят в MVP. Если они становятся requirement, нужен отдельный filesystem supplement с platform-specific tests.

## 30.7. License policy приложения

Нужно зафиксировать, допускается ли MPL-2.0 dependency. Это определяет Nucleo, но не меняет search architecture: matcher boundary остаётся заменяемым.

## 30.8. Multilingual search beyond Unicode tokenization

`unicode61` — baseline, но не русская morphology/stemming и не CJK-specific search strategy. Если product requirement становится «морфологический/языково-специфичный поиск», это отдельное tokenizer/ranking study, а не скрытый checkbox MVP.

# 31. Что переиспользуем / что пишем сами

## Переиспользуем

### GPUI

- windowing/layout/paint;
- text shaping primitives;
- `InputHandler`;
- variable-height `List` as first virtualization primitive;
- platform path prompts;
- `reveal_path` / `open_with_system`;
- executor/orchestration primitives.

### Floem editor core

- rope-backed buffer semantics;
- cursor/selection/movement;
- grapheme-aware editor operations;
- undo/redo;
- revisions/deltas;
- line endings;
- rope through `xi_rope` re-export (`lapce-xi-rope 0.3.2`).

### Tree-sitter Markdown

- `MarkdownParser`/`MarkdownTree` combined block+inline lifecycle;
- syntax ranges;
- incremental edit/parse;
- future injection/highlighting hooks.

### SQLite FTS5

- derived index persistence;
- BM25;
- snippets;
- optional future substring/trigram mode.

### notify ecosystem

- OS filesystem events;
- debounce/rename normalization.

### packaging/audit tooling

- cargo-packager;
- optional cargo-dist;
- cargo-deny;
- third-party notice tooling.

## Пишем сами

1. `DisplayMap` / live-preview projection.
2. GPUI ↔ editor-core input/layout bridge.
3. UTF-8 byte ↔ UTF-16/Point coordinate index.
4. Vault tree/reconcile and stable DocumentId/FileId mapping.
5. Safe save/conflict/close state machines.
6. Search orchestration, literal query builder, result→current-source mapping.
7. Wikilink overlay/resolution.
8. Application/session state.
9. Custom virtualization index **только если** GPUI List spike не проходит.

Уникальная сложность InkVault должна оставаться в projection/editor experience и data-safety orchestration, а не в повторной реализации базовых editor/platform primitives.

# 32. Architecture invariants

1. **User content source of truth = files in vault.**
2. **Search DB/cache can be deleted without user-data loss.**
3. **No application metadata is required inside vault for MVP.**
4. **Canonical document coordinate = UTF-8 byte offset.**
5. **UTF-16/platform coordinates are adapters, not stored editor truth.**
6. **Visual projection never rewrites source.**
7. **Stable tracked document identity is separate from mutable path.**
8. **UI thread never waits for filesystem, SQLite or full-vault work.**
9. **Background result applies only if revision/generation is still current.**
10. **Watcher events are hints; reconciliation determines disk state.**
11. **Save commit must verify expected disk base; watcher timing alone is insufficient.**
12. **Dirty external conflict never auto-overwrites either side.**
13. **Only `app` depends on GPUI.**
14. **Only editor adapter code depends directly on Floem editor-core API.**
15. **Use GPUI built-ins before adding duplicate platform/layout crates.**
16. **Supported writable note paths must round-trip; no lossy path writes.**
17. **Raw user search text is not raw FTS5 syntax by default.**
18. **One writable search-cache owner per vault in MVP.**
19. **No new runtime/database/search engine without measured evidence.**
20. **No network request required for normal vault usage.**
21. **Dependencies with new licenses/sources fail CI until reviewed.**
22. **Symlinked note files are not silently replaced by autosave in MVP.**

# 33. Decision summary

## GPUI

**Decision:** `gpui-pre 0.3.9` registry exact pin, feasibility-gated (ADR-0253; originally
`gpui 0.2.2`).

**Reason:** low-level control and editor-class performance profile match product thesis; dependency on GPUI stays confined to app layer. The 0.3.9 line is the maintained snapshot, while 0.2.2 is no longer republished.

## Editor semantics / rope

**Decision:** `floem-editor-core 0.2.0`; rope is its published `lapce-xi-rope 0.3.2` via re-export. No direct 0.4.0 in foundation.

**Reason:** reuse mature editor semantics and avoid incompatible duplicate rope types.

## Markdown syntax

**Decision:** `tree-sitter 0.26.13` + `tree-sitter-md 0.5.3` `parser` feature; use `MarkdownParser/MarkdownTree` first.

**Reason:** wrapper already solves block+inline lifecycle; custom orchestration is unjustified until a measured/API gap appears.

## Markdown live preview

**Decision:** custom `DisplayMap`; current line raw by default, containing block raw when multi-line construct requires it; exact element parity deferred.

**Reason:** preserves source model and keeps first editor state space bounded.

## Viewport

**Decision:** GPUI variable-height `List` first; custom height index only on failure.

**Reason:** platform/framework already ships a relevant primitive and team should not pre-build a second one.

## File/path identity

**Decision:** stable `DocumentId/FileId` separate from `CurrentPath`; writable/indexed note paths UTF-8 in MVP; no lossy path writes.

**Reason:** rename correctness and SQLite identity cannot rely on display path alone.

## Search

**Decision:** SQLite FTS5 `unicode61` + BM25; Quick Open separately; literal-safe query builder; trigram/true typo search deferred.

**Reason:** smallest reliable stack for target scale and actual stated need.

## Cancellation

**Decision:** dedicated SearchWorker + externally reachable `InterruptHandle` + generation suppression.

**Reason:** blocked worker cannot dequeue its own cancellation message.

## Saving

**Decision:** atomic replacement + expected-base fingerprint precondition + explicit conflict state.

**Reason:** atomic write prevents partial files, but only a base check addresses delayed-watcher lost-update races.

## Filesystem edge policy

**Decision:** symlinked notes not editable in MVP; advanced hard-link/non-UTF8/metadata-preserving semantics require supplement.

**Reason:** chosen atomic writer's documented semantics can otherwise silently change filesystem topology/metadata.

## iCloud

**Decision:** best-effort ordinary-folder support in MVP; no automatic NSFileCoordinator layer.

**Reason:** first-class coordinated semantics were not in the original product requirement and would add macOS-only complexity.

## Repository

**Decision:** start with `app + core + search-index`; split later by demonstrated boundaries.

**Reason:** keeps GPUI/SQLite isolation without forcing five crate APIs on a 1–2 person team.

## Releases

**Decision:** macOS first; cargo-packager; Developer ID + notarization; updater deferred.

# 34. Definition of “foundation complete”

Foundation research считается реализуемой основой, когда:

- Phase 0 GPUI editor/input/virtualization gate прошёл либо документирован fallback to Floem;
- minimal Cargo workspace resolves exact graph и committed lockfile;
- `cargo metadata`, duplicate/license/source checks и release build воспроизводимы;
- editor adapter + IME работают на Unicode fixtures;
- UTF-8↔UTF-16/Point conversion не имеет O(document)-from-start hot path;
- `MarkdownParser/MarkdownTree` incremental path проверен на large note;
- DisplayMap имеет bidirectional mapping tests;
- large note использует bounded viewport work;
- vault reconcile переживает missed/noisy events;
- stable DocumentId переживает rename/move scenarios;
- autosave проверяет expected disk base и delayed-watcher test не даёт silent overwrite;
- close/quit state machine не теряет dirty data;
- symlink/non-UTF8 unsupported cases не проходят через опасный writable fallback;
- search index полностью rebuildable/versioned;
- literal query builder не отдаёт raw user syntax напрямую FTS parser;
- SearchWorker реально cancellable извне либо физическая cancellation сознательно отключена с сохранением generation correctness;
- Quick Open/global search удовлетворяют calibrated targets или gap измерен;
- macOS package подписывается/нотаризуется воспроизводимо;
- Windows/Linux собираются в CI;
- accessibility/text-services baseline проверен на prototype;
- benchmark harness сохранён в репозитории.

После этого foundation можно считать закрытым и переходить к implementation handbook/feature iteration без повторного пересмотра базовой архитектуры.

# 35. Primary / upstream sources checked on 2026-09-03

Ниже — источники для изменчивых/спорных technical facts. Product scope и performance targets являются решениями InkVault, а не цитатами upstream.

## GPUI / Zed

- Published `gpui 0.2.2` manifest / Apache-2.0 / registry graph:  
  https://docs.rs/crate/gpui/0.2.2/source/Cargo.toml
- Published `gpui_sum_tree 0.2.2` manifest (no `ztracing` runtime dependency):  
  https://docs.rs/crate/gpui_sum_tree/0.2.2/source/Cargo.toml
- GPUI `InputHandler` UTF-16/IME contract:  
  https://docs.rs/gpui/0.2.2/gpui/trait.InputHandler.html
- GPUI App platform path/open/reveal APIs:  
  https://docs.rs/gpui/0.2.2/gpui/struct.App.html
- GPUI variable-height List behavior / `splice` / `reset`:  
  https://docs.rs/gpui/0.2.2/src/gpui/elements/list.rs.html
- Current Zed main `gpui` manifest, including direct `ztracing.workspace = true`:  
  https://github.com/zed-industries/zed/blob/main/crates/gpui/Cargo.toml
- Current `ztracing` manifest / `GPL-3.0-or-later`:  
  https://github.com/zed-industries/zed/blob/main/crates/ztracing/Cargo.toml

## Floem editor core / rope

- Published `floem-editor-core 0.2.0` manifest (`lapce-xi-rope = 0.3.2`):  
  https://docs.rs/crate/floem-editor-core/0.2.0/source/Cargo.toml
- Floem editor-core API and `xi_rope` re-export:  
  https://docs.rs/floem-editor-core/0.2.0/floem_editor_core/
- Full Floem 0.2.0 manifest for fallback dependency context:  
  https://docs.rs/crate/floem/0.2.0/source/Cargo.toml.orig

## Tree-sitter / Markdown

- Current stable `tree-sitter 0.26.13`:  
  https://docs.rs/crate/tree-sitter/0.26.13
- Tree-sitter releases:  
  https://github.com/tree-sitter/tree-sitter/releases
- `tree-sitter-md 0.5.3` manifest; `parser` feature and `tree-sitter = "0.26"`:  
  https://docs.rs/crate/tree-sitter-md/0.5.3/source/Cargo.toml.orig
- `MarkdownParser`:  
  https://docs.rs/tree-sitter-md/0.5.3/tree_sitter_md/struct.MarkdownParser.html
- `MarkdownTree` / `edit`:  
  https://docs.rs/tree-sitter-md/0.5.3/tree_sitter_md/struct.MarkdownTree.html
- Upstream parser goals/warning about correctness:  
  https://docs.rs/crate/tree-sitter-md/0.5.3

## Search / SQLite

- Official SQLite FTS5 docs (`unicode61`, trigram substring semantics, BM25, snippet):  
  https://www.sqlite.org/fts5.html
- Official SQLite WAL docs:  
  https://www.sqlite.org/wal.html
- `rusqlite 0.40.2`, bundled SQLite 3.53.2:  
  https://docs.rs/crate/rusqlite/0.40.2
- `InterruptHandle` behavior / interrupt query executing on another thread:  
  https://docs.rs/rusqlite/0.40.2/rusqlite/struct.InterruptHandle.html
- Nucleo 0.5.0 / MPL-2.0:  
  https://docs.rs/crate/nucleo/0.5.0/source/Cargo.toml.orig

## Filesystem / save

- `notify-debouncer-full 0.7.0`, dependency on notify 8.2.0 and rename normalization:  
  https://docs.rs/crate/notify-debouncer-full/0.7.0
- `atomic-write-file 0.3.1`, atomic replace and symlink/metadata limitations:  
  https://docs.rs/atomic-write-file/0.3.1/atomic_write_file/

## macOS coordinated access

- Apple `NSFileCoordinator`:  
  https://developer.apple.com/documentation/foundation/nsfilecoordinator

## Frontmatter

- `serde_yaml` deprecated/unmaintained:  
  https://docs.rs/serde_yaml/latest/serde_yaml/

## Packaging / release

- `cargo-packager 0.11.8`:  
  https://docs.rs/crate/cargo-packager/0.11.8
- `cargo-dist 0.32.0`:  
  https://github.com/axodotdev/cargo-dist/releases/tag/v0.32.0
- Apple Developer ID / distribution guidance:  
  https://developer.apple.com/support/developer-id/
  https://developer.apple.com/macos/distribution/

## Reference behavior

- Obsidian Live Preview:  
  https://help.obsidian.md/Live+preview+update

# 36. Final recommendation

V2 сохраняет основную архитектуру v1, потому что review не нашёл причины менять сам профиль решения: **GPUI + reusable editor semantics + custom DisplayMap + filesystem/reconcile + SQLite FTS5** остаётся рациональным для 1–2 разработчиков.

Но теперь foundation не опирается на несколько опасных предположений v1/review:

- rope version соответствует published `floem-editor-core`;
- tree-sitter pin соответствует текущему stable `0.26.13`;
- block+inline Markdown lifecycle сначала использует готовый wrapper;
- watcher не считается достаточным guard от lost update;
- path отделён от document identity;
- non-UTF8 support не обещается там, где schema его не сохраняет;
- SQLite cancellation имеет реально исполнимую thread topology;
- search UI не является raw FTS5 console;
- GPUI native APIs используются до собственного platform glue;
- crate split не становится ранней бюрократией;
- спорные функции из novice synthesis не маскируются под исходные requirements.

Первый engineering milestone остаётся прежним по сути, но теперь точнее:

> **доказать на реальном published dependency graph, что GPUI + floem-editor-core позволяет редактировать large UTF-8 Markdown через корректный IME/coordinate bridge и строить bounded virtualized Live Preview с устойчивым source↔visual mapping, не жертвуя data safety при внешних изменениях файлов.**

Если этот gate проходит, остальные подсистемы достаточно консервативны для маленькой команды. Если нет, менять следует UI/editor integration layer, а не заново проектировать vault/search/save core.
