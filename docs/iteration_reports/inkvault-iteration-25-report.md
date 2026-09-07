# InkVault — Iteration 25 report

**Date:** 2026-09-08  
**Baseline:** `inkvault-iteration-24-result.zip` (saved Iteration 24 current)  
**Field evidence:** `it24_logs.md`, `it24_menu.png`  
**Status:** **PARTIAL**

`PARTIAL` is a verification status, not an intentionally unfinished feature slice. The requested Iteration-25 changes are implemented in the repository and all checks available in this Linux artifact environment were run. This environment has no Rust 1.98 toolchain (`cargo`, `rustc`, `rustfmt`, `rustup`, `just`) and is not a macOS GPUI runtime, so compiler/type checks, clippy/tests/build and native fullscreen/layout interaction cannot honestly be marked passed.

## Что сделано

1. **Разобраны результаты Iteration 24 и исправлены два конкретных regression-класса.** В target-host log app-suite был зелёным (118/118), а два core failures отличались только macOS canonical spelling одного temp path (`/var/folders/...` vs `/private/var/folders/...`). Тесты теперь сравнивают canonical original path. `WorkspaceBlockFocus::is_active` больше не dead API: editor-focus control использует его непосредственно. Future-incompat notices для транзитивных `block 0.1.6` и `proc-macro-error2 2.0.1` не замаскированы случайным dependency upgrade.
2. **Исправлен inline Obsidian-style filename rename.** Удалено destructive ограничение/обрезание имени до 32 Unicode scalars при commit. Header оставляет полный stem и shaped-text caret hit testing. Главный root cause недоступной после rename заметки был глубже: `FileId` является scan-snapshot identity и reconciliation может выдать новый id. `VaultModel` теперь сохраняет navigation/document identity через relative-path remap, а explicit `VaultDelta::Renamed` мостит old-id → new-id до подмены tree snapshot. Загруженный document path также переписывается до snapshot swap. Title уменьшен до 1.10× editor size и остаётся первой прокручиваемой virtual row в том же content column.
3. **Document `…` menu больше не выходит за окно.** Popup position теперь вычисляется от live `window.viewport_size()`: document menu открывается внутрь от правого trigger, обе координаты clamped с edge inset, а top учитывает оценённую высоту конкретного menu target.
4. **PT Sans / PT Mono возвращены в embedded assets и снова являются defaults.** Из раннего сохранённого repo восстановлены byte-identical PT Sans Regular/Bold/Italic/BoldItalic и PT Mono Regular + OFL. Inter Variable и JetBrains Mono Variable сохранены как встроенные альтернативы. Settings schema поднята до 3; только точный Iteration-24 default quartet мигрирует обратно на PT, mixed/custom choices не перезаписываются.
5. **Добавлены два editor-font preset.** `Default` ставит PT Sans для текста редактора и PT Mono для кода. `Code-like` ставит PT Mono и для текста, и для кода. Preset меняет семейства, не вводя отдельный code-size multiplier. Существующий edit-mode invariant одного nominal editor size/line-height для body/headings/code сохранён.
6. **Добавлено system-local восстановление реального fullscreen окна.** Native main-window state хранится в `<system data>/system-state.sqlite`, а не в vault. До создания landing/workspace main window загружаются restore bounds + fullscreen flag; если прошлый main window был fullscreen, `WindowOptions` сразу создаётся с `WindowBounds::Fullscreen`, без windowed-first flash. При orderly close main window состояние обновляется. Auxiliary Settings/Vault-manager windows не становятся authority для этого state.
7. **Vault/external mirror хранит исходный язык документа.** External session schema поднята до 3 и каждый `ExternalEntry` содержит `DocumentLanguage`: Markdown, PlainText или Code(canonical language). Язык определяется по extension оригинального внешнего файла; `.txt/.text/.log` → plain, известные programming/data extensions → code, unknown/no extension → Markdown. Opaque `.md` mirror больше не определяет semantics. Язык копируется в `.inkvault/vault.json`, survives v1/v2 migration, attach/Save As и mirror moves.
8. **Renderer реально использует per-note language.** Markdown продолжает существующий Live Preview/Show Source pipeline. Plain/code documents получают exact source projection без Markdown hiding/replacements. Whole-document code использует configured code font и существующий bounded visible-row syntax highlighter без ложного fenced-code background/gutter. Для source-exact languages caret line исключён из projection cache identity, поэтому обычное движение caret не запускает O(document) rebuild.
9. **Presentation state стал vault-local и применяется до первого frame.** `.inkvault/vault.json` schema 2 хранит selected theme preset/mode, UI/tree/editor/code font families, UI/tree/editor sizes, sidebar visibility и optional editor-focus path. Theme definitions остаются app registry. При cold open и in-window vault switch один resolver применяет destination presentation до создания/replace GPUI root; новый vault без snapshot получает product defaults, а не presentation предыдущего vault. У обычного нового vault sidebar по умолчанию виден; у managed Temporary/system vault скрыт. Persisted editor-focus mode восстанавливает конкретный файл и fail-closed сбрасывается, если путь исчез.
10. **Добавлен Manual file-tree sort через drag.** Первый успешный same-parent drag seed-ит полный deterministic order, переключает per-vault sort mode в `Manual` и сохраняет flat relative-path ranks в vault metadata. Files/folders могут быть переставлены среди siblings без изменения filesystem hierarchy. Новые items в Manual вставляются после текущего active sibling в том же parent; последовательные создания следуют друг за другом. Rename/move/delete rewrite/remove ranks. Cross-parent drag намеренно не маскируется под move и отправляет пользователя к существующей filesystem `Move` операции.
11. **Исправлена lockfile consistency для новой system DB dependency.** `rusqlite = 0.40.2` уже был locked через search-index, но direct dependency `inkvault-core -> rusqlite` обязан присутствовать в workspace package entry `Cargo.lock`; он добавлен вручную без изменения package set/versions. Static semantic comparison подтверждает, что это единственная lockfile delta.
12. **Архитектурная конституция и verification guide обновлены.** Добавлены ADR-0013/0014, Iteration-25 research note, handbook §35.5, amendments к затронутым ADR и восстановлен/обновлён `docs/build/verification.md` с текущим native/manual gate.

## Изменённые / новые файлы

| Путь | Что и зачем |
|---|---|
| `README.md` | Current Iteration-25 behavior: PT defaults, complete inline title, language/presentation/manual-order state. |
| `CHANGELOG.md` | Iteration-25 feature/fix entry. |
| `Cargo.lock` | Только direct edge `inkvault-core -> rusqlite`; package versions не изменены. |
| `crates/core/Cargo.toml` | `rusqlite.workspace = true` для system-only main-window state DB. |
| `crates/core/src/session.rs` | Settings schema 3/PT defaults/migration, `TreeSortMode::Manual`, system SQLite main-window state load/save. |
| `crates/core/src/external_workspace.rs` | External schema 3, `DocumentLanguage`, extension inference, language migration/update, canonical macOS temp-path tests. |
| `crates/core/src/display_map/builder.rs` | Exact source projection для plain/code documents. |
| `crates/core/src/display_map/mod.rs` | Export plain display-map builder. |
| `crates/core/src/vault/metadata.rs` | Vault metadata schema 2: presentation, per-note language, manual order + round-trip/path helpers. |
| `crates/core/src/vault/mod.rs` | Экспорт новых metadata types/helpers. |
| `crates/app/src/assets.rs` | Register PT + Inter/JB embedded font pack. |
| `crates/app/src/font_catalog.rs` | Recommended/canonical built-in families включают PT + Inter/JB. |
| `crates/app/src/bootstrap.rs` | Pre-window fullscreen restore; vault presentation early resolve; external language sync before window creation. |
| `crates/app/src/models/editor_view_state.rs` | Language-aware projection/cache; source-exact caret-motion cache normalization + regression tests. |
| `crates/app/src/models/vault_model.rs` | FileId remap across reconcile/rename so tabs/docs remain reopenable. |
| `crates/app/src/ui/editor_block.rs` | Whole-document code font + syntax without fenced-code chrome. |
| `crates/app/src/ui/file_tree.rs` | Manual rank comparator/order projection/drop insertion algorithms + tests. |
| `crates/app/src/ui/shell.rs` | PT Sans fallback/default alignment. |
| `crates/app/src/ui/window.rs` | Inline-title fix, viewport-clamped menu, font presets, language rendering, vault presentation persistence/restore, manual drag ordering, metadata path maintenance. |
| `crates/app/assets/fonts/manifest.toml` | 9 embedded faces with byte/SHA-256 pins. |
| `crates/app/assets/fonts/README.md` | Current bundled/default/system typography policy. |
| `crates/app/assets/fonts/pt-sans/*` | Restored PT Sans faces + OFL. |
| `crates/app/assets/fonts/pt-mono/*` | Restored PT Mono face + OFL. |
| `docs/adr/0001-vault-metadata-folder.md` | Clarifies bounded presentation/language/manual-order metadata. |
| `docs/adr/0007-transient-workspace-block-focus-mode.md` | Persisted editor-focus restore intent exception delegated to ADR-0014. |
| `docs/adr/0009-native-json-color-theme-registry.md` | Theme definitions app-owned; vault stores only selection. |
| `docs/adr/0010-managed-external-file-workspace.md` | External language schema/opaque mirror semantics amendment. |
| `docs/adr/0011-default-inter-jetbrains-system-optional-pt.md` | Marked superseded by ADR-0013. |
| `docs/adr/0013-restore-bundled-pt-defaults-and-editor-presets.md` | Accepted typography reversal/preset decision. |
| `docs/adr/0014-vault-local-presentation-language-order-and-system-window-state.md` | State ownership/lifetime decision for vault vs system window. |
| `docs/adr/README.md` | ADR index update. |
| `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` | §35.5 Iteration-25 amendment. |
| `docs/architecture/inkvault-iteration-25-state-language-tree-research.md` | Narrow spike/root-cause note for rename ids, popup bounds, state ownership, language and manual order. |
| `docs/build/verification.md` | Restored source guide plus new Iteration-25 native/macOS verification gate. |
| `scripts/source-audit.sh` | New regression guards for all Iteration-25 seams and updated PT assumptions. |
| `docs/iteration_reports/inkvault-iteration-25-report.md` | Этот отчёт. |

## Важные архитектурные решения

- **Relative path, а не `FileId`, является durable identity между filesystem scans.** `FileId` остаётся быстрым snapshot-local key; rename/reconcile remap сохраняет tabs/history/documents вместо попытки сделать scan ids глобальными.
- **Inline title остаётся virtual filename input, не Markdown bytes.** Исправление не смешивает filename с source offsets/undo/plugin transformations, но устраняет destructive presentation truncation и остаётся внутри scroll/list geometry.
- **Presentation ownership — per vault; native fullscreen ownership — per installation/window.** Это предотвращает cross-vault theme/font/sidebar leakage и не загрязняет portable vault macOS-specific state.
- **Theme preset selection и theme definitions разделены.** Vault сохраняет выбранные IDs/mode; сама registry/theme JSON остаётся app-owned.
- **External mirror path не определяет язык.** Opaque `.md` нужен для managed vault identity/indexing, source language — отдельная metadata semantic, пригодная для будущего user override.
- **Non-Markdown projection source-exact.** Markdown renderer не пытается «угадывать» syntax по тексту; plain/code semantics явно выбираются metadata.
- **Manual ordering — presentation, не filesystem mutation.** Drag одного sibling не переименовывает/перемещает файл. Cross-parent physical move остаётся отдельной operation.
- **PT reversal сделан versioned migration, а не hardcoded reset.** Только известный точный Iteration-24 default migrates; explicit custom selections сохраняются.
- **Direct dependency требует lock workspace-edge даже при уже присутствующей package resolution.** `Cargo.lock` обновлён минимально; `--locked` иначе мог потребовать regenerate.

## Checks

| Команда / проверка | Статус | Результат / причина |
|---|---|---|
| Supplied Iteration-24 target-host `cargo test --workspace --locked` | **evidence: partial** | App: 118/118 passed. Core: 33/35; два failure только `/var/folders` vs `/private/var/folders` canonical spelling. Это входное evidence предыдущего artifact, не Iteration-25 pass. |
| `bash scripts/source-audit.sh` | **failed (inherited baseline assertion)** | Iteration 25: `PASS=454 FAIL=1`. Единственный FAIL — старый Iteration-23 release-workflow assertion. Exact Iteration-24 baseline rerun: `PASS=445 FAIL=1` с тем же assertion. Release workflow не менялся в этой UI/state итерации. |
| `bash -n` для всех repository `*.sh` | **passed** | Все shell scripts проходят Bash parser. |
| `python3 -m py_compile scripts/package_portable.py` | **passed** | Python helper syntactically valid; generated `__pycache__` удалён. |
| Parse all repository TOML/JSON + workflow YAML | **passed** | `tomllib`, `json`, PyYAML parse clean. |
| Font manifest bytes/SHA/SFNT + byte-compare PT assets with v23 saved baseline | **passed** | Все 9 faces соответствуют manifest; restored PT files byte-identical раннему baseline. |
| Literal Rust `include_bytes!` / `include_str!` target scan | **passed** | 38 literal include paths resolve. |
| Cargo.lock semantic compare vs Iteration 24 | **passed** | Package set/versions unchanged; единственная semantic delta — direct `inkvault-core -> rusqlite`. |
| Auxiliary lexical delimiter scan over all 15 changed Rust files | **passed** | Balanced Rust delimiters/comments/string literals по вспомогательному scanner. Это не parser/compiler. |
| `cargo fmt --all --check` | **not-run** | `cargo`/`rustfmt` отсутствуют в environment. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **not-run** | Rust toolchain/clippy отсутствуют. |
| `cargo test --workspace --locked` | **not-run** | Rust toolchain отсутствует; Iteration-25 fixes ещё не подтверждены target-host run. |
| `cargo deny check` | **not-run** | `cargo`/`cargo-deny` отсутствуют. |
| `cargo build --workspace --release --locked` | **not-run** | `cargo`/`rustc` отсутствуют. |
| Native GPUI/macOS smoke | **not-run** | Host Debian Linux x86_64; нет macOS fullscreen/window/font raster/input runtime. |

### Почему source audit всё ещё имеет один FAIL

Этот FAIL не появился в Iteration 25. Baseline Iteration 24 уже падает на том же assertion: поздний Iteration-23 report/handbook требует manual-only cross-platform release workflows и explicit packager config, но фактические `.github/workflows` baseline этим требованиям не полностью соответствуют. Текущая итерация не меняла release policy, чтобы не смешивать несвязанную юрисдикцию. Это остаётся отдельным maintenance item.

### Что именно было исправлено по входным Iteration-24 warnings/tests

- Два `external_workspace` tests теперь canonicalize expected `original` path перед сравнением, сохраняя production canonical identity.
- `WorkspaceBlockFocus::is_active` используется editor-focus control, поэтому конкретный dead-code warning должен исчезнуть при следующем clippy/test compile.
- `block 0.1.6` и `proc-macro-error2 2.0.1` остаются transitive future-incompat warnings до отдельной dependency review. На target host нужно запустить `cargo report future-incompatibilities --id 1` и решать по upstream chain, а не обновлять вслепую.

## Точные команды build / run / manual verify

### Подготовка pinned toolchain

```bash
rustup toolchain install 1.98.0 --profile minimal --component rustfmt --component clippy
rustup default 1.98.0
```

### Полный native gate

```bash
just check
just build-release
```

Эквивалентно:

```bash
bash ./scripts/source-audit.sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
cargo build --workspace --release --locked
```

После тестов:

```bash
cargo report future-incompatibilities --id 1
```

### Run обычного vault

```bash
just dev /absolute/path/to/disposable-vault
```

### Run external/system-file flow

```bash
just dev /absolute/path/to/sample.py
just dev /absolute/path/to/sample.txt
```

### Обязательный macOS smoke

1. **Inline filename regression:** переименовать note из inline title в >32 chars, затем Cyrillic/emoji. Click начало/середина/конец должен ставить caret; Enter и outside-click commit сохраняют полный stem. Переключиться на другую note и обратно — renamed note должна открыться и оставаться в tabs/history.
2. **Menu bounds:** открыть `…` у правого верхнего края, затем на минимальном размере window и после resize. Popup полностью внутри drawable viewport по X/Y.
3. **PT defaults/presets:** clean/fresh vault показывает PT Sans prose и PT Mono code. Settings → Editor fonts: `Default` = PT Sans/PT Mono, `Code-like` = PT Mono/PT Mono. В edit mode body/code имеют одинаковый nominal size/line-height; mono не получает скрытый scale-up.
4. **Real fullscreen:** перевести macOS main window в native fullscreen → quit normally → reopen. Первое main window появляется сразу fullscreen. Выйти из fullscreen → quit → reopen — fullscreen больше не форсируется.
5. **Language:** открыть внешние `.py`, `.txt`, unknown/no-extension. Python — whole-document code font/syntax, `.txt` — literal plain source без Markdown hiding, unknown/no-extension — Markdown. Save As на другой extension меняет persisted language semantics.
6. **Vault-local first frame:** fresh normal vault = sidebar visible; fresh Temporary/system = hidden. В каждом изменить theme/font sizes/sidebar/editor focus, перейти туда-обратно/restart. Destination должен появляться сразу со своим presentation без промежуточной темы/шрифта/side panel прошлого vault.
7. **Persisted editor focus:** включить editor focus для конкретной note, reopen vault — focus и та note восстанавливаются. Затем удалить recorded file извне и reopen — stale focus path безопасно очищается, unrelated note не захватывается.
8. **Manual order:** drag sibling вверх/вниз → `Manual`, restart → порядок сохранён. Создать новую note → сразу ниже active sibling в том же parent. Rename/move/delete ranked entries → metadata следует за path/removal. Cross-parent drag не должен тайно менять filesystem.
9. **Regression log:** повторить `cargo test --workspace --locked`; два macOS canonical tests должны стать green, warning `WorkspaceBlockFocus::is_active is never used` исчезнуть.

## Известные ограничения

- Главное: Iteration-25 artifact не прошёл `cargo fmt/clippy/test/build` и GPUI macOS runtime в этой среде. Static checks не заменяют compiler/type/borrow/API validation.
- Native fullscreen DB записывается при **orderly close main window**. Crash/power-loss continuous snapshot этой итерацией не вводился.
- `WindowBounds::Maximized` отдельно не восстанавливается как maximized, потому что запрос был именно про native fullscreen; его restore bounds сохраняются как обычные window bounds.
- Whole-document syntax coloring использует существующий lightweight/bounded regex highlighter, а не полный grammar/tree-sitter parser для всех языков.
- Unknown/no-extension external files намеренно default Markdown по текущему product requirement; user-facing language selector остаётся будущим extension point уже подготовленной metadata seam.
- Manual drag меняет порядок только среди siblings. Cross-parent drag остаётся explicit filesystem Move, чтобы presentation sorting не стал скрытой mutation operation.
- Long inline title больше не **мутируется/обрезается при rename**, но native macOS visual/caret acceptance для очень длинного title всё равно требуется: editor virtual row остаётся single-line presentation в текущей архитектуре.
- Future-incompat notices транзитивных `block`/`proc-macro-error2` не устранены без отдельного dependency/upstream review.
- Один pre-existing source-audit release-workflow FAIL сохранён сознательно и не относится к Iteration-25 UI/state slice.

## Что важно следующей итерации

1. Первым делом прогнать exact artifact на macOS с Rust 1.98: `just check`, `just build-release`, затем smoke выше; исправлять реальные compiler/borrow/API failures до любых новых features.
2. Особое acceptance-внимание: long inline title caret/visual clipping, immediate native fullscreen restore, `.py/.txt` whole-document rendering, no-flash vault switch, Manual drag/new-item placement.
3. Снять `cargo report future-incompatibilities --id 1`, определить dependency chain для `block`/`proc-macro-error2` и только затем планировать version bump.
4. Отдельной maintenance итерацией синхронизировать реальный release workflow с уже задокументированной Iteration-23 policy либо принять новый ADR; не смешивать это с editor behavior.
