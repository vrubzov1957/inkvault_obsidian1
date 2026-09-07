# ADR-0007 — Transient workspace block focus mode

**Status:** Accepted for Iteration 18.

## Context

InkVault нужен Zed-подобный режим концентрации, в котором один рабочий модуль временно занимает доступную область окна. Первый target — Editor: остаются верхние tabs и editor, а activity rail/file tree/editor toolbar/status скрываются. В будущем такой же shell mechanism должен быть применим к file-tree/Commander surface и к разрешённым plugin-host surfaces.

Это архитектурное изменение shell composition. Реализовывать его через изменение `sidebar_visible`, status settings или OS fullscreen неправильно: такие варианты либо теряют пользовательские preferences, либо смешивают window-level и module-level semantics.

Исследование актуального Zed (`docs/architecture/inkvault-zed-focus-block-research-v1.md`) показало два раздельных механизма — center-only `ToggleEditorZoom` и общий zoom overlay. Нужный InkVault UX ближе к workspace-surface focus, но намеренно сохраняет tab strip и потому не копирует ни один режим буквально.

## Decision

1. Workspace хранит один transient `WorkspaceBlockFocus` с `Option<WorkspaceBlockTarget>`; первый target — `Editor`.
2. Focus mode не является persisted preference и не записывается в vault/session settings.
3. Повторный toggle того же target очищает focus state и возвращает обычный shell. Когда появятся другие target, активация нового target атомарно заменяет предыдущий.
4. Shell composition, а не target implementation, решает какие surrounding surfaces скрыты. Для `Editor` текущий contract скрывает sidebar/activity rail, tab strip и status bar, но сохраняет editor toolbar с названием/navigation/reading/focus controls.
5. Нормальные user preferences (`sidebar_visible` и будущие shell preferences) не мутируются. После выхода shell возвращается в прежнее состояние.
6. Focused target обязан оставлять доступный exit control. Для Editor кнопка остаётся на том же месте в сохранённом editor toolbar; active state визуально отмечается `ACCENT`.
7. Если backing surface становится невалидным, workspace очищает focus state. Для Editor это исчезновение последнего active editor tab/file; временное отсутствие уже загруженного `Document` во время tab navigation/loading target не инвалидирует. Переключение между editor tabs target не меняет.
8. OS window blur сам по себе не сбрасывает focus mode.
9. Modal/overlay layers продолжают находиться поверх focused block. Focus mode не отключает Settings, Spotlight, notices или plugin transform preview.
10. При входе прекращаются transient pointer states, которые относятся к прежней shell composition (sidebar resize, custom scrollbar/minimap drag); stale context/git-history popup закрываются.
11. Invalid in-place rename не маскируется переключением layout: вход в focus mode сначала пытается корректно завершить rename и отменяется при validation failure.
12. На macOS normal topbar/tabs не рендерятся, но shell оставляет компактный native drag/traffic-light guard strip. Он не перекрывает traffic lights и не меняет `TitlebarOptions::traffic_light_position`.
13. Future file-tree/Commander и plugin-host targets расширяют `WorkspaceBlockTarget` только когда их реальные surfaces существуют. Сейчас не вводится generic render trait и не расширяется plugin ABI/UI capability.
14. Подключение будущего plugin target не отменяет ADR-0006: arbitrary plugin GPUI/DOM UI остаётся неразрешённым до отдельного host-surface decision.

## Why enum/state seam instead of a generic framework now

У проекта есть только один реальный target. Trait с render callbacks, capability registry или plugin-facing API сейчас был бы speculative architecture. Enum + single-active state уже фиксируют долговечные инварианты — exclusive ownership, toggle/restore, invalidation и separation from persisted preferences — и оставляют узкую совместимую точку расширения.

## Consequences

- Editor получает кнопку focus mode и Zed-подобный визуальный active state.
- Focused render не строит sidebar, tab strip и status subtree; editor toolbar остаётся доступным.
- Tab switching из normal shell остаётся обычной editor navigation и не меняет focus mode; в focus mode tabs намеренно скрыты до выхода.
- Закрытие последнего editor tab/file автоматически возвращает shell; переключение на ещё загружаемый tab не сбрасывает focus mode.
- Future targets смогут использовать один workspace policy, но каждый должен явно определить availability/invalidity и shell visibility profile.
- Это не OS fullscreen и не обещание идентичного Zed поведения.

## Validation

Минимальные model tests проверяют toggle/clear state. Real GUI smoke должен проверить: enter/exit, сохранённый editor toolbar и position кнопки, hidden minimap/tabs/sidebar/status, last-tab close, preserved sidebar preference, modal layering, invalid rename, active accent и macOS traffic-light safe area.

## Rollback

Удаление `WorkspaceBlockFocus` и focus control возвращает прежнюю shell composition; vault/document/session formats не меняются, migration данных не требуется.

## Iteration 18 target-host correction: discoverability contract

Target-host testing showed that a feature which exists only as an icon path is not sufficiently
observable when asset rendering or toolbar composition is wrong. The architectural state model is
unchanged, but Editor focus now has multiple routes to the **same** `ToggleEditorFocus` action:

- a bordered diagonal-arrows control immediately after the reading-mode book button;
- `Cmd/Ctrl+Shift+Enter`;
- native **View → Focus Editor**;
- Spotlight command **Toggle editor focus mode**.

These are alternate entry points, not separate focus states. They all call the same transient
workspace toggle and therefore preserve the lifecycle rules above. No persisted setting or plugin
ABI was added.
## Iteration 19 shell-composition amendment

Target-host testing showed that hiding the editor toolbar made focus mode less useful, while retaining
the tab strip consumed space that the requested Zen surface did not need. The state machine and
entry points are unchanged; only the Editor target's shell visibility profile changed:

- editor toolbar is always retained;
- minimap is forcibly not reserved while Editor focus is active, even if its preference is Always;
- normal tabs/topbar are replaced by the smallest safe macOS drag/traffic-light guard;
- the transient scroll-to-top action moved into the editor toolbar, so focus mode no longer needs
  floating body controls.

This amendment still is not OS fullscreen and does not mutate persisted minimap/sidebar/status
preferences.

## Iteration 24 unified-command-row amendment

Iteration 24 removes the separate editor-toolbar/titlebar split. The shell always renders one top
command row containing Back/Forward, Git history, reading mode, the management menu and the focus
exit control. In normal mode an optional tab strip may appear directly below it; in Editor focus
mode that tab strip, sidebar/activity rail, minimap and status bar remain absent. A compact 76 px
native drag/traffic-light region is retained at the macOS leading edge. This is a composition
change only: `WorkspaceBlockFocus` remains transient and no persisted visibility preference is
mutated.

