# InkVault — Iteration 10 report

**Status: PARTIAL**  
**Дата:** 2026-09-05  
**Baseline:** `obs_v9.zip`

`PARTIAL` выбран намеренно: существенная часть запрошенного поведения реализована в исходниках, но в текущем sandbox отсутствует Rust toolchain и нет macOS/GPUI runtime, поэтому native compile/test/UI smoke нельзя честно считать пройденными. Кроме того, Up/Down теперь работает Unicode-безопасно между логическими строками, но финальное перемещение по *визуальным* soft-wrapped строкам требует следующего Stage 2 шага — shaped-layout coordinate bridge + GPUI `InputHandler`/UTF-16/IME.

## Юрисдикция и входы

- фактический baseline: только `obs_v9.zip`;
- архитектурная конституция: `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`;
- supporting research: `docs/architecture/inkvault-foundation-research-v2.md`;
- визуальные reference inputs: текущий `obs-9-screen.png` и Obsidian reference `ink-ref(3).png`, сохранены как Iteration 10 evidence;
- альтернативные архивы/patches в baseline не подмешивались;
- `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `Justfile`, `deny.toml` не менялись относительно baseline.

Одна фраза задания обрывается на «также нужно реализовать аналогично если мы …». Недостающий смысл не выдумывался; существующая реализация hanging indent сохранена, а её пиксельная доводка включена в native manual verify.

## Что сделано

### 1. Git history UX

- Убран toolbar-level `Commit`; действие перенесено в шапку popup как `Commit now`, слева от Close.
- При любом editor read-only состоянии в шапке появляется жёлтый `Cancel`; он закрывает historical preview и/или выключает Reading mode.
- Git-history icon остаётся доступной только при активном Git repository и теперь отражает состояние:
  - серый — active file clean относительно последнего commit;
  - синий — active file changed;
  - жёлтый — historical/read-only preview.
- Git history перенесён на виртуализированный GPUI `ListState`; одновременно видно не более пяти строк.
- Добавлен path-scoped cache последней загруженной истории: повторное открытие/refresh не обнуляет уже показанные rows, что убирает источник пустого flash.
- При background refresh сохранён `ListState`, если количество строк не изменилось.
- Up/Down при открытом history popup переключает historical preview и прокручивает selected row. Быстрые последовательные нажатия ориентируются на `preview_loading_oid`, а не ждут завершения предыдущего preview load.
- В header добавлен компактный диапазон `oldest date — newest date`.
- History row уплотнён до одной строки: дата слева, справа line stats/binary marker и restore action; commit subject не отображается.

### 2. Read-only feedback

- Попытки ввода символов, Backspace/Delete/Enter/Tab в Reading mode или Git historical preview не изменяют документ и показывают transient corner notice с причиной read-only.
- Cut/Paste в read-only также дают тот же feedback вместо молчаливого no-op.

### 3. Вертикальное движение каретки — Stage 2 fallback

- В `EditorAdapter` добавлен Unicode-safe Up/Down между логическими строками.
- Preferred grapheme column сохраняется через короткие промежуточные строки.
- Shift+Up/Down расширяет selection через существующий cursor contract.
- Каретка не разрезает emoji/ZWJ/grapheme clusters.
- App layer хранит только preferred vertical column; xi-rope/grapheme semantics остаются в core.
- Это осознанный hard-line fallback. Soft-wrap-aware visual-row движение пока не объявляется завершённым.

### 4. Regression: `**bold**` иногда становился `*italic*`

- Single `*` delimiter больше не может поглотить первый/второй байт `**` strong delimiter.
- Добавлен regression test, фиксирующий strong delimiter projection.

### 5. Fenced code spacing

- Code block rendering теперь определяется раньше `hidden-only` fence state.
- Неактивные скрытые fence lines сохраняют ту же code-row/min-height/padding геометрию.
- При focus должны появляться только fence/source markers и language syntax, без скачка внешних крупных отступов.

### 6. Вертикальные indentation guides

- File tree: одна тонкая вертикальная guide на каждый уровень hierarchy, с существующим 18 px nesting cadence.
- Editor: guide создаётся на каждый 4-column leading indent; tabs переводятся к следующему 4-column stop.
- Добавлен unit test для определения количества editor indentation levels.
- Существующий source-derived hanging indent для wrapped list body не заменялся другим layout contract.

### 7. Rich clipboard → Markdown

Без добавления браузерного DOM/HTML runtime или новой dependency реализован bounded rich-paste pipeline:

- GPUI plain text остаётся обязательным fallback;
- macOS: HTML flavor через system AppleScript, fallback RTF → HTML через `pbpaste` + `textutil`;
- Windows: native CF_HTML через `powershell.exe -STA` + WinForms clipboard;
- Linux: `wl-paste text/html`, затем `xclip`;
- in-repo HTML→Markdown converter поддерживает headings, paragraphs, strong/emphasis/strike, inline/fenced code, blockquotes, nested ordered/unordered lists, links, images, horizontal rules, basic GFM tables, entities и CF_HTML fragments;
- `script/style/noscript` content отбрасывается, raw HTML не исполняется;
- добавлены converter regressions для common rich text, nested lists/entities, tables, CF_HTML/script filtering.

### 8. Settings как отдельное плавающее окно

- Settings больше не открывается поверх editor workspace как modal overlay.
- Добавлен отдельный `SettingsWindow` и bootstrap path с собственным native GPUI window, размерами/minimum bounds и title.
- Реальные существующие settings controls применяют изменения к originating `WorkspaceWindow`, сохраняют settings/session semantics и обновляют projection/minimap/zoom там, где это требуется.
- Старый embedded overlay path оставлен только как недостижимый compatibility code; `settings_open = true` больше нигде не устанавливается.

### 9. Следующий handbook slice / upstream spike

Добавлен `docs/architecture/inkvault-input-clipboard-iteration-10-spike.md`:

- перепроверен pinned GPUI 0.2.2 input/clipboard contract;
- зафиксировано решение не вводить параллельный private Cocoa/Win32 IME stack;
- зафиксирован следующий порядок Stage 2: bounded UTF-8↔UTF-16 rope metric → GPUI `InputHandler` → composition grouping/Japanese IME → shaped visual-row Up/Down → real macOS Gate 1.

### 10. Verification/evidence

- Обновлён source audit под Iteration 10 contracts.
- Сохранены supplied current/reference screenshots в `docs/ui/` как входное visual evidence; это не screenshot изменённой сборки.
- `docs/build/verification.md` обновлён на фактический Iteration 10 gate/check/manual-smoke статус.
- `CHANGELOG.md` дополнен Iteration 10 entry.

## Изменённые/новые файлы

| Путь | Что и зачем |
|---|---|
| `CHANGELOG.md` | Iteration 10 changelog entry и фактический verification status. |
| `crates/app/src/bootstrap.rs` | Bootstrap отдельного native Settings window. |
| `crates/app/src/main.rs` | Регистрация `rich_clipboard` module. |
| `crates/app/src/models/git_state.rs` | Path-scoped history cache. |
| `crates/app/src/rich_clipboard.rs` | Platform rich clipboard bridge + bounded HTML→Markdown converter + tests. |
| `crates/app/src/ui/editor_block.rs` | 4-column indent-guide calculation + regression. |
| `crates/app/src/ui/mod.rs` | Export `SettingsWindow`. |
| `crates/app/src/ui/shell.rs` | Central `WARNING` colour token для read-only/history state. |
| `crates/app/src/ui/window.rs` | Git history UX/cache/list/keyboard/status, read-only notices, Up/Down wiring, tree/editor guides, stable code spacing, rich paste integration, standalone Settings state/application. |
| `crates/core/src/display_map/builder.rs` | Strong-vs-emphasis delimiter fix. |
| `crates/core/src/document/editor_adapter.rs` | Grapheme-safe logical-line vertical movement. |
| `crates/core/tests/display_map_golden.rs` | Regression для `**` delimiter. |
| `crates/core/tests/editor_properties.rs` | Preferred vertical column и emoji/ZWJ vertical-movement regressions. |
| `docs/architecture/inkvault-input-clipboard-iteration-10-spike.md` | Stage 2/input/clipboard compatibility decision и follow-up order. |
| `docs/build/verification.md` | Current Iteration 10 checks, native rerun и manual smoke plan. |
| `docs/ui/iteration-10-current-workspace.png` | Supplied current UI evidence. |
| `docs/ui/iteration-10-ink-reference.png` | Supplied Obsidian reference evidence. |
| `scripts/source-audit.sh` | Iteration 10 source-level invariants; stale Iteration 9 screenshot assertions обновлены. |
| `docs/iteration_reports/inkvault-iteration-10-report.md` | Этот отчёт внутри результата. |

## Важные архитектурные решения

1. **Не менять pinned foundation без Gate-1 evidence.** GPUI остаётся platform input boundary; не добавлен скрытый AppKit/Win32 editor stack.
2. **Core владеет rope/grapheme semantics.** UI хранит preferred column, но не вычисляет Unicode source offsets самостоятельно.
3. **Logical Up/Down явно обозначен fallback.** Он не маскируется под завершённый visual soft-wrap cursor model.
4. **Git preview не checkout'ит worktree.** История/preview продолжает работать как read-only source projection, а restore — как существующая editor transaction.
5. **History cache локален по vault-relative path.** Cache улучшает continuity popup; authoritative background refresh всё равно выполняется.
6. **Rich paste не добавляет heavyweight parser/runtime.** Platform rich flavor конвертируется в bounded Markdown subset, а plain text остаётся hard fallback.
7. **Settings отделены на уровне OS window, а не новым settings backend.** Existing `AppSettings`/session semantics остаются authority.
8. **Новых dependencies нет.** `Cargo.toml` и `Cargo.lock` byte-identical baseline.

## Checks

| Команда / проверка | Статус | Причина / результат |
|---|---|---|
| `bash -n scripts/source-audit.sh` | **passed** | Shell syntax valid. |
| `./scripts/source-audit.sh` | **passed** | `PASS=271 FAIL=0`. После последнего source edit прогнано повторно. |
| `python3 /tmp/rust_balance.py <all changed Rust files>` | **passed** | Auxiliary comment/string-aware delimiter/lexical balance scan прошёл на всех 12 changed/new Rust files. Не заменяет Rust parser/compiler. |
| changed/new text trailing-whitespace scan | **passed** | Trailing whitespace не найден. |
| `cmp Cargo.toml <baseline>/Cargo.toml` | **passed** | Byte-identical. |
| `cmp Cargo.lock <baseline>/Cargo.lock` | **passed** | Byte-identical. |
| `cmp rust-toolchain.toml <baseline>/rust-toolchain.toml` | **passed** | Byte-identical. |
| `cmp Justfile <baseline>/Justfile` | **passed** | Byte-identical. |
| `cmp deny.toml <baseline>/deny.toml` | **passed** | Byte-identical. |
| `cargo fmt --all --check` | **not-run** | `cargo`/`rustfmt` отсутствуют в sandbox. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **not-run** | `cargo`/`rustc` отсутствуют. |
| `cargo test --workspace --locked` | **not-run** | `cargo`/`rustc` отсутствуют. |
| `cargo deny check` | **not-run** | `cargo-deny` отсутствует. |
| `just check` | **not-run** | `just` и Rust toolchain отсутствуют. |
| `cargo build --workspace --release --locked` | **not-run** | Rust toolchain отсутствует. |
| `just package-macos` | **not-run** | Нет `just`, Rust toolchain и macOS packaging runtime. |
| Native GPUI/macOS UI + IME smoke | **not-run** | Sandbox не является целевой macOS GUI средой. |

Дополнительно проверена возможность bootstrap toolchain: outbound DNS из container недоступен (`static.rust-lang.org` не разрешается), поэтому скачать pinned Rust 1.98.0 в этой итерации невозможно.

## Точные команды build/run/native verify

Из корня результата на машине с pinned Rust 1.98.0:

```bash
rustup show
cargo metadata --format-version 1 --locked
cargo tree -d --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
./scripts/source-audit.sh
cargo build --workspace --release --locked
cargo run -p inkvault-app --locked -- /absolute/path/to/disposable-vault
just check
just package-macos
```

Для локальной dev-сборки минимально:

```bash
cargo run -p inkvault-app --locked -- /absolute/path/to/vault
```

## Manual verify

1. В Git vault проверить clean → gray icon, modify/save → blue, historical preview → yellow; без Git history icon отсутствует.
2. Проверить отсутствие toolbar `Commit`, наличие `Commit now` в history header; в Reading/history read-only — жёлтый `Cancel` слева от Close.
3. На файле с >5 commits проверить максимум пять видимых rows, smooth wheel/trackpad scroll, компактную one-line структуру, date range header и Up/Down preview switching.
4. Закрыть/открыть Git history несколько раз и вызвать refresh/commit: cached rows не должны исчезать в пустой frame; при same-size refresh scroll position не должен сбрасываться.
5. В Git preview и Reading mode попробовать ввод, Backspace/Delete/Enter/Tab, Cut/Paste — документ неизменен, появляется transient reason notice.
6. Многократно кликать внутри и около `**bold**`: strong не должен становиться italic и marker не должен теряться.
7. Focus/unfocus fenced code: внешняя вертикальная геометрия/spacing стабильна, появляются только fence/source markers/language syntax.
8. Проверить tree vertical guides на 2–4 уровнях вложенности и editor guides на 4/8/12 spaces + tabs.
9. Проверить существующий wrapped-list hanging indent на 90/100/110% zoom и нескольких editor fonts; снять точный screenshot/px mismatch, если он остаётся.
10. Up/Down по hard lines: длинная → короткая → длинная, empty lines, Cyrillic, emoji/ZWJ; Shift+Up/Down расширяет selection. Soft-wrapped visual rows пока считать known limitation.
11. Rich paste: Safari/Chrome, Pages/Word, links, nested lists, bold/italic/strike, code, quote, basic table; отдельно plain-only clipboard. На поддерживаемых Windows/Linux повторить platform flavor check.
12. Settings открыть gear/menu: появляется отдельное OS window; изменить theme/font/size/sidebar/status/reading/minimap/tree sort, убедиться в live application к originating workspace и persistence после restart.
13. На macOS снять свежий screenshot изменённой сборки при геометрии, близкой к reference, и отдельно screenshot Settings/Git history для пиксельной доводки.

## Известные ограничения

- Native type-check/fmt/clippy/tests/build/deny не выполнены из-за отсутствия Rust toolchain; исходники не объявляются compile-proven.
- Up/Down сейчас работает по hard/logical lines. Перемещение по визуальным soft-wrapped rows и удержание preferred *x* в shaped layout остаются обязательным Stage 2 follow-up.
- GPUI `InputHandler`, bounded UTF-8↔UTF-16 rope metric adapter, composition transaction grouping, Japanese IME/candidate geometry ещё не реализованы; Gate 1 остаётся OPEN.
- Rich clipboard обрабатывает rich payload только если источник публикует HTML/RTF/plain flavor. Proprietary-only binary formats не декодируются.
- macOS/Windows rich clipboard bridge запускает system helper synchronously в момент explicit Paste; на тяжёлом/необычном clipboard это может добавить latency и требует native profiling.
- Linux rich HTML зависит от наличия `wl-paste` или `xclip`; без них корректно используется plain-text fallback.
- Editor indent-guide x-position пока использует текущую font/fallback character metric approximation; фактическая pixel alignment должна быть подтверждена native screenshot на целевых fonts/zoom.
- Standalone Settings сейчас допускает открытие нескольких Settings windows. Они стартуют с cloned snapshot, поэтому одновременное изменение одного и того же setting в нескольких окнах может дать last-writer-wins/stale control display. Нужен singleton/shared settings model follow-up.
- Старый embedded settings rendering code остаётся в `WorkspaceWindow`, но путь открытия недостижим. Его можно удалить после первого native acceptance, чтобы снизить duplicate UI code без смешивания этого cleanup с текущим risky UI change.
- В supplied requirement есть обрезанная фраза после «аналогично если мы …»; поведение по недостающей части не предполагалось.
- В `docs/ui/` лежат входные screenshots, а не evidence запущенного Iteration 10 binary.

## Что важно следующей итерации

1. **Закрыть обязательный Stage 2 input slice:** rope-metric UTF-8 byte ↔ UTF-16 code units, GPUI 0.2.2 `InputHandler`, marked-text/composition transaction grouping, Cyrillic/emoji/ZWJ/Japanese IME fixtures и candidate bounds.
2. **Сделать настоящий visual Up/Down:** shaped visible-row x/y geometry для soft-wrap с preferred x, сохранив core fallback для не-shaped состояния.
3. **Прогнать Gate 1 на реальном macOS** и приложить compiler/runtime/UI evidence; только после этого исправлять типовые GPUI несовместимости, если они проявятся.
4. По fresh screenshots довести Git history scroll/spacing, editor/tree guides и wrapped-list hanging indent до пиксельной стабильности.
5. После native acceptance сделать узкий cleanup standalone Settings: singleton window/shared live state и удалить недостижимый embedded overlay code.
