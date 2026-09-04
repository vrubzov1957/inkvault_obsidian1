# InkVault — Iteration 7 Report

**Status: PARTIAL**
**Дата:** 2026-09-04
**Baseline:** `inkvault-iteration-6-result.zip`

`PARTIAL` означает только то, что в текущем sandbox отсутствует Rust toolchain (`cargo`, `rustc`, `rustfmt`, `cargo-deny`, `just`), поэтому нативные compile/test/clippy/runtime-проверки Iteration 7 здесь не запускались и не выдаются за passed. Пользователь подтвердил, что baseline Iteration 6 собирается на macOS; изменения Iteration 7 прошли расширенный source/static audit и отдельный Git CLI spike.

## Что сделано

### 1. Стабильная позиция редактора при локальном редактировании

- Убрано поведение, при котором небольшой insert/delete (включая `Enter`) фактически пересоздавал виртуальный список и сдвигал viewport.
- При обновлении того же документа сохраняется `ListOffset` верхнего логического элемента, включая `offset_in_item`.
- Для небольших изменений количества блоков выполняется локальный `splice` виртуального списка вместо полного reset.
- Если вставка/удаление произошла выше viewport, индекс сохранённого top-anchor корректируется на delta.
- Крупные структурные изменения по-прежнему могут требовать rebuild, но после rebuild восстанавливается логический anchor.

### 2. Исправлена модель scrollbar редактора

- Убрана зависимость положения thumb от `ListState::max_offset_for_scrollbar()` как от основного источника progress: в GPUI 0.2.2 этот максимум зависит от уже измеренных виртуальных элементов и может заметно меняться по мере прокрутки.
- Положение editor scrollbar теперь вычисляется по стабильному логическому индексу верхнего блока.
- Высота thumb использует фактически измеренные видимые строки вокруг viewport; до появления измерений применяется font-scaled fallback.
- Drag scrollbar переводит progress обратно в логический item index через `ListState::scroll_to` и использует `scrollbar_drag_started/ended`.
- Полный `measure_all()` намеренно не используется, чтобы не разрушать виртуализацию больших заметок.
- Tree scrollbar оставлен на точной pixel-модели `ScrollHandle`, поскольку дерево уже имеет подходящую модель скролла.

### 3. Double/triple click в редакторе

- Double-click выделяет слово.
- Triple-click и более выделяет всю логическую строку без символа переноса.
- Word selection UTF-8-safe; буквы/цифры/underscore считаются word class, пробелы и punctuation обрабатываются отдельно.
- Добавлены regression tests, включая кириллицу.

### 4. Отступы fenced code blocks

- У первой визуальной строки блока кода добавлен небольшой внешний верхний margin.
- У последней визуальной строки блока добавлен нижний margin.
- Внутренняя подсветка/скругления блока не менялись.

### 5. Каталог шрифтов вынесен из UI critical path

- Удалено синхронное перечисление всех системных шрифтов при открытии настроек.
- Добавлен один background font-catalog worker:
  - macOS: `system_profiler SPFontsDataType -detailLevel full`;
  - Linux: `fc-list`;
  - Windows: PowerShell/registry font names.
- UI сразу открывает настройки с уже известными/выбранными family, а полный список приходит асинхронно.
- Font picker виртуализирован через GPUI `ListState/list`.
- Элементы длинного списка намеренно не рендерятся каждый своим font-family: это не заставляет GPUI синхронно shape/load сотни семейств во время скролла. Выбранный family применяется в контроле/реальном UI по существующей настройке.

### 6. Global Search: async подсветка активной заметки

- Добавлен отдельный coalescing worker для поиска совпадений в активном документе.
- Подсветка запускается только для `SearchMode::Global` и непустого query.
- Результаты защищены `generation + document + revision + query`, поэтому устаревший async result не применяется к уже изменившемуся файлу.
- Все совпадения текущего запроса в открытом файле получают приглушённый жёлтый background.
- Search highlight композится ниже selection highlight, поэтому обычное выделение текста остаётся визуально приоритетным.
- Клик по редактору снимает input-focus с Global Search, но не закрывает сам режим поиска и его подсветку.
- Клик по результату Global Search открывает файл, сохраняя search sidebar; дерево файлов больше не включается автоматически.

### 7. Базовая Git-поддержка vault

Реализован MVP по `docs/architecture/inkvault-git-integration-research-v1.md` без добавления Cargo-зависимостей.

- Один сериализованный background Git worker на vault; shell не используется.
- Все команды выполняются как `git -C <vault-root> ...` с literal pathspec (`GIT_LITERAL_PATHSPECS=1`) и `GIT_TERMINAL_PROMPT=0`.
- Добавлен ограниченный timeout выполнения Git-команд с kill parent process при превышении лимита.
- Probe различает:
  - Git недоступен;
  - vault не является repo;
  - vault находится внутри родительского repo;
  - vault является корнем repo.
- Для `NotRepository` внизу дерева появляется предложение инициализировать Git; `git init --initial-branch=main` выполняется только по явному действию пользователя.
- Parent repository считается отдельным консервативным состоянием: автоматическая one-click commit-функция там не активируется.
- При переходе между файлами status проверяется асинхронно и debounce/coalesce-ится.
- Status основан на Git porcelain v2, а не на собственном вычислении хеша.
- Синяя кнопка **Commit** в header появляется только для подтверждённо изменённого активного файла.
- Commit file-scoped:
  - dirty editor сначала проходит существующий durable save path;
  - commit не стартует, если revision после save уже изменился;
  - для untracked файла применяется `git add --intent-to-add`, затем `git commit --only -- <path>`;
  - unrelated staged changes не включаются в commit.
- Добавлена синяя SVG-кнопка истории рядом с header.
- История показывает commit date/time, subject и `+/-` line stats из `git log --follow --numstat`.
- Нажатие на history item открывает историческую версию как **read-only projection**, не заменяя live buffer.
- Выход из preview возвращает live document и сохранённую top-scroll позицию.
- Кнопка restore/play переносит содержимое выбранного commit в обычный editor buffer одной undoable transaction; это создаёт обычное локальное dirty-состояние и **не делает commit автоматически**.
- Async Git results имеют generation/document/path/revision guards, чтобы поздний status/history result не применялся к другому файлу.

### 8. Исследование VS Code-подобного minimap

- Добавлен отдельный `docs/architecture/inkvault-minimap-research-v1.md`; функционал minimap в Iteration 7 намеренно **не включался**.
- Перепроверены актуальные первичные источники VS Code/Monaco, Zed и pinned GPUI 0.2.2.
- Отброшен вариант «второй tiny-font editor», потому что он дублирует text shaping/layout и конфликтует с текущим performance-контрактом виртуального editor.
- Рекомендуемый MVP: source-derived compact snapshot в bounded/coalescing background worker + отрисовка маленькими GPUI `canvas`/quad primitives.
- Для очень длинных файлов план предусматривает deterministic sampling/bucketing, а mapping viewport/click/drag остаётся в source-line координатах; `measure_all()` и full-document shaping не нужны.
- В документе описаны UI-параметры, stale-result guards, search overlays и поэтапный план M0–M5 с обязательным performance gate до включения minimap по умолчанию.

## Изменённые / новые файлы

| Путь | Что и зачем |
|---|---|
| `CHANGELOG.md` | запись Iteration 7 |
| `README.md` | актуализирован текущий vertical slice и Git MVP |
| `crates/app/assets/icons/git-history.svg` | кнопка истории Git |
| `crates/app/assets/icons/play.svg` | restore выбранной версии |
| `crates/app/src/assets.rs` | регистрация новых SVG assets |
| `crates/app/src/font_catalog.rs` | async системный каталог шрифтов |
| `crates/app/src/git/mod.rs` | API Git-подсистемы |
| `crates/app/src/git/command.rs` | безопасный system-Git command layer |
| `crates/app/src/git/parse.rs` | machine-format parsers для porcelain/history |
| `crates/app/src/git/worker.rs` | сериализованный background Git worker |
| `crates/app/src/main.rs` | подключение новых модулей |
| `crates/app/src/models/editor_view_state.rs` | projection override/reveal для history preview |
| `crates/app/src/models/git_state.rs` | UI state/generations для Git |
| `crates/app/src/models/mod.rs` | экспорт Git model |
| `crates/app/src/models/search_state.rs` | async active-file highlight state/signature |
| `crates/app/src/search_highlight.rs` | coalescing background match worker |
| `crates/app/src/ui/editor_block.rs` | композиция search background + selection, code margins |
| `crates/app/src/ui/icons.rs` | константы Git SVG |
| `crates/app/src/ui/shell.rs` | цвет search-match highlight |
| `crates/app/src/ui/window.rs` | viewport anchor, scrollbar, multi-click, async fonts/search, Git UI/state flow |
| `crates/core/src/document/editor_adapter.rs` | select word/line и single-transaction restore |
| `crates/core/tests/editor_properties.rs` | regression tests UTF-8 multi-click/restore |
| `scripts/source-audit.sh` | контракты Iteration 7 |
| `docs/architecture/inkvault-minimap-research-v1.md` | исследование и phased implementation plan для VS Code-подобного minimap |
| `docs/iteration_reports/inkvault-iteration-7-report.md` | этот отчёт |

`Cargo.toml` и `Cargo.lock` относительно Iteration 6 не изменялись.

## Важные архитектурные решения

1. **Scroll anchor хранится в терминах виртуального списка, а не абсолютных пикселей документа.** Это позволяет локальным вставкам не пересчитывать/перемерять всю заметку.
2. **Scrollbar редактора — стабильная логическая аппроксимация для ещё не измеренных variable-height rows.** Точная pixel-высота всего виртуального документа потребовала бы измерить все элементы и уничтожила бы главный выигрыш виртуализации.
3. **Search highlight — отдельный worker от глобального search index.** Sidebar search и highlight активной заметки имеют разные latency/volume требования и не должны блокировать друг друга.
4. **Font enumeration не выполняется из GPUI interaction callback.** Даже platform font discovery и список сотен font families не должны входить в frame-critical path.
5. **Git остаётся инфраструктурной подсистемой за одним worker, а не набором UI callbacks, запускающих процессы.** Это сериализует операции, упрощает stale-result защиту и не блокирует GPUI thread.
6. **System Git вместо новой Rust Git dependency.** Это соответствует research-v1, уменьшает размер/сложность текущей итерации и использует привычную Git semantics пользователя.
7. **Commit проходит через durable save gate.** Git никогда намеренно не коммитит старую disk-версию поверх более нового dirty editor revision.
8. **Historical preview не мутирует live document.** Restore становится явной editor transaction, после которой действуют обычные save/status/commit правила.
9. **Vault внутри чужого parent repo не получает автоматический commit UX.** Это снижает риск затронуть репозиторий, которым InkVault не владеет.
10. **Minimap планируется как отдельная source-derived карта, а не второй renderer текста.** Первый spike должен использовать bounded snapshot + GPUI Canvas/quads, source-line viewport mapping и sampling; никакого `measure_all()`/full-document text shaping в frame-critical path.

## Checks

| Команда / проверка | Статус | Результат / причина |
|---|---|---|
| `./scripts/source-audit.sh` | **passed** | `PASS=228 / FAIL=0` |
| custom Rust delimiter/string/comment structural scan | **passed** | 96 `.rs` файлов |
| `python3` + `tomllib` для всех `.toml` | **passed** | все TOML parse OK |
| `python3` + XML parser для всех SVG | **passed** | 20 SVG parse OK |
| merge-conflict marker scan | **passed** | markers не найдены |
| `cmp baseline/Cargo.toml Cargo.toml` | **passed** | manifest unchanged |
| `cmp baseline/Cargo.lock Cargo.lock` | **passed** | lockfile unchanged |
| temporary Git CLI spike: file-scoped commit + unrelated staged file | **passed** | unrelated staged `other.md` сохранён в index |
| temporary Git CLI spike: Unicode/metachar untracked path | **passed** | `заметка [x].md` успешно committed literal path |
| temporary Git CLI spike: unborn HEAD + intent-to-add + `commit --only` | **passed** | первый file-only commit создан |
| temporary Git CLI spike: NUL `log --numstat` payload | **passed** | machine payload соответствует parser contract |
| minimap research: current VS Code/Monaco, Zed, GPUI 0.2.2 primary-source recheck | **passed** | источники и проверенная дата зафиксированы в `inkvault-minimap-research-v1.md` |
| package hygiene scan | **passed** | нет target/node_modules/dist/caches/logs/secrets |
| `cargo metadata --format-version 1 --locked` | **not-run** | `cargo` отсутствует в sandbox |
| `cargo fmt --all --check` | **not-run** | `cargo`/`rustfmt` отсутствуют |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **not-run** | `cargo` отсутствует |
| `cargo test --workspace --locked` | **not-run** | `cargo` отсутствует |
| `cargo deny check` | **not-run** | `cargo`/`cargo-deny` отсутствуют |
| `cargo build -p inkvault-app --locked` | **not-run** | `cargo` отсутствует |
| `cargo run -p inkvault-app --locked --` | **not-run** | Rust/GPUI runtime отсутствует в sandbox |

Наличие `source-audit` и structural scan не считается заменой компиляции.

## Точные команды build / run на macOS

Из корня проекта:

```bash
rustup show
cargo metadata --format-version 1 --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
cargo build -p inkvault-app --locked
cargo run -p inkvault-app --locked --
```

Если `cargo-deny` ещё не установлен локально, только соответствующая строка будет unavailable; это не должно блокировать обычный `cargo build/run`.

Для текущего project shortcut пользователя также достаточно начать с:

```bash
j dev
```

## Manual verify Iteration 7

1. Открыть длинную заметку, уйти примерно в середину, зафиксировать верхнюю видимую строку. Несколько раз нажать `Enter`, добавить/удалить текст выше и ниже курсора. Верх viewport не должен самопроизвольно прыгать к другому месту.
2. На очень длинной заметке прокручивать wheel/trackpad от начала к концу и обратно: thumb editor scrollbar должен двигаться монотонно и не становиться микроскопическим только из-за появления новых измеренных rows. Потянуть thumb мышью и проверить переход к ожидаемой логической области.
3. Проверить tree scrollbar отдельно на vault с деревом выше viewport.
4. Double-click по английскому и кириллическому слову; triple-click по строке с Unicode. Проверить точную selection.
5. Открыть fenced code block и проверить небольшой дополнительный breathing room сверху/снизу без разрыва его общего фона.
6. Открыть Settings → Fonts. Окно должно появиться без длительного фриза; список installed fonts может наполниться чуть позже. Быстро открыть/закрыть picker и прокрутить его.
7. Включить Global Search и набрать запрос, встречающийся много раз в текущей заметке. Совпадения должны появиться жёлтым фоном. Клик по editor должен вернуть клавиатурный ввод редактору, не выключая Global Search. Клик по результату другого файла должен оставить search sidebar, а не переключить его на tree.
8. На vault без `.git` проверить нижний callout и явный Initialize. После init callout должен исчезнуть после probe/status refresh.
9. Изменить одну заметку, дождаться save/status и проверить синюю **Commit** в header. Если Git identity не настроен, ошибка должна отображаться, приложение не должно зависать.
10. Перед commit отдельно staged-нуть другой файл из terminal. Commit заметки из InkVault не должен забрать unrelated staged change.
11. Открыть Git History: проверить дату/время, subject, `+/-`. Открыть старую версию: editor должен стать read-only; закрытие preview должно вернуть live document и прежнюю область скролла.
12. В preview нажать play/restore: выбранный текст должен перейти в live buffer как dirty change, без автоматического Git commit. После autosave/status должна снова появиться Commit-кнопка.
13. Открыть vault, который лежит внутри parent Git repo, но не является его корнем: InkVault должен показать безопасное inherited-repository состояние, не предлагать обычный one-click commit как для собственного repo.

## Известные ограничения

- Нативная компиляция и GPUI runtime Iteration 7 в sandbox не подтверждены; первый обязательный feedback-loop — `j dev` на macOS пользователя.
- Historical preview для файла, который в истории был переименован, пока читает blob по текущему относительному path. `git log --follow` историю найдёт, но открытие конкретной версии до rename может не найти blob. Нужен отдельный rename-path resolver.
- Read-only historical projection в MVP не поддерживает полноценную selection/copy модель: live editor selection специально не переносится на исторический buffer.
- Editor scrollbar для ещё не измеренных variable-height blocks является стабильной логической оценкой, а не точной pixel-картой всего документа. Это сознательный компромисс ради виртуализации.
- Git требует установленный system `git`; user.name/user.email и hook errors возвращаются как ошибки операции, автоматическая настройка identity не выполняется.
- Git MVP не является общим Git client: нет branches/remotes/push/pull/merge/rebase/stash UI.
- Timeout Git worker ограничивает ожидание основного `git` process, но это не позиционируется как полноценная process-tree sandbox для произвольных пользовательских hooks.
- Search highlight сейчас literal/case-insensitive по whitespace-разделённым термам; regex/fuzzy семантика sidebar index намеренно не смешивается с inline highlight.
- Minimap в Iteration 7 — **только research/plan**. Это сознательно: сначала нужен M0 paint/performance spike на реальном macOS host, затем bounded source snapshot и navigation mapping.

## Что важно следующей итерации

1. Сначала закрыть любые compiler/runtime diagnostics Iteration 7 на реальном macOS GPUI 0.2.2; такие исправления считать hotfix Iteration 7, а не новой функциональной итерацией.
2. Затем продолжить handbook vertical slice: в первую очередь Gate 1 / platform-native text-input/IME и оставшиеся editor correctness/performance контракты, если они ещё не закрыты.
3. Для Git — при необходимости добавить rename-aware historical blob resolution и selectable/copyable read-only projection, не расширяя MVP в полноценный Git client.
4. Продолжать performance gates на больших vault/notes: frame-time, отсутствие full-list measurement, bounded async queues и отсутствие subprocess/font enumeration на GPUI thread.
5. Для minimap начать только с M0 Canvas/quad paint spike из `inkvault-minimap-research-v1.md`; включать реальный source snapshot после подтверждения frame-time на reference Mac.
