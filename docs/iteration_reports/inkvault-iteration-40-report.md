# InkVault Iteration 40 Report

## Status

**PARTIAL**

Итерация 40 реализована поверх Iteration 39. Изменения покрывают стабильность позиции редактора и каретки, исправление minimap navigation/drag, мультиязычную системную проверку орфографии, корректную замену выделения при вводе/вставке, контроль полноты поискового индекса и видимую search telemetry, отдельный follow-active-file control с сохранением sidebar scroll state, единый обработчик disclosure папок и компактный vault switcher.

Статус не повышен до SUCCESS, потому что в текущем Linux-окружении отсутствует Rust toolchain/`just`, а целевые GPUI/macOS/Windows runtime-пути нельзя нативно запустить. Статические и структурные проверки приведены ниже; native build/test остаются обязательным gate на машине проекта.

## Что сделано

- **Редактор / virtual title / caret reveal.** Убран edit-driven recenter. После Enter, platform text input и soft-wrap выполняется только edge reveal, когда каретка действительно выходит за безопасную область viewport. Для небольших правок того же документа сохраняется логический верхний anchor/list offset; небольшая смена числа строк обновляется локальным splice вместо полного reset. Это устраняет возврат скрытой верхней virtual title строки при первом вводе и уменьшает скачки текста.
- **Minimap.** Track click снова запускает анимированный переход к позиции. Drag viewport marker отделён от ускоренного minimap wheel path: drag учитывает высоту marker и фактическую точку захвата, а wheel не вмешивается в активный drag gesture. Новое minimap interaction отменяет старую анимацию/reveal, чтобы обработчики не конкурировали.
- **Spellcheck.** macOS bridge теперь использует `NSSpellChecker` user-preferred/available dictionaries; Windows bridge — системный Spell Checking API и языки пользователя. Текст разделяется на Latin/Cyrillic runs, а для нескольких подходящих словарей ошибка принимается только при совпадении диапазона во всех задействованных словарях. Это позволяет проверять смешанный английский/русский текст без встроенных словарей проекта.
- **Selection replacement / paste.** Native text input, Enter и Cmd+V при непустом InkVault selection заменяют выделение вместо no-op. IME marked range остаётся приоритетным, чтобы не ломать composition. Paste ничего не меняет, если clipboard не содержит распознаваемого непустого текста.
- **Search completeness.** Добавлен сериализованный audit поискового индекса: source metadata сравнивается с files table и FTS; отдельно выявляются missing/outdated/stale paths. Repair читает и переиндексирует только missing/outdated документы, удаляет stale entries, выполняет flush и повторный audit. Это не запускает полный body-rescan на каждый поиск.
- **Search diagnostics.** Добавлены прямые `[search-telemetry]` сообщения для dispatch/result/startup/incremental/health-audit/health-repair с query/scope/generation, числом markdown/source файлов, числом indexed/FTS документов, missing/outdated/stale и bounded samples. При включённой render telemetry tracing также направляется в stderr.
- **Tree/Flat follow active file.** Рядом с сортировкой добавлена отдельная кнопка focus/follow. Включение центрирует текущий открытый файл; в Tree раскрывает ancestors. Выключение прекращает follow и показывает уведомление. Follow больше не спрятан в sort menu.
- **Sidebar scroll persistence.** В session сохраняются независимые top-visible paths для Tree и Flat; они восстанавливаются после запуска/переключения режима и переписываются при rename/move path prefix.
- **Tree disclosure.** У disclosure triangle больше нет собственного click handler; row — единственный владелец toggle. Double-click папки не выполняет второй toggle, поэтому folder не открывается и сразу закрывается.
- **Vault switcher.** Footer использует правый triangle. Popup расположен ближе к footer, compact layout показывает имена vault-папок без путей/иконок. Порядок: recent vaults → divider → «Открыть локальную папку» → «Управление Хранилищем» → нижнее search field. Search поддерживает native text input/selection/IME state.
- **Архитектура.** Добавлен ADR-0031 и amendment §35.18 в implementation handbook. Новых Cargo dependencies нет.

## Изменённые/новые файлы

- `CHANGELOG.md` → запись Iteration 40 и пользовательские изменения.
- `crates/app/src/app_events.rs` → событие завершения index-health audit/repair с диагностическими счётчиками.
- `crates/app/src/diagnostics.rs` → вывод tracing в stderr при debug/render telemetry.
- `crates/app/src/models/editor_view_state.rs` → удалён старый state принудительного recenter caret reveal.
- `crates/app/src/platform/macos.rs` → multilingual system spellcheck через `NSSpellChecker` и пользовательские/доступные словари.
- `crates/app/src/platform/windows.rs` → multilingual system spellcheck через Windows Spell Checking API и системные языки пользователя.
- `crates/app/src/ui/window.rs` → editor reveal/selection replacement, minimap gestures, search health/telemetry, sidebar focus/persistence, tree disclosure, vault switcher.
- `crates/core/src/session.rs` → persisted Tree/Flat top paths и migration-safe serde defaults/path rewrite.
- `crates/search-index/src/lib.rs` → index audit helpers для metadata и FTS path sets; транзакционное удаление stale FTS/files records.
- `crates/search-index/src/model.rs` → expected-document/index-audit model и writer command.
- `crates/search-index/src/writer.rs` → serialized audit implementation и unit tests missing/stale/outdated cases.
- `docs/adr/0031-iteration-40-stable-scroll-index-health-and-system-language-input.md` → архитектурное решение Iteration 40.
- `docs/adr/README.md` → индекс ADR-0031.
- `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` → amendment §35.18.
- `scripts/source-audit.sh` → guards для Iteration 40 и актуализация прежних guards под edge-only reveal/sanitized artifact.
- `docs/iteration_reports/inkvault-iteration-40-report.md` → этот отчёт.

## Важные архитектурные решения

1. **Scroll ownership.** Редактор не центрирует каретку после каждой правки. Edit path только обеспечивает видимость у края; explicit navigation (например, minimap track click) может использовать короткую анимацию. Текущий logical top anchor сохраняется при локальных изменениях документа.
2. **Minimap input paths разделены.** Track click, viewport-marker drag и accelerated wheel остаются разными жестами с разной математикой и lifecycle. Marker drag использует source ratio и не проходит через wheel multiplier.
3. **Native input selection authority.** Непустой InkVault selection имеет приоритет над collapsed native replacement range; активный IME marked range остаётся авторитетным для composition.
4. **Spellcheck остаётся системным.** Не добавлялись словари/third-party spell libraries. На каждой платформе используются языки пользователя и доступные системные providers; несколько подходящих словарей объединяются консервативно по совпадающим misspelling ranges.
5. **Index health — metadata-first и writer-serialized.** Проверка полноты не читает содержимое всех файлов. Сначала сравниваются expected metadata, files table и FTS path set; body read/reindex выполняется только для конкретных missing/outdated файлов и затем подтверждается повторным audit.
6. **Sidebar persistence — path anchor, не pixel offset.** Для Tree/Flat сохраняется top-visible vault-relative path, что устойчивее к изменению высоты/масштаба UI и позволяет rewrite при rename/move.
7. **Tree row владеет disclosure.** Triangle является только presentation; один row handler исключает двойное переключение одного клика.

Подробности зафиксированы в `docs/adr/0031-iteration-40-stable-scroll-index-health-and-system-language-input.md`.

## Checks

- `bash -n scripts/source-audit.sh` → **passed** → shell syntax корректен.
- `INKVAULT_AUDIT_TIMING=0 bash scripts/source-audit.sh` → **passed** → `PASS=612 FAIL=0 TOTAL=22000ms`.
- Repository structural parse (TOML/JSON/YAML/SVG) → **passed** → `15 TOML, 4 JSON, 5 YAML, 42 SVG; parse errors=0`.
- Rust lexical delimiter/comment/string scan → **passed** → `153 Rust files; delimiter/comment/string lexical errors=0`.
- Extract macOS JXA spellcheck bridge + `node --check /tmp/inkvault-iter40-spellcheck-macos.js` → **passed** → JXA/JavaScript syntax accepted by Node parser.
- `cargo fmt --all --check` → **not-run** → `cargo`/`rustfmt` отсутствуют в текущем окружении.
- `cargo test --workspace --locked` → **not-run** → `cargo` отсутствует; пользователь сообщил, что формальные тесты baseline проходят, но изменённая Iteration 40 здесь нативно не проверена.
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` → **not-run** → `cargo`/Rust toolchain отсутствуют.
- `cargo build --workspace --locked` → **not-run** → `cargo` отсутствует.
- `just test` / project-native just recipes → **not-run** → `just` отсутствует.
- macOS GPUI + `NSSpellChecker` runtime → **not-run** → текущая ОС Linux.
- Windows GPUI + Spell Checking COM runtime → **not-run** → текущая ОС Linux.
- Archive `unzip -t` + artifact policy scan → **passed** → `407 files; unzip integrity OK; forbidden build/cache/font/secret/log payload scan matched 0 entries`.

## Точные команды build/run/manual verify

На поддерживаемой машине проекта из корня repo:

```bash
cargo fmt --all --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo build --workspace --locked
just debug-dev
```

Если проектные `just` recipes являются canonical gate, дополнительно выполнить доступные `just fmt-check`, `just test`, `just clippy`/`just check` согласно `justfile`.

Manual verify:

1. Открыть длинный документ, стрелками прокрутить так, чтобы virtual filename исчез сверху, затем ввести символ: title не должен появляться и viewport не должен прыгать.
2. На minimap кликнуть вне viewport marker: редактор должен коротко анимированно перейти к месту клика. Затем захватить marker в верхней/средней/нижней точке и перетащить: позиция должна следовать 1:1 без ускорения/рывков. Wheel над minimap остаётся ускоренным, но не влияет на active drag.
3. Enter/набор с soft-wrap в середине viewport не должен сдвигать текст. У нижнего края viewport scroll выполняется только настолько, чтобы новая caret row оставалась видимой над status bar.
4. Несколько раз двигаться стрелками вниз/вверх около края и редактировать: не должно быть stale reveal/reverse snap или лишнего возврата предыдущей scroll position.
5. На macOS включить системные English + Russian spell dictionaries; в одном документе проверить английские и русские опечатки. В debug output проверить `inkvault::spellcheck` preferred/available/used languages. На Windows аналогично проверить языки из user language list и installed Spell Checking providers.
6. Выделить текст и нажать букву, Enter, Cmd+V: выделение должно заменяться вводом/переносом/clipboard text. При отсутствии текстового clipboard paste не должен менять документ. Отдельно проверить IME composition.
7. Добавить/изменить несколько `.md`, дождаться индекса и искать уникальные tokens. В console должны появляться `[search-telemetry] dispatch`, `result`, `health-audit` и при необходимости `health-repair`; после repair expected/files/fts должны сходиться, missing/outdated/stale стремиться к нулю.
8. В Tree и Flat нажать отдельную focus/follow кнопку рядом с sort: текущий editor file должен оказаться около центра; Tree раскрывает закрытые ancestors. Повторное нажатие отключает follow и показывает notice.
9. Задать разные scroll positions в Tree/Flat, перезапустить приложение и переключить режимы: оба top positions должны независимо восстановиться.
10. Один раз кликнуть по triangle и отдельно по имени папки: каждый single click выполняет ровно один toggle. Double-click папки не должен дать open→immediate-close.
11. Открыть vault switcher: popup близко к footer, recent vaults показаны одной строкой только именами, далее divider, «Открыть локальную папку», «Управление Хранилищем», снизу search. Проверить фильтрацию вводом и переключение vault.

## Известные ограничения

- В текущем окружении нет Rust compiler/Cargo/Just, поэтому compile/type-check, workspace tests и clippy этой итерации не подтверждены локально.
- macOS `NSSpellChecker`, Windows Spell Checking COM и фактическая GPUI pointer/input routing требуют target-runtime проверки. JavaScript bridge macOS проверен только синтаксически.
- Spellcheck использует только реально установленные/доступные пользователю системные словари. Если русский словарь/provider отсутствует в ОС, InkVault не поставляет собственный fallback dictionary.
- Search health audit рассчитан на convergent repair и intentionally metadata-first. Файлы, которые ОС не даёт прочитать во время bounded retries, остаются в `remaining/failed` telemetry до следующей проверки, а не вызывают постоянный full-vault rescan.
- Выдаваемый артефакт не содержит font payloads (`*.ttf`, `*.otf`, `*.woff*`) в соответствии с политикой выдачи. При наложении итерации на рабочий checkout нужно сохранить исходные локальные font assets baseline; Iteration 40 их не меняет.

## Что важно следующей итерации

- Сначала прогнать native build/test/clippy и приложить compile/runtime log, если выявятся target-specific type/API ошибки.
- Проверить minimap pointer routing реальной GPUI window: особенно press-inside-marker → threshold drag и click-outside-marker → animation.
- Проверить mixed English/Russian spelling на реальных macOS/Windows user language configurations и диагностические used-language списки.
- Снять `[search-telemetry]` после добавления проблемных файлов: ключевые значения `expected`, `files`, `fts`, `missing`, `outdated`, `stale`, `remaining`. Это позволит отличить file watcher/reconcile проблему от index/FTS repair.
- Если после edge-only reveal остаётся редкий editor jump, следующий диагностический шаг — логировать владельца каждого программного scroll (`caret-reveal`, `minimap`, `sidebar`, `session-restore`) и document/revision/anchor, а не добавлять новые recenter heuristics.
