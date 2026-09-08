# InkVault — Iteration 26 report

**Status: PARTIAL**

Baseline: `inkvault-iteration-25-result.zip` (saved Iteration 25 current). The supplied `it25_test.md` is treated as macOS field/test evidence, not as source code or an alternate baseline.

`PARTIAL` is a verification status rather than an intentional feature stub: the requested source slice is implemented, but this artifact environment is Debian Linux and has no Rust 1.98 toolchain (`cargo`, `rustc`, `rustfmt`, `rustup`), `just`, `cargo-deny`, or macOS/GPUI runtime. Therefore native compiler, Clippy, tests, release build, and macOS interactive acceptance cannot be honestly marked passed here. The user's multi-window sentence was also truncated after “если открываем”; the narrow compatible interpretation implemented here is explicit additional windows for **different vaults**, while the existing single-writer lock continues to reject opening the same vault writable twice.

### Correction pass after host compiler feedback

The first Iteration 26 artifact exposed one real GPUI type error on macOS: the new blank tree interaction root acquires an element id/mouse listener and therefore has type `gpui::Stateful<gpui::Div>`, while `render_tree` still declared `gpui::Div`. The renderer signature now matches the actual element type. No behavior was removed to silence the compiler: the blank-tree double-click target remains stateful and continues to own new-note creation. A dedicated source-audit guard now checks this return-type contract so the same mismatch cannot silently re-enter an artifact when native compilation is unavailable.

This corrected artifact supersedes the earlier Iteration 26 ZIP.

### Follow-up after minimap/selection/Clippy host feedback

This same Iteration 26 was refined again after the next macOS test pass. The follow-up is deliberately narrow: it does not replace the stabilized editor scrollbar or the existing long-document minimap follow window. It changes only the **minimap viewport rectangle extent**, adds a dedicated editor-selection theme role, makes the document popup truly toggle-close through an occluding backdrop, exposes the existing tree context menu from a left-click ellipsis, and rewrites every Rust 1.98 Clippy site reported in `it26_clippy.md` without adding lint suppressions.

The final ZIP produced from this report supersedes both earlier Iteration 26 artifacts.

### Follow-up after `it26_test2.md` host feedback

The same Iteration 26 received one more narrow correction pass. The supplied macOS log shows one stale production helper warning (`editor_scroll_visible_items`) and one test-only Clippy compile error where a selection regression still referenced the old generic `BG_SELECTED` token instead of the new semantic `EDITOR_SELECTION_BG`. Both are fixed directly rather than suppressed. The tree-row ellipsis is now hover-only via GPUI group-hover styling, and the status bar conditionally reports the UTF-8-safe number of selected characters next to the existing document statistics. No scrollbar/minimap authority, vault persistence, Temporary close, or multi-window behavior is changed by this pass.

This artifact supersedes all earlier Iteration 26 ZIPs.

## Что сделано

### 1. Минимапа больше не должна сдвигать редактор после первого кадра

- При `MinimapMode::Auto` решение о резервировании ширины теперь сначала берётся из уже подготовленной `DisplayMap` текущего документа, а не ждёт асинхронно опубликованный raster snapshot.
- `render_editor` подготавливает editor surface/projection **до** вычисления layout с минимапой.
- Асинхронная минимапа остаётся кешированной и не становится источником первой геометрии редактора.

Итоговый контракт: если минимапа для документа должна появиться, её ширина учитывается до первого editor layout, поэтому текст не должен сначала рисоваться шире, а потом прыгать влево.

### 2. Виртуальный Obsidian-title визуально отделён от тела заметки

- Виртуальная первая строка остаётся прокручиваемой и редактируемой частью editor surface.
- Заголовок теперь рисуется `FontWeight::BOLD` во всех состояниях: обычном, с caret и с выделением.
- Существующее безопасное rename/reconcile поведение Iteration 25 не заменялось отдельным filename widget вне editor flow.

### 3. Double-click по пустым областям

- Двойной клик по свободной области справа от tabs создаёт **реальный пустой navigation tab**, не фиктивный файл.
- Пустой tab является first-class flow с `current_file: None`; первая навигация заполняет его без искусственной записи в history.
- Empty tab не сериализуется как fake path в vault session.
- Двойной клик по пустой области дерева создаёт новую заметку в корне vault.
- Tree rows останавливают bubbling mouse events, поэтому double-click по существующему файлу/папке не запускает одновременно создание нового файла.
- Свободная tab-area намеренно больше не является macOS native drag zone: иначе системный titlebar может перехватить double-click как window zoom.

### 4. Меню `…` в верхней панели

- Document menu теперь привязано **ниже** fixed top command bar, а не к точной Y-координате клика внутри кнопки.
- После этого popup дополнительно clamp-ится по фактическому viewport окна по X и Y.
- Меню не должно перекрывать собственную кнопку и не должно уходить за правую/нижнюю границу.

### 5. Стабилизирован scrollbar редактора

- Высота и прогресс thumb больше не вычисляются из `bounds_for_item` materialized rows.
- Эти GPUI bounds могут меняться, когда selection/caret заставляет текущие строки re-shape/re-measure; именно это делало thumb мерцающим и меняющим высоту.
- Scrollbar использует стабильные source-line units, logical list offset и номинальную editor metric.
- `bounds_for_item` оставлен только там, где реально требуется локальное преобразование координаты drag → target.
- Короткий документ должен детерминированно не иметь scrollbar, а длинный — сохранять постоянную геометрию thumb на одной revision/viewport/font configuration.

### 6. Закрытие Temporary mirror через Save / Don’t Save / Cancel

Добавлен app-owned центрированный modal поверх всего workspace.

Поведение:

- Если mirror уже `Synced` и в открытом документе нет ещё не записанных локальных правок — удаление зеркала может завершиться сразу.
- Если состояние `Dirty`, `Conflict`, `Unsourced` либо есть live edits, открывается modal:
  - **Save** — сначала гарантирует durable private mirror; затем экспортирует во внешний source; только после успешного export удаляет mirror entry.
  - Если у `Unsourced` note нет external source, **Save** открывает native Save As. Cancel выбора пути, ошибка записи или ошибка export оставляют заметку открытой и mirror сохранённым.
  - **Don’t Save** — удаляет только private mirror/metadata relationship; внешний original не трогается.
  - **Cancel** — закрывает modal и ничего не удаляет.
- Если private mirror write уже in-flight, `Don’t Save` ждёт завершения writer, а затем discard-ит mirror, чтобы background save не воскресил уже закрытую запись.
- После фактического удаления note немедленно отсоединяется от tabs/navigation/document/save maps, затем запускается reconcile дерева.
- Live editor dirty state учитывается поверх persisted external status, поэтому устаревший `Synced` не может обойти modal.

Визуально Temporary affordance изменён:

- status dot уменьшен до 6 px;
- hover target оставлен достаточно большим для мыши;
- `×` увеличен и всегда использует нейтральный серый `ICON_MUTED`, независимо от красного/зелёного/серого status.

### 7. Temporary vault больше не блокирует обычное переключение из-за external sync state

- Сообщение `Vault switch blocked by unresolved note state` теперь относится только к обычному vault.
- Для managed Temporary vault переключение зависит от durability **private mirror**, а не от того, экспортирован ли original.
- `Conflict/Missing` private mirror может быть безопасно rebase/recreate из текущего in-memory документа, потому что это внутренний InkVault cache, а не пользовательский external source.
- External export полностью отделён от vault switching.
- Если именно локальную private-копию физически невозможно записать, switch может остановиться только как fail-closed защита от потери данных; обычный external unresolved status больше не является блокером.

### 8. Быстрый возврат между vaults

Чтобы не повторять тяжёлый synchronous tree scan при каждом возврате в уже открывавшийся vault:

- добавлен process-local bounded warm-tree cache на последние 4 vault;
- при switch текущий `VaultTreeSnapshot` сохраняется в cache;
- при возврате cached snapshot может быть использован для первого frame;
- сразу после создания workspace watcher выполняет eager background `full_reconcile`, поэтому warm snapshot — только latency hint, а не filesystem truth;
- cold open и `clear_cache` по-прежнему делают нормальный scan;
- существующий `index.sqlite` остаётся derived on-disk search cache и не дублируется новой persistent системой.

### 9. Vault manager: `…` menu

Для каждого recent vault добавлено контекстное меню:

- **Open in New Window**;
- **Reveal in File Manager** — Finder на macOS, системный file manager на других платформах через GPUI `reveal_path`;
- **Remove from list** — удаляет только launcher history / `last_vault` selection, но никогда не удаляет папку vault с диска.

Popup также clamp-ится к viewport manager window.

### 10. Поддержка нескольких окон без разрушения fullscreen state

- Bootstrap разделён на primary и auxiliary window roles.
- Primary window по-прежнему читает/записывает system-only native fullscreen state из Iteration 25.
- Auxiliary window создаётся обычным `Windowed` и **не** читает и **не** перезаписывает main-window fullscreen state.
- Разные vault могут быть открыты одновременно через Vault manager → Open in New Window.
- Существующий `VaultInstanceLock` сохраняет single-writer invariant и не позволяет двум writable окнам одновременно владеть одним и тем же vault.
- Ordinary vault switch в существующем окне остаётся same-window, поэтому multi-window не меняет привычную навигацию молча.

### 11. Per-vault theme в нескольких окнах

Iteration 25 сделал presentation/theme vault-owned. С multi-window одного app-global active theme стало недостаточно.

- Workspace/Landing/Settings перед render разрешают semantic color tokens из **своего** `ThemeSelection`.
- Получение активного имени темы также принимает explicit selection.
- Minimap захватывает palette до deferred canvas paint, чтобы другое окно не могло изменить глобальные compatibility tokens между render и paint.
- Settings live preview оставлен app-shared намеренно — это существующий preview contract; после commit/rollback каждый workspace снова рисует собственную vault selection.

### 12. Исправлены warning/Clippy/source-audit проблемы из `it25_test.md`

В field log были четыре `dead_code` warning:

- `WorkspaceBlockFocus::active`;
- `EditorViewState::projection_with_reveal`;
- `editor_block::prepare`;
- `file_tree::visible_rows`.

Они являются test helpers и теперь компилируются только под `#[cfg(test)]`.

Все шесть указанных Rust 1.98 `clippy::manual_pattern_char_comparison` заменены на pattern-array APIs (`find`, `trim_*_matches`). Это сделано в:

- `crates/markdown-cleanup/src/lib.rs`;
- `crates/core/src/display_map/builder.rs`;
- `crates/core/src/document/editor_adapter.rs`;
- `crates/core/src/external_workspace.rs`.

Также:

- `just clippy` теперь использует тот же строгий контракт `--workspace --all-targets --all-features --locked -- -D warnings`;
- macOS release workflow использует тот же all-features Clippy gate;
- source audit больше не требует отсутствия локального ignored `target/` после `cargo test`; он проверяет, что `target/` ignored и не tracked;
- старые brittle checks sidebar/focus переписаны на фактические behavioral invariants;
- Iteration 23 manual release policy приведена в соответствие с workflow: macOS workflow — `workflow_dispatch`, `cargo packager --config packager.json --release`; добавлен manual Linux/Windows portable validation workflow.

Транзитивные future-incompatibility notices для `block 0.1.6` и `proc-macro-error2 2.0.1`, которые видны в field log, намеренно **не** маскировались случайным dependency upgrade в этой UI/state итерации.

### 13. Стабилизирована именно высота viewport-подсветки минимапы

- Существующее позиционирование верхней границы через локально измеренную геометрию GPUI сохранено: это не меняет уже корректный top-position и sticky drift длинного документа.
- Убрана зависимость **нижней границы/высоты** прямоугольника от последнего materialized `bounds_for_item`. Selection/caret repaint больше не должен менять extent только потому, что виртуализированные строки были reshaped/re-measured.
- Высота теперь берётся из тех же стабильных source-document units, что и editor scrollbar, и преобразуется в visual minimap rows через `MinimapSnapshot::source_visual_starts`.
- Добавлен чистый regression test на source-unit → visual-span mapping. Никакого `measure_all()` и второй scroll-authority не введено.

### 14. Отдельный цвет выделения текста в теме

- Добавлен semantic token `editor.selection.background`, отдельный от generic `element.selected` дерева/tabs/controls.
- **InkVault Classic Dark** использует требуемый `#313F5CFF`.
- InkVault Light использует `#D4E1F5FF`, Aurora Night — `#344A68FF`, Aurora Day — `#CFDDF2FF`.
- Selection background применяется поверх syntax/text coloring, поэтому выделенный код не теряется на фоне code block.
- Сохранение следует существующей архитектуре тем: raw palette остаётся app-owned theme file, а vault уже сохраняет `ThemeSelection`. Поэтому новый selection token автоматически является частью выбранной для vault темы без дублирования всех цветов в metadata. Старые partial themes, где нового ключа нет, получают matching built-in fallback.

### 15. Повторный клик по document `…` закрывает popup

- Context menu теперь имеет собственный full-workspace occluding backdrop.
- Клик вне panel сначала закрывает popup и не проваливается в underlying control.
- Поэтому клик по тому же месту, где находится top-right ellipsis, когда меню уже открыто, закрывает его вместо последовательности `close → underlying click → reopen`.
- Существующие below-trigger anchor и viewport clamp сохранены.

### 16. `…` в каждой строке дерева

- В правой action-zone строки добавлена компактная ellipsis icon.
- Finder-style цветной label-dot остаётся рядом; если label нет, ellipsis всё равно занимает тот же action slot.
- Left mouse down останавливает bubbling и вызывает тот же `open_tree_context_menu`, что right-click: rename commit, selected-node sync и сами menu actions не дублируются второй реализацией.

### 17. Исправлен новый Rust 1.98 Clippy feedback из `it26_clippy.md`

Исправлены все 13 диагностик, которые были показаны host Clippy до остановки сборки:

- `field_reassign_with_default` для `VaultPresentationSettings` → struct update initializer;
- `collapsible_if` в create-parent expansion, rename Backspace/Delete и manual-order path rewrite → let-chain/combined conditions;
- три `needless_borrow` для `current.block()` / `target.block()`;
- три `eq_op` для `rems(16.0 / 16.0)` → `rems(1.0)`;
- `clone_on_copy` для `HighlightStyle`;
- test-only восьмиаргументный `projection_with_reveal` удалён, tests используют уже существующий language-aware `projection_for_language`.

Новых `#[allow(clippy::...)]` для этих замечаний не добавлялось.

### 18. Исправлены warning и test-Clippy из `it26_test2.md`

- Полностью удалён больше не используемый `WorkspaceWindow::editor_scroll_visible_items`. После перехода Iteration 26 на стабильные source-unit scrollbar metrics этот measured-row helper стал dead code и не должен оставаться как альтернативная скрытая authority.
- Regression `search_background_is_composed_under_selection` теперь сравнивает selection background с `EDITOR_SELECTION_BG`, а не с устаревшим generic `BG_SELECTED`. Это одновременно чинит `E0425` в test target и проверяет именно новый theme contract.
- Линт-атрибуты для маскировки этих двух проблем не добавлялись.

### 19. `…` в дереве показывается только на hover строки

- Action slot сохраняет постоянную ширину, поэтому название файла и цветная метка не прыгают при появлении кнопки.
- Сам `…` по умолчанию `invisible`, а видимость включается `group_hover` от конкретной tree row.
- Не добавлен отдельный per-row hover state в `WorkspaceWindow`: визуальный hover остаётся локальным GPUI style state и не вызывает лишний model/session churn.
- Left-click по появившейся кнопке по-прежнему вызывает ровно тот же `open_tree_context_menu`, что и right-click.

### 20. Счётчик выделенных символов в status bar

- При непустом editor selection справа показывается `Selected: N` рядом с текущими `Words / Characters`.
- Счётчик нормализует прямое и reverse-selection и считает Unicode scalar characters, а не UTF-8 bytes.
- Пустое selection/caret без диапазона не добавляет отдельный status item и не оставляет лишний gap.
- Полный source snapshot и document statistics продолжают использовать существующий revision cache; при drag-selection пересчитывается только выбранный slice.
- Добавлен UTF-8 regression с emoji и кириллицей.

## Изменённые / новые файлы

- `.github/workflows/manual-packages.yml` → manual Linux/Windows portable validation workflow.
- `.github/workflows/release-macos.yml` → manual-only release validation, explicit packager config, strict all-features Clippy.
- `Justfile` → strict Clippy command aligned with the user’s macOS gate.
- `crates/app/src/bootstrap.rs` → primary/auxiliary window roles, bounded warm-tree cache, eager reconcile marker; follow-up also uses idiomatic struct-update initialization required by Rust 1.98 Clippy.
- `crates/app/src/models/app_model.rs` → test-only accessor no longer produces production dead-code warning.
- `crates/app/src/models/editor_view_state.rs` → test-only projection wrapper removed in the follow-up; tests call the existing language-aware projection API directly.
- `crates/app/src/models/vault_model.rs` → empty tabs are real optional-file navigation flows; session/navigation logic adapted safely.
- `crates/app/src/theme/model.rs` → new `editor.selection.background` refinement/fallback field, including Classic `#313F5CFF`.
- `crates/app/src/theme/mod.rs` → resolve semantic theme tokens/name against explicit per-vault selection; new `EditorSelectionBackground` role.
- `crates/app/src/ui/shell.rs` → centralized editor-selection theme token for editor painting.
- `crates/app/src/ui/editor_block.rs` → test-only preparation helper; text selection paints the dedicated editor-selection background without replacing syntax foregrounds; follow-up regression now asserts `EDITOR_SELECTION_BG` rather than the obsolete generic token.
- `crates/app/src/ui/file_tree.rs` → test-only visible-row helper.
- `crates/app/src/ui/minimap.rs` → palette captured before deferred paint for multi-window isolation; follow-up adds stable source-unit → visual-row viewport-span conversion and regression test.
- `crates/app/src/ui/window.rs` → minimap pre-reserve, bold title, empty-area double clicks, stable scrollbar, Temporary close transaction/modal, Temporary switch semantics, Vault manager popup/new window, per-vault rendering; correction passes fix the `render_tree` GPUI `Stateful<Div>` type, stabilize only minimap highlight extent, add popup backdrop/toggle-close and tree ellipsis, apply host Clippy rewrites, make the tree ellipsis hover-only, remove the obsolete measured-row scrollbar helper, and add selected-character status output.
- `crates/app/assets/themes/inkvault-classic.json` → explicit editor selection colors; Classic Dark is `#313F5CFF`.
- `crates/app/assets/themes/inkvault-aurora.json` → palette-compatible editor selection colors for both Aurora variants.
- `crates/core/src/display_map/builder.rs` → Rust 1.98 pattern-array Clippy cleanup.
- `crates/core/src/document/editor_adapter.rs` → Rust 1.98 pattern-array Clippy cleanup.
- `crates/core/src/external_workspace.rs` → Rust 1.98 pattern-array Clippy cleanup.
- `crates/core/src/session.rs` → safe recent-vault `forget_vault` operation + regression test.
- `crates/markdown-cleanup/src/lib.rs` → Rust 1.98 pattern-array Clippy cleanup.
- `docs/adr/0015-opt-in-multi-window-vaults.md` → accepted narrow multi-window ownership/single-writer/fullscreen decision.
- `docs/adr/README.md` → ADR-0015 index entry.
- `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` → Iteration 26 persistence/window/Temporary/warm-cache constraints plus minimap-extent, popup-occlusion and selection-theme invariants.
- `docs/architecture/inkvault-iteration-26-close-scroll-window-research.md` → implementation research/spike notes, failure-mode analysis and host follow-up rationale.
- `docs/build/verification.md` → Iteration 26 native verification/smoke instructions added at the front.
- `scripts/source-audit.sh` → audit rules updated for real build workflow and Iteration 26 behavioral guards, including the GPUI stateful tree-surface, stable minimap highlight, dedicated selection token, popup backdrop, hover-only tree ellipsis, selected-character status and both `it26_test2.md` host-regression guards.
- `docs/iteration_reports/inkvault-iteration-26-report.md` → этот отчёт.

`Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` и `deny.toml` не изменены относительно Iteration 25; новых dependencies нет.

## Важные архитектурные решения

1. **Empty tab ≠ temporary file.** Пустой tab — navigation flow без `FileId`; файл создаётся только явной командой create.
2. **Temporary mirror — durable editing authority; original — отдельный export boundary.** Vault switching обязан сохранять зеркало, но не обязан экспортировать external source.
3. **Close Temporary note — транзакция.** Mirror удаляется только после успешного выбранного пользователем завершения Save/Discard; Cancel/ошибка не уничтожают единственную durable copy.
4. **Warm tree — только hint.** Cache ограничен четырьмя vault, process-local и всегда проверяется eager reconcile после первого frame.
5. **Multi-window opt-in.** Новое окно открывается только явным действием. Primary и auxiliary имеют разную system-window-state authority.
6. **Один writable owner на vault.** Существующий vault lock не ослаблен ради multi-window.
7. **Vault-owned presentation должен быть window-resolved.** Global theme registry остаётся каталогом/preview boundary, но committed workspace colors выбираются по theme selection конкретного vault.
8. **Scrollbar geometry не должна зависеть от virtualization churn.** Materialized row bounds не являются authoritative source для постоянной высоты thumb.
9. **Minimap highlight position и extent имеют разную authority.** Top может пользоваться measured local geometry; height — только stable source units → minimap visual prefix, чтобы selection repaint не менял размер.
10. **Selection color — semantic editor theme role.** Vault хранит выбор темы, а не копию raw palette; новый token разрешается из выбранной темы так же, как остальные цвета.
11. **Popup backdrop — часть input ownership.** Outside/repeat-trigger click закрывает menu и не должен одновременно активировать underlying workspace.
12. **Tree right-click и ellipsis не расходятся.** Оба входят в один `open_tree_context_menu`, а не поддерживают две реализации действий.

Подробности multi-window решения: `docs/adr/0015-opt-in-multi-window-vaults.md`.

## Checks

| Команда / проверка | Статус | Результат / причина |
|---|---|---|
| `bash -n` для всех `*.sh` | passed | 4 shell-файла синтаксически валидны |
| Python parse всех repo `*.toml` / `*.json` | passed | TOML: 13, JSON: 4 |
| PyYAML parse `.github/workflows/*.{yml,yaml}` | passed | 4 workflow-файла |
| `python3 -m py_compile scripts/package_portable.py` + `--help` | passed | helper загружается/парсится |
| auxiliary Rust lexical delimiter scan follow-up-файлов | passed | `PASS=8`; сканированы Rust-файлы, изменённые именно последним follow-up; это только sanity check, **не** Rust compiler |
| `cmp Cargo.toml/Cargo.lock/rust-toolchain.toml/deny.toml` с Iteration 25 | passed | foundation/dependency pins unchanged |
| `bash ./scripts/source-audit.sh` | passed | `PASS=474 FAIL=0` |
| source audit с локальным ignored `target/` | passed | audit policy остаётся устойчивой к локальному Cargo output; generated target не входит в deliverable |
| `unzip -t inkvault-iteration-26-result.zip` | passed | `No errors detected in compressed data` |
| source audit на распакованном финальном ZIP | passed | `PASS=477 FAIL=0`; behavioural guards проверены повторно именно в deliverable |
| artifact hygiene scan | passed | нет generated `target`/root `build`/`dist`/`node_modules`, caches, `.git`, sqlite/log/secret-like файлов; `docs/build` сохранён как source documentation |
| host compiler feedback from first Iteration 26 artifact | fixed-in-source | `render_tree`: declared `gpui::Div`, returned `gpui::Stateful<gpui::Div>` after adding blank-surface id/mouse listener; signature corrected and audit guard added |
| `cargo fmt --all --check` | **not-run** | `cargo/rustfmt` отсутствуют в Debian artifact environment |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **not-run** | Rust toolchain отсутствует; source-side diagnostics из `it25_test.md` и нового `it26_clippy.md` исправлены, но compiler confirmation нужен на macOS |
| `cargo test --workspace --locked` | **not-run** | Rust toolchain отсутствует |
| `cargo deny check` | **not-run** | `cargo-deny` отсутствует |
| `cargo build --workspace --release --locked` | **not-run** | Rust toolchain отсутствует |
| `just check` / `just build-release` | **not-run** | `just` и Rust toolchain отсутствуют |
| macOS GPUI interactive smoke | **not-run** | текущая среда Linux без Cocoa/native fullscreen/Finder runtime |

### Входной macOS test evidence

`it25_test.md` показал:

- 4 production `dead_code` warnings;
- 6 Rust 1.98 Clippy `manual_pattern_char_comparison` diagnostics, которые ломали `-D warnings`;
- source audit `PASS=449 FAIL=6`, включая ложный FAIL из-за созданного `target/` и устаревшие structural assertions;
- transitive future-incompatibility notices `block 0.1.6` и `proc-macro-error2 2.0.1`.

Iteration 26 адресует первые три группы на source/audit уровне. Future-incompatibility notices оставлены отдельным dependency-upstream verification debt до просмотра `cargo report future-incompatibilities` на нативной машине.

Следующий `it26_clippy.md` показал ещё 13 Rust 1.98 `-D warnings` диагностик: `field_reassign_with_default`, четыре `collapsible_if`, три `needless_borrow`, три `eq_op`, `clone_on_copy` и test-only `too_many_arguments`. Все перечисленные sites переписаны в follow-up source pass; новые lint suppressions для них не добавлены. Нативный повторный Clippy остаётся обязательным acceptance gate, поскольку Rust toolchain в artifact environment отсутствует.

`it26_test2.md` затем показал ещё два конкретных остатка: production `dead_code` для уже ненужного `editor_scroll_visible_items` и test-target `E0425` из-за старого `BG_SELECTED` в selection regression. Helper удалён, а test переведён на `EDITOR_SELECTION_BG`; source audit теперь отдельно запрещает возврат обоих состояний.

## Точные команды build / run / verify

На macOS из корня **распакованного Iteration 26 artifact**:

```bash
rustup toolchain install 1.98.0 --profile minimal --component rustfmt --component clippy
rustup default 1.98.0

bash ./scripts/source-audit.sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
cargo build --workspace --release --locked

just check
just build-release
just dev /absolute/path/to/disposable-vault
```

Если Cargo снова сообщает future incompatibilities:

```bash
cargo report future-incompatibilities --id 1
```

Release validation остаётся manual:

```bash
just package-macos
```

## Manual verify на macOS

0. **Compiler regression:** `cargo check --workspace --all-features --locked` must pass the previous `render_tree` `Div`/`Stateful<Div>` site before proceeding to UI smoke.
1. **Minimap first frame:** открыть длинную заметку при `Auto`/`Always`; текст с первого кадра должен иметь финальную ширину и не прыгать влево после появления raster minimap. Повторить при switch назад в warm-cached vault.
2. **Virtual title:** заголовок визуально жирный, скроллится с документом; caret/selection/rename продолжают работать, длинное UTF-8 имя не режется и note открывается после switch.
3. **Double-click:** дважды кликнуть по blank справа от tabs → появляется `New tab` без создания файла; выбрать note → он заполняет этот tab. Двойной клик по blank tree → один новый root note; double-click по row не создаёт лишний файл.
4. **Document `…`:** открыть меню у правого верхнего края и на минимальном размере окна; popup начинается ниже кнопки и остаётся внутри viewport. Не закрывая меню, снова нажать в область той же кнопки `…`: popup должен закрыться и не открыться заново. Outside click также закрывает menu без срабатывания underlying control.
5. **Scrollbar:** короткая note не показывает transient thumb при click/caret. На длинной note выделять мышью вверх/вниз, менять caret, скроллить top→middle→bottom: thumb не моргает и не меняет случайно высоту.
6. **Minimap viewport highlight:** на длинной note начать/продолжать selection, не двигая viewport — высота подсветки минимапы остаётся постоянной. Затем тащить selection за верх/низ editor viewport: top-position и существующий sticky drift минимапы продолжают двигаться как раньше, но rectangle extent не мигает и не меняется от re-shape materialized rows.
7. **Editor selection theme:** в Classic Dark выделение текста в prose, fenced code и whole-document code имеет фон `#313F5C`; syntax foreground остаётся читаемым. Проверить Classic Light и Aurora. Переключить два vault с разными выбранными темами: selection color должен с первого frame следовать теме конкретного vault. Старый partial custom theme без нового token должен безопасно получить fallback.
8. **Tree ellipsis:** без hover на строке `…` визуально отсутствует, но action slot не должен сдвигать имя/label-dot. Навести мышь на строку → `…` появляется; увести → исчезает. Left-click открывает то же menu/action set, что right-click; строка становится selected, event не запускает open/drag/create. Finder-style label dot остаётся рядом и не исчезает при наличии метки.
8a. **Selection counter:** выделить ASCII, кириллицу и emoji в обе стороны drag-selection. Status bar должен добавлять `Selected: N` рядом с `Words / Characters`, считать символы, а не UTF-8 bytes; после collapse selection item должен исчезнуть без лишнего пустого gap.
9. **Temporary dirty close, sourced:** изменить external note и нажать gray hover `×`. Проверить Save → original обновлён, затем mirror закрыт; Don’t Save → original не меняется, mirror закрыт; Cancel → note остаётся.
10. **Temporary unsourced:** Save открывает Save As. Cancel file picker и ошибка target должны оставить note/mirror. Только успешная запись должна позволить закрытие.
11. **Temporary in-flight save:** быстро изменить note и сразу Don’t Save; после background writer mirror не должен появиться снова.
12. **Temporary switch:** с dirty/conflict external state переключиться в обычный vault — без `Vault switch blocked by unresolved note state`; private mirror сохраняется, external original не экспортируется сам. Вернуться назад — first frame использует warm snapshot, затем изменения файлов, сделанные пока vault был неактивен, должны быстро появиться после eager reconcile.
13. **Vault manager:** `…` → Reveal открывает Finder, Remove from list убирает только запись launcher history и не удаляет папку, Open in New Window открывает другой vault во втором окне.
14. **Multi-window presentation:** открыть два разных vault с разными theme/fonts/sidebar settings. Окна не должны перетягивать committed theme друг у друга. Закрытие auxiliary window не должно менять сохранённый native fullscreen primary window. Попытка открыть тот же vault вторым writable окном должна fail-closed на существующем lock.
15. **Native fullscreen regression:** primary fullscreen → quit/reopen остаётся fullscreen; auxiliary window не должен становиться владельцем этого system state.
16. **Regression gate:** выполнить `just check`; warning/Clippy diagnostics из `it25_test.md`, все 13 sites из `it26_clippy.md`, а также dead helper / stale selection token из `it26_test2.md` должны отсутствовать.

## Известные ограничения

- Нативный Rust compile/borrow/type check **исправленного** Iteration 26 artifact не выполнен в artifact environment; конкретный host-reported `render_tree` type mismatch исправлен, но lexer/static audit не заменяет повторный `cargo check/clippy/test/build`.
- macOS fullscreen, Finder reveal, native Save As, multi-window GPUI behavior и modal z-order требуют реального Cocoa smoke.
- Пользовательский пункт про multi-window был оборван. Реализован наиболее узкий безопасный контракт: явное второе окно для другого vault. Same-vault concurrent writable window намеренно не разрешён.
- Warm-tree cache ускоряет только повторное переключение внутри текущего процесса. Cold app launch по-прежнему строит tree из filesystem. Warm first frame может кратко отражать предыдущий snapshot, если vault изменили вне InkVault пока он был неактивен; eager background reconcile должен сразу заменить его актуальным tree.
- Переключение Temporary vault больше не блокируется external sync conflict, однако реальная невозможность записать **единственную private durable mirror copy** всё ещё fail-closed. Это защита данных, а не external-save policy.
- `block 0.1.6` / `proc-macro-error2 2.0.1` future-incompatibility warnings остаются до отдельного review upstream dependency graph; dependency pins в этой итерации не менялись.
- Per-window themes используют совместимый с текущей архитектурой semantic-token seam поверх app-global registry. Если profiling/native acceptance обнаружит deferred-paint leakage в других surfaces помимо minimap, следующий шаг — сделать theme tokens window-local на уровне GPUI theme context, а не расширять список локальных workaround.

## Что важно следующей итерации

1. Первым делом прогнать exact artifact на macOS: `just check && just build-release`.
2. Если compiler найдёт borrow/type/API проблемы, исправлять их узко без пересмотра Temporary transaction или multi-window ownership contract.
3. Особое acceptance-внимание: minimap viewport highlight при drag-selection, selection color в code/prose, повторный `…` toggle-close, hover-only tree ellipsis без layout jump, UTF-8 `Selected: N`, Save/Don’t Save/Cancel при in-flight mirror write, warm-switch reconcile и независимые themes двух окон.
4. После compiler green отдельно снять `cargo report future-incompatibilities --id 1` и решить, требуется ли безопасное обновление транзитивных зависимостей.
5. Если нужно расширить multi-window дальше (например, отдельное окно той же note/vault или OS open-event routing), сначала уточнить ожидаемый ownership/write contract — текущий same-vault single-writer invariant намеренно сохранён.
