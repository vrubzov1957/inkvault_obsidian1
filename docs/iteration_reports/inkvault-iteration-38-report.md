# InkVault — Iteration 38 report

**Status: PARTIAL**

Iteration 38 is implemented against the Iteration 37 repository baseline. The requested editor/caret, rename, hover-tooltip, file-creation, file-tree toolbar, minimap and macOS spell-check paths were changed. The supplied Iteration 37 compile diagnostics were corrected in source. Native Rust compilation/tests and macOS runtime verification could not be executed in the current Linux environment because Cargo/Rust/rustfmt/clippy and AppKit are unavailable here. macOS system media-command integration was investigated but intentionally not shipped as an unverified/native-lifetime shortcut; this is the reason the overall iteration remains PARTIAL rather than SUCCESS. The downloadable archive does not repackage binary font payloads; restore the existing `crates/app/assets/fonts/**/*.ttf` files from the Iteration 37/baseline repository before native build.

## Что сделано

- Исправлена мелочёвка из `obs37_comp.md`:
  - обход `Arc<[VaultNode]>` теперь идёт через `.iter()`;
  - подсчёт дочерних элементов папки учитывает `VaultNodeKind::Image(_)`;
  - breadcrumb tooltip строится на stateful element и больше не смешивает `Div`/`Stateful<Div>`;
  - удалены два неиспользуемых публичных метода Read Aloud, которые давали warning.
- Исправлено вертикальное движение каретки:
  - `Down` на последней логической строке переводит каретку в конец документа, `Up` на первой — в начало;
  - если shaped-переход на соседнюю визуальную строку возвращает тот же byte offset (случай пустой/длинной wrapped-строки), обработка падает обратно на логический mover вместо блокировки;
  - навигационный reveal больше не использует принудительный `scroll_to_reveal_item`, если точная shaped-геометрия ещё не готова, что уменьшает обратный рывок при движении вверх;
  - `Enter` ставит post-layout reveal с целевой позицией каретки примерно в 56% высоты viewport, если каретка уже находится низко;
  - обычный platform text input ставит post-layout reveal без принудительного центрирования, поэтому soft-wrap внизу догоняется после пересчёта layout.
- Доработано переименование в виртуальной строке заголовка:
  - пустое имя коммитится с collision-safe fallback (`Untitled`, `Untitled N`, для папки `New Folder`, `New Folder N`);
  - каретка контента не рисуется, пока активен `RenameEdit`, поэтому одновременно видна только одна каретка;
  - double-click выбирает слово/пробелы/пунктуационную группу, triple-click — всё имя;
  - hit-test по краям TextLayout явно зажимает координату к `0..len`, поэтому обратное выделение может захватить первый символ.
- Hover metadata cards файлов и breadcrumb сдвинуты вправо/вниз относительно pointer anchor, чтобы не закрывать имя, по которому наведена мышь.
- Добавлена первая платформа системной проверки орфографии — macOS:
  - новая настройка `Spell check`, schema `AppSettings` поднята до 10;
  - bounded/debounced background worker привязывает результат к `DocumentId + Revision` и отбрасывает stale-ответы;
  - macOS backend использует `NSSpellChecker`, не блокируя GPUI thread;
  - NSRange в UTF-16 переводится в UTF-8 `SourceOffset` с защитой от разрезания surrogate pair;
  - опечатки в обычном Markdown рисуются штатным GPUI `UnderlineStyle { wavy: true }` красным подчёркиванием и композиционно не стирают selection/search background;
  - code-like документы и code runs не декорируются spell-check подчёркиванием.
- Глобальное создание (`Cmd/Ctrl+N`, toolbar) теперь всегда создаёт в корне vault. Контекстное меню вычисляет parent явно: контекст папки создаёт внутри неё, контекст файла — рядом с файлом в его parent.
- Кнопка file-tree collapse стала toggle-all:
  - если раскрыта хотя бы одна папка — сворачивает все;
  - если раскрытых папок нет — разворачивает все папки;
  - tooltip динамически показывает `Collapse all folders` / `Expand all folders`;
  - добавлены tooltips на sort/new note/new folder controls дерева.
- Minimap получил отдельную pointer-gesture модель:
  - одиночный click не прыгает мгновенно, а запускает короткий cubic ease scroll;
  - drag стартует только при press внутри текущего viewport marker и движении более 4 px;
  - drag marker управляет тем же scroll authority, что и editor scrollbar;
  - tiny movement остаётся click, а release-out отменяет click;
  - hit-test marker учитывает retained minimap window, а не только whole-document ratio.
- Архитектурные решения записаны в ADR-0029 и в handbook amendment 35.16.

## Изменённые / новые файлы

- `CHANGELOG.md` → запись Iteration 38.
- `crates/app/src/main.rs` → подключён модуль spellcheck.
- `crates/app/src/models/editor_view_state.rs` → policy-флаг post-layout caret reveal.
- `crates/app/src/platform/macos.rs` → macOS `NSSpellChecker` bridge через системный JXA process без `unsafe` и без новой Cargo dependency.
- `crates/app/src/plugins/read_aloud.rs` → удалены два dead-code метода из compile diagnostics.
- `crates/app/src/spellcheck.rs` → новый bounded/debounced spellcheck worker и UTF-16 → UTF-8 conversion.
- `crates/app/src/ui/editor_block.rs` → misspelling ranges и GPUI wavy underline decoration.
- `crates/app/src/ui/minimap.rs` → viewport-marker fraction для retained minimap window + unit test.
- `crates/app/src/ui/window.rs` → compile fixes, caret/reveal policy, rename interactions, tooltip positioning, spellcheck orchestration/settings, root/context creation, tree toolbar toggle/tooltips, minimap click/drag gesture.
- `crates/core/src/document/editor_adapter.rs` → terminal Up/Down semantics.
- `crates/core/src/session.rs` → settings schema 10 + `spellcheck` preference.
- `crates/core/tests/editor_properties.rs` → edge vertical-movement regression test.
- `docs/adr/0029-iteration-38-editor-input-spellcheck-and-minimap-gesture.md` → архитектурное решение итерации.
- `docs/adr/README.md` → индекс ADR-0029.
- `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` → amendment 35.16.
- `scripts/source-audit.sh` → guards для Iteration 38 и устранён pre-existing SIGPIPE exit в timing summary (`head` под `pipefail` заменён на `sed`).
- `docs/iteration_reports/inkvault-iteration-38-report.md` → этот отчёт.

## Важные архитектурные решения

1. **Один scroll authority сохранён.** Caret reveal и minimap drag продолжают двигать существующий GPUI `ListState`; отдельный параллельный scroll state не введён.
2. **Shaped visual movement дополняет, а не заменяет logical movement.** Если shaped hit-test не способен изменить source offset, событие разрешается логическому mover. Это закрывает dead-end на пустых/wrapped строках без нового редакторного state machine.
3. **Edit-driven caret reveal двухфазный.** Сначала после edit синхронизируется projection/list, затем точная shaped geometry корректирует viewport. `Enter` может центрировать низкую каретку, обычный soft-wrap лишь обеспечивает видимость.
4. **Rename остаётся единственным transient UI state.** Не создан второй редактор/Document; exclusive caret определяется наличием `RenameEdit`.
5. **Create scope передаётся явно.** Глобальные команды используют root; контекстное меню вычисляет parent в момент открытия. Selection больше не используется как неявный create destination.
6. **Spellcheck — асинхронная revision-bound decoration, а не часть document model.** Это позволяет использовать системный macOS словарь, не делать NSSpellChecker частью core и не блокировать UI. Workspace invariant `unsafe_code = "forbid"` сохранён, новых crates не добавлено.
7. **Minimap click и drag различаются по press target + threshold.** Стационарный click анимирует переход; drag возможен только с viewport marker, чтобы не конфликтовать с click-to-jump.
8. **OS media controls для TTS не имитировались.** Apple `MPRemoteCommandCenter` требует долгоживущей регистрации command target/handler и корректного lifecycle/Now Playing состояния. В этой среде нельзя валидировать macOS native bridge, а добавление непроверенной FFI/dependency противоречило бы текущим ограничениям репозитория. Это оставлено как отдельный target-macOS follow-up.

## Checks

| Команда / проверка | Статус | Результат / причина |
| --- | --- | --- |
| `bash -n scripts/source-audit.sh` | **passed** | shell syntax проверяется в текущей среде. |
| `./scripts/source-audit.sh` | **passed** | `PASS=594 FAIL=0`; включая новые Iteration 38 guards. |
| Structural parse: TOML / JSON / YAML / SVG | **passed** | Проверено 15 TOML, 4 JSON, 5 YAML и 42 SVG. |
| Supplemental Rust lexical delimiter scan | **passed** | 153 `.rs` файла; проверка баланса delimiters, не замена rustc. |
| Generated-artifact/secrets/log scan before ZIP | **passed** | Не включаются generated `target`/root build outputs/`dist`/`node_modules`, caches, `.git`, `.env*`, `*.log`, key/cert payloads и бинарные font payloads. Source-controlled `docs/build/verification.md` сохранён: это документация, закреплённая source-audit guard. |
| `cargo fmt --all -- --check` | **not-run** | В текущем Linux sandbox нет `cargo`/`rustfmt`. |
| `cargo test --workspace --locked` | **not-run** | В текущем Linux sandbox нет Rust toolchain. |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **not-run** | В текущем Linux sandbox нет Cargo/clippy. |
| `cargo build --workspace --locked` | **not-run** | В текущем Linux sandbox нет Cargo/rustc. |
| macOS `NSSpellChecker` runtime | **not-run** | Sandbox Linux, AppKit/osascript отсутствуют. |
| macOS TTS media-key / Control Center runtime | **not-run** | Integration intentionally deferred; no unverified native bridge shipped. |

## Точные команды build / run / manual verify

На целевом macOS development host сначала восстановить неизменённые bundled `.ttf` из Iteration 37/baseline в `crates/app/assets/fonts/`, затем использовать toolchain из `rust-toolchain.toml`:

```bash
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo build --workspace --locked
just dev
```

Для диагностического запуска и производительности:

```bash
just debug-dev
just perf-dev
```

Manual verify:

1. Собрать target и подтвердить, что четыре ошибки из `obs37_comp.md` (`Arc<[VaultNode]>`, raw `Div.tooltip`, `Div`/`Stateful<Div>`, `Image(_)` match) и два dead-code warning больше не воспроизводятся.
2. Caret: проверить terminal `Down`/`Up`; переход вниз с пустой строки через длинную wrapped-строку; повторный Enter у нижней границы; soft-wrap при наборе у нижней границы; возврат стрелкой вверх без обратного snap/рывка.
3. Rename header: удалить имя полностью и подтвердить fallback; убедиться, что caret контента скрыт; double-click по слову; triple-click по всему имени; reverse-drag до левого края включает первый символ.
4. Hover: file/tree/flat-list и breadcrumb tooltip должны появляться с offset и не закрывать имя.
5. Settings → Spell check: включить, набрать явную опечатку в обычном Markdown — увидеть красную волнистую линию; исправить слово — линия должна исчезнуть после debounce; повторить рядом с emoji; убедиться, что fenced/inline code и code-like document не получают spell decoration.
6. Находясь в глубокой папке, `Cmd+N`/toolbar New Note должны создать объект в vault root. `New Note/New Folder` из context menu папки должны создать внутри этой папки.
7. Tree toolbar: при любой раскрытой папке toggle сворачивает все и tooltip говорит `Collapse all folders`; при полностью свёрнутом дереве tooltip меняется на `Expand all folders` и click раскрывает все.
8. Minimap: stationary click должен сделать короткую анимацию; press на viewport marker + движение >4 px — drag как scrollbar; tiny movement — click; press вне marker не должен превращаться в drag; release outside не должен совершать click jump.

## Известные ограничения

- Downloadable ZIP не переупаковывает бинарные `.ttf` assets. Они не менялись в Iteration 38; перед сборкой нужно сохранить/восстановить их из baseline Iteration 37. Source-audit `594/594` выполнен на рабочем baseline с этими assets; на распакованном ZIP font-existence guards ожидаемо потребуют их восстановления.
- Rust compilation, rustfmt, clippy и test suite должны быть обязательно прогнаны на целевом toolchain; текущая среда не позволяет честно пометить их passed.
- macOS spellcheck bridge нельзя runtime-проверить на Linux. Реализация намеренно изолирована в `platform/macos.rs`; если target profiling покажет заметную стоимость запуска `osascript`, следующий шаг — безопасный долгоживущий native bridge, а не перенос этой работы на GPUI thread.
- Системные macOS media controls для TTS в этой итерации не добавлены. Для корректной реализации нужен отдельный lifecycle-owning `MPRemoteCommandCenter` adapter и target-host validation.
- Minimap animation интерполирует source-line target небольшим числом кадров, а не физический pixel offset. Это соответствует текущему virtual-list source mapping и сохраняет единственный scroll authority, но должно быть визуально проверено на очень длинных/wrapped документах.

## Что важно следующей итерации

- Первым делом выполнить native macOS gate (`fmt/test/clippy/build`) и исправить любые target-only API/JXA отличия, если они проявятся.
- Профилировать macOS spellcheck process cost на длинных документах; при необходимости заменить JXA bridge на безопасный persistent native service без нарушения `unsafe_code = "forbid"`.
- Если системное управление TTS остаётся приоритетом, сделать отдельный spike для `MPRemoteCommandCenter` + Now Playing lifecycle с play/pause/toggle/stop и тестируемой маршрутизацией в существующий Read Aloud state.
- Визуально проверить caret-centering и minimap easing/drag на документах с большим числом soft-wrap строк и скорректировать только policy constants, не вводя второй scroll state.
