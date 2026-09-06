# InkVault Iteration 19 Report

**Status: PARTIAL**  
**Date:** 2026-09-06  
**Baseline for this follow-up:** prior `inkvault-iteration-19-result.zip` field-test artifact  
**Reference-only:** `nexus_v130.zip` and CommonMark 0.31.2

`PARTIAL` means implementation is complete at source level but native Rust/GPUI verification is not available in this artifact environment: `cargo`, `rustc`, `rustfmt`, `clippy-driver` and `just` are absent. Source audit/archive checks are supplementary evidence only and are not reported as compilation or runtime success.

## Что сделано

### 1. Исправлена authority-модель editor scrollbar

Target-host тест показал, что первый Iteration 19 вариант слишком буквально перенёс Nexus-подход с GPUI pixel scrollbar API. Для InkVault это оказалось неверно: у variable-height Markdown `max_offset_for_scrollbar()` зависит от постепенно измеряемой геометрии virtual rows, поэтому thumb мог упереться в край, пока editor/minimap ещё продолжали двигаться.

Теперь scrollbar editor:

- полностью независим от minimap и её sticky/follow window;
- использует физические source-line units всего документа как стабильную координату;
- берёт точную долю первого/последнего materialized viewport row только для перевода видимой геометрии в source units — без `measure_all()` и без O(document) прохода;
- в Reading Mode, где несколько source lines могут стать одним visual paragraph block, переводит block ↔ source-line через `DisplayMap`;
- drag также целится в source-document position; если target block уже измерен, используется intra-block fraction;
- больше не использует `scroll_px_offset_for_scrollbar()`, `max_offset_for_scrollbar()` или `set_offset_from_scrollbar()` как position authority.

Nexus остаётся полезным reference, но его стабилизированная timeline/chunk geometry не эквивалентна variable-height Markdown surface. Это зафиксировано в architecture note как исправление предыдущего решения.

### 2. Focus/fullscreen icon приведена к требуемому виду

- SVG теперь состоит из двух диагональных стрелок: вниз-влево и вверх-вправо.
- Arrowheads уменьшены.
- У кнопки убраны постоянные border/background.
- Inactive state — muted icon, active state — только accent/siren icon, по тому же визуальному контракту, что Reading Mode.
- Расположение рядом с Reading Mode не менялось.

### 3. Scroll-to-top теперь быстрый анимированный

- Toolbar-кнопка вверх больше не делает single-frame jump.
- Добавлена короткая ease-out анимация: 9 шагов × 14 ms, около 126 ms суммарно.
- Используется generation token: повторное нажатие отменяет влияние предыдущей анимации.
- Финальный frame использует тот же session/top-state commit, что и прежний немедленный переход.
- Для прокрутки внутри очень высокого первого visual block поддерживается intra-item offset, а не только item index.

### 4. Reading Mode получил Markdown/CommonMark line-break semantics

Перед реализацией проверен первичный источник CommonMark 0.31.2. По спецификации обычный line ending внутри paragraph — soft break и может отображаться как space; два или больше пробела перед line ending либо backslash перед line ending дают hard break (не в конце block); leading spaces следующей строки после hard break игнорируются. CommonMark сначала строит block structure, затем inline structure.

Реализация сделана отдельной read-only projection, не меняя editing/Live Preview mutation model:

- `alpha\nbeta` в одном paragraph → визуально `alpha beta`;
- два trailing spaces → hard visual break, сами marker spaces скрыты;
- trailing unescaped backslash → hard visual break, marker скрыт;
- blank line разделяет paragraphs;
- blank lines и новые heading/list item/fence/rule остаются visual block boundaries текущего lightweight block classifier; последовательные `>`-строки и CommonMark lazy continuation объединяются в один quote paragraph;
- fenced code сохраняет точные physical rows и существующую syntax/code-surface логику;
- Reading toggle, session viewport restore, minimap viewport и scrollbar используют physical source-line anchors, поэтому переход между presentation modes не должен телепортировать документ.

Новая parser dependency не добавлялась. Это целевой line-break/block-boundary upgrade поверх существующего DisplayMap, а не попытка незаметно внедрить второй полноценный Markdown AST.

Primary references:

- <https://spec.commonmark.org/0.31.2/#hard-line-breaks>
- <https://spec.commonmark.org/0.31.2/#soft-line-breaks>
- <https://spec.commonmark.org/0.31.2/#appendix-a-parsing-strategy>

### 5. Добавлены regression guards

- Core tests для Reading soft breaks, two-space/backslash hard breaks, blank/block boundaries, blockquote/lazy continuation, fenced-code row preservation и source-line ↔ visual-block mapping.
- Editor projection cache теперь различает editing и Reading projections.
- Scrollbar pure regression проверяет whole-document unit progress.
- Source audit обновлён так, чтобы старое pixel-authority решение больше не считалось требованием.
- Manual verification checklist расширен target-host сценариями для scrollbar/minimap independence, Reading toggle/session restore, focus icon и animated scroll-to-top.

## Изменённые / новые файлы

- `CHANGELOG.md` → field-test correction Iteration 19: source-authoritative scrollbar, Reading line breaks, icon/animation.
- `crates/app/assets/icons/focus-expand.svg` → две компактные диагональные стрелки.
- `crates/app/src/models/editor_view_state.rs` → Reading-aware projection cache, physical source-line pending anchor, current projection mapping helpers, regression test.
- `crates/app/src/ui/window.rs` → document-authoritative scrollbar/drag, Reading source anchors for session/navigation/minimap, borderless focus control, animated scroll-to-top.
- `crates/core/src/display_map/builder.rs` → отдельный `build_reading_display_map`, CommonMark-style soft/hard break projection, refactor shared visual-block construction.
- `crates/core/src/display_map/model.rs` → `source_line_count`, source-line ↔ visual-block mapping helpers.
- `crates/core/src/display_map/mod.rs` → export Reading projection builder.
- `crates/core/tests/display_map_golden.rs` → Reading mode line-break/boundary regressions.
- `docs/architecture/inkvault-iteration-19-focus-minimap-labels-syntax.md` → исправлено scrollbar decision после runtime feedback; добавлены CommonMark и interaction decisions.
- `docs/build/verification.md` → target-host Iteration 19 follow-up acceptance checklist.
- `scripts/source-audit.sh` → guards под source-authoritative scrollbar, Reading semantics, focus icon и animation.
- `docs/iteration_reports/inkvault-iteration-19-report.md` → этот обновлённый отчёт.

`Cargo.toml` и `Cargo.lock` этим follow-up не изменяются.

## Важные архитектурные решения

1. **Editor scrollbar authority = physical source document, не minimap и не cold-row pixel max.** Minimap — отдельная overview projection и может иметь собственный sticky drift без влияния на scrollbar.
2. **Materialized viewport geometry используется только локально.** Мы переводим реально видимые row fractions в source units, но не измеряем скрытый документ целиком.
3. **Reading Mode — отдельная read-only presentation projection.** Editing/Live Preview остаются source-line/addressability authority; это уменьшает риск для caret/edit/undo paths.
4. **Viewport/session anchors теперь physical-source-line aware.** Visual block count может отличаться между Editing и Reading mode, а persisted view state не должен зависеть от presentation.
5. **Nexus pattern применяется только там, где совпадает geometry contract.** Его pixel scrollbar не копируется в InkVault после target-host evidence, показывающего различие workloads.
6. **Scroll-to-top animation — presentation-only transient state.** Она не меняет persisted document/session semantics.

## Checks

| Команда / проверка | Статус | Результат / причина |
|---|---|---|
| `bash -n scripts/source-audit.sh` | **passed** | Shell syntax valid. |
| `bash scripts/source-audit.sh` | **passed** | `PASS=367 FAIL=0` на рабочем дереве перед финальной упаковкой. Это source-level guard, не Rust compilation. |
| CommonMark primary-source research | **passed** | Проверены hard/soft line-break rules, block-first parsing и lazy blockquote continuation в CommonMark 0.31.2. |
| `cmp Cargo.toml/Cargo.lock` с baseline Iteration 19 | **passed** | Оба manifest/lock файла этим follow-up не изменены. |
| XML parse `focus-expand.svg` | **passed** | SVG разбирается как валидный XML. |
| `unzip -t inkvault-iteration-19-result.zip` | **passed** | Финальный архив не имеет ошибок compressed data. |
| re-extracted `bash scripts/source-audit.sh` | **passed** | `PASS=367 FAIL=0` после распаковки финального ZIP. |
| archive exclusion scan | **passed** | Нет `.git`, `target`, `node_modules`, caches, `*.log`, `.DS_Store`, common key files; source `docs/build/verification.md` сохранён. |
| external/internal report byte comparison | **passed** | Внешний report и `docs/iteration_reports/inkvault-iteration-19-report.md` в финальном ZIP идентичны. |
| `cargo fmt --all -- --check` | **not-run** | `cargo`/`rustfmt` отсутствуют в artifact environment. |
| `cargo check -p inkvault-app --locked` | **not-run** | `cargo`/`rustc` отсутствуют. |
| `cargo test -p inkvault-app --locked` | **not-run** | `cargo` отсутствует. |
| `cargo test --workspace --locked` | **not-run** | `cargo` отсутствует. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **not-run** | `cargo`/`clippy-driver` отсутствуют. |
| `just check` | **not-run** | `just` и Rust toolchain отсутствуют. |
| macOS GPUI runtime smoke | **not-run** | Текущая среда не является target macOS GPUI runtime. |


## Точные команды build / run / manual verify

Из корня распакованного результата:

```bash
cargo fmt --all -- --check
cargo check -p inkvault-app --locked
cargo test -p inkvault-app --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
just check
cargo run -p inkvault-app --locked --
```

Manual verify:

1. Большой mixed-height note: top → middle → bottom → немного обратно. Editor scrollbar не должен упираться в край раньше документа и не должен зависеть от движения minimap sticky window.
2. Повторить с minimap `Off`, `Auto`, `Always`: одна и та же editor viewport позиция должна давать ту же scrollbar position.
3. Drag editor thumb через весь документ; проверить proportional navigation и особенно bottom/top edges.
4. Focus icon: две стрелки down-left/up-right, без border/fill; active меняет только icon color. Вход/выход focus по-прежнему сохраняет editor toolbar.
5. Scroll вниз → toolbar up-arrow → click: быстрый плавный возврат примерно за 0.13 s; повторные clicks не должны создавать борьбу анимаций.
6. Reading Mode fixtures: `alpha\nbeta`, two trailing spaces, trailing backslash, blank paragraphs, list items, headings, quotes, fenced code. Сравнить с CommonMark expectations выше.
7. В середине длинного note toggle Reading Mode туда/обратно: viewport остаётся на той же физической части документа. Перезапустить приложение в Reading Mode и проверить session restore.
8. После этих functional checks повторить CPU/FPS scroll profile отдельно; этот follow-up не заявляет новых performance improvements относительно предыдущего Iteration 19 slice.

## Известные ограничения

- Нативная Rust type-check/test/clippy/rustfmt не выполнена здесь; source audit не доказывает компилируемость.
- Reading projection реализует запрошенные line-break semantics и текущие block boundaries, но это не полный CommonMark/GFM block+inline parser. Cross-line inline constructs (например emphasis, spanning source lines), setext headings, tables и сложные nested-container cases могут оставаться упрощёнными до отдельного parser unification slice.
- Drag в далёкий ещё не materialized variable-height visual block может сначала попасть на top этого block; intra-block fraction применяется, когда target row уже имеет measured bounds. Это остаётся bounded и не требует full-list measurement.
- Анимация scroll-to-top намеренно короткая и дискретная (9 frames), чтобы не добавлять длительный foreground animation workload.

## Что важно следующей итерации

1. Сначала получить green native `fmt/check/test/clippy/just check` на macOS. Если есть ошибка — исправлять первую фактическую compiler/test error до новых feature slices.
2. Проверить именно scrollbar/minimap independence на target host, поскольку эта правка сознательно отменяет неверный первый Iteration 19 pixel-authority перенос из Nexus.
3. После functional green снять Instruments Time Profiler для editor scrolling и Markdown Cleanup preview; performance roadmap не смешивать с этой geometry/Reading semantic правкой без профиля.
4. Если требуется полная CommonMark/Obsidian Reading fidelity (nested blockquotes/lists, tables, cross-line inline emphasis), следующим шагом проектировать единый block parser/projection boundary вместо дальнейшего разрастания line classifier heuristics.
