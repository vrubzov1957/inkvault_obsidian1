# InkVault — UI shell profiles implementation handbook v1

Статус: **нормативная инструкция для bootstrap и реализации**.  
Основание: `inkvault-ui-shell-profiles-supplement-v2.md`, исходный source pack, ADR-0014/0015/0054/0056/0088 и implementation foundation handbook.

Этот документ фиксирует реализацию. Следующая LLM должна выполнять его как контракт и не переизобретать модель профилей, ownership или порядок переходов.

## 0. Принятые решения, закрывающие развилки v2

1. **Code tabs и bottom bar свободны.** Code скрывает vault selector, правый кластер document controls, name filter, sidebar actions и right pane, но не меняет вкладки и существующую нижнюю полосу. Это сохраняет доступ к Git/readouts и не добавляет ненужных lock-правил.
2. **Notes сохраняет name filter.** Он остаётся единственным поисковым входом в список заметок. Full-text search не считается name filter и требует выхода в Standard.
3. **Notes не имеет vault selector и Git surface.** Смена vault, Git, Tree и скрытые административные действия требуют выхода в Standard; выход доступен через `⋯`, `Cmd/Ctrl-,` и `Cmd/Ctrl-Shift-Enter`/`ToggleEditorFocus` не используется как обход профиля.
4. **History back/forward в Notes остаются клавиатурными командами.** Кнопки topbar скрыты, но текущие/добавленные bindings `Alt/Option-Left` и `Alt/Option-Right` вызывают существующие history actions. Нельзя добавлять визуальную кнопку только для Notes.
5. **Soft overrides общие для vault, не отдельные для профилей.** Маленькая команде проще объяснить один пользовательский override. При смене профиля override продолжает действовать; профильный default применяется только при `None`.
6. **Follow возобновляется при следующем изменении active file.** Ручная прокрутка временно приостанавливает follow и не записывает hard-disable; выбор другого файла/таба снова ставит reveal.
7. **«Подсветка ошибок текста» = существующая spelling underline. «Автокоррекция» = существующий correction popup.** Новая автоматическая замена текста и syntax-highlighting policy в эту фичу не входят.
8. **Один процесс — поддерживаемая модель записи app settings.** Все окна одного процесса используют один `SettingsWriter` actor. Второй процесс может атомарно читать и писать файл, но last-writer-wins считается неподдерживаемым конфликтом и не маскируется как merge. Vault metadata пишется существующим atomic writer; два writer-а одного vault уже ограничены `VaultInstanceLock`.
9. **Неизвестный profile id сохраняется как raw string.** Runtime effective profile для него — `Standard`, notice показывается один раз при открытии vault. Явный выбор пользователя заменяет raw id на известный.
10. **Managed Temporary-files workspace всегда открывается в Standard.** Его presentation/profile не используется в MVP; при попытке выбрать Code/Notes Settings показывает отказ.

## 1. Цель и границы

Фича добавляет три встроенных per-vault shell profiles:

- `Standard`: существующее поведение и свободные настройки;
- `Code`: Sublime-подобная минимальная оболочка для редактирования;
- `Notes`: Simplenote-подобная оболочка для списка заметок и набора текста.

Профиль управляет только **composition/visibility и отдельными soft defaults**. Он не меняет права, содержимое документов, tabs model, read-only, reading mode, tab-lock, theme, fonts, zoom, keymap semantics или TTS transport.

MVP не включает пользовательские профили, импорт/экспорт, profile-specific keymaps, новую систему preferences, новый crate или замену GPUI layout primitives.

## 2. Repo tree и границы подсистем

Добавляются только два production-модуля и тестовые расширения:

```text
crates/core/src/
  shell/
    mod.rs                 # публичные типы и re-export
    profile.rs             # ShellProfile, persisted id, policy matrix
    resolver.rs            # pure resolve() и EffectiveShell
    tests.rs               # table/serde/policy tests без GPUI
  vault/
    metadata.rs            # additive shell_profile + soft overrides
  session.rs               # только существующие AppSettings/VaultSession fields

crates/app/src/
  ui/window/
    shell_policy.rs        # WorkspaceWindow adapter: setter, reveal, notices
    mod.rs                 # только wiring/renderer calls, без новой матрицы
    settings.rs            # profile selector, locked rows, typed patches
    caption.rs             # существующий native caption, не переписывать
  settings_writer.rs       # process-wide actor/queue для settings.json
  bootstrap.rs             # resolve profile before root install
  keymap.rs                # bindings for Settings/exit/history only
  spotlight/commands.rs   # existing commands; profile exit/settings actions

crates/app/src/ui/window/tests.rs
  shell_policy_tests.rs    # app adapter tests if module layout requires it

docs/adr/0090-shell-profiles.md # короткий ADR amendment после acceptance
```

### 2.1. Ownership

| Состояние | Владелец | Persist |
|---|---|---|
| `ShellProfile` raw id | `VaultMetadata.presentation` | `.inkvault/vault.json` |
| base sidebar/theme/fonts/focus | существующий `VaultPresentationSettings` | `.inkvault/vault.json` |
| ordinary app prefs | `AppSettings` | app `settings.json` через `SettingsWriter` |
| soft spell/correction overrides | `VaultPresentationSettings.shell_soft_overrides` | `.inkvault/vault.json` |
| tree/flat sort and follow | `VaultSession`/vault model | existing session store |
| effective shell | derived `WorkspaceWindow.effective_shell` | никогда |
| active temporary surface | `WorkspaceWindow.sidebar_panel_mode` | никогда |
| saved editor focus intent | existing `editor_focus_path` | vault metadata |

Не хранить `EffectiveShell`. Он пересчитывается при изменении inputs и перед render.

## 3. Core contracts

### 3.1. Profile and persisted identity

```rust
// crates/core/src/shell/profile.rs

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellProfile { Standard, Code, Notes }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PersistedShellProfile {
    Missing,
    Known(ShellProfile),
    Unknown(String),
}

impl PersistedShellProfile {
    pub fn effective(&self) -> ShellProfile {
        match self { Self::Known(p) => *p, Self::Missing | Self::Unknown(_) => ShellProfile::Standard }
    }
}

pub const STANDARD_ID: &str = "standard";
pub const CODE_ID: &str = "code";
pub const NOTES_ID: &str = "notes";
```

Use a custom serde field adapter for `Option<String>`; do not use `#[serde(other)]` as a runtime value. Rules:

- missing or `null` => `Missing`/effective Standard;
- exact known lowercase ids => `Known`;
- any other string => `Unknown(raw)`/effective Standard;
- wrong JSON type => metadata load error, vault opens in safe Standard fallback only after a recoverable notice and must not overwrite the malformed field until explicit profile selection.

### 3.2. Shell keys and values

```rust
pub enum ShellKey {
    VaultSelector, AppMenu, DocumentControls, Tabs,
    SidebarVisible, FileSurface, SidebarFilter, SidebarActions,
    StatusBar, StatusReadouts, RightPane, Minimap, LineNumbers,
    FlatTwoLine, FollowActiveFile, Spellcheck, CorrectionPopup,
}

pub enum SidebarSurface { FilesTree, FlatFiles, GitChanges, GlobalSearch, ReadAloud }

pub enum PrefValue {
    Bool(bool),
    Minimap(MinimapMode),
    SidebarSurface(SidebarSurface),
}

pub struct ShellSoftOverrides {
    pub spellcheck: Option<bool>,
    pub correction_popup: Option<bool>,
}
```

`ShellSoftOverrides` lives in `VaultPresentationSettings` with `#[serde(default)]`. It is shared by Code and Notes. A Settings toggle writes the override, not the profile default.

### 3.3. EffectiveShell

```rust
pub struct EffectiveShell {
    pub profile: ShellProfile,
    pub vault_selector_visible: bool,
    pub app_menu_visible: bool,
    pub document_controls_visible: bool,
    pub tabs_visible: bool,
    pub sidebar_visible: bool,
    pub file_surface: FileSurfacePolicy,
    pub sidebar_filter_visible: bool,
    pub sidebar_actions_visible: bool,
    pub status_bar_visible: bool,
    pub status_readouts_visible: bool,
    pub right_pane_visible: bool,
    pub minimap_mode: MinimapMode,
    pub line_numbers_visible: bool,
    pub flat_two_line: bool,
    pub follow_active_file: bool,
    pub spellcheck: bool,
    pub correction_popup: bool,
    pub allowed_temporary_surfaces: AllowedSidebarSurfaces,
}

/// Five fixed surfaces; use a byte mask so no collection or dependency is needed.
pub struct AllowedSidebarSurfaces(u8);
impl AllowedSidebarSurfaces {
    pub const NONE: Self = Self(0);
    pub const GIT: u8 = 1 << 0;
    pub const GLOBAL_SEARCH: u8 = 1 << 1;
    pub const READ_ALOUD: u8 = 1 << 2;
    pub fn contains(&self, flag: u8) -> bool { self.0 & flag != 0 }
}

pub struct FileSurfacePolicy {
    pub locked: bool,
    pub default: SidebarSurface, // Tree or FlatFiles only
}
```

Use a small fixed representation (`[bool; N]` or bitset) instead of `HashMap<ShellKey, Value>`; keys are compile-time and table tests should be exhaustive.

### 3.4. Resolver rules

`resolve(input)` is pure and deterministic. Input contains base `AppSettings`, vault presentation, session, runtime panel, focus state and workspace kind.

Rules:

1. Temporary workspace forces `Standard` and empty profile lock set.
2. Focus active hides sidebar/tab/status according to existing focus contract after profile composition; it never mutates profile or base prefs.
3. `Standard` returns base values.
4. `Code`: vault selector off, app menu compact on, document controls off, sidebar on, file default FlatFiles locked, filter off, actions off, right pane off, minimap Auto locked, line numbers on locked, status bar/readouts from base, tabs/base two-line/base follow, spellcheck/correction from soft resolution with defaults false.
5. `Notes`: vault selector off, app menu compact on, document controls off, sidebar on, file default FlatFiles locked, filter on, actions off, tabs off, status bar/readouts off, right pane off, minimap Off, line numbers off, flat two-line on, follow on, spellcheck/correction from soft resolution with defaults true, allowed temporary surfaces empty.
6. `spellcheck` and `correction_popup`: `override.or(profile_default).unwrap_or(base_value)`; explicit override always wins.
7. `sidebar_visible` in a profile is effective only; base presentation is untouched.

No renderer may encode these rules independently.

## 4. Metadata and persistence contracts

### 4.1. Vault metadata

Extend existing `VaultPresentationSettings`:

```rust
#[serde(default)]
pub struct VaultPresentationSettings {
    // existing theme/font/sidebar/editor_focus_path fields
    pub shell_profile: Option<String>,
    pub shell_soft_overrides: ShellSoftOverrides,
}
```

Do not increment `VAULT_METADATA_SCHEMA`. `normalize()` must not replace unknown `shell_profile`. `persist_vault_presentation()` must update theme/fonts/sidebar/focus exactly as before and preserve shell fields. Add `set_shell_profile(id)` as the only explicit profile mutation.

### 4.2. Atomic metadata mutation

Implement `update_vault_metadata(mutator)` in core/app adapter:

1. take current in-memory `VaultMetadata` owned by the workspace;
2. apply one typed mutation;
3. normalize known fields without touching unknown profile id;
4. call existing `save_metadata` (atomic write);
5. on failure retain in-memory pending dirty state, show notice, and retry on explicit user action/flush;
6. never serialize effective settings into base presentation.

`VaultInstanceLock` makes same-vault writable duplicate windows unsupported. Do not add a second vault lock.

### 4.3. SettingsWriter actor

Create one app-owned actor during bootstrap:

```rust
pub struct SettingsWriter {
    tx: Sender<SettingsCommand>,
    revision: AtomicU64,
}

pub enum SettingsCommand {
    Patch { revision: u64, patch: SettingsPatch, reply: oneshot::Sender<Result<u64, SettingsWriteError>> },
    Flush { reply: oneshot::Sender<Result<(), SettingsWriteError>> },
    Shutdown { reply: oneshot::Sender<Result<(), SettingsWriteError>> },
}
```

The actor owns the latest app-settings snapshot. Each patch is typed (`SetSpellcheck`, `SetCorrectionPopup`, `SetShowStatusBar`, etc.), applied in order, debounced for up to 250 ms, and flushed on explicit Save, window deactivation and shutdown. File I/O runs on a blocking worker, never on the UI thread.

The actor is process-wide and shared by all workspace/settings windows. It does not merge independent external processes. Atomic replace prevents partial JSON; cross-process lost updates are documented and logged.

UI contract: a control may show optimistic effective state immediately, but “saved” notice is emitted only after the actor returns success. On failure show notice and keep the dirty patch for retry.

## 5. Bootstrap and state flow

### 5.1. Cold open

```text
load settings.json → start SettingsWriter
        ↓
acquire VaultInstanceLock
        ↓
read/normalize vault.json
        ↓
parse raw shell_profile + soft overrides
        ↓
resolve_workspace_presentation (before GPUI root paint)
        ↓
create WorkspaceWindow(base state + profile inputs)
        ↓
compute EffectiveShell
        ↓
install editor/sidebar/status/caption renderers
```

If profile id is unknown, open with Standard, emit one non-blocking notice, preserve raw id. If metadata type is malformed, keep a read-only in-memory fallback until user explicitly chooses a known profile; do not silently destroy metadata.

### 5.2. In-window vault switch

1. Finish pending save/file operation according to existing ADR-0015 rules.
2. Acquire destination instance lock and load destination metadata/session.
3. Resolve destination presentation and shell **before** `replace_root`.
4. Swap workspace state atomically from the UI perspective; no frame may render source shell with destination vault.
5. Clear transient panels not allowed by destination; restore valid focus intent only.
6. Recompute `EffectiveShell`, invalidate width/height layout and restore anchor.
7. Release old lock after destination is installed.

### 5.3. Profile change

`select_profile(target)` is the only public profile command:

1. reject Temporary workspace;
2. if target equals current raw known id, no-op;
3. commit rename and close context menu/find popup if their owner disappears;
4. clear hidden input focus, pointer capture, sidebar resize, minimap gesture and pending reveal;
5. capture editor source anchor and active list positions;
6. update raw profile id in metadata in memory;
7. resolve new effective shell;
8. apply panel transition (close disallowed surface, retain Code Git only as temporary surface);
9. invalidate width/height and restore anchor;
10. persist explicit profile patch; on write failure retain dirty metadata and show notice;
11. notify once.

Document bytes, editor model, undo history, tabs and TTS worker are untouched.

## 6. App adapter and renderer integration

### 6.1. WorkspaceWindow fields

Add:

```rust
effective_shell: EffectiveShell,
shell_dirty: bool,
shell_notice_deduper: NoticeDeduper,
settings_target_generation: u64,
```

`effective_shell` is refreshed by `refresh_effective_shell()` after any input change and once before each shell render. It is not persisted.

### 6.2. `shell_policy.rs`

This file owns:

- `refresh_effective_shell`;
- `locked_by(key)`;
- `set_shell_pref(key, PrefValue)`;
- `select_profile`;
- `reveal_panel`/`close_temporary_surface`;
- `apply_profile_transition`;
- notice deduplication.

`mod.rs` calls these methods; it must not add profile-name branches to every renderer.

### 6.3. Renderer rules

- `render_topbar`: read `vault_selector_visible`, `document_controls_visible`, `app_menu_visible`; always render native caption/drag guard from `caption.rs`.
- `render_tabbar`: read `tabs_visible`; hidden tabbar must release focus and not remain in tab order.
- `render_sidebar`: first resolve allowed surface, then render filter/file list/actions toolbar based on effective fields. Git/read-aloud/global-search branches must pass through `reveal_panel`.
- `render_status`: entire bar is gated by `status_bar_visible`; readouts additionally gated by `status_readouts_visible`. Do not use `show_status_bar` as whole-bar policy.
- Editor gutter reads `line_numbers_visible`; minimap reservation reads effective minimap mode and right-pane state.
- Flat list reads `flat_two_line`; its existing `flat_row_height` and reveal math remain the only row geometry authority.
- Spelling dispatch/render reads effective `spellcheck`/`correction_popup`; toggles route through `set_shell_pref` and write soft override when profile default is active.

Hidden controls must be absent from the GPUI element tree and keyboard tab order. They must not be painted with opacity 0 while retaining handlers.

### 6.4. Settings UI

Settings Interface displays profile selector first. For each hard-locked row:

- render effective value;
- show neutral lock glyph and profile name;
- disable pointer handler;
- keep row readable by keyboard but not editable;
- selecting it through a stale command returns `LockedBy` and notice.

Settings writes typed patches against `target_workspace` generation and vault id. If target changed, discard stale patch and reopen/rebind Settings.

The app `⋯` menu contains `Settings`, `Profile: Standard/Code/Notes` and `Exit profile → Standard` when applicable. In Notes this menu is the visible exit path.

## 7. Concurrency and event model

### 7.1. UI event ownership

All GPUI callbacks are UI-thread events. They may mutate workspace state and enqueue work, but must not perform blocking filesystem/SQLite/full-vault operations. Workers send typed results through existing mailbox/pump patterns.

Event categories:

```text
UserAction(ProfileSelect | ShellToggle | RevealPanel | ManualScroll)
WorkspaceEvent(VaultSwitched | ActiveFileChanged | FocusChanged)
WorkerResult(SettingsWritten | MetadataWritten | SpellcheckReady | SaveConflict)
PumpEvent(ApplyFollow | ApplyAnchor | FlushDebounce | DedupNotice)
```

Each event is handled once, updates authoritative state, refreshes effective shell if inputs changed, then calls `cx.notify()` at most once for the batch.

### 7.2. Follow and manual scroll

`ManualScroll` clears pending reveal, sets `follow_suspended_until_active_file = true`, and defers session persistence until the list borrow ends. `ActiveFileChanged` clears the suspension and queues centered reveal. No render callback spawns a task.

### 7.3. Notice behavior

Notices are independent from status bar. Deduplicate by `(kind, profile, vault_id)` for 1 second. User-triggered lock rejection always emits one notice; repeated worker rejection in the same pump logs diagnostics only.

## 8. Platform-specific layer

### macOS

- Preserve traffic-light left pad and explicit drag region from existing topbar/caption implementation.
- Hidden Code/Notes topbar controls must not remove the native drag/traffic-light guard.
- Run native fullscreen restore smoke; profile switch must not flash an intermediate layout.

### Windows

- Keep `windows_caption_cluster` and `WindowControlArea::{Min, Max, Close}` unchanged.
- Caption buttons are rendered even when profile hides topbar controls; they are not part of `DocumentControls`.
- Verify snap/maximize hit testing and drag region after Notes layout.

### Linux X11/Wayland

- Preserve explicit drag region and existing platform decoration assumptions.
- Spellcheck profile controls the existing editor underline/popup; no system adapter is required by this feature.
- Smoke both backends before declaring release support.

No platform-specific profile enum or duplicated resolver is allowed. Only caption/drag/inset adapters may branch by target.

## 9. Domain operations and error/conflict behavior

### 9.1. Error types

```rust
pub enum ShellError {
    LockedBy { profile: ShellProfile, key: ShellKey },
    UnsupportedWorkspace,
    StaleSettingsTarget,
    MetadataRead(String),
    MetadataWrite(String),
    SettingsWrite(String),
    InvalidProfileType,
}
```

Errors are typed internally. UI maps them to short notices; raw paths/serde details go to tracing diagnostics.

### 9.2. Required operation contracts

| Operation | Success | Failure |
|---|---|---|
| Select profile | effective shell transitions, explicit id queued for write | keep previous effective profile, dirty metadata, notice |
| Toggle locked key | no state change | `LockedBy`, one notice naming profile and Standard exit |
| Toggle soft spell/correction | writes shared vault override | retain old override, notice on metadata failure |
| Reveal Code Git | temporary Git surface opens | blocked only if policy disallows; no base panel mutation |
| Reveal Notes Git/Tree/vault switch | no surface opening | notice “доступно после выхода в Standard” |
| Hide Notes status bar | notices/conflict banner remain visible | if notice surface fails, log + keep last visible emergency banner |
| Unknown profile id | open Standard, preserve raw id | never overwrite raw id automatically |
| Concurrent app settings patch | ordered actor revision | failed patch remains dirty for retry; no false saved state |

### 9.3. Profile exit

`Exit profile` is exactly `select_profile(Standard)`. It does not restore a snapshot of every preference; resolver naturally exposes base values. This prevents stale snapshots from overwriting changes made while the profile was active.

## 10. Tests and release gates

### Core unit tests

1. Resolver table covers every `ShellKey` for Standard/Code/Notes.
2. Focus overlay precedence and Temporary workspace Standard forcing.
3. Soft override precedence and shared-vault behavior.
4. Missing/null/known/unknown/wrong-type profile serde behavior.
5. Unknown raw id survives unrelated metadata mutation and serialization.
6. Flat/Git temporary surface policy.

### App unit/integration tests

1. `set_shell_pref` rejects every locked key without state mutation.
2. `select_profile` applies anchor/focus cleanup and calls writer exactly once.
3. Settings stale target rejects patch; current target accepts it.
4. Notes hidden bar still renders notices/conflict banner.
5. Code Git opens and closes back to Flat.
6. Notes blocked Git/tree/vault actions produce one deduplicated notice.
7. Follow suspends on manual scroll and resumes on next active file.

### Persistence tests

- SettingsWriter preserves command order, coalesces patches, flushes on shutdown and reports failure.
- Metadata write failure leaves dirty state and raw profile intact.
- Atomic replacement never leaves truncated JSON in a crash simulation.
- Cross-process behavior is documented as last-writer-wins; do not claim merge semantics.

### UI smoke acceptance

- Standard→Code→Notes→Standard with active document, selection, undo, scroll and open popup.
- Cold open each profile; switch vault A→B→A.
- Valid and missing editor focus path.
- Empty vault/no active document: Settings and profile exit remain reachable.
- Keyboard-only profile selection, exit, New Note, Settings, history and notices.
- macOS/Windows/Linux platform checks listed in §8.
- Two-line flat-list benchmark against existing ADR-0088 corpus; no p95 regression beyond established foundation budget.

### Source audits

- `rg` guard: no direct `AppSettings` shell writes outside policy/settings writer.
- `rg` guard: no `set_sidebar_visible(true, …)` programmatic reveal outside `reveal_panel` migration shim.
- `rg` guard: no profile branch in renderers except reading `EffectiveShell` fields.
- `cargo fmt --check`, `cargo test -p inkvault-core`, app tests, clippy/checks required by CI.

## 11. Implementation order and definition of done

### Order

1. Add core profile/raw-id/override types and resolver tests.
2. Add metadata fields and round-trip tests; keep schema 3.
3. Add SettingsWriter actor and typed patches; migrate existing settings save call sites.
4. Add bootstrap profile parsing before root creation.
5. Add WorkspaceWindow `effective_shell` and `shell_policy.rs`.
6. Migrate renderers and sidebar reveal call sites.
7. Add Settings/menu/profile exit and key bindings.
8. Implement transition cleanup, anchor restoration, follow suspension and notices.
9. Run platform smoke, benchmark and source audits.
10. Write ADR-0090 amendment and release notes only after all gates pass.

### Definition of done

The implementation is complete only when:

- every matrix row is enforced by resolver and rendered from `EffectiveShell`;
- no hard-locked action mutates state through UI, Settings, command or worker path;
- profile selection is per-vault, survives restart, and unknown ids survive unrelated writes;
- Standard exit restores base prefs without snapshot rollback;
- Notes is genuinely list/editor-focused with hidden bar and independent error notices;
- Code keeps Git temporary access and returns to Flat;
- transitions preserve editor continuity and focus cleanup;
- writer/metadata failures are visible and retryable;
- tests, source audits and platform smoke pass.

Any implementation that meets visual screenshots but violates ownership, persistence, or typed policy contracts is incomplete.

## 12. File anchors for implementation

Paths are relative to the supplied source pack. Use symbol search rather than copying old line numbers.

| Area | Anchor |
|---|---|
| Base settings/session | `crates/core/src/session.rs`: `AppSettings`, `VaultSession` |
| Vault persistence | `crates/core/src/vault/metadata.rs`: `VaultPresentationSettings`, `ensure_metadata`, `save_metadata` |
| Bootstrap | `crates/app/src/bootstrap.rs`: `resolve_workspace_presentation`, `prepare_workspace_from_locked_root` |
| Window shell | `crates/app/src/ui/window/mod.rs`: `render_topbar`, `render_sidebar`, `render_status`, `toggle_editor_focus_mode`, `persist_vault_presentation`, `set_sidebar_visible` |
| Settings | `crates/app/src/ui/window/settings.rs`: `apply_to_workspace`, Interface rows |
| Caption | `crates/app/src/ui/window/caption.rs`: `windows_caption_cluster` |
| Keymap/commands | `crates/app/src/keymap.rs`, `crates/app/src/spotlight/commands.rs` |
| Flat list/minimap | `mod.rs` flat renderer, `crates/app/src/ui/minimap.rs`, ADR-0088 |
| Notices/conflicts | `show_notice`, `crates/app/src/ui/conflict_banner.rs` |

The source pack uses GPUI `0.3.9` (`gpui-pre`, ADR-0253) and `atomic-write-file = 0.3.1`; this handbook does not add dependencies.
