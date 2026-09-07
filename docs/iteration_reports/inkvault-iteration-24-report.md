# InkVault Iteration 24 Report

**Date:** 2026-09-07
**Baseline:** supplied `obs_v23.zip`
**Reference screenshots:** `obs-23-screen.png`, `simlenote-head.png`, `obsidian-menu.png`
**Architecture authority:** `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` + accepted ADRs
**Supplementary research:** `docs/architecture/inkvault-foundation-research-v2.md`
**Iteration:** 24
**Status: PARTIAL**

The requested Iteration 24 behavior is implemented in source and the repository-level static/source gates pass. The status is `PARTIAL` only because this execution environment does not contain the pinned Rust/native toolchain (`cargo`, `rustc`, `rustfmt`, `just`) or a GPUI/macOS runtime, so compile, Clippy, Rust tests and native UI interaction could not be run honestly here.

## Что сделано

### 1. Виртуальное имя файла стало частью scrollable editor surface

- Имя файла больше не живёт отдельным фиксированным блоком над редактором. Оно вставляется в **первую виртуальную строку GPUI `ListState`**, поэтому прокручивается вместе с Markdown-текстом и использует тот же центрированный/full-width content column.
- Размер title уменьшен до умеренного `1.35x` от editor body вместо прежнего визуально чрезмерного размера; family берётся из editor font.
- Title остаётся UI-only и не попадает в Markdown source, `DisplayMap`, undo offsets, plugin input или search offsets.
- Обычный vault: title кликабелен как text input, показывает selection/caret, поддерживает существующий rename keyboard/clipboard path и commit-on-blur. Первый mouse-down сразу ставит caret в ближайшую shaped text position, а не только в конец имени.
- Temporary/system vault: title показывает metadata display name, но не переименовывает opaque mirror identity — имя внешнего sourced файла по-прежнему принадлежит внешнему пути.
- Physical line-number gutter учитывает высоту virtual title, поэтому номер первой source-строки начинается ниже title и не накладывается на него.

### 2. Настройки source visibility и ширины editor

В `AppSettings` добавлены и сохранены:

- `show_markdown_source` — по умолчанию `false`;
- `limit_editor_width` — по умолчанию `true`;
- `show_tabs` — по умолчанию `false`.

Для `show_markdown_source = true` добавлен отдельный source projection: Markdown markers/fences не скрываются вне caret line. Existing semantic styling/source mapping сохраняются.

Для ширины editor:

- constrained mode сохраняет существующую меру `83ch`;
- full-width mode использует фактическую ширину editor list viewport после shell composition;
- line-number gutter резервируется row padding, minimap/tree уже исключены из viewport geometry;
- переключение ширины/source старается сохранить текущую visual/source top anchor, а не прыгать в начало файла.

Standalone Settings и существующий in-workspace Settings surface оба получили соответствующие controls.

### 3. Sidebar теперь единая поверхность: rail + file tree

- Если `sidebar_visible = false`, `render_sidebar()` возвращает zero-width surface: activity/plugin rail больше не остаётся отдельно от скрытого file tree.
- Для обычного vault persisted default остаётся `sidebar_visible = true`.
- Для managed Temporary/system vault sidebar на **каждом открытии** стартует скрытым и это session-only runtime choice: переключение не затирает persisted preference обычного vault.
- Standalone Settings при применении к Temporary workspace также не перезаписывает runtime sidebar значением обычного vault.

### 4. Font defaults: Inter Variable + JetBrains Mono

- UI/tree/editor defaults переключены на `Inter`.
- Fenced-code default переключён на `JetBrains Mono`.
- Bundled `PT Mono` удалён из assets и manifest.
- `PT Mono` остаётся доступным через существующий asynchronous OS font catalog, если установлен в системе или уже указан в legacy/current setting.
- `PT Sans` сохранён как compatibility bundled family; установленный системный PT Sans также дедуплицируется catalog'ом.
- Settings schema поднята до 2. Только **точная schema-1 комбинация прежних defaults** (`PT Sans/PT Sans/PT Sans/PT Mono`) мигрирует один раз на новые defaults. Явный выбор PT family в schema 2 не переписывается.
- Existing edit-mode typography regression test подтверждает, что code/body используют одну text-size/line-height metric в editing mode; собственный дополнительный scale для mono code не добавлялся.

### 5. Tabs стали опциональными, command chrome объединён

- `show_tabs` по умолчанию `false`.
- Tab strip появляется отдельной строкой **под** верхней command bar только при включённой настройке и не показывается в editor-focus mode.
- Если tabs выключены, `NavigationDisposition::NewTab` деградирует в обычную current-flow navigation; tree context menu не предлагает `Open in New Tab`.
- Back, Forward и Git history перенесены в единую верхнюю строку. Справа в этой же строке: scroll-to-top (когда нужен), Reading mode, новый More menu, Focus/fullscreen control.
- Breadcrumb/filename из верхней chrome удалён: filename теперь только virtual first editor line.
- Git history popup anchor пересчитан относительно новой единой command row и optional tab strip.

### 6. Temporary search/quick-open использует metadata display names

- Quick-open matcher при наличии metadata title использует его как user-facing search key вместо opaque physical mirror filename.
- Initial/incremental FTS indexing для Temporary entries пишет metadata display name в `file_name` и `title`; opaque relative path сохраняется только как identity/navigation key.
- Global search, Spotlight/recent presentation и quick-open rows отображают metadata display name, включая content matches.
- Добавлен regression test, что opaque physical mirror name не становится альтернативным quick-open search key, если есть metadata title.

### 7. Temporary status dot слева + explicit discard

- Status control теперь расположен **между disclosure и filename**, то есть слева от имени.
- Цвета: synced — серый, dirty/unsourced — зелёный, missing/conflict — красный.
- В обычном состоянии `×` окрашен тем же цветом, что background, поэтому виден как круг; на hover background сменяется и проявляется `×` того же status color.
- Click запускает новый **explicit discard** flow: удаляется managed mirror `.md` и запись metadata, но внешний original path никогда не удаляется.
- Core discard сначала staging-переносит mirror, затем atomically сохраняет metadata и имеет rollback path на ошибки persistence/unlink.
- UI защищён от повторного concurrent discard одного path и после завершения очищает navigation/document/pending-save state перед reconcile.
- Добавлен core regression test, который проверяет удаление mirror + metadata при сохранении внешнего original.

### 8. More menu в верхней панели

- Использован существующий horizontal `more.svg`; добавлен `check.svg` для checked state.
- Меню открывается из top command row слева от focus/fullscreen control.
- Реализованы пункты:
  - `Reading mode` с check;
  - `Show source code` с check;
  - `Find…`;
  - `Delete file`.
- Для обычного vault Delete использует существующий trash flow; для Temporary — explicit discard mirror, а не удаление external original.

### 9. Архитектурные документы и audit обновлены

- Handbook дополнен Iteration 24 amendment, фиксирующим boundary между UI-only virtual title и source, source/full-width settings, unified sidebar/chrome и Temporary metadata/discard semantics.
- ADR-0002 дополнен optional-tab presentation policy.
- ADR-0007 дополнен unified top command row/focus composition.
- ADR-0010 дополнен Temporary metadata-name/search/discard/sidebar policy.
- `scripts/source-audit.sh` обновлён под реально текущую архитектуру. Несколько старых assertions ссылались на удалённые iteration-23/старше toolbar/title структуры и на workflow assumptions, которые уже не соответствовали самому supplied baseline; unrelated CI/release workflows не переписывались ради прохождения audit.

## Изменённые / новые / удалённые файлы

### Application/core source

- `crates/app/src/ui/window.rs` → virtual title внутри первой list row, full-width/source settings wiring, единая command bar, optional tabs, More menu, unified sidebar, Temporary metadata presentation/status/discard, scroll-anchor preservation.
- `crates/app/src/ui/editor.rs` → расчёт constrained/full editor content width + unit regression.
- `crates/app/src/ui/shell.rs` → default UI token `Inter`.
- `crates/app/src/ui/icons.rs` → export `CHECK`/More icon references для нового menu.
- `crates/app/src/app_events.rs` → completion event explicit Temporary discard.
- `crates/app/src/models/editor_view_state.rs` → projection cache key учитывает show-source mode и вызывает source projection.
- `crates/app/src/models/vault_model.rs` → quick-open rebuild с metadata display names.
- `crates/app/src/assets.rs` → 8 bundled font faces без PT Mono + registration `check.svg`.
- `crates/app/src/font_catalog.rs` → PT Mono system-only behavior; recommended family seed соответствует bundled compatibility pack.
- `crates/core/src/session.rs` → settings schema 2, новые settings/defaults и one-time PT-default migration.
- `crates/core/src/display_map/builder.rs` → explicit always-source `DisplayMap` builder.
- `crates/core/src/display_map/mod.rs` → export source display-map API.
- `crates/core/src/quick_open.rs` → metadata title становится единственным filename search key при его наличии + regression test.
- `crates/core/src/external_workspace.rs` → transactional explicit mirror discard + safety regression test.
- `crates/core/tests/display_map_golden.rs` → golden test always-visible Markdown source markers/fences.

### Assets/fonts

- `crates/app/assets/icons/check.svg` → новый checked-state SVG.
- `crates/app/assets/fonts/manifest.toml` → 8 payloads; PT Mono удалён.
- `crates/app/assets/fonts/README.md` → новые default/system-font semantics.
- `crates/app/assets/fonts/pt-mono/OFL.txt` → удалён вместе с больше не bundled PT Mono.
- `crates/app/assets/fonts/pt-mono/PTMono-Regular.ttf` → удалён.

### Docs / decisions / project audit

- `CHANGELOG.md` → Iteration 24 summary.
- `README.md` → актуальные font defaults/bundling semantics.
- `docs/adr/0002-navigation-flow-tabs.md` → optional tabs amendment.
- `docs/adr/0007-transient-workspace-block-focus-mode.md` → unified command row amendment.
- `docs/adr/0010-managed-external-file-workspace.md` → metadata-name/search/discard/sidebar amendment.
- `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` → §35.4 Iteration 24 constitution amendment.
- `scripts/source-audit.sh` → current-architecture guards и Iteration 24 source contracts.
- `docs/iteration_reports/inkvault-iteration-24-report.md` → этот отчёт; также поставляется отдельным файлом рядом с result ZIP.

## Важные архитектурные решения

1. **Filename title остаётся UI-only, но теперь участвует в той же virtual-scroll geometry, что и source.** Это даёт нужное Obsidian-подобное ощущение без изменения document identity/offsets и без миграции Markdown bytes.
2. **Full width вычисляется от реального editor viewport, а не повторяет shell arithmetic.** Tree/rail/minimap уже отняты layout-композицией; line-number gutter остаётся row decoration. Это снижает риск рассинхронизации при дальнейших shell changes.
3. **Always-source — отдельная presentation projection, не мутация source/reveal state.** Cursor-driven hidden-marker behavior остаётся стандартным режимом, а setting лишь выбирает другой projection contract.
4. **Tabs — presentation option поверх существующей flow/navigation модели.** Session/history contracts не удаляются; при скрытых tabs NewTab intent не создаёт невидимую дополнительную flow.
5. **Temporary mirror path остаётся opaque identity.** User-facing search/display берётся из metadata, поэтому UUID-like basename не просачивается в UX и не становится пользовательским rename target.
6. **Explicit discard отделён от safe-history cleanup.** Пользовательский X имеет собственную destructive transaction, которая может удалить dirty/unsourced mirror, но ни при каких условиях не удаляет external original. Это намеренно другой contract, чем автоматическая safe cleanup.
7. **Temporary sidebar visibility session-only.** Special system vault не имеет права переписывать normal-vault preference.
8. **PT compatibility migration versioned.** Schema bump не позволяет повторно «лечить» сознательный пользовательский выбор PT fonts при каждом запуске.
9. **Новых dependencies нет.** Изменения используют существующие GPUI/text/index/session/external-workspace APIs.

## Checks

| Команда / проверка | Статус | Результат / причина |
|---|---|---|
| `bash -n` для `scripts/*.sh` | passed | 4 repository shell scripts синтаксически валидны |
| `python3 -m py_compile scripts/*.py` | passed | Python packaging helper компилируется; созданный `__pycache__` затем удалён |
| repo structured parse (`tomllib`, `json`, PyYAML, XML parser) | passed | 13 TOML, 4 JSON, 3 workflow YAML и 23 SVG разобраны без ошибок |
| bundled-font manifest/hash + `fontTools.ttLib` parse | passed | 8/8 faces совпали по bytes/SHA-256; families: Inter, JetBrains Mono, PT Sans; `pt-mono/` отсутствует |
| `bash scripts/source-audit.sh` | passed | final source tree: `448 PASS / 0 FAIL` |
| `git diff --no-index --check /mnt/data/obs_v23_baseline_compare /mnt/data/obs_v24_work` | passed | whitespace diagnostics отсутствуют; `--no-index` возвращает `1` только потому, что деревья действительно различаются |
| generated/secret/log scan | passed | нет generated `target/dist/node_modules/cache` dirs, secret/log-like файлов; `docs/build` сохранён как baseline documentation, не build artifact |
| `unzip -t /mnt/data/inkvault-iteration-24-result.zip` | passed | ZIP integrity: compressed data без ошибок |
| extract result ZIP + `bash scripts/source-audit.sh` | passed | extracted artifact: `448 PASS / 0 FAIL` |
| extracted artifact structured/forbidden scan + report identity | passed | 291 repo files; 13 TOML, 4 JSON, 3 YAML, 23 SVG; forbidden/generated/secrets/logs отсутствуют; bundled report byte-identical standalone report |
| `cargo fmt --all --check` | **not-run** | `cargo` и `rustfmt` отсутствуют в execution environment |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **not-run** | Rust toolchain/clippy отсутствуют |
| `cargo test --workspace --locked` | **not-run** | `cargo`/`rustc` отсутствуют |
| `cargo build -p inkvault-app --release --locked` | **not-run** | `cargo`/`rustc` отсутствуют |
| `cargo run -p inkvault-app --release --locked -- /absolute/path/to/vault` | **not-run** | нет Rust toolchain и native GPUI/macOS runtime |
| native GPUI manual smoke against supplied screenshots | **not-run** | environment не предоставляет target GUI runtime/window interaction |

## Точные команды build / run / manual verify

На target host с pinned Rust `1.98.0`:

```bash
rustup toolchain install 1.98.0 --profile minimal --component rustfmt --component clippy
rustup default 1.98.0
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
bash scripts/source-audit.sh
cargo build -p inkvault-app --release --locked
cargo run -p inkvault-app --release --locked -- /absolute/path/to/test-vault
```

Manual verify:

1. В обычном vault открыть длинную заметку: filename title должен быть визуально в одном content column с body, прокручиваться вместе с ним, не оставаться закреплённым сверху; первый клик по середине имени должен поставить caret близко к месту клика, rename/selection/clipboard/blur commit должны работать.
2. Settings → Editor: переключить `Editor width` между `83 columns` и `Full width`; проверить resize окна, tree on/off, line numbers on/off, minimap on/off. Text не должен залезать под gutter/minimap, а scroll position не должен прыгать в начало.
3. Settings / More → `Show source code`: при On `#`, `*`, link/fence markers остаются видимыми без caret; при Off возвращается существующее caret-reveal поведение.
4. Скрыть sidebar: одновременно должны исчезнуть file tree и activity/plugin rail. Открыть обычный vault повторно — persisted normal-vault preference применяется. Открыть `Temporary files` — sidebar должен стартовать hidden независимо от normal preference.
5. На clean settings проверить defaults: Inter для UI/tree/editor и JetBrains Mono для code. В edit mode mono code не должен выглядеть больше body из-за InkVault scaling. Если PT Mono установлен в OS, он должен появиться в font picker; explicit PT choice после сохранения не должен сам мигрировать обратно.
6. На fresh/default settings tabs не показываются. Верхняя строка должна содержать Back → Forward → Git слева и Reading → `…` → Focus справа. Включить Navigation tabs — strip появляется под этой строкой; выключить — New Tab UI/behavior не создаёт невидимый tab flow.
7. Открыть More menu: checked-state у Reading/Show source должен соответствовать настройкам; Find открывает существующий Cmd/Ctrl+F flow; Delete в обычном vault использует trash.
8. В `Temporary files` импортировать файл с понятным внешним именем и opaque mirror basename. Quick Open/Global Search по metadata filename должен находить запись, а result row/content hit должен показывать metadata name, не UUID-like basename.
9. В Temporary tree status dot должен быть слева от filename; hover показывает `×` в status color. Нажатие удаляет mirror + metadata entry. После этого **внешний original file обязан остаться на месте и с прежним содержимым**.
10. Проверить git-history popup с tabs Off/On и focus mode: anchor должен оставаться под Git control новой command row.

## Известные ограничения

- Native Rust compile/type-check не выполнен в этой среде. Static/source audit не является заменой `cargo check/test/clippy` и GPUI runtime smoke.
- Pixel-level spacing/hover/traffic-light behavior новой topbar и exact title baseline относительно supplied screenshots нужно подтвердить на target macOS GPUI renderer; здесь нет возможности открыть приложение.
- Full-width mode основан на measured `ListState` viewport. Source contract выглядит корректно, но resize/minimap/sidebar transitions должны быть проверены runtime smoke, особенно первый frame после layout change.
- Temporary sourced title намеренно не редактируется inline: display name принадлежит external path. Это сохраняет ADR-0010 identity boundary; rename external source остаётся внешней операцией.
- `PT Sans` не удалялся из bundle, потому что задание явно требовало удалить `PT Mono`; PT Sans оставлен как compatibility family. Если следующая product decision требует сделать **оба** PT family строго system-only, это отдельная маленькая asset-policy migration.
- Body content по-прежнему участвует в full-text search. Изменение касается filename/title key и user-facing presentation: при content match Temporary result показывает metadata display name.

## Что важно следующей итерации

1. Первый gate — native `cargo fmt/clippy/test/build` на target Rust 1.98.0 и полный compiler diagnostic при любой ошибке.
2. Затем один focused GPUI smoke-pass по 10 пунктам выше, особенно: first-click caret в title, scroll geometry, full-width resize, topbar/tab layout и Temporary discard safety.
3. Если runtime покажет mismatch, исправлять по измеренному GPUI geometry/API diagnostic, не возвращая fixed overlay title, duplicate toolbar или opaque mirror name в user-facing search.
