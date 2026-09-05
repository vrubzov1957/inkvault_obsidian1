# InkVault — Iteration 11 report

**Status: PARTIAL**
**Дата:** 2026-09-05
**Baseline/current для hotfix:** ранее выданный `inkvault-iteration-11-result.zip`

`PARTIAL` выбран намеренно: native macOS run подтвердил реальный runtime crash в первой сборке Iteration 11; root cause исправлен и смежный Stage 2 код переаудирован, но в текущей среде нет Rust toolchain/macOS GPUI runtime для собственного подтверждающего rerun. Поэтому type-check/fmt/clippy/tests/build и повторный native crash/IME smoke не выдаются за `passed`.

## Юрисдикция и входы

- для этого hotfix фактический baseline — ранее выданный `inkvault-iteration-11-result.zip`; первоначальная Iteration 11 была построена от сохранённого current/result Iteration 10;
- supplied `obs-10-screen.png` и follow-up `obs-11-block.png` использованы только как current UI references и сохранены внутри результата как `docs/ui/iteration-11-current-workspace.png` и `docs/ui/iteration-11-block-current.png`;
- архитектурная конституция — `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`;
- supporting research — `docs/architecture/inkvault-foundation-research-v2.md`;
- предыдущие reference screenshots/documents не подмешивались как код;
- `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `Justfile`, `deny.toml` не менялись hotfix-ом и byte-identical ранее выданной Iteration 11 (следовательно, и Iteration 10 foundation baseline).


## Native crash hotfix — GPUI `TextLayout` lifecycle

Падение локализовано до новой Iteration 11 shaped-layout cache. При построении virtual-list row код получал `StyledText::layout()` и сразу вызывал `layout.len()` для вычисления hanging-list offset. В GPUI 0.2.2 `TextLayout` — lifecycle-bound handle: `len`/`line_height`/`bounds` unwrap'ят внутреннее measured state, а `position_for_index`/`index_for_position` требуют measurement + prepaint. До request-layout/prepaint это state = `None`, что и соответствует native panic из `gpui-0.2.2/src/elements/text.rs`.

Исправление сделано на уровне lifecycle, без обходного `catch_unwind`/fallback layout:

- render/list-row construction теперь только создаёт `TextLayout` handle и переносит source-derived `visible_offset`; никаких geometry calls там нет;
- `EditorBlockLayout` публикуется в общий cache из `canvas` paint callback, то есть после GPUI measurement/prepaint;
- visual Up/Down и `EntityInputHandler` читают только этот paint-ready cache; если layout ещё не опубликован, уже существующий logical/grapheme-safe fallback остаётся безопасным;
- pointer hit-test использует известный `visible_offset` и обращается к geometry только из mouse event после paint;
- caret geometry остаётся исключительно в paint callbacks;
- `Window::handle_input` перепроверен и остаётся зарегистрирован только из paint callback, как требует GPUI 0.2.2;
- candidate bounds теперь выбирают cache entry детерминированно по logical line, а point hit-test использует half-open row bounds, устраняя пограничную зависимость от порядка `HashMap`;
- UTF-16 boundary adapter чинит только реальный surrogate split (±1 code unit) и отклоняет offsets за концом документа вместо молчаливого retarget в EOF;
- invalid/stale IME range теперь валидируется **до** изменения `composition_undo`/redo, с regression tests: rejected callback не может уничтожить redo, начать phantom composition или отредактировать несвязанный EOF.

Primary upstream source перепроверен: GPUI 0.2.2 `TextLayout` явно требует measurement/prepaint для geometry, а `Window::handle_input` документирован как paint-phase-only API. Решение зафиксировано в `docs/architecture/inkvault-input-session-iteration-11.md`.

## Follow-up field fixes — caret follow-scroll и fenced-code geometry

По следующему native screenshot/field test в этой же Iteration 11 добавлены два узких исправления без смены editor architecture:

- keyboard caret navigation теперь после фактического изменения позиции проверяет exact paint-ready `TextLayout` координату каретки против `ListState::viewport_bounds()` и вызывает `ListState::scroll_by()` только на минимальный недостающий pixel delta. Это работает и для нескольких soft-wrapped visual rows внутри **одной** source line; Left/Right crossing logical lines проходит через тот же visibility helper. Если target row ещё не shaped/cached, используется `scroll_to_reveal_item` как bounded off-cache fallback, без synchronous full-document shaping;
- `scrolled_from_top` теперь учитывает не только `item_ix > 0`, но и ненулевой `offset_in_item`, поэтому scroll-to-top affordance не исчезает при pixel-scroll внутри первого очень высокого/wrapped virtual row;
- fenced-code outer geometry отвязана от видимости raw fence markers. `OpeningFence` всегда владеет верхним rounding/outer top spacing, `ClosingFence` — нижним, а body rows не создают внутренние rounded islands рядом с fence rows. В результате focused/unfocused состояния имеют один и тот же connected code surface; меняется только source affordance (` ```/~~~ ` и info-string), а не фон/углы/крупные отступы;
- добавлены pure regression для viewport-scroll delta и regression, сравнивающий rounding map focused vs inactive fenced code; `obs-11-block.png` сохранён как evidence/reference.

## Что сделано

### 1. Git history — исправления по `obs-10-screen`

- Git-history icon возвращена **справа** от Back/Forward: порядок `Back → Forward → Git history`.
- `Commit now` больше не постоянная: action рендерится только при актуальном Git status `changed=true` именно для active document/path/revision. Во время реально уже запущенного commit та же кнопка может показать `Committing…`, пока active status ещё changed.
- Активный historical snapshot (и row, для которого preview ещё грузится) имеет стабильную `BG_SELECTED` подсветку.
- History row переразложен: дата занимает левую гибкую часть; `+added/-deleted` и restore arrow собраны в фиксированную правую группу с `justify_end`/`ml_auto`.
- Header date compacted до `YYYY-MM-DD`; если oldest/newest попадают в один календарный день, показывается одна дата, иначе date-only range.
- Сохранены Iteration 10 cache/five-row virtual list/keyboard preview semantics.

### 2. Настоящий visual Up/Down по soft-wrapped строкам

- Добавлен bounded cache exact GPUI `TextLayout` для реально отрисованных editor blocks.
- Каретка теперь для Up/Down проходит цепочку `SourceOffset → visible byte → shaped pixel position → соседний visual row с preferred x → visible byte → SourceOffset`.
- Preferred **x**, а не character column, сохраняется между последовательными Up/Down; это учитывает proportional glyph widths, headings, zoom и реальные GPUI wrap decisions.
- Shift+Up/Down использует тот же visual coordinate bridge и расширяет selection через существующий core cursor contract.
- Для list hanging layout хранится `visible_offset`, чтобы body layout не путал скрытый/отдельно shaped Markdown prefix с source offsets.
- Если adjacent virtual-list block ещё не shaped/cached, остаётся безопасный grapheme/logical-line fallback; full-document synchronous shaping не вводилось.

### 3. GPUI `InputHandler` + UTF-16/IME Stage 2 slice

- `WorkspaceWindow` реализует pinned GPUI 0.2.2 `EntityInputHandler`.
- `ElementInputHandler` регистрируется через `Window::handle_input` в paint phase editor surface, как требует upstream GPUI contract.
- Platform UTF-16 selection/marked ranges переводятся через существующий rope-backed `CoordinateMapper`; отдельный linear UTF-16 shadow buffer/index не добавлен.
- Невалидный platform offset внутри surrogate pair нормализуется только на boundary adapter с deterministic start/end affinity; строгий core mapper остаётся строгим.
- Ordinary printable typing больше не вставляется вторично через `KeyDownEvent::key_char`; printable input отдаётся GPUI platform handler.
- Backspace/Delete/Enter/Tab/Left/Right/Up/Down и keyboard-owned rename/find/search paths останавливают propagation, чтобы platform text handler не получил уже обработанную команду повторно.
- Editor command key завершает активный marked-text transaction до cursor/delete action, чтобы stale IME marked range не переживал ручное перемещение.

### 4. IME composition = одна undo transaction

- В `EditorAdapter` введён один pre-composition rope/cursor snapshot.
- Повторные marked-text updates не создают отдельный undo record на каждый candidate update.
- Final replacement/unmark/direct editor command/undo/redo завершают composition и добавляют ровно один pre-composition undo snapshot.
- Добавлены regressions для multi-update composition и Japanese text replacement.
- Добавлен UTF-16 roundtrip fixture с emoji ZWJ + Japanese text по всем valid UTF-8 boundaries.
- Пока IME marked text активен, document исключён из autosave и periodic session checkpoint; committed text возвращается в обычный dirty/autosave flow.

### 5. Editor indentation guides — только реальный source indent

- Количество editor guides вычисляется из raw source line, а не из projected/soft-wrapped presentation text.
- Guide рисуется только на высоту первого shaped source row; soft-wrapped continuation background больше не получает ложную вертикальную линию из-за presentation offset/hanging layout.
- Fenced-code rows исключены из generic Markdown indent-guide path: indentation внутри кода не трактуется как document/list hierarchy.
- Решение сверено с Obsidian semantics: indentation guides обозначают отношения/nesting source structure, а не soft-wrap.

### 6. Restorable caret + selection + scroll, Sublime-like по UX модели

- Existing per-file session view state расширен optional `selection_anchor_offset`; active caret остаётся `cursor_offset`, viewport — `top_line`.
- `#[serde(default)]` сохраняет backward compatibility с schema-1 sessions Iteration 10: старый session без selection field открывается как обычный insertion caret.
- При restore оба offsets clamp'ятся к текущим valid UTF-8 char boundaries; selection direction восстанавливается через opposite anchor + active caret edge.
- State снимается live вместе со scroll/caret/selection и проходит через уже существующий session LRU (`RECENT_FILE_VIEW_LIMIT=200`).
- Persistence остаётся в существующей безопасной архитектуре: one-second bounded coalesced write-behind, background writer, atomic `session.json`, final clean-shutdown flush.
- Это повторяет полезную UX-модель Sublime — selection state и viewport state восстанавливаются независимо — без зависимости от private Sublime workspace format и без преждевременного внедрения multi-selection.
- При аварийном kill/power loss честный upper bound потери view-state — последний ещё не записанный checkpoint (~1s). Zero-loss на каждом caret move/scroll потребовал бы journaling/fsync на hot path и сознательно не вводился.

### 7. Field-test polish: caret stays visible + code-block focus stability

- Arrow-key caret moves теперь сопровождаются viewport correction по shaped caret y, включая soft-wrap внутри одной logical line.
- Pixel delta корректируется только когда caret пересекает safe viewport edge; лишнего recenter/jump на каждом keypress нет.
- Off-cache row раскрывается через virtual-list item reveal и затем попадает в обычный paint-ready cache path.
- Code block больше не разваливается в inactive state на отдельные верхнюю/body/нижнюю плашки: outer rounding и spacing одинаковы с focused state.
- `docs/ui/iteration-11-block-current.png` фиксирует полученный от пользователя pre-fix field screenshot для следующего native comparison.

### 8. Architecture/research/verification

Добавлен `docs/architecture/inkvault-input-session-iteration-11.md`, где зафиксированы:

- exact shaped-layout bridge и off-cache fallback;
- GPUI как единственный platform IME boundary;
- UTF-8/UTF-16 rope mapping contract;
- one-undo IME composition semantics;
- Sublime-like view-state model поверх текущей atomic/LRU session architecture;
- source-only indentation guide semantics;
- native acceptance risks/gates.

Перепроверены primary/public sources GPUI 0.2.2, Sublime Text API/settings и Obsidian settings; URLs сохранены в architecture note.

## Изменённые/новые файлы

| Путь | Что и зачем |
|---|---|
| `CHANGELOG.md` | Iteration 11 summary и честный verification status. |
| `crates/app/src/ui/editor_block.rs` | Экспорт source→visible mapping для shaped caret bridge. |
| `crates/app/src/ui/window.rs` | Git-history/Stage 2 implementation plus hotfixes: paint-ready `TextLayout` lifecycle, strict UTF-16/IME handling, shaped caret viewport follow-scroll for arrow navigation, non-zero intra-item scroll state detection, and fenced-code rounding independent of fence-marker visibility; regressions added. |
| `crates/core/src/document/editor_adapter.rs` | Grouped IME composition transaction/undo semantics; stale/invalid range validation moved before redo/composition bookkeeping. |
| `crates/core/src/session.rs` | Backward-compatible optional selection anchor в per-file view state и tests. |
| `crates/core/tests/coordinates.rs` | UTF-16 roundtrip fixture для emoji ZWJ + Japanese. |
| `crates/core/tests/editor_properties.rs` | IME composition/undo/Japanese regressions плюс rejected-range/redo regression. |
| `docs/architecture/inkvault-input-session-iteration-11.md` | Stage 2 + session persistence decision note и upstream evidence. |
| `docs/build/verification.md` | Iteration 11 native rerun/manual acceptance checklist, включая caret-follow viewport и code-block focus-stability smoke. |
| `docs/ui/iteration-11-current-workspace.png` | Supplied `obs-10-screen` как current visual reference. |
| `docs/ui/iteration-11-block-current.png` | Supplied `obs-11-block` как field-test reference для fenced-code focus/unfocus geometry. |
| `scripts/source-audit.sh` | Iteration 11 source invariants, включая caret viewport-follow и stable fenced-code geometry; итог `PASS=289 FAIL=0`. |
| `docs/iteration_reports/inkvault-iteration-11-report.md` | Этот отчёт внутри результата. |

## Важные архитектурные решения

1. **Canonical coordinate остаётся `SourceOffset`.** Shaped layouts — bounded UI geometry cache, а не второй document model.
2. **Не shape'ить весь документ для стрелки Up/Down.** Используются exact layouts visible/overscan rows; off-cache case имеет deterministic logical fallback.
3. **GPUI 0.2.2 остаётся единственным platform/IME boundary.** Private AppKit/Win32 editor stack не добавлялся.
4. **UTF-16 mapping остаётся rope-backed.** Нет линейного пересчёта всего документа на каждую IME операцию и нет shadow UTF-16 buffer.
5. **IME candidate updates — одна editor transaction для Undo.** Intermediate marked state не считается committed disk/session state.
6. **View state — durable-ish session metadata, не document durability.** Atomic one-second checkpoints дают bounded crash window без fsync на typing hot path.
7. **Selection persistence совместима со schema 1.** Новый optional field не требует format bump/migration только ради отсутствующего значения.
8. **Indent guides привязаны к source semantics.** Presentation soft-wrap не создаёт искусственную hierarchy line.
9. **Новых dependencies нет.** Foundation pin/lockfile сохранены byte-identical Iteration 10 current.
10. **Caret-follow scroll остаётся поверх virtual `ListState`, а не отдельным scroll model.** Exact shaped y используется только для minimal `scroll_by`; off-cache case раскрывает item и сохраняет bounded rendering.
11. **Fence reveal не имеет права менять code-block geometry.** Raw Markdown markers — transient editing affordance; outer code surface определяется структурным `CodeBlockPart`, а не visible/hidden projection run.

## Checks

| Команда / проверка | Статус | Причина / результат |
|---|---|---|
| `bash -n scripts/source-audit.sh` | **passed** | Shell syntax valid. |
| `./scripts/source-audit.sh` | **passed** | Финальный source-level run: `PASS=289 FAIL=0`. |
| `python3 /tmp/rust_balance_iter11.py <6 changed Rust files>` | **passed** | Comment/string-aware delimiter/lexical balance passed для всех changed Rust files; не заменяет Rust parser/compiler. |
| changed/new text trailing-whitespace scan | **passed** | Проверены все текущие hotfix-изменённые text files, включая report/changelog/verification; trailing whitespace не найден. |
| `cmp Cargo.toml <pre-hotfix-iteration-11>/Cargo.toml` | **passed** | Byte-identical pre-hotfix Iteration 11. |
| `cmp Cargo.lock <pre-hotfix-iteration-11>/Cargo.lock` | **passed** | Byte-identical pre-hotfix Iteration 11. |
| `cmp rust-toolchain.toml <pre-hotfix-iteration-11>/rust-toolchain.toml` | **passed** | Byte-identical pre-hotfix Iteration 11. |
| `cmp Justfile <pre-hotfix-iteration-11>/Justfile` | **passed** | Byte-identical pre-hotfix Iteration 11. |
| `cmp deny.toml <pre-hotfix-iteration-11>/deny.toml` | **passed** | Byte-identical pre-hotfix Iteration 11. |
| `cargo fmt --all --check` | **not-run** | `cargo`/`rustfmt` отсутствуют в sandbox. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **not-run** | `cargo`/`rustc` отсутствуют. |
| `cargo test --workspace --locked` | **not-run** | `cargo`/`rustc` отсутствуют. |
| `cargo deny check` | **not-run** | `cargo-deny` отсутствует. |
| `just check` | **not-run** | `just` и Rust toolchain отсутствуют. |
| `cargo build --workspace --release --locked` | **not-run** | Rust toolchain отсутствует. |
| `just package-macos` | **not-run** | Нет `just`, Rust toolchain и macOS packaging runtime. |
| Native GPUI/macOS UI + Japanese IME smoke | **not-run** | Sandbox не является целевой macOS GUI средой. |

Environment probe перед финализацией: `cargo`, `rustc`, `rustfmt`, `rustup`, `just`, `cargo-deny` — **NOT FOUND**.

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

Минимальный dev run:

```bash
cargo run -p inkvault-app --locked -- /absolute/path/to/vault
```

## Manual verify

Полный порядок сохранён в `docs/build/verification.md`. Критические проверки этой итерации:

1. **Crash regression first:** `RUST_BACKTRACE=1 cargo run -p inkvault-app --locked -- /absolute/path/to/disposable-vault`; cold-start into long wrapped/list note, resize to force rewrap, click/drag and Up/Down. Никакого panic из `gpui-0.2.2/src/elements/text.rs`.
2. Toolbar: `Back → Forward → Git history`; clean/changed/preview colors = gray/blue/yellow.
2. Clean file: `Commit now` отсутствует; saved Git-changed file: появляется; после commit clean state — исчезает.
3. Git snapshot row: selected/loading background стабильный; date слева; stats+restore строго справа; same-day header = одна date-only дата.
4. На note с 4+ soft-wrapped visual rows проверить Up/Down и Shift+Up/Down с preferred x; отдельно viewport boundary и переход на соседний logical line.
5. Проверить single insertion ASCII/Cyrillic/emoji и отсутствие double-input после перехода на GPUI handler.
6. macOS Japanese IME: composition/candidate placement/finalization; один Undo возвращает exact pre-composition source+caret.
7. 4/8/12 spaces + tabs: guide есть только на реальном source row; soft-wrap continuation не получает ложную линию; fenced code не получает generic source guide.
8. Forward и reversed selection + scroll → подождать >1s → normal quit/reopen: caret/anchor/direction/top line восстановлены.
9. Force termination после completed checkpoint и отдельно внутри ~1s window: проверить bounded crash behavior, не ожидать невозможного zero-loss до fsync/journal architecture.
10. Открыть legacy Iteration 10 session без `selection_anchor_offset`: должен восстановиться insertion caret без migration failure.
11. Caret-follow: на длинной note удерживать Down/Up через границу viewport и через несколько soft-wrapped rows одной source line; caret не должен исчезать, viewport должен смещаться минимально, без recenter jump. Left/Right crossing line boundary также не должен оставлять caret вне экрана.
12. Fenced code: repeatedly focus/unfocus one-line и multi-line blocks; фон остаётся одной connected rounded surface с теми же outer margins/corners, меняется только reveal raw fence/info syntax.

## Известные ограничения

- Native Rust type-check/fmt/clippy/tests/build/deny не выполнены; source implementation не объявляется compile-proven.
- Exact visual Up/Down работает по cached shaped layouts visible/overscan virtual-list blocks. Если adjacent block ещё не shaped, используется grapheme-safe logical-line fallback. Full-document synchronous shaping специально не вводилось.
- Caret-follow viewport использует тот же paint-ready cache. При off-cache target сначала раскрывается virtual-list item; pixel-perfect intra-row correction становится доступна после его paint, без синхронного shaping всего документа.
- IME candidate bounds зависят от наличия shaped layout для visible source position. Реальный Japanese IME/candidate window на macOS остаётся обязательным native acceptance gate.
- `EntityInputHandler`/key propagation были сверены с pinned GPUI 0.2.2 upstream source, но platform-specific behavior без native run не считается доказанным.
- Session checkpoint window — около 1s; abrupt kill внутри окна может потерять последний caret/selection/scroll change. Clean shutdown выполняет final flush.
- Persisted selection сейчас одна, потому что текущая core cursor model — single selection. Sublime-style multi-selection не добавлялась без отдельного editor-model решения.
- `top_line` остаётся logical-line viewport anchor; exact sub-row pixel offset не сохраняется. Это соответствует текущей virtual-list/session contract и снижает хрупкость при font/zoom/layout changes.
- Новая editor guide semantics source-correct по реализации, но pixel alignment и Obsidian-like visual weight требуют fresh native screenshot.
- Git-history smoothness/row geometry после исправлений source-level; новый macOS screenshot/trackpad smoke нужен для финальной пиксельной доводки.
- В `docs/ui/iteration-11-current-workspace.png` и `docs/ui/iteration-11-block-current.png` находятся supplied pre-change/current screenshots, а не screenshots запущенного corrected Iteration 11 binary.

## Что важно следующей итерации

1. **Сначала native Gate 1:** собрать Iteration 11 на macOS с Rust 1.98.0, сохранить полный `fmt/clippy/test/build` output и проверить Japanese IME/candidate bounds + duplicate-input regressions.
2. Прислать свежие screenshots Git history, fenced-code focused/unfocused и editor у viewport boundary с soft-wrap+real indent: по ним можно сделать только pixel/runtime fixes, не переизобретая архитектуру.
3. Если viewport-boundary visual Up/Down реально проявит fallback jump, следующий узкий шаг — pre-shape/scroll-retry только соседнего virtual block, а не full-document shaping.
4. После acceptance расширять handbook slice дальше: composition visual marking/candidate polish, sub-row session anchor только если native UX показывает реальную необходимость, и затем следующий крупный незакрытый Gate 2/3 пункт.
