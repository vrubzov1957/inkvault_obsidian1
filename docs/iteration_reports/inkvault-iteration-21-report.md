# InkVault Iteration 21 Report

**Date:** 2026-09-06  
**Baseline:** `obs_v20.zip`  
**Iteration:** 21  
**Status: PARTIAL**

Реализация запрошенного scope завершена и прошла доступные source/static/contract проверки. Нативные Rust/GPUI проверки в этой среде не запускались: `cargo`, `rustc`, `rustfmt` и `just` отсутствуют, а загрузка toolchain недоступна из-за отсутствия DNS/сети. Поэтому компиляция, тесты Rust, macOS UI и performance-проверка не заявляются как passed.

## Что сделано

1. **Отдельный monospace/code font.** В `AppSettings` добавлен `code_font_family` с backward-compatible default/normalization. В Settings → Editor появился отдельный выбор шрифта для fenced code blocks. Обычный текст и inline-code продолжают использовать основной editor font.
2. **Cmd/Ctrl+§ → fenced code block.** Добавлен GPUI action и editor transaction, которая оборачивает текущую физическую строку либо полные строки выделения в тройные backticks, а при нахождении внутри существующего fenced block снимает fence. Добавлены `Cmd/Ctrl+\`` как fallback для физической клавиши на ANSI-layout. Операция остаётся одной Undo-транзакцией.
3. **Нормальное редактирование rename-полей.** Header rename и tree rename получили UTF-8-safe selection, замену выделения при вводе/вставке, `Cmd/Ctrl+A/C/X/V`, cut/delete/backspace, Shift+стрелки/Home/End, collapse-selection semantics и mouse caret hit-testing через GPUI `TextLayout`. Выделение визуализируется.
4. **Git history сохраняет позицию.** Перед каждым live↔snapshot и snapshot↔snapshot переходом сохраняется physical source-line, находившаяся сверху. После построения нового `DisplayMap` строка восстанавливается через source-line mapping с clamp к ближайшей доступной. Pending anchor имеет приоритет, чтобы быстрые последовательные переключения не брали устаревший scroll offset.
5. **Host-owned Git-like diff для document transform preview.** WASM ABI не расширялся: plugin по-прежнему возвращает bounded edits, а host валидирует, строит preview и применяет. Host один раз после `TransformPlan` строит changed-row + inline byte-range diff и хранит его как derived state; modal рендерит только видимые строки через virtualized lists. Before подсвечивается error/red, after — success/green. Полный diff/LCS на каждом кадре отсутствует.
6. **Markdown Cleanup: Partial / Full.** Стабильные command IDs сохранены (`Normalize`/`Simplify`), UI titles уточнены. Оба режима удаляют поддерживаемые base64 image embeddings, превращают links/wiki-links/reference links в `[n]` с полными URL в `Links:` appendix, нормализуют leading/repeated horizontal whitespace вне защищённых Markdown-регионов и приводят unordered `*`/`+` к `-`, сохраняя physical line breaks и code spans/fences. Full дополнительно снимает heading/emphasis/strong/strike/highlight presentation; закрывающие ATX `#` тоже удаляются. Frontmatter/tables/raw HTML/code защищены от опасной blanket-normalization. Thematic breaks `---`, `***`, `___` сознательно не переписываются.
7. **Опциональная нумерация строк.** Добавлен `show_line_numbers` рядом с Minimap setting. Глобальный gutter рисует только видимые physical line numbers. Внутри fenced blocks показывается относительная нумерация строк блока. Code ordinals вычисляются в `DisplayMap` projection, а не поиском/пересчётом каждый кадр. Новый theme token не добавлялся: используется существующий семантический `text.muted`; для after-diff host теперь экспонирует уже существующий asset token `success`.
8. **Архитектурная фиксация.** ADR-0006 и implementation handbook дополнены узким Iteration 21 clarification; добавлена отдельная implementation note с performance/ownership решениями. WIT и Rust plugin SDK не менялись.

## Изменённые/новые файлы

- `CHANGELOG.md` → запись Iteration 21 и границы доступной верификации.
- `crates/app/src/commands.rs` → новый `ToggleCodeBlock` action.
- `crates/app/src/keymap.rs` → `Cmd/Ctrl+§` и backtick physical-key fallback bindings.
- `crates/app/src/models/git_state.rs` → physical source-line anchor для Git preview navigation.
- `crates/app/src/plugins/transform.rs` → host-derived cached/virtualized transform diff model и тесты диапазонов.
- `crates/app/src/theme/mod.rs` → runtime role/token для уже существующего semantic `success`.
- `crates/app/src/ui/editor_block.rs` → code-font-only fenced rows, global/relative line-number gutters без per-frame document scan.
- `crates/app/src/ui/shell.rs` → runtime theme token wiring (`SUCCESS`).
- `crates/app/src/ui/window.rs` → settings UI, rename selection/clipboard/mouse caret, Git anchor restore, transform diff modal, action routing.
- `crates/core/src/display_map/builder.rs` → projection-time fenced-code relative line ordinal.
- `crates/core/src/display_map/hit_test.rs` → source-line/block mapping support used for stable history navigation.
- `crates/core/src/display_map/model.rs` → `VisualBlock.code_line_number` projection metadata.
- `crates/core/src/document/editor_adapter.rs` → fenced code toggle transaction and selection/cursor remapping.
- `crates/core/src/session.rs` → persisted `code_font_family` / `show_line_numbers`, defaults/normalization/tests.
- `crates/core/tests/display_map_golden.rs` → fenced-code line-number and source-line clamp regressions.
- `crates/core/tests/editor_properties.rs` → code-block toggle / Undo regressions.
- `crates/markdown-cleanup/src/lib.rs` → Partial/Full cleanup semantics, CommonMark-aware transforms and regression corpus.
- `docs/adr/0006-experimental-document-transform-plugin-runtime.md` → host owns derived diff; guest ABI remains edits-only.
- `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` → Iteration 21 amendment.
- `docs/architecture/inkvault-iteration-21-editor-transform-note.md` → новое узкое implementation decision note.
- `plugins/markdown-cleanup/README.md` → документированы два режима, preview/apply flow и protected regions.
- `plugins/markdown-cleanup/plugin.toml` → user-facing command titles Partial / Full без смены command IDs.
- `scripts/source-audit.sh` → новые Iteration 21 invariants; несколько прежних хрупких grep-проверок переведены на архитектурные инварианты без ослабления проверки.
- `docs/iteration_reports/inkvault-iteration-21-report.md` → этот отчёт.

## Важные архитектурные решения

- **Transform diff остаётся host capability.** Менять WIT/SDK ради визуализации неверно: plugin сообщает семантическое изменение как validated edits, host уже владеет source, preview, Apply/Cancel и theme. Diff строится один раз при получении plan и переиспользуется кадрами.
- **Нумерация — derived projection metadata.** Relative code line number вычисляется при построении `DisplayMap`; глобальный номер берётся из уже существующего physical `line_index`. Рендер не сканирует весь документ.
- **Новый цвет для line numbers не нужен.** `text.muted` уже является корректным semantic role для второстепенной editor navigation typography. Отдельный токен только увеличил бы theme contract без новой семантики.
- **Git scroll anchor — physical source-line, не visual row.** Visual rows нестабильны между snapshot-ами из-за разной Markdown projection/длины. Physical line — дешёвая и предсказуемая единица; при исчезновении строки используется clamp.
- **Rename использует shaped `TextLayout`.** Mouse caret вычисляется тем же layout, которым рисуется строка, поэтому UTF-8/variable glyph widths не переводятся в ошибочный `x / char_width`.
- **Cleanup не копирует `mdformat`.** Актуальный `mdformat` канонизирует thematic breaks и шире реформатирует block whitespace; здесь задача lossy-cleanup с сохранением физических переносов. Поэтому `---`, `***`, `___` сохраняются байт-в-байт, а semantic-sensitive regions защищены.
- **Plugin ABI не изменён.** `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, WIT и standalone Rust plugin SDK остались byte-identical baseline.

## Checks

| Команда / проверка | Статус | Результат / причина |
|---|---|---|
| `bash -n scripts/source-audit.sh` | passed | shell syntax корректен |
| `bash scripts/source-audit.sh` | passed | финальный audit: 390 PASS / 0 FAIL |
| `find . -type f -name '*.json' ... | xargs jq empty` | passed | все JSON валидны |
| Python `tomllib` по всем `*.toml` | passed | 12 TOML-файлов распарсены |
| byte-compare `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `wit/**`, `sdk/rust/inkvault-plugin-sdk/**` с baseline | passed | manifest/toolchain/WIT/SDK contract не изменён |
| semantic theme check: every bundled theme style has `text.muted` and `success` | passed | Aurora + Classic variants покрыты существующими tokens |
| scan forbidden output/secrets/logs (`target`, `dist`, `node_modules`, caches, `*.log`, `.env`, `*.pem`, `*.key`) | passed | в рабочем repo перед упаковкой не найдено |
| `unzip -t inkvault-iteration-21-result.zip` + archive-path scan | passed | ZIP читается без ошибок; generated output/secrets/logs не упакованы; iteration report присутствует |
| `cargo fmt --all --check` | not-run | `cargo`/`rustfmt` отсутствуют в среде |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | not-run | `cargo`/toolchain отсутствуют |
| `cargo test --workspace --locked` | not-run | `cargo`/toolchain отсутствуют |
| `cargo build --workspace --release --locked` | not-run | `cargo`/toolchain отсутствуют |
| `just --justfile plugins/markdown-cleanup/Justfile test` | not-run | `just` и Rust toolchain отсутствуют |
| `just --justfile plugins/markdown-cleanup/Justfile build` | not-run | `just`, Rust toolchain и `wasm32-wasip2` toolchain недоступны |
| macOS GPUI manual UI/performance verification | not-run | текущая среда Linux без desktop target/UI |

Попытка получить отсутствующий Rust toolchain ранее завершилась DNS-ошибкой (`Could not resolve host: static.rust-lang.org`), поэтому скачивание toolchain вместо честного `not-run` невозможно.

## Точные команды build/run/manual verify

На штатной development machine из корня repo:

```bash
just fmt-check
just clippy
just test
just build-release
just plugin-sample-test
just plugin-sample-build
just dev
```

Эквивалентные ключевые Rust-команды:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --release --locked
cargo run -p inkvault-app --locked --
```

Для первого WASM build на машине без target:

```bash
just --justfile plugins/markdown-cleanup/Justfile setup
just --justfile plugins/markdown-cleanup/Justfile test
just --justfile plugins/markdown-cleanup/Justfile build
```

Manual verify после `just dev`:

1. Settings → Editor: выбрать разные Editor font и Code block font; убедиться, что второй влияет только на fenced code, а prose/inline-code не меняются.
2. Включить Line numbers и отдельно Minimap; проверить большие заметки, глобальные номера слева и относительные номера внутри fenced block, включая пустые code lines.
3. На строке и multi-line selection нажать `Cmd+§` (macOS) / `Ctrl+§`; проверить wrap/unwrap и один Undo. На ANSI keyboard проверить fallback `Cmd/Ctrl+\``.
4. В header rename и tree rename проверить Unicode filename: mouse click переставляет caret, Shift+click/стрелки выделяют, `A/C/X/V`, Backspace/Delete работают как в обычном text field.
5. В Git history на длинной заметке поставить примерно строку 200 сверху, быстро переключать live → short snapshot → long snapshot → live; верх должен оставаться на той же physical line либо ближайшей доступной при коротком snapshot.
6. Запустить Markdown Cleanup Partial: увидеть current слева, затем красно/зелёную Git-like подсветку после расчёта; Apply меняет документ, Cancel — нет. Проверить URL appendix/base64/bullets/whitespace/code preservation.
7. Повторить с Full и проверить removal headings/emphasis/strong/strike/highlight, включая `# Title #`, при сохранении code fences/spans и переносов строк.
8. На большой заметке и крупном cleanup preview профилировать scroll/idle CPU: не должно быть полного пересчёта diff или line-number scan на каждый frame.

## Известные ограничения

- Нативная компиляция, Rust tests/clippy/rustfmt и реальный GPUI/macOS smoke test не выполнены из-за среды; это основная причина статуса `PARTIAL`.
- Transform modal намеренно показывает bounded preview (текущий host policy: до 6000 chars), а не пытается отрисовать весь большой документ; Apply всё равно использует исходный validated plan.
- Git history сохраняет верхнюю **physical line**, но не fractional pixel offset внутри строки.
- Line numbers используют общий `text.muted`; отдельная кастомизация их цвета в theme schema не добавлялась намеренно.
- Cleanup не blanket-нормализует whitespace внутри fenced code, frontmatter, tables и raw HTML, чтобы не повреждать семантически чувствительные структуры.
- Выбор Code block font основан на доступных системных family names; отдельная классификация «только monospace families» не вводилась.

## Что важно следующей итерации

1. На macOS с pinned toolchain обязательно прогнать `just check`, `just build-release`, `just plugin-sample-test`, `just plugin-sample-build`, затем исправить любой реальный compile/API drift, если он проявится.
2. Провести ручной regression pass rename/Git history/cleanup на Unicode, очень длинных строках и быстром переключении snapshot-ов.
3. Снять Instruments/profile на большой заметке с line numbers + minimap и на большом transform preview; подтвердить отсутствие frame-proportional full-document work.
