# InkVault — Iteration 18 report (corrected after target-host test)

**Status: PARTIAL**

Этот отчёт **заменяет** первую версию отчёта iteration 18. После теста собранного артефакта были
подтверждены четыре проблемы: высокая CPU/вязкость scroll, особенно в Markdown Cleanup preview;
недоступный Editor focus/full-block control; неработающий wheel над minimap; отсутствие серого
fenced-code surface в minimap. Исправления ниже выполнены в рамках той же iteration 18.

`PARTIAL`, а не `SUCCESS`, потому что в sandbox отсутствуют `cargo`, `rustc`, `rustfmt`,
`clippy-driver` и `just`; поэтому Rust compile/clippy/test и GUI runtime smoke здесь выполнить
невозможно. Source-level checks и целостность итогового архива проверены отдельно и не выдаются за
компиляцию.

## Baseline / роль входов

- `obs_v17.zip` — исходный основной baseline проекта.
- Предыдущий `inkvault-iteration-18-result.zip` — current для correction pass; он был получен из
  `obs_v17.zip` и не является отдельной альтернативной архитектурой.
- `nexus_v130.zip` — **reference-only** GPUI проект для анализа render/scroll architecture; файлы из
  него в InkVault не копировались.
- `obs-12.png` и `zed-zoom.png` — visual/reference материалы.
- `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`, foundation research и
  существующие ADR — архитектурная конституция.

Проверка file inventory: в итоговом work tree нет ни одного файла, потерянного относительно
`obs_v17`; отдельно восстановлен `docs/build/verification.md`, который по ошибке отсутствовал в
первом iteration-18 ZIP.

## Что сделано

### 1. Повторный performance/root-cause audit и реальные scroll hot-path исправления

Вторая проверка показала, что первая оптимизация была слишком поверхностной. Virtual `ListState`
ограничивал количество editor rows, но scroll всё ещё заставлял `WorkspaceWindow` делать работу,
масштабирующуюся с полным документом.

Исправлено:

- `EditorAdapter::source()` больше не материализует весь rope в новый `String` на каждом
  scroll-driven `WorkspaceWindow::render`; добавлен revision-addressed `Arc<str>` snapshot cache.
- Status bar больше не делает отдельный full-source copy + `split_whitespace()` + `chars()` scan на
  каждом wheel frame; `Words / Characters` кэшируются по `(DocumentId, Revision)`.
- 32 ms event pump продолжает сохранять top-line session anchor, но больше не инициирует второй
  repaint на каждую пересечённую строку поверх native GPUI list repaint.
- Editor list overdraw уменьшен с `720 px` до `192 px`; transform preview — до `96 px`.
- Убрано глубокое `VisualBlock::clone()` для каждой materialized editor row: event/layout cache
  хранит `Arc<DisplayMap> + block index`.
- COPY у fenced code block больше не собирает весь block body `String` при render; вычисляется
  только source range, allocation происходит только по click.
- Добавлены regression tests для source snapshot/stats и code-copy range semantics.

### 2. Markdown Cleanup / plugin transform preview

Первая версия iteration 18 уже перевела before/after на GPUI `ListState`, но оставила ключевую
ошибку: обе preview lists принадлежат `WorkspaceWindow`, поэтому их scroll repaint заново строил
**полностью скрытые editor/tree под opaque modal**.

Теперь при открытом transform preview normal shell вообще не строится. Preview хранит заранее
разбитые `Arc<[SharedString]>` rows и рендерит только viewport + bounded overdraw. `Esc` также
явно закрывает preview.

Это повторяет полезный принцип Nexus: full-pane review surface не должен одновременно строить
occluded terminal/timeline surface.

### 3. Более глубокое сравнение с `nexus_v130.zip`

Зафиксированы причины, почему Nexus выдерживает большие text histories дешевле:

- крупный timeline живёт в отдельном `Entity<PaneView>`; list scroll инвалидирует pane, а не весь
  workspace shell;
- normal overdraw — небольшой bounded prefetch примерно на восемь rows (96–256 px), а не лишняя
  большая страница;
- full-pane review surfaces не строят скрытый timeline;
- после того как model/list virtualization уже стала дешёвой, Nexus отдельно оптимизировал
  downstream text shaping/layout: bounded `Arc<gpui::ShapedLine>` cache и direct canvas paint для
  подходящих rows, затем консолидировал terminal paint на pane-level canvas.

Подробности: `docs/architecture/inkvault-render-performance-iteration-18.md`.

InkVault пока **не** переносит terminal-style shaped-line path вслепую: Markdown editor имеет
variable height, wrap, caret/selection mapping, inline reveal, syntax/highlight, images. Если новый
release trace всё ещё покажет этот слой dominant, следующий узкий structural change —
`Entity<EditorSurface>` + bounded shaped presentation cache для безопасных статических rows.

### 4. Minimap wheel действительно получает input

Найдена причина поведения «над minimap ничего не происходит, потом editor едет с momentum после
перевода мыши»: platform text-input canvas был absolute-fill над всем editor body и мог перекрывать
minimap по hit-testing.

Исправлено:

- platform input canvas ограничен `editor-scroll-surface`, то есть только text/editor областью;
- у minimap появился отдельный foreground `editor-minimap-interaction` layer;
- этот layer `occlude()`-ит underlying hit target, принимает `ScrollWheelEvent`, делает
  `stop_propagation()` и сразу двигает единственный authoritative `editor_list`;
- wheel distance остаётся в том же направлении и умножается на `4x`.

Отдельного minimap scroll state не создано.

### 5. Серый fenced-code surface в minimap

Найдена конкретная визуальная ошибка первой реализации: minimap background использовал `BG_TAB`,
а fenced-code background — `BG_CODE`; оба token равны `0x282c34`. Worker корректно маркировал code
rows, но цвет физически не мог отличаться.

Теперь minimap base использует editor `BG_ROOT`, fenced rows — distinct `BG_CODE`, с небольшими
горизонтальными gutters, чтобы block выглядел как вложенный серый rectangle. Сохраняется фон для
opening/body/closing fence rows, включая projection-hidden fence markers. Добавлены raster/palette
regression checks.

### 6. Editor focus/full-block mode сделан явно доступным

State/lifecycle первой реализации сохранены, но control усилен и добавлены независимые entry points
к одному `ToggleEditorFocus` action:

- более контрастная four-corner diagonal-arrows SVG;
- bordered control **сразу после reading-mode book**; inactive icon — `TEXT_CHROME`, active —
  сиреневый `ACCENT`;
- `Cmd/Ctrl+Shift+Enter`;
- native **View → Focus Editor**;
- Spotlight: **Toggle editor focus mode**.

В focus mode остаются tabs + editor; rail/tree/editor toolbar/status скрываются; exit icon остаётся
на editor overlay и активна сиреневым. Tab switch сохраняет mode; last editor file/tab очищает
state; normal sidebar/status preferences не мутируются.

ADR-0007 дополнен discoverability contract, но архитектурная модель не менялась.

## Изменённые/новые файлы

Путь | Что и зачем
---|---
`Justfile` | `audit-source` запускается через `bash`, без зависимости от executable bit ZIP.
`crates/app/assets/icons/focus-expand.svg` | Более заметная four-corner focus/full-block SVG.
`crates/app/src/assets.rs` | Регистрация focus SVG.
`crates/app/src/commands.rs` | Canonical `ToggleEditorFocus` action.
`crates/app/src/keymap.rs` | `Cmd/Ctrl+Shift+Enter` для Editor focus.
`crates/app/src/minimap/model.rs` | Row background metadata для fenced-code surfaces.
`crates/app/src/minimap/worker.rs` | Code background metadata строится из projected display blocks.
`crates/app/src/minimap/rasterizer.rs` | Distinct nested `BG_CODE` region + raster regression tests.
`crates/app/src/models/app_model.rs` | Transient `WorkspaceBlockFocus` / `WorkspaceBlockTarget`.
`crates/app/src/models/editor_view_state.rs` | Revision-addressed source snapshot и document-stats caches + tests.
`crates/app/src/models/mod.rs` | Re-export workspace focus target.
`crates/app/src/platform/app_menu.rs` | View → Focus Editor fallback.
`crates/app/src/plugins/transform.rs` | Bounded one-pass transform preview preparation из первого pass.
`crates/app/src/spotlight/commands.rs` | Discoverable Editor focus Spotlight command + test.
`crates/app/src/ui/file_tree.rs` | Cached tree projection + ListState virtualization из первого pass.
`crates/app/src/ui/icons.rs` | Focus icon constant.
`crates/app/src/ui/minimap.rs` | `BG_ROOT` base vs `BG_CODE` fenced surface; texture/palette regression.
`crates/app/src/ui/window.rs` | Основные render hot-path fixes, occluded preview suppression, minimap hit ownership, focus action/UI.
`docs/adr/0007-transient-workspace-block-focus-mode.md` | Focus-mode ADR + correction addendum по discoverability.
`docs/adr/README.md` | ADR-0007 index.
`docs/architecture/inkvault-render-performance-iteration-18.md` | Углублённый Nexus/GPUI performance analysis и residual migration seam.
`docs/architecture/inkvault-zed-focus-block-research-v1.md` | Zed lifecycle research + discoverability correction note.
`docs/build/verification.md` | Восстановлен из `obs_v17` после обнаружения случайной потери в первом iteration-18 ZIP.
`scripts/source-audit.sh` | Исправлен stale code-copy guard; добавлен correction-pass audit section.
`docs/iteration_reports/inkvault-iteration-18-report.md` | Этот superseding report.

## Важные архитектурные решения

1. **Scroll-only root render не должен быть O(document).** Source/materialized stats теперь
   revision-addressed и immutable между edits.
2. **List virtualization и render isolation — разные задачи.** `ListState` ограничивает rows, но
   whoever owns/renders the list still gets invalidated. Полностью occluded surface не строится.
3. **Не добавлять artificial FPS cap.** Цель — уменьшить work/frame, а не скрыть проблему снижением
   частоты кадров.
4. **`WorkspaceWindow` остаётся текущим editor-list owner только как совместимый промежуточный
   этап.** Nexus показывает более сильную boundary — `Entity<PaneView>`; для InkVault заранее
   зафиксирован seam `Entity<EditorSurface>`, но миграция должна идти по target profile и не ломать
   Markdown interaction semantics.
5. **Minimap использует один editor scroll authority.** Wheel/drag мутируют `editor_list`; второго
   offset/model нет.
6. **Block focus — transient module policy, не persisted preference и не OS fullscreen.** Все
   toolbar/keyboard/menu/Spotlight entry points вызывают один action/state machine.
7. **Nexus — reference, не patch.** Его terminal-specific assumptions и dependencies не переносились.

## Checks

Команда | Статус | Результат / причина
---|---|---
`bash -n scripts/source-audit.sh` | **passed** | Shell syntax valid.
`bash scripts/source-audit.sh` | **passed** | `SUMMARY: PASS=354 FAIL=0` после correction code/docs.
Original-vs-result file inventory check | **passed** | `MISSING_FROM_ORIGINAL 0`; ни один baseline file не потерян.
Static delimiter balance по затронутым Rust files | **passed (non-compiler)** | `{}`, `()`, `[]` balanced; только sanity check, не Rust validation.
`cargo fmt --all --check` | **not-run** | `cargo` и `rustfmt` отсутствуют в sandbox.
`cargo clippy --workspace --all-targets --locked -- -D warnings` | **not-run** | `cargo`/`clippy-driver` отсутствуют.
`cargo test --workspace --locked` | **not-run** | `cargo` отсутствует.
`cargo deny check` | **not-run** | Rust/cargo toolchain отсутствует.
`cargo build --workspace --release --locked` | **not-run** | `cargo`/`rustc` отсутствуют.
`cargo test --manifest-path sdk/rust/inkvault-plugin-sdk/Cargo.toml` | **not-run** | Rust toolchain отсутствует.
`just --justfile plugins/markdown-cleanup/Justfile test` | **not-run** | `just` и Rust toolchain отсутствуют.
`just --justfile plugins/markdown-cleanup/Justfile build` | **not-run** | `just`, Rust toolchain и WASM target отсутствуют.
`unzip -t /mnt/data/inkvault-iteration-18-result.zip` | **passed** | Final ZIP integrity checked after packaging.
Packaged-tree `bash scripts/source-audit.sh` | **passed** | Final extracted artifact repeats `PASS=354 FAIL=0`.
External vs bundled report `cmp` | **passed** | Отдельный report и report внутри ZIP byte-identical.
Archive forbidden-path scan | **passed** | Нет root `target/build/dist`, `node_modules`, caches, `.git`, `*.log`; `docs/build/verification.md` сохранён как документация.

`source-audit`, delimiter check и ZIP integrity **не считаются** доказательством Rust compilation или
runtime correctness.

## Точные команды build / run

На машине с рабочим pinned Rust toolchain:

```bash
cd <repo>
rustup show
just check
just build-release
cargo test --manifest-path sdk/rust/inkvault-plugin-sdk/Cargo.toml
just --justfile plugins/markdown-cleanup/Justfile test
just --justfile plugins/markdown-cleanup/Justfile build
```

Run debug:

```bash
cd <repo>
just dev
# эквивалентно:
cargo run -p inkvault-app --locked
```

Run release:

```bash
./target/release/inkvault
```

## Manual verify — обязательно для этой correction pass

### A. Editor scroll / CPU

1. Собрать **release** build.
2. Открыть тот же большой Markdown file, на котором было 80–100% CPU.
3. 30–60 s быстро скроллить editor сначала с minimap off, потом on.
4. Сравнить с предыдущим iteration-18 build на той же машине. Проверить не только Activity Monitor,
   но и subjective frame pacing.
5. В Instruments Time Profiler проверить, исчезли ли из hot path whole-rope materialization/status
   scans и уменьшился ли root render cost.

Пример:

```bash
xcrun xctrace record --template 'Time Profiler' --time-limit 30s --launch -- ./target/release/inkvault
```

### B. Markdown Cleanup preview

1. На большой note запустить sample WASM Markdown Cleanup.
2. Быстро скроллить **Before** и **After**.
3. Проверить, что FPS/CPU больше не получают цену скрытого editor/tree под preview.
4. `Esc` должен закрывать preview без применения изменений.

### C. Minimap wheel

1. Навести pointer строго на minimap, не на scrollbar.
2. Wheel/trackpad должен **сразу** двигать editor в том же направлении примерно в 4x быстрее
   обычного editor scroll.
3. Не должно быть сценария «editor не двигается, затем начинает ехать только после переноса pointer
   на editor».
4. Проверить top/bottom clamp и trackpad momentum.

### D. Minimap code blocks

1. Открыть note с несколькими fenced blocks (` ```rust ` / ` ``` `), включая длинный block.
2. В minimap должен быть виден distinct серый nested rectangle на `BG_ROOT`, а не обычные text
   strokes на том же фоне.
3. Surface должен включать opening/body/closing rows даже когда fence markers скрыты Live Preview.

### E. Editor focus/full-block

1. В editor toolbar справа должны быть **book** и сразу после неё bordered diagonal-arrows icon.
2. Альтернативно вызвать `Cmd/Ctrl+Shift+Enter`, **View → Focus Editor** или Spotlight command.
3. После входа видны только top tabs + editor; rail/tree/editor toolbar/status скрыты.
4. Exit icon остаётся справа поверх editor и подсвечивается сиреневым `ACCENT`.
5. Tab switch сохраняет focus; повторный toggle возвращает прежний shell; закрытие последнего file/tab
   сбрасывает focus.
6. Проверить Settings/Spotlight/plugin preview поверх focused editor и macOS traffic-light safe area.

## Известные ограничения

- Нет Rust compile/clippy/test/runtime подтверждения в текущей среде; поэтому статус `PARTIAL`.
- Нет достоверных CPU/FPS numbers для **этой correction build**: улучшения основаны на конкретных
  удалённых hot paths, но их размер должен подтвердить target-host release profile.
- Editor `ListState` всё ещё рендерится `WorkspaceWindow`; GPUI scroll поэтому инвалидирует root.
  Root теперь существенно дешевле, но Nexus-style child-view boundary ещё не внедрена.
- `editor_block::prepare` / `StyledText` shaping остаются viewport-bounded, но cold rows всё ещё
  создают text/highlight/layout work. ShapedLine/direct-canvas optimization не вводилась без
  compile/runtime parity proof.
- Transform preview намеренно bounded существующим preview limit; он не является full-document diff
  viewer.
- Minimap глобально остаётся sampled/cached representation; на экстремально больших документах
  sample cap дискретизирует visual rows.
- Reusable block-focus framework сейчас реализует только `Editor`. Commander/file tree и plugin-host
  targets остаются будущими отдельными slices.

## Что важно следующей итерации

1. Сначала прогнать этот ZIP на target Mac: `just check` + release build + manual matrix A–E выше.
2. Если editor scroll всё ещё заметно выше Nexus/Obsidian, приложить **matched Instruments Time
   Profiler traces**. Если dominant остаются `WorkspaceWindow::render`/text shaping, делать уже
   измеренный `Entity<EditorSurface>` split и bounded shaped-row cache, а не ещё один случайный
   micro-cache.
3. Расширять block focus на plugin-host/Commander только после runtime acceptance Editor target,
   используя тот же single-active transient policy из ADR-0007.
