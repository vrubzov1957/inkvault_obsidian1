# InkVault Iteration 23 Report

**Date:** 2026-09-06  
**Baseline:** supplied `obs_v22(1).zip`  
**Current follow-up baseline:** previously produced `inkvault-iteration-23-result.zip`  
**Architecture authority:** `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` + accepted ADRs  
**Supplementary research:** `docs/architecture/inkvault-foundation-research-v2.md`  
**Iteration:** 23, follow-up correction pass  
**Status: PARTIAL**

Iteration 23 now contains the requested inline filename title, non-navigating current-file Spotlight highlighting, manual cross-platform packaging/release surface, Rust/WASI plugin preflight, private/local URL cleanup behavior, and a substantially hardened Sublime-like **Temporary files** workspace. The follow-up specifically adds selectable access to that system workspace, stable path-independent mirror identity, unsourced durable buffers + Save As, move-safe external relationships, left-edge line-number gutter geometry, and uniform edit-mode text metrics.

The status remains `PARTIAL`, not because a known requested feature in this follow-up is intentionally stubbed, but because this execution environment has no Rust/native toolchain (`cargo`, `rustc`, `rustup`, `rustfmt`, `just`, `cargo-packager`) and no native GPUI/macOS runtime. Source/static/package-script gates pass, but Rust compile/test/clippy and real UI/DMG interaction gates are therefore honestly `not-run`.

## Что сделано

### 1. Obsidian-style виртуальное имя файла

- Виртуальный filename title остаётся UI-only над Markdown source и не входит в `DisplayMap`, line identity, undo, plugins или search offsets.
- Для обычной новой заметки после создания фокус переходит на filename title, имя выделяется целиком.
- Лимит inline filename title — 32 Unicode scalar characters; превышение обрезается с пользовательским notice до существующей collision-safe rename transaction.
- Existing rename path по-прежнему сохраняет dirty document до файловой операции и не перезаписывает занятое имя.
- В **Temporary files** opaque physical UUID-like имя mirror пользователю не показывается как редактируемое имя: для sourced entry показывается имя внешнего файла, для unsourced — content-derived display name.

### 2. Spotlight → Search current file

- В Spotlight есть **Search current file**.
- `Tab`/`Enter` переводит Spotlight в отдельный `CurrentFile` scope.
- Ввод запускает существующий revision/generation-guarded highlight worker и подсвечивает совпадения жёлтым.
- Scope не публикует selectable result rows; `Enter` не навигирует, не двигает caret и не скроллит к совпадению.
- Обычный Cmd/Ctrl+F остаётся отдельным navigable find-in-file.

### 3. Temporary files — selectable system Vault

- Managed external workspace теперь явно доступен как **Temporary files**:
  - отдельная action-row на landing screen;
  - отдельный фиксированный пункт в Vault switcher/chooser.
- Пользователь не должен искать скрытую системную директорию вручную.
- Это всё ещё специальный managed Vault: он **не** попадает в `recent_vaults`/`last_vault`, поэтому не подменяет обычный пользовательский vault при следующем старте.
- Bootstrap умеет создать/открыть системный root через этот пункт и берёт `VaultInstanceLock` до session repair/import.

### 4. Stable mirror identity и move-safe внешние связи

ADR-0010 уточнён до schema 2.

Каждый managed mirror теперь имеет:

- стабильный `entry_id`;
- стабильное opaque имя `<entry_id>.md` для новых/migrated mirrors;
- текущий `cache_relative_path` внутри Temporary files;
- `original_path: Option<PathBuf>` — внешний источник может отсутствовать;
- display name;
- base/observed external fingerprints;
- current mirror fingerprint/missing state.

Ключевой инвариант: **путь mirror внутри Vault не является его identity**.

- Mirror можно перемещать во вложенные папки Temporary files.
- Move/folder-move проходит через существующий save-first file-operation flow.
- `VaultDelta::Renamed` переписывает metadata path-prefix, не меняя `entry_id`/external source.
- Если процесс упал между filesystem move и metadata write, следующий startup ищет mirror рекурсивно по stable filename и чинит `cache_relative_path`.
- Если найдено несколько кандидатов с одним stable filename, recovery fail-closed — система не выбирает случайный файл и не перебиндивает внешний путь молча.
- Обычный rename UUID mirror и обычный trash остаются заблокированы: пользовательская организация делается folder/move, identity basename не становится пользовательским именем.
- Folder/new-note операции в Temporary files разрешены; это позволяет строить Obsidian-like структуру вокруг durable mirrors.

### 5. Migration schema 1 → schema 2

- Старый `external-session.json` version 1 принимается и мигрируется, а не отвергается.
- Stable `entry_id` восстанавливается детерминированно из прежней записи.
- Найденный legacy mirror безопасно переименовывается в opaque `<entry_id>.md` **без изменения его содержимого** и остаётся в текущей папке.
- Если recorded path legacy mirror уже не существует, metadata не удаляется; старый basename остаётся recovery key вместо потери association.
- Collision при миграции/duplicate repair приводит к явной ошибке, а не к overwrite.

### 6. Unsourced mirrors как Sublime-like durable buffers

- `New Note` внутри Temporary files создаёт сразу пустой opaque `.md` mirror без внешнего источника.
- Mirror физически создаётся через create-new/fail-closed semantics, а не overwrite существующего файла.
- Обычный 500 ms debounced autosave продолжает сохранять content именно в mirror через существующий SaveWorker.
- Для unsourced entry display name автоматически берётся из первой непустой строки content, очищается от типовых Markdown prefix markers/whitespace и ограничивается 32 символами; пустой buffer отображается как `Untitled`.
- Cmd+S на unsourced mirror открывает native GPUI Save dialog (`prompt_for_new_path`). Cancel не меняет и не удаляет mirror.
- Выбранный путь становится первым external source только после durable cache save.
- Первичная Save As attachment **не перезаписывает существующий target**; collision возвращается как conflict.
- После attachment display name берётся из имени внешнего файла и дальнейший explicit Save использует fingerprint lost-update protection.
- Внешний target не может находиться внутри самого managed Temporary files root, что предотвращает self-link loops.

### 7. Устранён metadata race с возможной потерей связи

При ревизии follow-up найден существенный race: background create сначала работал с клоном полного `ExternalWorkspaceSession`. Если одновременно завершался Cmd+S/Save As, более поздняя запись stale clone могла откатить новый `original_path`/fingerprints в JSON.

Исправлено:

- background create больше не записывает full-session snapshot;
- background создаёт только durable mirror + `ExternalEntry`;
- live owner/UI state получает `ExternalWorkspaceEntryCreated`, merge'ит entry и только затем атомарно сохраняет metadata;
- collision entry-id/mirror-name fail-closed;
- pending outward-save target очищается при save failure/prune, чтобы stale Save As state не переживал document lifecycle.

### 8. History/remove safety усилен

- Unsourced mirror считается зеленым «не сохранено вовне», но **не считается безопасным для удаления**: это может быть единственная durable копия текста.
- Core history removal теперь разрешён без отдельного discard flow только для `Synced` entry.
- Непосредственно перед destructive remove metadata/fingerprints повторно refresh'ятся с диска; stale stored fingerprint не может сделать реально изменённый mirror «ложно synced».
- Hover dot→X UI по-прежнему не включён до native interaction smoke; когда он будет добавлен, core уже не позволит простой X потерять unsourced/dirty/conflicting data.

### 9. Line-number gutter у левого видимого края

- Physical source-line gutter больше не привязан к центрированной readable text column.
- Он absolute-positioned относительно editor viewport с `left: 0`:
  - при видимом file tree находится непосредственно справа от tree;
  - в editor-focus/fullscreen режиме приходит к левому видимому краю editor/window surface.
- Gutter не расширяет authoritative 83-column readable width.
- Для каждой physical source row добавлен тонкий `1px` bottom separator только внутри узкого gutter.
- Fenced-code local `1..N` остаётся отдельной внутренней code numbering системой и не смешивается с physical file line identity.

### 10. Единая высота текста в Editing mode

- В edit mode Heading1/2/3/general heading/code/body используют **один font size** — body metric.
- В edit mode все текстовые source rows используют **один line-height** — body metric.
- Heading-specific top/bottom vertical padding отключён в edit mode.
- Code-block top/bottom row padding/min-height в edit mode приведён к единой source-row высоте.
- Blank/hidden/rule textual projection rows в edit mode также используют uniform source-row height.
- Цвет и font-weight заголовков сохраняются, поэтому Markdown hierarchy всё ещё видна без прыгающей вертикальной геометрии.
- Reading mode сохраняет прежние увеличенные H1/H2/H3 sizes, code metrics и presentation spacing.
- Reading/editing mode включён в typography cache signature, поэтому shaped-line cache не переиспользует геометрию другого режима.

### 11. Packaging/plugin/Markdown Cleanup из основной части Iteration 23 сохранены

- `just package-macos` использует явный `cargo packager --config packager.json --release`.
- `.app` + `.dmg` остаются в Cargo Packager config; portable archives есть для Linux/Windows/macOS.
- GitHub workflows остаются только manual `workflow_dispatch`.
- Portable installer scripts выбирают OS/arch и проверяют SHA-256 до extraction.
- `.md/.markdown` OS association по-прежнему intentionally disabled до корректной маршрутизации повторных `Application::on_open_urls` в уже открытый managed workspace.
- Plugin preflight продолжает явно фиксировать Rust `1.98.0` + `wasm32-wasip2` и даёт platform repair commands до тяжёлого Cargo work.
- Markdown Cleanup оставляет localhost/private/IANA non-routable URLs в тексте как inline code вместо переноса в `Links:`.

## Исследование и архитектурные решения

### Sublime Text 4

Перед follow-up перепроверена текущая ветка Sublime Text 4:

- current dev version на 2026-09-06 — Build 4207 от 2026-08-12;
- `hot_exit`/session behavior продолжает считать unsaved buffers восстанавливаемым application/session state;
- публичное разъяснение maintainer указывает на `Local/Session.sublime-session` для unsaved buffers;
- Build 4205 содержит отдельное исправление восстановления encoding unsaved files.

InkVault сознательно копирует **семантику durability**, но не giant-JSON implementation. User content хранится в отдельных atomic Markdown mirrors, а JSON остаётся маленьким relationship/state index. Это лучше согласуется с существующим Obsidian-like file tree, indexing/search и save architecture.

Primary/current references:

- https://www.sublimetext.com/dev
- https://www.sublimetext.com/blog/articles/sublime-text-4
- https://www.sublimetext.com/docs/settings.html
- https://www.sublimetext.com/docs/side_by_side.html
- https://github.com/sublimehq/sublime_text/issues/6339

### GPUI 0.2.2 Save As seam

Опубликованный GPUI 0.2.2 предоставляет `App::prompt_for_new_path(&Path, Option<&str>) -> Receiver<Result<Option<PathBuf>>>`; cancel возвращает `None`. Именно этот native seam используется для first attachment unsourced mirror:

- https://docs.rs/gpui/0.2.2/gpui/struct.App.html#method.prompt_for_new_path

### ADR

`docs/adr/0010-managed-external-file-workspace.md` обновлён, потому что follow-up меняет важный архитектурный инвариант первой версии решения: structural move больше не запрещён полностью; вместо этого stable identity отделена от mutable presentation path. Это root-cause fix, а не локальный path workaround.

## Изменённые/новые файлы

### Follow-up к уже выданному Iteration 23 artifact

- `CHANGELOG.md` → отражены schema-2 Temporary files, move-safe mirrors, edit metrics/gutter и исправлена прежняя неточная формулировка про уже включённые file associations.
- `README.md` → Temporary files описан как selectable managed workspace; association явно помечена deferred.
- `crates/app/src/app_events.rs` → owner-state event `ExternalWorkspaceEntryCreated` вместо передачи stale full-session clone.
- `crates/app/src/bootstrap.rs` → opening managed system root через Vault chooser; lock-before-repair сохранён; optional active mirror path.
- `crates/app/src/ui/editor_block.rs` → mode-aware font/line-height helpers + regression test uniform edit metrics.
- `crates/app/src/ui/window.rs` → landing/vault-switcher Temporary files, unsourced create/Save As flow, metadata merge, move path rewrite, content-derived labels/status, pending target lifecycle, left-edge line gutter and mode-aware editor geometry.
- `crates/core/src/external_workspace.rs` → session schema 2, stable entry/mirror identity, optional source, unsourced mirrors, Save As export, path repair, v1 migration, duplicate guards, remove safety and focused regressions.
- `docs/adr/0010-managed-external-file-workspace.md` → architecture amendment for durable mirrors + mutable organization.
- `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` → Iteration-23 authority updated for schema 2, selectable Temporary files and edit-mode geometry.
- `docs/architecture/inkvault-iteration-23-inline-title-external-files-research.md` → updated Sublime Build 4207/session evidence, GPUI native Save As API and design rationale.
- `scripts/source-audit.sh` → follow-up regression guards for chooser, schema/migration/move recovery, unsourced safety, stale-session race, edit metrics and gutter placement.
- `docs/iteration_reports/inkvault-iteration-23-report.md` → этот актуализированный отчёт.

### Остальные Iteration 23 изменения относительно `obs_v22(1).zip`, сохранённые без отката

- `.github/workflows/ci.yml` → manual-only multi-platform CI/test/clippy/release build + plugin WASI checks.
- `.github/workflows/manual-packages.yml` → manual Linux/Windows/macOS x86_64+ARM64 package matrix.
- `.github/workflows/release-macos.yml` → manual macOS package/release flow.
- `.github/workflows/scheduled-audit.yml` → schedule removed; manual audit/bench trigger.
- `Justfile` → explicit packager config, platform recipes, portable/package/plugin preflight commands.
- `crates/app/src/main.rs` → regular-file launch routing vs directory vault routing.
- `crates/app/src/models/search_state.rs`, `crates/app/src/spotlight/commands.rs`, `crates/app/src/spotlight/model.rs` → current-file Spotlight scope.
- `crates/core/src/lib.rs` → external workspace module export.
- `crates/core/src/save/fingerprint.rs` → serde-persistable fingerprints for relationship manifest.
- `crates/markdown-cleanup/src/lib.rs` → local/private/special-purpose link-to-inline-code behavior and tests.
- `docs/plugins/quickstart.md` → pinned Rust/WASI preflight/setup instructions.
- `docs/release/cross-platform-packaging.md` → platform recipes, assets/installers and association gate.
- `packager.json` → `.app/.dmg` configuration; unsafe association remains absent.
- `plugins/markdown-cleanup/Justfile` → explicit rustup toolchain/target commands.
- `scripts/install-portable.sh`, `scripts/install-portable.ps1` → checksum-verified portable release installers.
- `scripts/package_portable.py` → portable archive + SHA-256 builder.
- `scripts/plugin-preflight.sh`, `scripts/plugin-preflight.ps1` → fail-fast Rust/WASI toolchain checks/repair.
- `scripts/run-python.sh` → portable Python launcher for recipes.

## Checks

| Команда | Статус | Результат / причина |
|---|---|---|
| `bash scripts/source-audit.sh` | **passed** | `PASS=436 FAIL=0`, включая 7 follow-up guards. |
| `python3 -m py_compile scripts/package_portable.py` | **passed** | Python packager syntax/import compile passed. |
| `for f in scripts/*.sh; do bash -n "$f"; done` | **passed** | Все Bash scripts syntactically valid. |
| Inline Python: parse all repository `*.json` with `json`, `.github/workflows/*.yml` with PyYAML | **passed** | JSON/YAML parse clean. |
| Portable smoke: fake executable/app → `package_portable.py` Linux x86_64, Windows arm64, macOS arm64 + `sha256sum -c` + archive member checks | **passed** | Все 3 archive/checksum paths passed. |
| `cargo fmt --all -- --check` | **not-run** | `cargo`/`rustfmt` отсутствуют в execution environment. |
| `cargo test --workspace --locked` | **not-run** | `cargo`/Rust toolchain отсутствуют. |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **not-run** | `cargo`/clippy toolchain отсутствуют. |
| `cargo build -p inkvault-app --release --locked` | **not-run** | `cargo`/Rust toolchain отсутствуют. |
| `just package-macos` | **not-run** | нет `just`, `cargo-packager` и macOS host/runtime. |
| `just package-linux` / `just package-windows` native binary build | **not-run** | нет Rust toolchain; Windows runner/PowerShell отсутствует. |
| `pwsh -NoProfile -File scripts/plugin-preflight.ps1` | **not-run** | `pwsh` отсутствует. |
| Real GPUI interaction smoke | **not-run** | нет desktop/native GPUI runtime. |
| Real `.app` / `.dmg` install-open smoke | **not-run** | нужен macOS target host. |

### Что static checks не доказывают

`source-audit.sh`, JSON/YAML parsing и archive smoke не являются заменой Rust compiler/type checker. В частности, они не могут доказать GPUI borrow/type/API correctness или визуальное позиционирование после real layout. Поэтому native CI обязателен до merge/release.

## Точные команды build / run / manual verify

### Первый обязательный native gate

```bash
rustup toolchain install 1.98.0
rustup default 1.98.0
rustup component add rustfmt clippy
rustup target add wasm32-wasip2 --toolchain 1.98.0

cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo build -p inkvault-app --release --locked
bash scripts/source-audit.sh
```

### Run

```bash
cargo run -p inkvault-app --locked -- /absolute/path/to/vault
```

External file launch smoke:

```bash
cargo run -p inkvault-app --locked -- /absolute/path/to/file.txt
```

### Temporary files manual verify

1. Запустить InkVault без vault и выбрать **Temporary files** на landing page.
2. Из обычного workspace открыть Vault chooser и убедиться, что **Temporary files** всегда отдельным пунктом сверху.
3. Перезапустить InkVault и убедиться, что Temporary files не стал `last_vault` и не появился как обычный recent vault.
4. В Temporary files создать **New Note**: должна открыться пустая заметка без filename-rename UUID; физическое имя на диске — opaque `<entry_id>.md`.
5. Набрать `# My scratch note`, подождать >500 ms, закрыть/открыть заметку: content должен остаться, tree/tab/title должен показывать `My scratch note`.
6. Создать вложенную папку, переместить mirror в неё, перезапустить приложение: display name и external association должны сохраниться.
7. Для imported external file повторить move во вложенную папку и Cmd+S: запись должна идти в **тот же original path**, а не в новый cache path.
8. Искусственно изменить original вне InkVault и затем Cmd+S: overwrite должен быть отказан с conflict notice.
9. Удалить attached original вне InkVault: status red; explicit Save может восстановить original из mirror.
10. На unsourced mirror нажать Cmd+S: native Save dialog; Cancel → mirror/content остаются; новый несуществующий `.txt`/`.md` path → attachment и outward save; существующий target → refuse/no overwrite.
11. Временно скопировать один UUID mirror во вторую папку, затем нарушить recorded path и перезапустить: recovery должен fail closed, не выбирать случайную копию.

### Editor geometry manual verify

1. Включить line numbers, открыть документ с body/H1/H2/H3/fenced code/list.
2. С видимым file tree: physical numbers должны стоять у левой границы editor, сразу после tree, а не рядом с центрированным текстом.
3. В focus/fullscreen editor mode: gutter должен остаться у левого видимого края editor/window surface.
4. Проверить тонкий горизонтальный separator между соседними physical-number rows.
5. В **Editing mode** H1/H2/H3/body/code должны иметь одинаковый font-size/line-height/вертикальную высоту source rows; headings отличаются только weight/color.
6. Переключить **Reading mode**: крупные headings и presentation vertical spacing должны вернуться.
7. Проверить fenced code: outer physical file numbering и local code `1..N` остаются разными системами.

### Packaging

macOS:

```bash
just package-macos
```

Current host portable package:

```bash
just package-current
```

Manual GitHub package workflow: **Actions → Manual cross-platform packages → Run workflow**.

Plugin authoring:

```bash
just plugin-sample-preflight
just plugin-sample-setup
just plugin-sample-test
just plugin-sample-build
```

## Известные ограничения

- Native Rust compilation/tests/clippy/fmt не были доступны в этой среде, поэтому возможные Rust/GPUI type-level ошибки должны быть отловлены первым manual CI/native gate.
- System `.md/.markdown` association всё ещё не публикуется: GPUI `Application::on_open_urls` repeated-open routing в уже открытый managed workspace и lock lifecycle требуют target-host implementation/smoke до включения association.
- Hover status-dot → X UI ещё не подключён. Core removal теперь fail-closed и не удаляет unsourced/dirty/conflicting data, но сам destructive affordance требует отдельного native interaction check.
- External source changes не имеют отдельного live watcher для произвольных paths; re-open/explicit outward save проверяет fingerprint и не перезаписывает изменённый source.
- Safe external text slice остаётся UTF-8 regular files without NUL, <=64 MiB. UTF-16/legacy encodings требуют отдельной codec policy.
- Opaque mirror basename не предназначен для ручного rename. Пользовательский display name берётся из external filename/content, организация делается folders/move.
- Native Save As path suggestion по умолчанию использует `.md`, но file dialog не ограничивает extension; пользователь может сохранить внешний source как `.txt` и другой текстовый extension.

## Что важно следующей итерации

1. Сначала запустить manual CI/native Rust gate на реальных Linux/macOS/Windows runners и исправить только реальные compiler/clippy/test failures, не маскируя их source-audit guards.
2. На macOS проверить Temporary files create/move/restart/Save As/conflict сценарии и точную GPUI geometry line gutter/edit-vs-reading metrics.
3. После этого реализовать `Application::on_open_urls` routing в уже живой Temporary files workspace и только затем включать system `.md/.markdown` association.
4. После native safety smoke можно добавить requested hover dot→X, сохранив core rule: synchronized entry удаляется сразу; unsourced/dirty/conflict требует explicit save/discard UX и никогда не исчезает одним hover-click.
