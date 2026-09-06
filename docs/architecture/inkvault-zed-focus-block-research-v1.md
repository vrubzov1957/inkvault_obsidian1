# InkVault — research note: Zed-style focused workspace blocks v1

**Date:** 2026-09-06  
**Scope:** уточнить поведение Zed перед реализацией «full-screen блока» в InkVault. Это исследование не переносит код Zed и не меняет выбранный GPUI 0.2.2 dependency; оно фиксирует UX/state-machine ориентиры.

## Источники

Первичный источник — актуальный `main` Zed на дату исследования:

- `crates/workspace/src/workspace.rs`: https://raw.githubusercontent.com/zed-industries/zed/main/crates/workspace/src/workspace.rs
- GPUI `List`, использованный отдельно для scroll/performance сверки: https://raw.githubusercontent.com/zed-industries/zed/main/crates/gpui/src/elements/list.rs

Проверялись определения `ToggleZoom` / `ToggleEditorZoom`, `toggle_editor_zoom`, очистка `maximized_pane`, render zoom overlay и тесты zoom/focus lifecycle.

## Что фактически делает Zed

Zed различает **два механизма**, которые визуально легко принять за один:

1. `ToggleEditorZoom` максимизирует активный editor pane **внутри center area**. Остальные editor split panes скрываются, но docks/panels остаются. Повторный toggle на том же pane восстанавливает layout.
2. `ToggleZoom` — более общий zoom активного pane/panel. В render он представлен отдельным absolute `inset_0` occluding surface поверх workspace content. Это ближе к «занять весь рабочий блок окна», чем `ToggleEditorZoom`.

Следовательно, требуемый InkVault UX **не является буквальной копией `ToggleEditorZoom`**: по заданию должны исчезать file tree/activity rail/editor toolbar/status, но оставаться верхние tabs. Это намеренно отдельная shell-composition policy.

## Lifecycle/edge cases, которые полезно перенять

- Повторный toggle того же target восстанавливает обычный layout.
- Перед переключением режима уже активный несовместимый zoom сбрасывается, а не наслаивается.
- Если maximized target удалён, Zed очищает stale state.
- Для center-pane maximize переход на другой center pane очищает старое maximized состояние, чтобы UI не ссылался на неактивную поверхность.
- Для panel zoom потеря фокуса **всего окна** не считается причиной сброса режима; lifecycle привязан к workspace surface, а не к OS window activation.
- Modal/notification layers находятся поверх workspace/zoomed content, а не «исчезают» вместе с обычным shell.

## Перенос решения в InkVault

Для текущего продукта target — не конкретный Markdown document и не tab, а **модуль Editor**. Поэтому:

- переключение между editor tabs не выводит из focus mode;
- закрытие последнего editor tab/file делает target невалидным и очищает focus mode;
- состояние временное и не сохраняется в settings/session;
- sidebar/status preferences не мутируются: при выходе возвращается именно пользовательская конфигурация;
- верхняя tab strip остаётся видимой согласно product requirement;
- обычный editor toolbar скрывается, поэтому exit-control должен оставаться доступным непосредственно на editor surface;
- на macOS остаётся прозрачный отступ под traffic lights, но normal left chrome не возвращается;
- modal surfaces (Settings, plugin transform preview, Spotlight, notices) продолжают композироваться выше editor focus surface.

## Target model для будущих модулей

На текущем этапе достаточно enum/state seam:

`WorkspaceBlockFocus = Option<WorkspaceBlockTarget>`

с первым target `Editor`. Не вводится преждевременный trait/plugin UI protocol. Когда появятся реальные поверхности File Tree/Commander и plugin-host windows, они смогут добавить target identity и собственную validity policy, а workspace shell останется владельцем правила «не более одного focused block».

Для plugin surfaces это **не** означает автоматическое разрешение arbitrary plugin GPUI/DOM UI; будущий target подключается только после отдельного host-surface contract.

## Edge-case matrix для Editor slice

| Событие | Ожидаемое поведение |
|---|---|
| Toggle при открытом editor | Вход в focus mode |
| Toggle повторно | Возврат обычного shell без изменения saved preferences |
| Переключение tab | Focus mode остаётся: target всё ещё `Editor` |
| Закрыт последний editor tab/file | Focus state очищается |
| Активен invalid rename | Вход блокируется, пока rename не может быть корректно завершён |
| Открывается modal/preview/settings | Modal остаётся над focused editor |
| OS window blur/focus | Focus mode не сбрасывается |
| Активный minimap drag/scrollbar drag | При переключении focus transient drag state очищается |
| macOS traffic lights | Tab content не заезжает под системную область |

## Вывод

Архитектурно правильная модель для InkVault — **transient workspace block focus**, а не изменение sidebar settings и не OS fullscreen. Она повторяет полезные lifecycle-инварианты Zed, но shell visibility profile намеренно соответствует UX InkVault: `tabs + focused block`.

## Target-host correction: action discoverability

The first implementation exposed the Editor target through the intended toolbar slot, but the
target-host build did not show a usable control. The corrected slice keeps the Zed-like icon next
to reading mode and also exposes one canonical `ToggleEditorFocus` action through keyboard,
Spotlight and the native View menu. This does not change Zed-derived lifecycle semantics; it makes
the InkVault action testable and recoverable even if one visual affordance regresses.
