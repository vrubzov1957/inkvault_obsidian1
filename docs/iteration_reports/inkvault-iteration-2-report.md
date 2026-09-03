# InkVault — Iteration 2 report

**Date:** 2026-09-03  
**Baseline:** `archive_v1.zip`  
**Visual references:** supplied `current-1-screen.png` (before) and `ink-ref.png` (Obsidian reference), copied verbatim to `docs/ui/`  
**Status: PARTIAL**

`PARTIAL` is intentional: the requested source changes are implemented and the repository source audit passes, but this sandbox has no Rust toolchain, so `cargo fmt/clippy/test/build/deny` and a real GPUI runtime/screenshot verification could not be executed. Several handbook gates (notably real GPUI text input/IME, syntax-authoritative projection, scale, full file-operation/quit flows and release) also remain open.

## Что сделано

### 1. Live Preview и видимый caret

- Добавлен мигающий caret в editor; тот же blink state используется в Global Search, Quick Open и inline rename.
- Активная Markdown-строка теперь раскрывает source-маркеры, но сохраняет semantic block style: заголовок не превращается в обычный мелкий body-текст при фокусе.
- Inline strong/emphasis/code/link/wiki-link source reveal сохраняет semantic styling вместо полного «raw flatten».
- Selection теперь проецируется поверх source-backed runs, поэтому search jump получает видимую подсветку совпадения.
- Добавлена корректная пустая последняя visual line для документа, оканчивающегося `\n`, чтобы caret после Enter имел renderable row.

### 2. Fenced code blocks

- В `DisplayMap` введена явная семантика `CodeBlockPart` (`OpeningFence` / `Body` / `ClosingFence`).
- Тело fenced code всегда остаётся raw monospaced code и не проходит inline Markdown projection.
- При фокусе на любой строке code block показываются обе fences; тело и фон блока не «выпрыгивают» из code surface.
- Добавлены rounded top/bottom границы как у единого блока.
- Добавлен `COPY` affordance в правом верхнем углу: в inactive block он привязан к первой видимой строке, при reveal — к opening fence; в clipboard уходит только тело кода.
- Fenced code оставлен soft-wrapped в соответствии с handbook §19.6.

### 3. Tabs, геометрия, цвета и шрифт

- У каждой вкладки появился явный `×`; он использует тот же durable close/save contract, что и `Cmd/Ctrl+W`.
- Закрытие неактивной вкладки больше не должно самопроизвольно менять active tab; при закрытии active выбирается соседняя.
- Ширина file tree увеличена с 360 до 440 logical px — ближе к пропорциям supplied Obsidian reference.
- Inactive tab использует reference top-strip surface token вместо отдельного более тёмного фона.
- Палитра в целом не переписывалась: существующие tokens уже были близки к pixel-sampled reference; изменения сфокусированы на geometry/surface usage.
- Весь shell/editor/search/rename переведён на единый временный monospace family `Menlo`.

### 4. Global Search → текущий match

- И mouse, и keyboard activation теперь проходят через единый `PendingSearchJump` path.
- Offset из FTS не считается источником истины: match повторно ищется в текущем source snapshot.
- Выбирается самое раннее актуальное exact occurrence среди терминов; затем case-insensitive fallback.
- Найденный range выделяется и reveal line обновляется.
- Scroll переносится на момент после `ListState` sync, поэтому переход не зависит от старого item count.
- Если совпадение исчезло после индексации, файл открывается с начала и показывается non-modal статус о changed match.

### 5. Inline rename и стабильная identity

- Добавлена команда `RenameSelected` и binding `F2`.
- Tree row входит в inline rename mode с отдельным мигающим caret; для Markdown редактируется stem, `.md` остаётся на диске.
- Rename validation вынесена в core (`validate_rename_stem`), чтобы invalid input не закрывал поле редактирования.
- Исправлен root cause известной app-initiated rename операции: обычный path-based rescan моделировал её как delete+create и не мог сохранить identity. Добавлен узкий `full_reconcile_after_rename`, который при известном app operation сохраняет `FileId` для файла/папки и всего renamed subtree и выдаёт `VaultDelta::Renamed`.
- Open documents обновляют `relative_path/native_path` по rename delta; expanded-folder session keys переписываются вместе с известной rename транзакцией.
- Rename dirty/saving/conflicted open items сейчас безопасно блокируется до clean state; автоматический «flush → resume rename» handbook flow ещё не реализован и указан в ограничениях.

### 6. Reference/audit материалы

- Supplied screenshots сохранены в `docs/ui/current-iteration-2-before.png` и `docs/ui/ink-ref.png`.
- Добавлен `docs/ui/reference-iteration-2.md` с зафиксированными визуальными различиями и native acceptance checklist.
- `README.md` и `docs/build/verification.md` очищены от устаревших утверждений о несуществующей evidence и обновлены под фактический статус Iteration 2.
- `scripts/source-audit.sh` расширен проверками caret, semantic reveal, code block, tab close, search jump, rename identity, reference assets и handbook soft-wrap rule.

## Изменённые / новые файлы

| Путь | Что и зачем |
|---|---|
| `README.md` | Актуальный Iteration 2 status, реальные возможности/ограничения и команды проверки без устаревших claims. |
| `crates/app/src/commands.rs` | Добавлен `RenameSelected`. |
| `crates/app/src/keymap.rs` | `F2` для inline rename. |
| `crates/app/src/models/editor_view_state.rs` | `pending_scroll_line` для search jump после синхронизации списка. |
| `crates/app/src/ui/editor_block.rs` | Semantic primary style, source selection highlight, caret projection, стабильная code-row treatment. |
| `crates/app/src/ui/shell.rs` | Reference tab surface + централизованный `Menlo`. |
| `crates/app/src/ui/sidebar.rs` | Tree width 440 logical px по supplied reference proportions. |
| `crates/app/src/ui/window.rs` | Blink state, editor decorations, tabs close, fenced-code rendering/copy, search jump, inline rename, rename delta path/session handling, root action wiring. |
| `crates/core/src/display_map/model.rs` | `CodeBlockPart` и semantic `block_style` в `VisualBlock`. |
| `crates/core/src/display_map/builder.rs` | Fenced-code classification/reveal, semantic active-line reveal, inline marker projection, trailing empty line. |
| `crates/core/src/display_map/mod.rs` | Re-export нового code-block metadata. |
| `crates/core/src/vault/operations.rs` | Generic extension-preserving rename + shared rename-stem validation. |
| `crates/core/src/vault/reconcile.rs` | Known app rename reconciliation с сохранением FileId/subtree identity и `Renamed` deltas. |
| `crates/core/src/vault/mod.rs` | Re-export rename validation/reconcile APIs. |
| `crates/core/tests/display_map_golden.rs` | Regression cases для semantic reveal, inline formatting, code fences и trailing line. |
| `crates/core/tests/vault_integration.rs` | Regression cases для note/folder rename identity. |
| `crates/search-index/src/query.rs` | Current-source match resolution выбирает earliest current occurrence. |
| `crates/search-index/tests/query_builder.rs` | Search jump exact/case-insensitive/earliest-term regression cases. |
| `docs/build/verification.md` | Iteration 2 native rerun, smoke checklist и handbook gate audit. |
| `docs/ui/current-iteration-2-before.png` | Supplied before screenshot, сохранён verbatim. |
| `docs/ui/ink-ref.png` | Supplied Obsidian reference, сохранён verbatim. |
| `docs/ui/reference-iteration-2.md` | Visual comparison/acceptance notes. |
| `scripts/source-audit.sh` | 62 source/package contract checks для текущей итерации. |
| `docs/iteration_reports/inkvault-iteration-2-report.md` | Этот отчёт внутри repository. |

## Важные архитектурные решения

1. **Semantic style не выводится из первого видимого run.** `VisualBlock` теперь отдельно несёт `block_style`; raw reveal меняет видимость source markers, но не уничтожает semantic block identity. Это узкое расширение существующего DisplayMap contract, а не новая renderer-specific модель.
2. **Fenced code — multi-line editing unit.** Fence/body metadata хранится в DisplayMap, а GPUI renderer отвечает только за visual surface/corners/copy control. Markdown body source остаётся нетронутым.
3. **Known app rename не пытается «угадываться» watcher-ом.** Когда приложение само знает `from → to`, reconcile получает этот факт явно и сохраняет FileId/subtree identity. Это следует handbook rename contract и устраняет delete+create root cause; новый ADR не нужен, потому что архитектурная политика не менялась.
4. **Search jump всегда recompute against current source.** FTS snippet/старый offset не используется как authority; scroll выполняется только после актуализации list model.
5. **Caret decoration ≠ завершённый input foundation.** Видимый blink исправляет UI defect, но не маскируется под Gate 1: полноценный GPUI `EntityInputHandler`/IME bridge остаётся отдельной следующей задачей.
6. **Новых dependencies не добавлено.** Для использованных GPUI 0.2.2 surface APIs (rounded block helpers, clipboard write, event propagation) сверялась primary docs.rs API документация.

## Checks

| Команда | Статус | Результат / причина |
|---|---|---|
| `bash -n scripts/source-audit.sh` | **passed** | Shell syntax valid. |
| `./scripts/source-audit.sh` | **passed** | `PASS=62 FAIL=0`. Source-level consistency only. |
| `cargo metadata --format-version 1 --locked` | **not-run** | `cargo` отсутствует в sandbox. |
| `cargo tree -d --locked` | **not-run** | `cargo` отсутствует в sandbox. |
| `cargo fmt --all --check` | **not-run** | `cargo`/`rustfmt` отсутствуют в sandbox. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **not-run** | `cargo`/Rust toolchain отсутствуют в sandbox. |
| `cargo test --workspace --locked` | **not-run** | `cargo`/Rust toolchain отсутствуют в sandbox. |
| `cargo deny check` | **not-run** | `cargo` и `cargo-deny` отсутствуют в sandbox. |
| `cargo build -p inkvault-app --locked` | **not-run** | `cargo`/Rust toolchain отсутствуют в sandbox. |
| `cargo run -p inkvault-app --locked -- /absolute/path/to/disposable-vault` | **not-run** | Нет Rust toolchain; GUI/native smoke в этой среде не выполнен. |

Наличие `Cargo.lock` подтверждено; он не редактировался вручную. В sandbox также отсутствуют `rustc`, `rustfmt`, `rustup`, `rust-analyzer`, `just`.

## Точные команды build / run / manual verify

```bash
cargo metadata --format-version 1 --locked
cargo tree -d --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
cargo build -p inkvault-app --locked
cargo run -p inkvault-app --locked -- /absolute/path/to/disposable-vault
```

После запуска на disposable vault проверить в таком порядке:

1. визуальную геометрию against `docs/ui/ink-ref.png`;
2. blink caret в editor / Global Search / Quick Open / F2 rename;
3. active heading и inline Markdown reveal без потери heading typography;
4. fenced code: стабильный фон, rounded corners, обе fences при focus, `COPY`, soft-wrap;
5. close `×` на clean/dirty tabs и отсутствие потери данных;
6. Global Search mouse+keyboard activation → current-source selection/highlight + scroll;
7. `F2` note/folder rename, сохранение open tab identity и expanded-folder state;
8. autosave/external-conflict path;
9. Quick Open/search после create/rename/reconcile/index updates;
10. новый screenshot в примерно том же размере, что supplied reference.

## Известные ограничения

- Нет compiler/runtime proof Iteration 2 до native cargo rerun.
- Gate 1 остаётся открытым: нет реального `EntityInputHandler`, marked text/IME, candidate bounds, shaped x/y caret hit-testing. Mouse click в editor пока выбирает source end строки, а не точную x-position.
- DisplayMap всё ещё строится O(document) и не использует текущий `MarkdownTree` snapshot как syntax authority; scroll anchoring/performance gate не закрыты.
- Rename dirty/saving open docs блокируется вместо handbook-required автоматического flush-and-resume; case-only rename на case-insensitive FS и watcher self-operation suppression ещё не завершены.
- External rename, пришедший только от watcher, всё ещё ограничен возможностями path-based reconcile; app-known rename обрабатывается отдельно и стабильно.
- Move/Trash/context-menu file operations, полная single-vs-double-click tree semantics, real inline image painting, rendered-link navigation, settings и whole-app durable quit не завершены.
- Иконки пока остаются Unicode placeholder glyphs; размеры/геометрия стали ровнее, но финальная reference-quality icon set требует отдельного asset pass.
- Pixel-perfect visual result нельзя подтвердить без нового native screenshot после сборки.

## Что важно следующей итерации

1. Сначала выполнить native `fmt → clippy → tests → deny → build → run`; исправить именно compiler/runtime failures, если они появятся.
2. Снять новый screenshot и сделать узкий visual pass по реальному результату (особенно icon metrics, divider position, tab spacing, code block geometry).
3. Закрыть Gate 1 через настоящий GPUI `EntityInputHandler`/IME и source↔visual hit-testing, а не наращивать обработку `key_char`.
4. Перевести DisplayMap на immutable `MarkdownTree` syntax snapshot и начать visible/overscan projection вместо O(document) rebuild.
5. Довести rename operation до handbook flush/resume + case-only/self-operation handling; затем move/trash на том же domain-operation contract.
6. Добавить model-level tests для tab/rename/search coordination и выполнить handbook large-vault/performance fixtures.
