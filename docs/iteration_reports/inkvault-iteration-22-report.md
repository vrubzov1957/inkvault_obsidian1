# InkVault Iteration 22 Report

**Date:** 2026-09-06
**Baseline:** last supplied `inkvault-iteration-21-result.zip`
**Current correction baseline:** previous `inkvault-iteration-22-result.zip`
**Reference:** `nexus_v130(1).zip` — architecture/performance reference only
**Additional inputs:** `cur-21-lines.png`, supplied Inter/PT Sans/PT Mono/JetBrains Mono packages
**Compile-correction input:** target-host `cargo run -p inkvault-app --locked --` diagnostics `E0382` and `E0599`
**Font-resource correction:** supplied PT Sans/PT Mono/Inter/JetBrains Mono TTF packages promoted from reference-only to bundled runtime assets
**UX correction input:** wrapped list/leading-tab alignment, Markdown Cleanup picker height, intermittent macOS window-move warning, full-width file-tree hover
**Iteration:** 22
**Status: PARTIAL**

Iteration 22 implements the requested editor-performance, line-number, transform-preview, large-file Cleanup and Settings/font corrections. Available source/static checks pass. Status remains `PARTIAL` because this artifact environment does not provide `cargo`, `rustc`, `rustfmt`, `clippy`, `just` or a macOS GPUI runtime, so native compilation/tests and the target CPU measurements cannot honestly be marked passed.

## Что сделано

1. **Ещё уменьшен editor scroll hot path.** После Iteration 21 root `WorkspaceWindow` уже не являлся scroll repaint owner, однако materialized rows всё ещё создавали по набору одинаковых mouse handlers и отдельные text-layout primitives для line numbers. Теперь один `editor-scroll-surface` владеет pointer interaction и hit-test только по геометрии видимых rows. Пустой indent-guide layer не строится. Физические и code-local номера проходят через bounded `ShapedLine` cache и direct canvas paint.
2. **Убрана session-bookkeeping работа из 32-ms scroll cadence.** Раньше event pump при интенсивном скролле до ~31 раз/с обновлял per-file session LRU (до 200 записей: search/retain/push) при каждом изменении top line. Визуальные `top_visible_line/scrolled_from_top` остаются live, а durable scroll anchor теперь coalesced до 250 ms. Переключение файла/таба и другие explicit navigation paths по-прежнему вызывают немедленный `capture_active_view_state`, поэтому финальная позиция перед уходом не теряется.
3. **Nexus использован по назначению, без копирования terminal architecture.** Применены его подтверждённые практики: viewport-level interaction ownership, bounded resident/prepared caches, отсутствие hit-side LRU maintenance ниже лимита, direct `ShapedLine` paint для простых строк и перенос периодического bookkeeping из frame cadence. Terminal cell renderer/glyph-atlas модель Nexus не переносилась в Markdown editor.
4. **Исправлены два независимых уровня line numbers.** Внешний gutter всегда показывает физический source line `line_index + 1`, включая opening/body/closing fence. Локальные `1..N` показываются отдельно внутри code surface и больше не заменяют/затирают file numbering. Удалён ошибочный presentation `gutter_line_number`.
5. **Узкое окно больше не прижимает gutter к дереву.** Outer gutter остаётся absolute и не получает право расширять authoritative 83-column content. При включённых номерах увеличен только minimum horizontal row clearance, поэтому на узком окне текст начинает сжиматься чуть раньше и оставляет номерному gutter место рядом с file tree.
6. **Transform preview больше не обрезает файл.** Старый host cutoff в 6,000 символов полностью удалён. `preview_after` строит результат одним forward pass по validated edits; changed ranges проходят monotonic sweep; дополнительный newline-count full pass тоже удалён. Complete diff строится на background executor и только затем устанавливается в paired virtualized `ListState`.
7. **Большие Cleanup-файлы действительно возвращаются батчами.** WIT и раньше был one-shot whole-document invocation, но guest мог возвращать много micro-edits. Protected ranges теперь merge/sweep, а близкие non-overlapping edits coalesced в bounded transport batches (до 256 KiB replacement, до 128 bytes неизменённого gap). 20,000-line fixture требует меньше 100 WIT edits. Это уменьшает guest allocations, component serialization, host validation и preview-range overhead.
8. **Не включён Cranelift скрытым способом.** Текущий developer-preview runtime остаётся Wasmtime Pulley согласно ADR-0006. `.wasm` сам по себе не означает native machine-code execution; поэтому после устранения host/algorithmic overhead Pulley всё ещё может быть engine-level пределом на compute-heavy cleanup. Переход на native Cranelift остаётся отдельным signed/notarized macOS packaging/security gate, а не локальным performance-костылём.
9. **Font Settings получили быстрый selector.** В standalone Settings сохранены стрелки previous/next; клик по имени открывает virtualized font selector. Строки каталога показывают только имя в уже загруженном UI font, а выбранный family preview остаётся в центральном контроле. Сам Settings window запускает background installed-font discovery, поэтому он больше не фиксируется на первых ~5 seed fonts, если workspace discovery ещё не завершился.
10. **PT defaults и reset controls.** Новые/reset defaults: UI `PT Sans` 13, tree `PT Sans` 13.5, editor `PT Sans` 16, fenced code `PT Mono`. `Inter` и `JetBrains Mono` также доступны из коробки. Для font family и независимых sizes есть `↺` reset.
11. **Settings запоминают последний раздел.** В `AppSettings` добавлен serde-defaulted `last_settings_section`; legacy schema получает `General`. Обе Settings navigation surfaces обновляют preference, standalone Settings открывается сразу на последнем разделе без editor projection invalidation.
12. **Базовые шрифты теперь действительно bundled.** Из supplied архивов включены 9 TTF faces (~3.22 MiB source payload): PT Sans Regular/Bold/Italic/BoldItalic, PT Mono Regular, variable roman/italic Inter и JetBrains Mono. Все четыре OFL 1.1 notices сохранены рядом, exact size/SHA-256 записаны в manifest. На старте app регистрирует payloads через native GPUI `TextSystem::add_fonts`; системная установка не требуется.
13. **Target-host compile correction.** `WeakEntity<WorkspaceWindow>` больше не переносится целиком в editor-row `move` closure: для materialized rows создаётся отдельный `row_workspace_weak`, а исходный handle остаётся доступен scrollbar/minimap wiring. В plugin command picker восстановлен стабильный `.id("plugin-command-picker-scroll")` перед `.overflow_y_scroll()`, как требуют уже рабочие GPUI 0.2.2 scroll surfaces в этом же файле. Поведение UI не менялось.
14. **Soft-wrap теперь сохраняет paragraph indentation.** Markdown list rows продолжаются точно от начала содержимого после marker/task checkbox; обычные строки с leading spaces/tabs получают тот же hanging-prefix contract. Hanging layout больше не отключается, когда caret находится внутри marker/prefix: prefix caret рисуется по отдельному shaped `TextLayout`, поэтому перенос не прыгает к левому краю во время редактирования. Minimap использует ту же continuation indentation.
15. **Markdown Cleanup mode chooser больше не требует прокрутки для двух действий.** Проблема была в host layout, не в WASM plugin: host всегда превращал command container в scroll viewport. Теперь short catalog (до 4 commands) имеет natural height, а scroll включается только для более длинных plugin command lists. Две большие карточки Partial/Full помещаются целиком.
16. **Сужено ownership macOS transparent titlebar.** Весь parent topbar больше не `WindowControlArea::Drag`, потому что он содержит clickable tabs/buttons. Drag остаётся только у явно пустого промежутка в left chrome, отдельного trailing gap и пустого focus-mode guard. Это устраняет найденный конфликт класса AppKit `Window move completed without beginning` без добавления platform bridge/dependency; живое подтверждение warning остаётся target-host gate.
17. **Tree hover занимает всю ширину sidebar row.** Виртуализированная строка дерева теперь `w_full()`: hover/selected background растягивается на всю доступную ширину, а depth padding продолжает сдвигать только содержимое.

## Изменённые/новые файлы

- `crates/app/src/ui/window.rs` → viewport-owned editor pointer routing; direct-shaped number cache; continuous physical + internal code numbering; narrow-window clearance; 250 ms durable view-state coalescing; complete background transform preview; standalone font selector/reset/default behavior; last Settings section persistence wiring; compile correction; stable hanging-prefix caret layout; natural short plugin chooser; blank-only titlebar drag zones; full-width tree rows.
- `crates/app/src/plugins/transform.rs` → complete untruncated preview, linear transformed-text construction and range sweep, no newline-count prepass, large-document regression test.
- `crates/app/src/assets.rs` → 9 embedded font faces, payload sanity guard and one-time GPUI `TextSystem::add_fonts` registration.
- `crates/app/src/main.rs` → registers bundled fonts before opening any window.
- `crates/app/assets/fonts/**` → compact PT Sans/PT Mono/Inter/JetBrains Mono TTF pack, OFL notices, upstream notes and exact hash manifest.
- `crates/app/src/font_catalog.rs` → stable recommended family seed/canonicalization plus background installed-font discovery support and test.
- `crates/app/src/bootstrap.rs` → standalone `SettingsWindow` construction receives its own GPUI context for async font discovery.
- `crates/app/src/ui/shell.rs` → native UI fallback token aligned with `PT Sans` default.
- `crates/app/src/ui/editor_block.rs` → hanging-prefix preparation now covers ordinary leading spaces/tabs in addition to list content; regression tests for tab/space continuation alignment.
- `crates/app/src/minimap/worker.rs` → minimap soft-wrap continuation uses the same leading indentation when the row is not a list; regression test added.
- `crates/core/src/display_map/model.rs` → removed conflated `gutter_line_number`; retained physical `line_index` and code-local ordinal as separate facts.
- `crates/core/src/display_map/builder.rs` → removed presentation-ordinal assignment; code-local fenced numbering remains projection-derived.
- `crates/core/src/display_map/hit_test.rs` → fixtures updated to the corrected projection model.
- `crates/core/src/session.rs` → PT typography defaults, reset constants and persisted `SettingsSectionPreference` with legacy-default compatibility.
- `crates/core/tests/display_map_golden.rs` → regression coverage for continuous physical identity + separate code-local numbering, including Reading mode.
- `crates/markdown-cleanup/src/lib.rs` → merged protected-range sweep, bounded transport edit batching, 20k-line large-file regression.
- `docs/adr/0006-experimental-document-transform-plugin-runtime.md` → Iteration 22 clarification for complete host preview/batching while keeping Pulley boundary unchanged.
- `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` → §35.2 performance/transform/Settings amendment.
- `docs/architecture/inkvault-iteration-22-performance-settings-note.md` → detailed diagnosis, Nexus comparison, decisions and limits.
- `plugins/markdown-cleanup/README.md` → complete-file preview and large-document batching behavior.
- `README.md` → Settings/font defaults/selector/persistence and complete transform flow.
- `CHANGELOG.md` → Iteration 22 entry.
- `scripts/source-audit.sh` → updated old invariants and added Iteration 22 performance/line/transform/font/settings gates plus regression checks for compiler, hanging-wrap, plugin-picker, titlebar-drag and tree-hover corrections.
- `docs/iteration_reports/inkvault-iteration-22-report.md` → this report.

## Важные архитектурные решения

- **Один editor/scroll authority сохранён.** `ListState`, document source, `DisplayMap`, selection/IME and mutation authority remain existing InkVault state. Viewport interaction consolidation is presentation/invalidation work only.
- **Не переносить Nexus terminal renderer в Markdown.** Его direct cell/glyph atlas path оптимален для terminal geometry, но Markdown имеет variable heights, soft wrapping, inline images, selection/search and syntax projections. Использованы только общие measured patterns.
- **Session persistence не должна работать с частотой frame/event pump.** Durable scroll state coalesced отдельно; explicit navigation remains synchronous capture.
- **Physical and local code numbers are different identities.** File gutter is physical; code-local number belongs inside code surface. Ни один из них не меняет source/document identity.
- **Preview полнота принадлежит host policy.** Plugin ABI остаётся one-shot values-in/edits-out; complete preview is host-derived after validation and built off foreground.
- **Batching выполняется в guest до crossing WIT boundary.** Это снижает serialization/validation overhead without extending ABI.
- **Pulley/Cranelift boundary не маскируется.** Алгоритмические проблемы исправлены, но engine switch требует accepted ADR gate and target packaging evidence.
- **Bundled fonts используют существующий GPUI text subsystem.** TTF bytes являются application resources и регистрируются один раз через `TextSystem::add_fonts`; web-font engine/второй rasterizer не вводятся, OS font discovery остаётся additive.
- **Soft-wrap indentation является presentation geometry, не source mutation.** Один hanging-prefix path обслуживает list content и обычный leading whitespace; source bytes/tab semantics не переписываются.
- **Native titlebar gesture ownership должно быть однозначным.** `WindowControlArea::Drag` применяется только к blank chrome. Интерактивные tabs/buttons не наследуют native drag от общего parent.
- **Short plugin chooser не обязан быть scroll surface.** Manifest определяет команды, host определяет presentation; natural height для короткого списка не меняет plugin ABI.

## Checks

| Команда | Статус | Результат / причина |
|---|---|---|
| `bash -n scripts/source-audit.sh` | passed | audit script syntax valid |
| `bash scripts/source-audit.sh` | passed | `417 PASS / 0 FAIL` after final Iteration 22 UX correction gates |
| wrapped-indent/static contract | passed | list content + plain leading tab/space use hanging prefix; prefix caret layout retained; minimap continuation mirrors indentation |
| plugin chooser host-layout contract | passed | scroll viewport only when command count > 4; Markdown Cleanup 2-card chooser uses natural height |
| titlebar gesture ownership contract | passed | interactive topbar parent has no Drag area; explicit blank drag zones remain |
| file-tree full-width hover contract | passed | virtualized tree row is `w_full()` before hover/selection chrome |
| parse repo `*.toml` via Python `tomllib` | passed | 13 TOML files parsed |
| parse repo `*.json` via Python `json` | passed | 4 JSON files parsed |
| shell-syntax check for repository shell scripts | passed | 1 shell script checked with `bash -n` |
| `git diff --no-index --check /mnt/data/iter22_fix2_base /mnt/data/iter22_fix2` | passed | no whitespace diagnostics after cleanup; `--no-index` returns non-zero because trees differ, not because diagnostics exist |
| bundled-font manifest/hash validation | passed | 9 TTF payloads, 4 OFL notices; exact byte sizes/SHA-256 match manifest |
| bundled-font SFNT/name validation (`fontTools.ttLib`) | passed | all 9 TTFs parse; families resolve as PT Sans, PT Mono, Inter, JetBrains Mono; Inter/JetBrains variable faces detected |
| final worktree `bash scripts/source-audit.sh` | passed | packaged staging tree: `417 PASS / 0 FAIL` |
| `unzip -t /mnt/data/inkvault-iteration-22-result.zip` | passed | compressed data integrity OK |
| extract result ZIP + `bash scripts/source-audit.sh` | passed | extracted artifact: `417 PASS / 0 FAIL` |
| extracted artifact structured/forbidden scan | passed | 13 TOML, 4 JSON; 0 generated dirs; bundled 9 TTF payloads present; 0 secret/log-like files |
| target-host `cargo run -p inkvault-app --locked --` supplied by user, pre-correction | failed | `E0382` moved `workspace_weak`; `E0599` `overflow_y_scroll` called on plain `Div` |
| target-host `cargo run -p inkvault-app --locked --` after this correction | not-run | target Rust/macOS environment unavailable here; exact two reported source causes are corrected |
| `cargo fmt --all --check` | not-run | `cargo`/`rustfmt` absent in artifact environment |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | not-run | `cargo`/`clippy` absent |
| `cargo test --workspace --locked` | not-run | `cargo`/`rustc` absent |
| `just --justfile plugins/markdown-cleanup/Justfile test` | not-run | `just` + Rust toolchain absent |
| `just --justfile plugins/markdown-cleanup/Justfile build` | not-run | `just` + Rust toolchain absent |
| `cargo build --workspace --release --locked` | not-run | Rust toolchain absent |
| target macOS GPUI scroll CPU comparison | not-run | target Mac/runtime/Activity Monitor/Instruments unavailable here |
| target Pulley 20k+/MiB Cleanup benchmark | not-run | target macOS Wasmtime runtime unavailable here |

## Точные команды build / run / manual verify

На target Mac с pinned Rust `1.98.0`:

```bash
rustup show
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
bash scripts/source-audit.sh
just --justfile plugins/markdown-cleanup/Justfile test
just --justfile plugins/markdown-cleanup/Justfile build
cargo build --workspace --release --locked
RUST_LOG=inkvault::plugins=debug cargo run -p inkvault-app --locked -- /absolute/path/to/test-vault
```

Manual/performance verification:

1. Сначала повторить именно target-host compile gate: `cargo run -p inkvault-app --locked --`. Ошибки `E0382`/`E0599`, приведённые в correction input, не должны повториться. Если компилятор откроет следующий независимый error, сохранить полный diagnostic.
2. На том же файле, размере окна, font/size и release profile сравнить Iteration 21 и Iteration 22: 30 секунд интенсивного scroll вниз/вверх; записать Activity Monitor CPU и Instruments Time Profiler. Проверить отдельно first traversal и repeated traversal.
3. С Line numbers On проверить обычный текст и fenced code: outer gutter должен идти физически непрерывно (`52,53,54...`), а code body внутри блока показывать локальные `1,2,3...`. Opening/closing fences не получают локальный номер. При узком окне gutter не должен перекрывать file tree; основной 83-column max на широком окне остаётся тем же.
4. Открыть Settings → typography. Стрелки должны работать как раньше; клик по имени открывает быстрый virtualized selector с полным installed catalog после background refresh. Ряды selector не должны каждый рендериться своим family. Проверить `↺` для family/sizes и defaults PT Sans/PT Mono.
5. Перейти в любой Settings section, закрыть окно, открыть снова — должен восстановиться тот же section.
6. На длинном bullet/task item и на обычной строке, начинающейся с tab/4 spaces, сузить окно до soft-wrap: каждая continuation row должна начинаться точно на content/indent column, а не у левого края. Поставить caret внутрь `- ` / task marker и убедиться, что при мигании caret wrap geometry не прыгает.
7. Нажать rail icon Markdown Cleanup: две карточки Partial/Full должны быть видны целиком без внутренней вертикальной прокрутки. Для plugin с >4 commands scroll viewport остаётся допустим.
8. Кликать/перетаскивать окно только за пустые участки topbar, затем активно кликать tabs/buttons. Проверить отсутствие повторяющегося `Warning: Window move completed without beginning`; если warning останется, сохранить surrounding log + точный gesture.
9. В file tree провести hover по короткому имени: background должен доходить до правого края sidebar, не обрываться по ширине label/content.
10. На Markdown Cleanup использовать файл минимум 20,000 строк с изменениями и изменения в самом конце. Выбрать Partial/Full, дождаться preview. Последняя строка должна присутствовать в обеих колонках; скролл preview остаётся синхронным. В debug log сравнить `plugin transform invocation finished` и `complete transform preview prepared`, чтобы разделить guest/Pulley cost и host-preview cost.
11. Apply/Undo large cleanup: весь batch применяется одной host transaction; Cancel не меняет source.

## Известные ограничения

- **CPU target ещё не доказан измерением.** В этой correction устранены дополнительные concrete hot-path costs (row listener allocation, line-number shaping, empty guide nodes, 31 Hz session-LRU mutation), но конкретные 30–40% можно подтвердить только тем же target-Mac fixture/release build.
- **AppKit warning исправляется по ownership root cause, но не воспроизведён в artifact environment.** Если `Window move completed without beginning` останется после blank-only drag zones, нужен точный gesture/stack; platform `NSWindow.setMovable` bridge не добавлен без необходимости.
- **Cold first-seen shaping остаётся foreground GPUI work.** Static shaped-row cache делает повторное движение дешёвым; если Instruments после этой версии всё ещё покажет dominant `shape_line` on cold traversal, следующий шаг должен опираться на telemetry, а не на unbounded prefetch.
- **Pulley остаётся interpreter engine.** Batching/linear host code устраняют нашу лишнюю работу, но compute-heavy guest всё ещё может быть заметно медленнее native/Cranelift. Cranelift нельзя объявить production default до ADR-0006 packaging/security gate.
- **Transform input policy остаётся 8 MiB.** Десятки тысяч обычных Markdown строк входят в этот диапазон, но файл >8 MiB будет отклонён текущей policy.
- **Font payload budget:** bundled pack добавляет около 3.22 MiB несжатых TTF в source tree (ZIP меньше). Намеренно не включены десятки static Inter/JetBrains weight duplicates; variable faces покрывают weight range. Если конкретный platform backend не сможет зарегистрировать payload, GPUI продолжит platform fallback и запишет runtime error.
- Paired transform preview остаётся edit-plan/index-row diff, не Myers/LCS alignment. Complete rows больше не обрезаются, но transforms, вставляющие/удаляющие строки в середине, могут визуально сдвигать последующие paired rows.

## Что важно следующей итерации

1. Первый gate — повторный native compile на target host после этого correction, затем Clippy/tests/release smoke; любой следующий compiler/API diagnostic исправлять узко и без изменения authority boundaries.
2. Снять Instruments sample именно этой версии. Если dominant stack теперь `shape_line`/glyph preparation — решать cold shaping; если GPUI layout/paint — рассматривать ещё более узкий custom static-row element. Если event-pump/session work заметен, проверить coalescing before changing cadence again.
3. Для plugin runtime отдельно замерить Pulley no-op / 1 MiB / 5 MiB cleanup и host preview time. Только эти числа дают основание открыть conditional Cranelift packaging sub-gate ADR-0006.
