# InkVault — UI shell profiles: согласованный архитектурный supplement v2

Дата: 2026-10-14  
Статус: основной фича-документ для планирования; реализация в этом документе не выполняется.

## Changelog относительно v1

### Оставлено

- Профиль является **неразрушающим overlay** над обычными настройками. Он вычисляет effective shell и не перезаписывает свободные пользовательские значения.
- Выбор профиля хранится per vault в `VaultPresentationSettings`/`.inkvault/vault.json` и применяется до первого кадра при cold open и при смене vault.
- Вводится чистый resolver в существующем core-крейте, единый путь изменения настроек и единая проверка фиксации для Settings, меню, команд и программных открытий.
- В MVP только три встроенных профиля: `Standard`, `Code` (нейтральное название Sublime-подобного режима) и `Notes` (Simplenote-подобный режим). Пользовательских JSON-профилей и нового крейта нет.
- Профиль не меняет read-only, reading mode, tab-lock, тему, шрифты, права редактирования или keymap.
- При смене профиля сохраняются документ, undo/redo и позиция чтения через существующий scroll-anchor/width invalidation контракт.
- Схема vault не повышается: поле optional. Для неизвестного имени сохраняется исходная строка, а effective-профиль становится `Standard`.

### Изменено

- В Notes нижний статус-бар **полностью скрывается**. Обязательными остаются только видимые/клавиатурные пути выхода из профиля и Settings, новая заметка, навигация и независимые notices об ошибках/конфликтах. Полное command-покрытие всех скрытых функций больше не является условием выпуска: исходное требование прямо допускает осознанное ограничение доступа.
- В модель добавлены `SidebarActionsVisible`, `sidebar_follow_active_file`, отдельные сортировки tree/flat, `spellcheck` и `spelling_autocorrect_popup` как мягкие профильные defaults, а также видимый `AppMenu`/`⋯` для Settings и смены профиля.
- Flat-lock уточнён: профиль фиксирует **представление файлового списка** (`Tree` или `FlatFiles`), но не запрещает временные sidebar surfaces. В Code Git может открыться временно и после закрытия возвращает Flat. В Notes Git доступен только после выхода в Standard, если это не будет отдельно изменено продуктовым решением.
- Unknown enum заменён на persisted raw id + runtime parsing. `#[serde(other)]` как единственный способ совместимости не используется: unit-вариант не может восстановить и повторно записать неизвестную строку.
- Существующая `persist_vault_presentation` сохраняет theme/fonts/sidebar/focus как и раньше; профиль изменяется только явным действием. Effective sidebar visibility не записывается вместо базового значения.
- Atomic replace больше не называется решением конкурентной записи. Для app settings нужен отдельный последовательный writer/patch контракт; если он не входит в первую итерацию, это явно остаётся риском, а не «решённой eventual consistency».
- Сохранённый editor focus описан как отдельный источник композиции. Он имеет приоритет над профилем, но не должен незаметно ломать переходы; для cold open добавлены acceptance-сценарии.
- Внешний раздел по Wasmtime скорректирован: `Cargo.lock` содержит 48.0.5, а перечисленные advisory исправлены в ветке 48.x начиная с 48.0.3/48.0.4. Это не заменяет полный security audit и не относится к архитектуре shell.

### Почему

Review подтвердил сильные архитектурные решения v1, но показал четыре фактических расхождения с исходным UX: скрытая нижняя панель Notes, мягкие настройки проверки текста, отдельный sidebar toolbar/follow и доступный Git. Также были исправлены обещания, которые текущий код не гарантирует: round-trip неизвестного enum, конкурентная запись и «неперсистентный» focus.

### Что всё ещё требует отдельного supplement/spike

1. Координация записи `settings.json` между несколькими окнами и процессами: shared lock или документированный last-writer-wins.
2. Product decision по сроку действия мягких spellcheck/autocorrect overrides: на vault или отдельно на профиль; а также точная семантика «подсветки ошибок» и «автокоррекции».
3. Product decision по Notes: фильтр имени, vault selector, history back/forward, Git после выхода в Standard и сохранение shortcuts для недоступных поверхностей.
4. Platform smoke для macOS traffic lights/fullscreen, Windows caption cluster и Linux X11/Wayland drag-зоны.
5. Benchmark двухстрочного flat-list и проверка notices при полностью скрытом status-bar.

## 1. Подтверждённые границы и факты source pack

Исследование выполнено адресным поиском и чтением связанных участков, а не всего репозитория.

| Факт | Подтверждение | Следствие |
|---|---|---|
| Vault presentation уже per-vault и применяется до первого кадра | `crates/core/src/vault/metadata.rs`; `crates/app/src/bootstrap.rs::resolve_workspace_presentation`; ADR-0014 | Профиль добавляется в эту точку, не в новый глобальный реестр |
| Metadata schema сейчас 3 и неизвестная более высокая схема отклоняется | `metadata.rs` | Новое optional-поле добавляется без повышения schema |
| `AppSettings.spellcheck` и `spelling_autocorrect_popup` независимы | `crates/core/src/session.rs`; Settings Interface | Профиль задаёт два мягких defaults, не одну «проверку текста» |
| `sidebar_follow_active_file` живёт в `VaultSession` | `session.rs`; `mod.rs` follow/reveal handlers | Notes должен менять effective session behavior, а не только AppSettings |
| Sidebar footer/toolbar — отдельная нижняя полоса | `render_sidebar` в `mod.rs` | Нужен отдельный `SidebarActionsVisible`; `show_status_bar` её не скрывает |
| Git, Tree и Flat — разные значения `SidebarPanelMode` | `render_sidebar` | Нельзя одновременно обещать «Flat hard lock» и свободное открытие Git без временной surface policy |
| Flat two-line уже реализован | ADR-0088 и flat-list renderer | Профиль только включает существующую настройку |
| Status message и notice — разные поверхности | `show_notice`, `status_message`, `render_status` | При скрытом bar ошибки должны идти через notice/banner |
| Windows caption использует GPUI `WindowControlArea` | `crates/app/src/ui/window/caption.rs` | Hidden topbar не должен скрывать native caption buttons |
| `atomic-write-file` даёт атомарную замену файла | Cargo.toml, crate API | Это не read-modify-write transaction и не защита от lost update |

Связанные правила: handbook §1.2 (keyboard-only chrome и focus), §3.2 (не блокировать UI filesystem), §9.4–9.5 (scroll/width anchoring), ADR-0014 (vault presentation/focus), ADR-0015 (instance lock и смена vault), ADR-0054/0056 (bottom bar), ADR-0088 (two-line flat list).

## 2. Продуктовое решение: три профиля

Профиль — это именованный режим композиции shell. В `Standard` все строки свободны и работают как сегодня. В `Code` и `Notes` строки бывают трёх типов:

- **hard lock** — effective значение задаётся профилем; попытка изменения возвращает typed rejection, не меняет state и показывает общий notice;
- **soft default** — профиль предлагает значение только пока нет явного per-vault override; пользователь может изменить его без отключения профиля;
- **free** — используется обычная настройка.

Hard lock относится к композиции интерфейса, а не к правам редактирования. Выход из профиля в `Standard` возвращает сохранённые свободные значения. В Settings заблокированная строка видна с нейтральным glyph и объяснением «зафиксировано профилем …; выберите Standard», но не принимает ввод.

### 2.1. Effective precedence

```text
transient focus / active overlay
              ↓
hard profile value
              ↓
explicit soft override
              ↓
profile soft default
              ↓
ordinary per-vault or app preference
              ↓
product default
```

Focus mode остаётся отдельным composition layer. Если profile и focus конфликтуют, focus может временно скрыть shell; выход из focus возвращает effective profile. Профиль не должен записывать результат resolver обратно в base prefs.

## 3. Согласованная матрица

`lock` означает hard lock. `soft` означает мягкий default/override. `free` означает обычную настройку.

| Shell key | Standard | Code | Notes |
|---|---|---|---|
| Vault selector | free/видим | lock/скрыт | lock/скрыт |
| Application/document `⋯` menu | free/видим | lock/компактный | lock/компактный |
| Остальные правые controls topbar | free | lock/скрыты | lock/скрыты |
| Native caption/traffic-light/drag guard | free | free/обязателен | free/обязателен |
| Tabs | free | free (рекомендация; продукт уточнить) | lock/off |
| Sidebar visibility | free | lock/on | lock/on |
| File surface type | free | lock/FlatFiles | lock/FlatFiles |
| Sidebar name filter | free/видим | lock/скрыт | recommendation: lock/видим |
| Sidebar actions toolbar | free | lock/скрыт | lock/скрыт |
| Temporary Git surface | free | allowed temporary surface; returns to Flat | requires Standard (product question) |
| Right pane | free | lock/off | lock/off |
| Bottom status bar | free | free (рекомендация) | lock/off |
| Status readouts (`show_status_bar`) | free | free | lock/off |
| Minimap | free | lock/Auto | lock/Off |
| Line numbers | free | lock/On | lock/Off |
| Flat two-line list | free | free (or lock per product choice) | lock/On |
| Follow active file | session free | session free | effective On, manual scroll may suspend |
| Spellcheck underline | free | soft default Off | soft default On |
| Correction popup | free | soft default Off | soft default On |
| Read-only / reading mode / tab-lock | free | free | free |
| Theme, fonts, zoom | free | free | free |

### 3.1. Notes filter and two-line decision

The original request explicitly says to disable file search/filter in Code, but does not explicitly disable it in Notes. Therefore Notes keeps the name filter visible by recommendation, because it is central to a note-list workflow. This is not the same as full-text search. If product chooses to hide it, only the matrix and resolver rule change.

Two-line mode already exists as `flat_list_two_line`/ADR-0088. Notes enables it with hard lock. Code leaves it free by default to avoid inventing an unrequested constraint.

### 3.2. Git and sidebar policy

`SidebarPanelMode::GitChanges` replaces the file list, so “panel = Flat and Git always available” is contradictory if interpreted as a single hard value. The resolver must instead expose:

```text
file_surface_lock = FlatFiles
allowed_temporary_surfaces = { GitChanges } for Code
```

Opening Git is a temporary surface. Closing it returns to FlatFiles. `reveal_panel` checks `allowed_temporary_surfaces`; it is the only route for programmatic openings from Git/read-aloud/search. In Notes, no Git surface is exposed until a separate product decision allows it; a blocked request produces one deduplicated notice.

## 4. Interface schemes

The following schemes describe presence and ownership, not pixel-perfect measurements.

### 4.1. Standard

```text
┌──────────────────────────────────────────────────────────────────────────┐
│ [Vault ▾]  breadcrumb                 [page][history][git][⋯][focus]       │
├──────────────────────────────────────────────────────────────────────────┤
│ [tab A ×] [tab B ×]                                                       │
├─────────────────┬──────────────────────────────────────┬─────────────────┤
│ Filter…         │ # Title                            1 │ Outline / pane  │
│ ▸ Folder        │ text …                             2 │                 │
│   note.md       │ …                                  3 │                 │
├─────────────────┴──────────────────────────────────────┴─────────────────┤
│ [sidebar][tree][flat][git]   saved · words · selection       [right pane] │
└──────────────────────────────────────────────────────────────────────────┘
```

### 4.2. Code (Sublime-подобный)

```text
┌──────────────────────────────────────────────────────────────────────────┐
│ native drag / traffic-light / caption zone; vault and document controls  │
│ are hidden                                                                  │
├──────────────────────────────────────────────────────────────────────────┤
│ tabs remain according to ordinary preference                              │
├──────────────────┬───────────────────────────────────────────────────────┤
│ Folder            │  1 │ # Title                              minimap Auto │
│ note.md           │  2 │ text …                                             │
│ note2.md          │  3 │ …                                                 │
│ no name filter    │                                                        │
├──────────────────┴───────────────────────────────────────────────────────┤
│ file surface = Flat; actions toolbar hidden; Git may temporarily replace  │
│ the list; status bar remains unless ordinary preference hides readouts    │
└──────────────────────────────────────────────────────────────────────────┘
```

### 4.3. Notes (Simplenote-подобный)

```text
┌──────────────────────┬───────────────────────────────────────────────────┐
│ native caption zone  │                                                     │
│ Search notes…        │ # Title                                             │
│ ┌──────────────────┐ │ text of the note, focused editor                   │
│ │ Note title       │ │ …                                                   │
│ │ preview line …   │ │                                                     │
│ ├──────────────────┤ │                                                     │
│ │ Other note       │ │                                                     │
│ │ preview …        │ │                                                     │
│ └──────────────────┘ │                                                     │
└──────────────────────┴───────────────────────────────────────────────────┘
```

Tabs, right pane, minimap, line numbers, actions toolbar, bottom bar and topbar controls are hidden. The name filter remains visible by recommendation. Two-line flat list and follow active file are enabled. Notices/errors float independently of the hidden bar.

### 4.4. Settings with active profile

```text
Interface
  Profile                         [ Notes ▾ ]
  Applies to this vault; saved in vault.json.

  Tabs                            [ Off ]       lock Notes
  File surface                    [ Flat ]      lock Notes
  Bottom status bar               [ Hidden ]    lock Notes
  Two-line file list              [ On ]        lock Notes
  Minimap                         [ Off ]       lock Notes
  Line numbers                    [ Off ]       lock Notes
  Spellcheck underline            [ On ]        soft default; editable
  Correction popup                [ On ]        soft default; editable

  Locked shell values are restored by selecting Standard.
```

Settings must have a visible entry from the `⋯` app menu and retain `Cmd/Ctrl-,` as a keyboard route. The entry must work with no active document and with an empty vault.

## 5. Architecture

### 5.1. Core model

Add a GPUI-free module, for example `crates/core/src/shell/`:

```rust
pub enum ShellProfile { Standard, Code, Notes }
pub enum PersistedShellProfile { Known(ShellProfile), Unknown(String), Missing }
pub enum ShellKey { VaultSelector, AppMenu, DocumentControls, Tabs, SidebarVisible,
    FileSurface, SidebarFilter, SidebarActions, StatusBar, StatusReadouts,
    RightPane, Minimap, LineNumbers, FlatTwoLine, FollowActiveFile,
    Spellcheck, CorrectionPopup }
pub struct ShellPrefs<'a> { /* ordinary prefs + session + soft overrides */ }
pub struct EffectiveShell { /* resolved values and allowed temporary surfaces */ }
pub fn resolve(input: ShellInput<'_>) -> EffectiveShell;
pub fn lock_for(profile: ShellProfile, key: ShellKey) -> Option<LockedValue>;
```

Do not make a universal preference registry. The type list is small and a table-driven resolver is easier for a 1–2 person team to audit. The renderer reads `EffectiveShell`; it does not repeat `if profile == …` checks.

### 5.2. Persisted profile identity

Persist a string field such as `shell_profile: Option<String>` inside `VaultPresentationSettings`.

- missing field → `Standard`;
- JSON `null` → `Standard` (or reject and normalize; choose one in serde tests);
- non-string type → metadata error with a recoverable notice, not silent data loss;
- known string `standard`, `code`, `notes` → corresponding runtime profile;
- unknown string → effective `Standard`, raw string retained until explicit profile selection.

This is additive and does not require `VAULT_METADATA_SCHEMA` to change. The raw id matters because an older/newer build cannot reconstruct an unknown enum variant after serialization. `save_metadata` serializes the complete `VaultMetadata`, so every metadata write must preserve the raw profile id.

### 5.3. Base vs effective sidebar

Keep the vault-owned base `presentation.sidebar_visible` separate from effective profile visibility. A Code/Notes overlay may force visible, but exiting the profile restores the prior base value. Do not assign effective visibility to `AppSettings.sidebar_visible` and then persist it as if it were the user’s choice.

### 5.4. Soft spelling/autocorrect values

The two existing booleans remain ordinary AppSettings fields. Add the smallest per-vault structure needed for profile defaults, for example:

```rust
struct ShellSoftOverrides {
    spellcheck: Option<bool>,
    correction_popup: Option<bool>,
}
```

Resolver order is `explicit override → Code/Notes default → existing ordinary value`. The implementation must decide whether override is shared by both profiles or keyed by profile; this is a spike, because the user requirement permits changing it but does not specify lifetime. No new automatic replacement engine is implied: “autocorrection” maps to the existing correction popup until product explicitly requests text replacement.

### 5.5. Setter and reveal choke points

All shell mutations go through one policy boundary:

```rust
fn set_shell_pref(&mut self, key: ShellKey, value: PrefValue, cx: &mut Context<Self>)
    -> Result<(), LockedBy>;

fn reveal_panel(&mut self, panel: SidebarPanel, cx: &mut Context<Self>)
    -> Result<(), LockedBy>;
```

On a hard lock, return `Err(LockedBy(profile))`, leave state unchanged, and show a deduplicated notice only for a user action. Background/programmatic calls may be rejected silently with diagnostics if the same notice would repeat every frame.

`reveal_panel` handles Git, Read Aloud, Global Search and file surfaces. It checks allowed temporary surfaces, closes incompatible popups, and never calls `set_sidebar_visible(true)` directly. Existing `set_sidebar_visible` can remain as a lower-level ordinary action during migration, but direct call sites must be audited and moved behind policy.

### 5.6. Settings target identity and persistence

`SettingsWindow::apply_to_workspace` currently applies a cloned full `AppSettings` snapshot. For this feature it must send typed patches to the current target workspace and re-check the current profile/lock at apply time. The target must include vault identity or workspace generation; changing the active vault while Settings is open must not apply a stale patch to another vault.

The existing `persist_vault_presentation` continues to persist theme/fonts/sidebar/focus. Profile changes are an explicit metadata patch. For app-global settings, use one process-wide sequential writer with typed patches and a shutdown flush. A patch writer reduces stale-snapshot loss; it does not solve multi-process races. If multiple processes are supported, add a shared file lock or document last-writer-wins as a limitation.

## 6. Transitions and state invariants

### 6.1. Profile transitions

For `Standard → Code → Notes → Standard`, and for repeated selection of the current profile:

1. Finish/close rename and editor/list popups that cannot survive the new composition.
2. Clear keyboard focus from fields that will disappear; cancel sidebar resize, minimap pointer gestures and pointer capture.
3. Capture scroll anchor `(top_visible_source_offset, y_offset_inside_unit)`.
4. Update profile id and effective resolver input.
5. Rebuild width/height-dependent editor list through the existing invalidation path.
6. Restore anchor; do not reopen hidden surfaces or restore an effective profile value into base prefs.
7. Persist profile selection and notify once.

No document reload, undo reset, tab close or TTS stop is caused by a profile change.

### 6.2. Focus precedence

ADR-0014 persists `editor_focus_path`; runtime `WorkspaceBlockFocus` remains separate. A valid saved focus path may open with the editor focus layer active, temporarily hiding sidebar/list even when Notes normally shows them. This is allowed only if the transition contract is explicit: exiting focus returns to Notes; an invalid path clears the restore intent; `Cmd/Ctrl-\\` and the existing focus shortcut remain usable. Cold-open tests cover valid and missing focus paths.

### 6.3. Follow active file

Notes effective follow is on. Existing manual-scroll behavior is retained: a wheel/scrollbar drag suspends follow and drops pending reveal so the user can browse. Recommended contract is to resume on the next active-file change; if product wants permanent disable after manual scroll, store that decision in session and document it. Do not hard-lock manual scrolling.

### 6.4. Hidden status bar

When Notes hides the bottom bar, `status_bar_inset` must resolve to zero for that shell. Notices and conflict/save failures use the independent notice/banner surface. The existing `show_status_bar` flag continues to control readouts in Standard/Code; it is not reused as the whole-bar policy.

### 6.5. Vault switching

Switch A→B→A must run the same presentation resolver before `replace_root`, with no intermediate frame using A’s effective shell for B. Each vault owns profile, base presentation and focus intent. Existing same-vault writable lock from ADR-0015 remains unchanged.

## 7. Scope

### MVP

- `Standard`, `Code`, `Notes` profile selector per vault;
- resolver, hard-lock setter, reveal policy and effective rendering;
- Code and Notes matrix above, including toolbar visibility, flat list, Notes two-line/follow and soft spelling defaults;
- `⋯` menu path to Settings/profile selection;
- raw profile id persistence and preservation through unrelated metadata writes;
- transitions, scroll anchor, focus cleanup, notice routing and tests;
- macOS smoke plus compile/test targets for Windows/Linux.

### Deferred

- user-authored profiles/import/export;
- profile-specific keymaps;
- profile-specific themes/fonts;
- cycle-profile shortcut;
- universal command coverage for intentionally unavailable Notes features;
- onboarding/tutorial;
- multi-process settings coordination if not required by the current release;
- new right-pane modes.

## 8. Tests and acceptance

### Core tests

- Table-test every profile × shell key × focus state against the matrix.
- Missing/`null`/unknown/wrong-type profile id behavior.
- Unknown raw id survives load → unrelated metadata edit → save.
- Soft defaults and explicit overrides for spellcheck/correction popup.
- Flat file surface plus temporary Git allowance policy.

### App/policy tests

- Locked setter returns `Err` and does not mutate state.
- Locked `reveal_panel` does not open the panel.
- Code Git opens temporarily and returns to Flat; Notes policy is deterministic.
- Settings patch targets the current vault and rejects stale workspace generation.
- Notices remain visible when bottom bar is hidden.

### Transition tests

- Standard↔Code↔Notes preserves document, selection, undo and scroll anchor.
- Active search, Git, Read Aloud, rename, popup and resize gesture are cleaned up on profile switch.
- Cold open with valid/missing persisted focus path.
- Vault A→B→A restores each profile and base sidebar preference.
- Manual sidebar scroll suspends follow without immediate reveal reclaim.

### Source audit and smoke

- No direct shell-pref writes outside policy setter/patch writer.
- No programmatic sidebar reveal outside `reveal_panel`.
- Keyboard-only: open Settings, change/exit profile, create note, navigate, dismiss notice with no active document.
- macOS: traffic lights, drag guard, native fullscreen and first-frame layout.
- Windows: `WindowControlArea::{Min,Max,Close}` remain reachable with hidden topbar.
- Linux: X11 and Wayland drag/caption smoke when release support is declared.

Benchmark Notes flat two-line list on the existing representative corpus; do not add a cache or row limiter before measurement. Existing ADR-0088 bounded previews and virtualization are the starting point.

## 9. Risks and mitigations

| Risk | Mitigation |
|---|---|
| Hidden Notes surfaces reduce discoverability | Keep Settings/profile exit, new note, navigation and keyboard access; document intentionally unavailable functions |
| Stale settings snapshot loses unrelated changes | Typed patch + single writer; otherwise document limitation and schedule persistence spike |
| Effective sidebar contaminates base preference | Separate base/effective fields and golden round-trip test |
| Git/Flat contradiction | File-surface lock plus explicit allowed temporary surfaces |
| Unknown profile lost by old/new writer | Persist raw string; test unrelated metadata writes; document downgrade limitation |
| Saved focus hides expected Notes list | Explicit precedence and cold-open/exit-focus tests |
| Hidden bar overlaps notices | Central shell-dependent inset and independent notice surface |
| Two-line list costs too much | Measure on representative corpus; preserve existing bounded preview implementation |
| Profile lock confused with tab/read-only lock | Neutral glyph and separate explanatory text |

## 10. Implementation sequence

1. **Spike A — core model:** `ShellProfile`, raw id, `ShellKey`, resolver, matrix tests, serde round-trip. No GPUI.
2. **Spike B — persistence contract:** typed metadata/app patches, target identity, writer/flush decision. Resolve multi-window/process scope before broad UI edits.
3. **Iteration 1 — policy integration:** effective shell in renderers, setter, `reveal_panel`, Settings selector/locks, menu entry.
4. **Iteration 2 — profile surfaces:** Notes hidden bar/two-line/follow, Code flat/minimap/gutter, soft spellcheck defaults, Git temporary policy.
5. **Iteration 3 — transitions and smoke:** anchor/focus cleanup, vault switch, notices/insets, platform smoke and benchmark.

Do not estimate calendar days from this document until Spike A/B produce a concrete WBS. The task is architecture planning, not a promise that all persistence infrastructure fits in one UI iteration.

## 11. Open product decisions

1. Code tabs and bottom bar: free as recommended or hard-lock to a canonical arrangement?
2. Notes filter: keep visible (recommended) or hide?
3. Notes vault selector/history/Git: keyboard-only route, Standard-only route, or explicit retained control?
4. Soft override scope: shared per vault or separate per profile?
5. Manual scroll follow: resume on next active file (recommended) or remain disabled until re-enabled?
6. What exactly does “подсветка ошибок текста” mean in product copy: spelling underline only, syntax highlighting, or both? v2 maps it to existing spelling underline.
7. What exactly does “автокоррекция” mean: existing suggestion popup or automatic replacement? v2 promises only the existing popup.
8. Is Notes permitted on managed Temporary-files workspace? Default recommendation: defer until its shell semantics are separately specified.

## 12. Source and external references

Internal paths are relative to the supplied source pack:

- `crates/core/src/session.rs` — `AppSettings`, `VaultSession`, spellcheck/autocorrect/follow;
- `crates/core/src/vault/metadata.rs` — `VaultPresentationSettings`, schema 3, metadata persistence;
- `crates/app/src/bootstrap.rs` — pre-first-frame presentation resolver;
- `crates/app/src/ui/window/mod.rs` — render topbar/sidebar/status, focus, follow, persistence, notices;
- `crates/app/src/ui/window/settings.rs` — Settings apply and Interface controls;
- `crates/app/src/ui/window/caption.rs` — Windows native caption controls;
- `crates/app/src/keymap.rs` and `spotlight/commands.rs` — existing keyboard/command surfaces;
- `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` — interaction, threading and scroll contracts;
- ADR-0014, ADR-0015, ADR-0054, ADR-0056, ADR-0088.

External facts checked 2026-10-14:

- [gpui 0.2.2 manifest](https://docs.rs/crate/gpui/0.2.2/source/Cargo.toml) — pinned version and Apache-2.0 license;
- [Serde container attributes](https://serde.rs/container-attrs.html) and [variant attributes](https://serde.rs/variant-attrs.html) — unknown fields/variant behavior to be verified with local serde tests;
- [atomic-write-file 0.3.1](https://docs.rs/atomic-write-file/0.3.1/atomic_write_file/) — atomic replacement primitive, not a transaction;
- [RUSTSEC-2026-0315](https://rustsec.org/advisories/RUSTSEC-2026-0315.html), [0316](https://rustsec.org/advisories/RUSTSEC-2026-0316.html), [0325](https://rustsec.org/advisories/RUSTSEC-2026-0325.html), [0326](https://rustsec.org/advisories/RUSTSEC-2026-0326.html), [0327](https://rustsec.org/advisories/RUSTSEC-2026-0327.html) — patched Wasmtime ranges; `Cargo.lock` has 48.0.5.

The document intentionally does not claim that external product behavior of Sublime Text or Simplenote was independently verified; those names describe the requested interaction intent.
