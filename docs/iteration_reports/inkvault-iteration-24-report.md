# InkVault — Iteration 24 report

**Date:** 2026-09-07  
**Baseline:** `obs_v23(2).zip` (repository state from Iteration 23)  
**Status:** **PARTIAL**

`PARTIAL` here is a verification status, not an intentionally unfinished feature slice. The requested Iteration-24 implementation is present in the repository and the available source/static gates were run, but this execution environment has no Rust 1.98 toolchain and is Linux rather than a native macOS GPUI host. Therefore compiler/type checks, clippy/tests and real GPUI interaction cannot honestly be marked passed.

## Что сделано

1. **Виртуальное имя заметки стало частью прокручиваемой editor surface.** Оно остаётся отдельным filename-input и не попадает в Markdown bytes, но теперь материализуется только в первой виртуальной строке `ListState`, находится в том же ограниченном/центрированном content container, что и Markdown, прокручивается вместе с текстом и использует shaped-text hit testing/caret/selection для обычного vault. Размер уменьшен с отдельного 36 px заголовка до относительного 1.45× editor font. Gutter/indent geometry первой строки учитывает высоту title.
2. **Добавлены настройки ширины и исходного Markdown.** `Editor width` переключает существующий измеренный 83-column cap и всю доступную ширину editor viewport после gutter/minimap chrome. `Show source` делает Markdown markers/fences постоянно видимыми в Live Preview; это presentation flag DisplayMap, а не мутация документа. При включённом source-mode caret position канонизируется из projection-cache key, поэтому перемещение каретки не создаёт лишнюю O(document) reprojection.
3. **Sidebar/tree связаны.** Скрытие sidebar теперь скрывает весь левый workspace shell: activity/plugin rail и дерево. Свежий обычный vault использует persisted/default-visible preference; managed `Temporary files` стартует со sidebar hidden и не перезаписывает preference обычного vault.
4. **Шрифты переведены на Inter / JetBrains Mono.** Bundled/default UI/tree/editor font — Inter Variable, code — JetBrains Mono Variable. PT Sans/PT Mono удалены из embedded archive и остаются доступными только через platform font discovery, если установлены в системе. Settings schema поднята до 2 с одноразовой миграцией только прежних точных PT-defaults. Отдельного app-side увеличения mono/code размера не найдено: существующие edit-mode font/line-height helpers уже дают body/heading/code одинаковые метрики; regression guard сохранён.
5. **Tabs стали опциональной presentation-фичей и по умолчанию выключены.** Внутренний ADR-0002 navigation-flow model, history/session/close semantics сохранены. При `show_tabs=false` strip не рендерится и `Open in New Tab` не предлагается в tree context menu; при включении tab strip находится под верхней command bar. Back/Forward, Git, scroll-to-top, reading, document menu и focus/fullscreen перенесены в верхнюю command bar; дублирующий filename/breadcrumb toolbar удалён.
6. **Managed/system vault использует metadata display names в поиске.** Temporary-files Quick Open матчится по `ExternalEntry.display_name`, FTS получает metadata name в `file_name`, а opaque mirror path остаётся только identity/navigation key. Search/content rows показывают metadata name и не выставляют UUID-like mirror path как пользовательское имя. Untracked managed Markdown mirrors не подмешиваются в Quick Open/index как обычные заметки.
7. **Статус external mirror перенесён слева от имени и стал remove-control.** Серый/зелёный/красный resting control визуально выглядит как круг; на hover фон исчезает и виден `×` того же status color. Synced entry удаляется через повторную fingerprint-проверку. Dirty/conflict/unsourced entry требует второй клик в течение 5 секунд; explicit discard удаляет только managed `.md` snapshot и metadata, никогда не исходный внешний файл.
8. **Добавлено document menu по горизонтальному SVG-троеточию.** Кнопка стоит в top command bar слева от focus/fullscreen control. Меню содержит `Reading mode`, `Show source` с SVG checkmark, `Find…` и `Delete file`; для managed entry delete использует тот же безопасный mirror-removal path.
9. **Архитектурная конституция обновлена.** Добавлены ADR-0011/0012, Iteration-24 research note и §35.4 amendment handbook. ADR-0002/0010 дополнены без переписывания их исторического решения.

## Изменённые / новые файлы

| Путь | Что и зачем |
|---|---|
| `README.md` | Актуальный Iteration-24 shell/fonts/title/Temporary-files status. |
| `crates/core/src/session.rs` | Settings schema 2; `limit_editor_width`, `show_markdown_source`, `show_tabs`; Inter/JB defaults и one-time PT migration. |
| `crates/core/src/display_map/builder.rs` | `show_source` projection mode поверх существующего source-authoritative DisplayMap. |
| `crates/core/src/display_map/mod.rs` | Экспорт нового source-mode builder. |
| `crates/core/tests/display_map_golden.rs` | Regression: source-mode показывает heading/emphasis/fences без caret focus. |
| `crates/core/src/quick_open.rs` | Optional presentation title становится match surface для managed Quick Open; regression на отсутствие UUID-match. |
| `crates/core/src/external_workspace.rs` | Explicit confirmed discard primitive, удаляющий только mirror+metadata; safety regression test. |
| `crates/app/src/models/editor_view_state.rs` | `show_source` в projection cache; source-mode cache не зависит от движения caret. |
| `crates/app/src/models/vault_model.rs` | Замена Quick Open items после metadata/external reconcile. |
| `crates/app/src/ui/window.rs` | Основная GPUI интеграция: inline title в row 0, width/source/tabs settings, unified sidebar, top command bar, document menu, metadata search labels/indexing, external status/remove control. |
| `crates/app/src/ui/shell.rs` | Default UI font token → Inter. |
| `crates/app/src/ui/icons.rs` | Check icon token. |
| `crates/app/src/assets.rs` | Bundled fonts сокращены до Inter/JB; register `check.svg`. |
| `crates/app/src/font_catalog.rs` | PT Sans/PT Mono только canonicalized when discovered; не синтезируются как bundled recommendations. |
| `crates/app/assets/icons/check.svg` | SVG checkmark для document menu. |
| `crates/app/assets/fonts/manifest.toml` | 4 embedded variable faces с byte/SHA-256 pins. |
| `crates/app/assets/fonts/README.md` | Bundled/system font policy. |
| `crates/app/assets/fonts/pt-sans/` | **Удалено** из bundled assets; PT Sans теперь system-optional. |
| `crates/app/assets/fonts/pt-mono/` | **Удалено** из bundled assets; PT Mono теперь system-optional. |
| `docs/adr/0002-navigation-flow-tabs.md` | Clarification: visual strip optional per ADR-0012, flow model remains authority. |
| `docs/adr/0010-managed-external-file-workspace.md` | Metadata-name search/presentation и safe hover-X discard amendment. |
| `docs/adr/0011-default-inter-jetbrains-system-optional-pt.md` | Новое принятое решение по typography/default migration. |
| `docs/adr/0012-top-command-bar-optional-tab-strip.md` | Новое принятое решение по shell/tab presentation/sidebar ownership. |
| `docs/adr/README.md` | Индекс новых ADR. |
| `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` | §35.4 Iteration-24 amendment; Iteration-22 PT default отмечен как исторически superseded только в typography части. |
| `docs/architecture/inkvault-iteration-24-editor-shell-search-research.md` | Spike/root-cause note по title/ListState, source projection, tab model, fonts, metadata search и discard safety. |
| `scripts/source-audit.sh` | Iteration-24 regression guards и обновление устаревших presentation assertions для sidebar/topbar/fonts. |
| `docs/iteration_reports/inkvault-iteration-24-report.md` | Этот отчёт. |

## Важные архитектурные решения

- **Filename title не смешивается с Markdown source.** Он только визуально находится в той же virtual row/content geometry. Это сохраняет source offsets, undo, plugins, save format и search body semantics.
- **`ListState` остаётся единственной scroll/height authority.** Не добавлен второй scroll container или sticky header.
- **Full-width и Show source — presentation settings.** Они не попадают в document/session content identity; Show source переиспользует существующую reveal projection.
- **Tab strip ≠ navigation model.** Выключение strip не уничтожает durable flows/history и не создаёт второй navigation subsystem.
- **Font policy меняется через schema migration, а не hardcoded fallback hack.** После schema 2 пользовательский выбор системного PT сохраняется.
- **Managed metadata name — presentation/search truth, opaque path — identity truth.** Search index не переименовывает физические mirrors.
- **Hover-X не обходит ADR-0010 durability invariant.** One-click destructive delete разрешён только для re-observed Synced; остальные требуют явного второго действия. External original не удаляется.

## Checks

| Команда / проверка | Статус | Результат / причина |
|---|---|---|
| `bash scripts/source-audit.sh` | **failed (pre-existing baseline assertion)** | Current Iteration-24 result: `PASS=445 FAIL=1`. Единственный FAIL — Iteration-23 packaging assertion о manual-only workflows. Тот же untouched baseline `obs_v23` даёт `PASS=435 FAIL=1`. Архив baseline фактически содержит `ci.yml` с `pull_request`, `release-macos.yml` с tag `push` и не содержит заявленный в Iteration-23 report `manual-packages.yml`; current task workflows не менял. |
| `find scripts -type f -name '*.sh' ... bash -n` | **passed** | Все shell scripts синтаксически валидны для Bash parser. |
| `python3 -m py_compile scripts/package_portable.py` | **passed** | Python package helper компилируется в bytecode. Generated `__pycache__` удалён перед упаковкой. |
| Parse repository `*.json` + `.github/workflows/*.yml` (`json`, PyYAML) | **passed** | JSON/YAML syntax parse clean. |
| Parse `crates/app/assets/fonts/manifest.toml` + verify `bytes`/SHA-256 | **passed** | Все 4 Inter/JB payload соответствуют manifest. |
| Static scan of Rust `include_bytes!` / `include_str!` targets | **passed** | Все literal asset include targets существуют. |
| Static call-site/stale-symbol audit (`projection_with_reveal`, `index_document`, `start_initial_index`, removed toolbar constants/functions) | **passed** | Новые сигнатуры используются согласованно; удалённых toolbar/focus-guard symbols не осталось. |
| `cargo fmt --all --check` | **not-run** | `cargo`/`rustfmt` отсутствуют в execution environment. |
| `cargo test --workspace --locked` | **not-run** | Rust toolchain отсутствует. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **not-run** | `cargo`/clippy отсутствуют. |
| `cargo build -p inkvault-app --release --locked` | **not-run** | `cargo`/`rustc` отсутствуют. |
| Native GPUI/macOS interaction smoke | **not-run** | Host — Linux x86_64; нет macOS window/runtime для проверки real layout/hit testing/traffic lights/font discovery. |

### Не считать static checks доказательством native correctness

В среде явно отсутствуют `cargo`, `rustc`, `rustup`, `just`; host определяется как Linux x86_64. Поэтому source audit не доказывает Rust type/borrow/API correctness и не доказывает визуальные GPUI bounds. Merge/release должен ждать native compiler gate и macOS smoke.

### Предсуществующее несоответствие baseline, не исправленное этой итерацией

Iteration-23 report/release docs и поздний handbook amendment заявляют manual-only workflows и explicit Cargo Packager config, но фактический `obs_v23` baseline имеет PR-triggered CI, tag-triggered macOS release, отсутствующий `manual-packages.yml`, а `release-macos.yml` вызывает `cargo packager --release` без `--config packager.json`. Это не связано с текущими 8 UI/editor требованиями; чтобы не смешивать юрисдикции и не менять release policy молча, workflow files оставлены как в baseline. Source audit поэтому честно сохраняет этот единственный pre-existing FAIL.

## Точные команды build / run / verify

### Native Rust gate

```bash
rustup toolchain install 1.98.0 --profile minimal --component rustfmt --component clippy
rustup default 1.98.0
cargo fmt --all --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build -p inkvault-app --release --locked
bash scripts/source-audit.sh
```

### Run обычного vault

```bash
cargo run -p inkvault-app --locked -- /absolute/path/to/vault
```

### Run external/system-file flow

```bash
cargo run -p inkvault-app --locked -- /absolute/path/to/sample.txt
```

### Manual verify — обязательный macOS smoke

1. **Inline title:** открыть длинную заметку; убедиться, что title начинается ровно по той же text-column, что body, размер близок к editor text, click ставит caret по glyph position, Shift-selection/typing/Enter/blur переименовывают заметку, а vertical scroll уносит title вместе с первой строкой.
2. **83/full width:** с line numbers + minimap + видимым/скрытым sidebar переключать `Editor width`; проверить 83-column cap и заполнение оставшегося viewport без захода под gutter/minimap.
3. **Show source:** на headings, emphasis, links, lists и fenced code включить setting/document-menu item; markers должны оставаться видимыми независимо от caret. Выключение возвращает Live Preview reveal behavior без прыжка текущего source anchor.
4. **Sidebar:** свежий normal vault стартует с left shell visible; hide убирает одновременно rail/plugins + tree. Temporary files при входе стартует hidden; ручное открытие/скрытие там не меняет saved normal-vault default.
5. **Fonts:** на clean host проверить Inter UI/editor и JetBrains Mono fenced code; body/code в edit mode должны иметь одинаковую nominal size/line-height. Установить PT Sans/PT Mono системно и убедиться, что они появляются в selector; без установки их быть не должно.
6. **Tabs/topbar:** default `show_tabs=false`; Back/Forward/Git/reading/ellipsis/focus находятся в самой верхней command bar и filename там отсутствует. Включить Tabs — strip должен появиться непосредственно под command bar; `Open in New Tab` доступен только тогда.
7. **Temporary-files search:** импортировать файл с human name и opaque mirror ID; Quick Open/global/content search должны матчить/показывать metadata human name, а запрос по opaque mirror ID не должен выдавать файл как filename-match.
8. **External status/remove:** synced gray, dirty/unsourced green, missing/conflict red; resting circle слева от имени, hover показывает same-color `×`. Synced удаляется из mirror; dirty/conflict/unsourced первый click только предупреждает, второй в 5 s удаляет mirror+metadata. Внешний original после обоих путей должен остаться на диске.
9. **Document menu:** horizontal ellipsis открывает checked Reading/Show source, Find и Delete. Проверить закрытие по outside click и отсутствие click-through в editor.
10. **Regression:** editor typing/selection/IME, Git history source-anchor switching, line-number gutter, minimap scrolling, file rename/move/trash в normal vault, plugin rail и transform preview.

## Известные ограничения

- Rust compiler/clippy/tests и native GPUI smoke не запускались в этой среде; это главный блокирующий verification gap.
- Визуальные детали title caret, macOS traffic-light/topbar spacing и exact font rasterization требуют реального macOS run.
- PT Sans/PT Mono availability зависит от того, что конкретный platform font catalog сообщает GPUI; в Linux sandbox это не доказывает macOS discovery.
- Для managed dirty/conflict/unsourced remove специально используется двухкликовое 5-second confirmation вместо безусловного single-click delete, чтобы не нарушить ADR-0010 и не уничтожить единственную durable copy.
- Предсуществующее release-workflow/docs несоответствие baseline оставлено отдельным последующим maintenance item, а не смешано с этой UI итерацией.

## Что важно следующей итерации

1. Сначала прогнать pinned Rust 1.98 `fmt/test/clippy/build` и исправлять только реальные compiler/test failures, не маскируя их source checks.
2. На macOS провести visual/input smoke именно по title-in-list, topbar/tab geometry, Show source, full-width, sidebar defaults и external hover-X confirmation.
3. После UI acceptance отдельно решить baseline release-policy inconsistency: либо вернуть manual-only workflows + explicit `--config`, как требует поздний handbook amendment, либо принять новый ADR и синхронно обновить handbook/release docs/source audit.
