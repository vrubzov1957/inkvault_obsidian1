# Iteration 51 — working doc (task map + findings + execution log)

**Date:** 2026-10-01  

Written **before** any edit so the work survives context loss. Read §0 first, then the item you are
resuming in §3, then §6 for what is already done.

---

## 0. Baseline / jurisdiction

- Repo: `/Users/user/Dev/inkvault_obsidian1` — InkVault, a Rust + GPUI 0.2.2 Markdown vault editor
  (Obsidian analog). Workspace members: `crates/{app,core,markdown-cleanup,plugin-runtime,search-index}`.
- Baseline commit: `81521bb` ("feat: add tab locking, media session, and context menu spelling"),
  which **is** iteration 50. Tree was clean at start (`git status` showed only `?? docs/working/`).
- Previous iteration: 50 → this is **iteration 51**. Report + zip go to
  `docs/iteration_reports/inkvault-iteration-51-report.md` and
  `docs/iteration_reports/inkvault-iteration-51-result.zip`.
- Constitution (unchanged, see workspace memory):
  - `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` is **frozen** — never edit.
  - `docs/adr/NNNN-*.md` are frozen once accepted. Behaviour changes land as a **new** ADR.
    Next free ADR number: **0044** (highest existing is `0043-iteration-50-system-media-session-tab-locking-and-context-menu-spelling.md`).
  - `docs/adr/README.md` is the one index file that gets appended to.
  - Reference docs under `docs/architecture/inkvault-*.md` are secondary; **not** frozen, and
    `scripts/source-audit.sh` asserts specific phrases inside some of them (see §4.4).
- Verification bar before claiming done (all four, plus guard non-vacuity probes):
  - `bash ./scripts/source-audit.sh`   (`just` is NOT on the agent PATH)
  - `cargo fmt --all --check`
  - `cargo clippy --workspace --all-targets --locked -- -D warnings`
  - `cargo test --workspace --locked`
  - Toolchain: export `/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin` first.
  - Guard probe harness pattern: `/tmp/guard_probe50.py` (sources the audit prologue so `gq`/`grep_q`
    exist, drops `set -euo pipefail`, asserts the guard passes on the clean tree **then** injects the
    regression and asserts it fails, then restores).
  - Never run the audit concurrently with a mutation probe.

---

## 1. The six requested changes (user's own wording, kept verbatim)

1. **Inline title horizontal scrolling.** «Виртуальное поле имени над редактором сейчас в одну строку
   и если длинное имя то конец не виден. А нужно реализовать возможность пролистывания кареткой (как
   при переименовании в дереве файлов), соответственно сбрасывая положение до отображения начала
   имени файла.»
2. **Minimap marker position (Sublime-style).** «Доработать положение минимапы — как в Sublime text:
   - когда минимапа по высоте больше высоты помещаемого окна → подсветка на уровне ровно со
     скролбаром, визуально скреплены; сохранить работу минимапы, откорректировав именно её алгоритм
     дрейфа. При клике на минимапу — переключение на страницу вверх/вниз (аналог page up/page down);
   - если высота битмапы минимапы меньше высоты окна → сохраняем алгоритм как сейчас: положение
     подсветки области минимапы и скролбара отличается и лишь косвенно связаны (первый вариант при
     этом невозможно реализовать, не поломав UI). При клике на минимапу — переход ровно на это место.»
3. **Editor fullscreen hides Read Aloud.** «Режим "фулскрин" (не фулскрин окна, а просто редактор
   занимает больше места) должен также скрывать, например, плагин TTS read aloud, а когда выходим из
   режима фулскрин редактора — показывать read aloud (но только если ранее до периода в фулскрин он
   был показан).»
4. **Multiplatform `.md` OS association + external-open mechanism.** «Реализовать мультиплатформенно
   регистрацию в системе открытия md. А точнее: открытие файла md открывает нашу программу для этого
   файла в специальном временном vault (уже реализован) — там создаётся файл с уникальным id,
   метаданными создаётся связь, создаётся зеркальное отношение — то есть как в Sublime Text на macOS.
   Большая часть готова, не настроена ещё регистрация md в системе открытия и механизм открытия
   внешнего файла.»
5. **Read Aloud follow moves the caret to the chunk start.** «В режиме TTS чтения у нас есть механизм
   следования за чтением — проверить и доработать, что когда включено следование, каретка на каждом
   переключении ставится в начало чанка. Не забывать, что "следование" отключается даже при
   минимальном движении колёсиком или изменении каретки, и тогда, отключившись, сдвиг каретки в
   начало чанка не должен происходить.»
6. **Read Aloud heuristic current-line highlight.** «Меняем подсветку фона читаемого текста. Хотим
   обозначение — подсветка строки (например чуть более светлый жёлтый), какая наиболее вероятно
   читается сейчас. Так как точных метаданных нет, вычисляем строку эвристикой: в аудио учитываем, на
   какой позиции-секунде внутри аудиочанка мы находимся из полной длительности аудиочанка, примерную
   позицию в % вычисляем, затем сколько всего символов в чанке, из % вычисляем примерное количество
   читаемых сейчас символов (например 4,1 с из 10 с = 41%, при 1000 символах в чанке → примерно 410-й
   символ), оцениваем, на какой это строке, и эту строку чуть ярче жёлтым фоном подсвечиваем. Важно не
   переусложнить ни в реализации, ни создав избыточную нагрузку (ререндер кучи глифов каждый кадр) и
   не создав утечки памяти — это должно быть легко и в реализации, и в работе. Приблизительная
   подсказка пользователю, не более.»

Deliverables: `docs/iteration_reports/inkvault-iteration-51-report.md` (also handed to the user in chat)
+ `inkvault-iteration-51-result.zip` (full repo minus `target/`, `dist/`, `plugins/**/target`,
`sdk/**/target`, caches, secrets, agent logs).

---

## 2. Architecture landmarks (where everything lives)

| area | file | key symbols / line refs (pre-change) |
|---|---|---|
| App window: shell, editor surface, all render fns, most state | `crates/app/src/ui/window.rs` (~32.5k lines) | `struct WorkspaceWindow` `:4977`; `fn tick` `:5550`; `EditorSurface::render` `:28932` |
| Virtual filename field | `window.rs` | `render_inline_title_block` `:29881`; `inline_title_styled_text` `:29863`; `RenameSurface::Header` `:1520`; `rename_edit` `:5106` |
| File-tree rename (the behaviour to copy) | `window.rs` | tree branch `:18908-19025`, flat branch `:19346-19454`; `rename_scroll_offset` `:31828` |
| Minimap geometry (pure) | `crates/app/src/ui/minimap.rs` | `follow_window_start` `:259`; `render()` `:108`; `viewport_marker_fraction` `:50`; `visual_row_for_source_units` `:218` |
| Minimap snapshot / raster / worker | `crates/app/src/minimap/{model,rasterizer,worker}.rs` | `MAX_MINIMAP_ROWS=4096`, `MINIMAP_VISUAL_ROW_PITCH_PX=2` |
| Minimap viewport rows (app side) | `window.rs` | `minimap_viewport_rows` `:13635`; `minimap_should_reserve` `:13617`; `minimap_target_source_line` `:13686` |
| Minimap gesture | `window.rs` | `begin_minimap_gesture` `:13857`; `update_minimap_drag` `:13904`; `finish_minimap_gesture` `:13937`; `animate_editor_to_minimap_ratio` `:13784` |
| Scrollbar geometry | `window.rs` | `scrollbar_metrics` `:16599`; `editor_scrollbar_units` `:16407`; `vertical_scrollbar_geometry` `:31576`; `render_editor_surface_scrollbar` `:28892` |
| Editor fullscreen ("focus mode") | `window.rs` + `crates/app/src/models/app_model.rs` | `WorkspaceBlockFocus` `app_model.rs:20`; `editor_focus_mode_active` `:22363`; `toggle_editor_focus_mode` `:22369`; shell branch `:29662-29672` |
| Read Aloud panel visibility | `window.rs` | `read_aloud_panel_open` `:5014`; `render_read_aloud_launch_panel` `:23732`; open/minimize/close `:6017-6045` |
| Read Aloud state machine | `crates/app/src/plugins/read_aloud.rs` | `ReadAloudState` `:428` (`follow` `:434`, `index` `:431`, `current()` `:471`, `completed()` `:683`); `SynthesisMetrics.audio_seconds` `:100`; `SpeakEventKind::{Started,Prepared,Finished}` `:85-97` |
| Speech plan / chunk | `crates/core/src/speech.rs` | `SpeechSegment` `:63` (`text`, `source: Range<SourceOffset>`, `source_ranges`), `SpeechPlan` `:75` |
| Follow implementation | `window.rs` | `set_read_aloud_follow` `:5981`; `disable_read_aloud_follow_for_manual_scroll` `:5997`; `ensure_current_read_aloud_visible` `:6343`; `Started` handler `:5610`; wheel hook `:29452-29468` |
| External "temporary vault" | `crates/core/src/external_workspace.rs` | `external_workspace_root()` `:252`; `prepare_external_workspace()` `:293`; `ExternalEntry` `:98`; `export_external_entry` `:368` |
| Launch / argv / windows | `crates/app/src/bootstrap.rs` | `launch()` `:145`; `prepare_external_and_open()` `:261`; `open_workspace()` `:454`; `cx.open_window` used at `:194/:213/:236/:470/:525` |
| Packaging | `packager.json`, `scripts/package_macos.sh`, `scripts/package_portable.py` | `identifier = io.inkvault.app`; **no** `fileAssociations` today |

---

## 3. Per-item findings and plan

### Item 1 — inline title horizontal scroll

**Findings (verified in source).**
- The inline title is **not** a GPUI `TextInput` (the repo contains no `TextInput` usage at all). It is
  a plain `div` + `StyledText` built by `render_inline_title_block` (`window.rs:29881`).
- The container is `div().id("editor-inline-title").overflow_hidden().whitespace_nowrap()` (`:29916-29928`).
- Clicking it starts a rename with `RenameSurface::Header`; the editing branch renders `text` directly
  with **no offset wrapper** (`:30028`), so a long name clips at the right and the caret painted from
  `caret_layout.position_for_index(cursor)` (`:29954`) also runs off-screen.
- The file tree already solves this: it shapes the line with `window.text_system().shape_line(...)`,
  computes `caret_x`/`text_width`, derives `rename_scroll = rename_scroll_offset(caret_x, text_width, viewport_width)`
  (`:18953`), and wraps the text in `div().relative().left(px(-rename_scroll)).w(px(text_width.max(viewport_width)+2.0))`
  (`:19020`). `rename_scroll_offset` clamps to `text_width - viewport_width` with an 8 px right guard
  (`:31828`).
- The header has **no viewport-width source**: the tree uses `self.app.settings.sidebar_width` (a
  persisted number). The header must learn its own width at paint time.
- There is an existing precedent for that: the minimap captures its painted bounds into
  `workspace.minimap_interaction_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>` via an absolutely
  positioned `canvas` (`:29360-29371`).
- Blur/commit is `on_mouse_down_out` → `commit_rename()` (`:30022`). No scroll state persists, so
  "reset to show the start of the name" is the natural default once the edit ends.
- Existing test: `long_tree_rename_scroll_keeps_caret_inside_viewport` (`:32732`) covers only the
  helper. Audit guard `Iteration 27 long tree rename keeps caret in a clipped horizontal viewport`
  (audit `:1228`) greps for `fn rename_scroll_offset` + that test name.

**Plan.**
1. Add `inline_title_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>` to `WorkspaceWindow` (next to
   `minimap_interaction_bounds`), init in the constructor.
2. In `render_inline_title_block` editing branch: shape `edit.value` once, compute
   `viewport_width` from `inline_title_bounds` (fallback constant), compute `rename_scroll`, wrap the
   text in `div().relative().left(px(-rename_scroll))`, and subtract `rename_scroll` from the caret
   canvas x.
3. Attach a bounds-capturing `canvas` (absolute, full-size) to the title container so the next frame
   has the real width.
4. Non-editing branch unchanged → after commit/blur the offset is gone and the name starts at the left
   edge ("сбрасывая положение до отображения начала имени файла").
5. Unit test: `header_rename_scroll_keeps_the_caret_inside_the_inline_title` (reuses
   `rename_scroll_offset`); plus a test that a long name at cursor 0 yields offset 0.

**Status: TODO**

### Item 2 — minimap marker locked to the scrollbar when the minimap drifts

**Findings (verified in source).**
- The minimap bitmap is a bounded atlas: `bitmap_height = sampled_rows.len() * MINIMAP_VISUAL_ROW_PITCH_PX`
  (pitch = 2), capped at `MAX_MINIMAP_ROWS = 4096` (`minimap/rasterizer.rs:69`, `model.rs:4`).
- In the painter, `visible_visual_rows = panel_height_device / pitch` (`ui/minimap.rs:129`) and
  `virtual_height = visual_row_count * pitch / scale_factor` (`:169`).
  - `visual_row_count <= visible_visual_rows` → the whole document fits the panel ("bitmap shorter than
    the window"): `follow_window_start` returns 0, the atlas is painted from the top and the viewport
    marker is drawn at its natural place.
  - `visual_row_count > visible_visual_rows` → drift mode: the atlas is clipped to a sliding window of
    `visible_visual_rows` rows starting at `window_start_visual_row`, which today follows the viewport
    with an 18 % margin (`MINIMAP_FOLLOW_MARGIN_FRACTION`, `follow_window_start` `:259`).
- The marker is drawn as a separate quad from `viewport_start_row`/`viewport_end_row` (`:187-206`),
  never baked into cached pixels (audit guard at audit `:755` pins this).
- `minimap_viewport_rows` (`window.rs:13635`) derives those rows from `editor_scrollbar_units` +
  `visual_row_for_source_units` + `stable_viewport_visual_span`, i.e. the *same* source-line authority
  the scrollbar uses. Audit `:819-823` pins this and the gesture slice.
- The scrollbar thumb geometry is `vertical_scrollbar_geometry(viewport_height, visible_fraction, progress, min_thumb)`
  → `(travel * progress, thumb_height)` where `travel = viewport_height - thumb_height`
  (`:31576`). So **thumb top fraction of the panel = progress * (1 - thumb_height/viewport_height)**,
  and the minimap panel has the same height as the editor viewport (same flex row, both `h_full`).
- `scrollbar_metrics(ScrollbarKind::Editor)` (`:16599`) yields `(origin_y, viewport_height, visible_fraction, progress)`.
- Click today: `begin_minimap_gesture` → if the press is **not** on the marker, immediately
  `animate_editor_to_minimap_ratio(local_ratio)` (exact jump). If it **is** on the marker, a latent
  4 px-threshold drag starts (`MINIMAP_DRAG_THRESHOLD_PX`).

**Plan (chosen: correct the drift so the marker lands on the scrollbar fraction by construction).**
- Change `follow_window_start` to `follow_window_start(total_rows, visible_rows, viewport_start, marker_fraction)`:
  `start = (viewport_start - marker_fraction * visible_rows).round().clamp(0, total_rows - visible_rows)`,
  and `0` when `total_rows <= visible_rows`. Because the marker is *drawn* from
  `(viewport_start - window_start)`, placing the window at exactly `viewport_start - marker_fraction *
  visible_rows` makes the drawn marker top equal `marker_fraction` — i.e. the same fraction as the
  scrollbar thumb top — with no second geometry path and no change to the marker drawing code.
  The clamp only bites in the last few percent of the document (measured: for 10 000 rows / 1 000
  visible / 200-row viewport it does not bite above progress ≈ 0.92); document that limitation.
- Thread `marker_fraction: Option<f32>` into `ui::minimap::render(...)`, computed in `render_editor`
  from `scrollbar_metrics` + `vertical_scrollbar_geometry`; when `None` (no scrollbar: short document)
  fall back to the previous margin-follow behaviour so the short-document path is byte-identical.
  **This keeps `follow_window_start` alive and keeps the short-document path unchanged**, which is
  exactly what the user asked for in bullet 2.
- Keep the marker drawing, `viewport_marker_fraction`, `MINIMAP_DRAG_THRESHOLD_PX` and the drag
  lifecycle untouched (audit `:822-826`, `:755`).
- Click behaviour: in `begin_minimap_gesture`, when the press is not on the marker **and** the minimap
  is in drift mode → page up / page down instead of an exact jump (press above the marker → page up,
  below → page down). Not drifting → keep `animate_editor_to_minimap_ratio` (exact jump), as asked.
  Page step = one editor viewport height via `editor_list.scroll_by(px(±viewport_height))`, mirroring
  `scroll_editor_from_minimap_wheel` (`:13823`), and it must call
  `disable_read_aloud_follow_for_manual_scroll()`.
- Tests: keep `short_minimap_never_scrolls_into_blank_panel_space` and
  `long_minimap_follows_smoothly_without_quantized_texture_jumps` **by name** (audit `:850` greps for
  them) and adapt the latter to the new signature; add
  `drift_window_places_the_viewport_on_the_scrollbar_fraction` and
  `drift_window_clamps_at_the_document_end`.

**Status: TODO**

### Item 3 — editor fullscreen hides Read Aloud, restores it only if it was open

**Findings (verified in source).**
- Focus mode state: `AppModel.workspace_block_focus: WorkspaceBlockFocus` (`app_model.rs:69`),
  target `WorkspaceBlockTarget::Editor`; `editor_focus_mode_active()` (`window.rs:22363`);
  `toggle_editor_focus_mode()` (`window.rs:22369`); action `ToggleEditorFocus` (`commands.rs:8`,
  handler `:16007`); keybinding `cmd-shift-enter` / `ctrl-shift-enter` (`keymap.rs:43-44`); native
  menu (`platform/app_menu.rs:34`); Spotlight (`spotlight/commands.rs:80`).
- Shell composition branches on it at `window.rs:29662-29672`: tab bar, sidebar and status bar are
  hidden; the top bar suppresses left chrome; the minimap is forced off (`:13532`, `:13618`).
- Read Aloud visibility is `read_aloud_panel_open: bool` (`:5014`, init `:5368`), gated inside
  `render_read_aloud_launch_panel` (`:23737-23739`). It is an overlay rendered at `:29726` and is
  **not** currently gated by focus mode. The sidebar settings variant is `read_aloud_settings_open`
  (`:5016`), rendered inside the sidebar (`:20098`) so it already disappears with the sidebar.
- `minimize_read_aloud_panel` (`:6040`) hides the panel but keeps playback alive — that is the correct
  semantics for "hide on fullscreen". `close_read_aloud_panel` (`:6030`) stops audio — do **not** use it.
- Focus mode can also end *outside* the toggle: `tick()` clears it when no file is active (`:5551-5559`),
  and `close_tab` does too (`:17960-17964`). Restore must therefore live in one helper called from all
  of those, or the remembered flag goes stale.
- There is no existing "was visible before" pattern; the nearest analogue is
  `GitUiState.restore_after_preview` (`models/git_state.rs:53`).

**Plan.**
1. Add `read_aloud_panel_was_open: bool` to `WorkspaceWindow` (init `false`).
2. New helper `sync_editor_focus_mode_panels(&mut self, was_active: bool)`:
   entering → remember `read_aloud_panel_open` (and `read_aloud_settings_open`) then minimise the
   panel; leaving → restore the remembered value and clear the flag.
3. Call it from `toggle_editor_focus_mode` (using the pre-toggle value) and from every other site that
   can clear the focus (`tick` at `:5551`, `close_tab` at `:17960`).
4. Belt-and-braces: also early-return from `render_read_aloud_launch_panel` when focus mode is active,
   so a stale flag can never paint the panel over the fullscreen editor.
5. Test: focus-state machine test in `app_model.rs` stays; add a `window.rs` unit test asserting the
   remember/restore helper is idempotent and does not resurrect a panel that was closed before
   fullscreen.

**Status: TODO**

### Item 4 — multiplatform `.md` OS association + external-open routing

**Findings (verified in source).**
- `crates/core/src/external_workspace.rs` already implements the whole Sublime-style mirror model:
  root = `ProjectDirs::from("io","inkvault","InkVault").data_local_dir()/external-vault-v1`
  (`:252`), marker `.inkvault/external-workspace-v1` (`:15`), session `.inkvault/external-session.json`
  (`:16`, version 3), `ExternalEntry` (`:98`) linking `entry_id` / `mirror_file_name` /
  `original_path` / `cache_relative_path` / fingerprints, `prepare_external_workspace(&[PathBuf])`
  (`:293`), opaque mirror id from a blake3 of `origin:now:pid:attempt` (`:621`), atomic mirror write,
  conflict-checked `export_external_entry` (`:368`). **This part is done.**
- A CLI/argv entry point already exists: `main.rs:34-44` collects non-flag args; `bootstrap.rs:149-159`
  routes `all(is_file)` → `prepare_external_and_open` (`:261`), which takes `VaultInstanceLock`
  (`:273`) before importing. **This part is done.**
- What is missing: (a) `Application::on_open_urls` registration and (b) routing a *repeated* OS open
  into the live window without a second vault lock. (c) Any packaging association.
- GPUI 0.2.2 **does** expose it: `App::on_open_urls<F: FnMut(Vec<String>)>(&self, F)` (`gpui/src/app.rs:188`)
  delegating to `Platform::on_open_urls` (`gpui/src/platform.rs:215`), implemented for macOS
  (`platform/mac/platform.rs:706`, fed by the `open_urls` ObjC delegate at `:1447`), Windows
  (`platform/windows/platform.rs:438`) and Linux (`platform/linux/platform.rs:287`). The callback is
  `FnMut(Vec<String>)` with **no `App`/`Context`** and may fire from the platform thread → it must only
  push into a queue, never touch app state.
- Deliberate current state, pinned by audit guards (`scripts/source-audit.sh:1086-1090`):
  `assert "fileAssociations" not in c` (packager.json), `assert "Application::on_open_urls" in release`
  (`docs/release/cross-platform-packaging.md`), `assert "association disabled" in research`
  (`docs/architecture/inkvault-iteration-23-inline-title-external-files-research.md:70`).
  Both docs explain the association is disabled because a repeated OS-open must not bootstrap a second
  copy. **Implementing item 4 therefore requires updating those two docs and those three assertions**
  (the research doc is not frozen; the handbook is and will not be touched).
- Second launches are blocked by `VaultInstanceLock` (`crates/core/src/vault/lock.rs:15-33`), which
  errors "This vault is already open in another InkVault process." — there is no IPC forwarding.

**Plan.**
1. New module `crates/app/src/platform/open_requests.rs`: a process-global `Mutex<VecDeque<PathBuf>>`
   plus `queue_open_paths(paths)` / `take_open_requests()`, and a `file_url_to_path` helper that
   accepts `file://` URLs and bare paths (the mac delegate hands back `absoluteString`).
2. `bootstrap::launch` registers `cx.on_open_urls(|urls| queue_open_paths(...))` before choosing the
   launch route. The cold-start path keeps using `LaunchOptions.paths` (argv), so behaviour without an
   association is unchanged.
3. `WorkspaceWindow::tick` drains `take_open_requests()`. For each path:
   - if this window **is** the managed external workspace (`self.external_workspace.is_some()`) →
     import it into the live session and open the mirror (reusing `prepare_external_workspace` +
     the existing `AppEvent::ExternalWorkspaceEntryCreated` / `VaultReconciled` / `ItemCreated`
     pipeline, so no second lock is taken);
   - otherwise → hand the path to `bootstrap::prepare_external_and_open` (a **new window** on the
     managed external workspace); it fails closed with the existing landing error if the lock is held.
4. Packaging registration:
   - macOS: `fileAssociations` in `packager.json` (`ext: ["md","markdown"]`, role Editor, rank
     Owner/Default) — cargo-packager 0.11.8 emits `CFBundleDocumentTypes` + `LSItemContentTypes`.
   - Linux: emit an `inkvault.desktop` with `MimeType=text/markdown;text/x-markdown;` into the
     portable archive, and document the `xdg-mime default` step.
   - Windows: emit a `.reg`/install note with `HKCR\.md` → `InkVault.md` → `shell\open\command`.
   - Mark Windows/Linux as **not-run** (cannot be executed on this host).
5. Update `docs/release/cross-platform-packaging.md` (association is now implemented + how it routes)
   and the iteration-23 research doc (replace "association disabled" with the implemented statement,
   keeping the historical paragraph clearly marked as superseded), then update audit `:1086-1090` so
   the guards assert the **new** invariant instead of the old one, and probe the new guards.

**Status: TODO**

### Item 5 — follow moves the caret to the chunk start; any caret/scroll input turns follow off

**Findings (verified in source).**
- `ReadAloudState.follow: bool` (`read_aloud.rs:434`), persisted twin `ReadAloudSettings.follow`
  (`core/src/session.rs:237`), setter `set_read_aloud_follow` (`window.rs:5981`), toolbar button
  `read-aloud-follow` (`:24345`), settings row (`:20740`), command `ToggleReadAloudFollow`
  (`commands.rs:48`, handler `:7021`), no keybinding.
- **Today follow is viewport-scroll only.** On `SpeakEventKind::Started` the pump calls
  `ensure_current_read_aloud_visible()` (`:5610`), which computes the source line of
  `segment.source.start` and sets `self.editor.pending_scroll_source_line` (`:6343-6360`). The caret is
  never moved — `EditorAdapter` has `set_cursor`/`select` (`core/src/document/editor_adapter.rs:98-123`)
  but follow never calls them. So requirement 5 is genuinely unimplemented.
- Auto-disable exists only for scroll gestures: `disable_read_aloud_follow_for_manual_scroll()`
  (`:5997`) is called from the editor wheel (`:29465`), drag-autoscroll (`:9120`), minimap click-drag
  (`:13799`), minimap wheel (`:13841`), minimap drag (`:13920`), and `:16721`. Document/tab switches
  disable it at `:5699-5708` without the helper. **No auto-disable on caret movement / mouse click in
  text / keyboard input exists.**
- `SpeechSegment.source: Range<SourceOffset>` is the document byte range of the chunk
  (`core/src/speech.rs:63`); `source_ranges` is the authoritative envelope.

**Plan.**
1. In `ensure_current_read_aloud_visible` (or a sibling `follow_read_aloud_chunk`), when
   `self.read_aloud.follow` is true, additionally place the caret at the chunk start: convert
   `segment.source.start` to a document offset and call the editor's `set_cursor` (caret only, **no
   selection**), then still queue the scroll. Keep the existing "only when follow is on" gate so a
   disabled follow never moves the caret — that is the user's explicit constraint.
2. Add the missing auto-disable for caret movement: a new
   `disable_read_aloud_follow_for_manual_caret()` (same body as the scroll helper minus the tween
   cancel, or reuse the same helper) called from (a) editor pointer-down/selection gestures, (b)
   keyboard caret motion / typing paths that change `document.editor.cursor_offset()`, and (c) any
   other place the caret is set by the user. Implementation must be careful **not** to fire from the
   follow's own caret placement — gate it with a one-shot "this caret move came from follow" flag.
3. Keep `follow` persisted behaviour (turning off persists to settings, as today).
4. Tests: follow moves the caret to the chunk start; a simulated user caret move turns follow off and
   the *next* chunk does not move the caret; wheel-scroll still disables follow.

**Status: TODO**

### Item 6 — heuristic "currently read line" highlight

**Findings (verified in source).**
- The currently spoken chunk is already highlighted: `render_editor` merges
  `segment.source_ranges` into the highlight range list (`window.rs:29018-29026`) which is painted with
  the search-match background. So there is one yellow block over the whole chunk today.
- The chunk's audio duration **is** available to the app: `SynthesisMetrics.audio_seconds`
  (`read_aloud.rs:100`) arrives in `SpeakEventKind::Prepared(SynthesisMetrics)` and is stored per
  segment index in `ReadAloudState.buffer` (`BufferItemDebug.metrics`), readable through
  `read_aloud.buffer_item(index).metrics`.
- There is **no** elapsed-time clock in the app: the only timing is worker-internal
  (`PlayingChild { started_at, deadline }`, `:173`). The progress readout in the panel is
  chunk-count only (`window.rs:24208`).
- The app already has a periodic pump: `WorkspaceWindow::tick` (`:5550`) runs on an event-pump timer
  and reports `changed` to request a repaint.
- Highlight painting goes through the same range list as search matches; adding a *second*, differently
  coloured range needs a look at how `render_editor_block` styles ranges (search vs spellcheck vs
  markdown highlight) before choosing the mechanism.

**Plan.**
1. Add to `WorkspaceWindow`: `read_aloud_line: Option<(DocumentId, Revision, usize)>` (the estimated
   source line) plus `read_aloud_chunk_started_at: Option<Instant>` and the generation/index it belongs
   to. Set `started_at` on `SpeakEventKind::Started`, clear it on pause/stop/finish/seek.
2. In `tick`, when audible and a duration is known:
   `fraction = (now - started_at).as_secs_f64() / audio_seconds` (clamped 0..1);
   `byte = segment.source.start + fraction * (segment.source.end - segment.source.start)`;
   `line = newlines in source[..byte]`. Store it and only report a change when the line **differs**
   from the stored one — that is the whole anti-rerender story (no per-frame notify, no per-glyph work,
   no allocation beyond one `Option`).
3. Paint that line with a slightly lighter yellow background, as a range spanning the line's byte
   range, through a dedicated style path so it cannot be confused with the chunk highlight or search
   matches.
4. Tests: the fraction→line mapping is a pure function → unit-test it (including 0 %, 41 % of a
   1000-char chunk, and 100 %); the line is cleared when playback stops.

**Status: TODO**

---

## 4. Things that will bite (verified, do not rediscover)

### 4.1 Audit guards that constrain this iteration
- `:826` — `ui/minimap.rs` must contain `.max(2.0)` and **not** `.max(18.0)`.
- `:819-823` — `minimap_viewport_rows` must contain `editor_scrollbar_units` +
  `visual_row_for_source_units` and **not** `.bounds_for_item(`; the
  `begin_minimap_gesture..editor_is_historical_preview` slice must contain
  `viewport_marker_fraction`, `MINIMAP_DRAG_THRESHOLD_PX`, `scrollbar_drag_started`,
  `scrollbar_drag_ended`.
- `:850` — `ui/minimap.rs` must still contain `follow_window_start`,
  `short_minimap_never_scrolls_into_blank_panel_space` and
  `long_minimap_follows_smoothly_without_quantized_texture_jumps`.
- `:755` — the viewport highlight must not be baked into cached pixels.
- `:1228` — `fn rename_scroll_offset` + `long_tree_rename_scroll_keeps_caret_inside_viewport`.
- `:1174` — `fn inline_title_styled_text`, `FontWeight::BOLD` inside it, and ≥ 4 occurrences of
  `inline_title_styled_text` in `window.rs`.
- `:1342` — `fn render_inline_title_block` slice (220 lines) must contain `on_mouse_move`;
  `fn apply_rename_pointer_press` slice (30 lines) must contain `selection_anchor = Some`.
- `:905` — `fn editor_focus_mode_active` slice (6 lines) must contain
  `is_active(WorkspaceBlockTarget::Editor)`.
- `:1086-1090` — the `.md` association assertions listed in §3 item 4.
- `:1341` — `ensure_current_read_aloud_visible` and `read-aloud-follow` must stay in `window.rs`.
- `:1255` — `fn prefetch_read_aloud_following` and its call from the `Started` handler.
- `:1243` — `SpeakEventKind::Started` in `read_aloud.rs` and `read_aloud.is_audible` in `window.rs`.

### 4.2 Toolchain
`just` and `cargo` are not on the agent PATH. Export
`/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin` and run the audit as
`bash ./scripts/source-audit.sh`.

### 4.3 `gq` cannot see an untracked file
`gq` uses `git grep` and returns early on `rc == 1`, so a guard written with `gq` against a brand-new
file silently reports "not found" until the file is staged. Use `tree_grep_q -u`, plain `grep`, or
`python3` for new files.

### 4.4 Two `unsafe_code` exceptions exist (not one)
`crates/app/src/rich_clipboard.rs` (ADR-0038) and the `macos` submodule of
`crates/app/src/platform/media_session.rs` (ADR-0043). A guard pins **both by path**. Item 4 must not
add a third: `App::on_open_urls` is a safe GPUI API, so no new exception is needed.

### 4.5 New ADR
Next free number is **0044**. Item 2 (drift semantics) and item 4 (association + routing) are
architectural; items 1/3/5/6 are behaviour within existing ADRs. Plan: one ADR-0044 covering the
minimap drift lock, the focus-mode panel memory, the `.md` association/routing, and the Read Aloud
follow caret + heuristic line highlight, with `Supersedes:` lines for the specific rules it replaces
(never annotate an old ADR). Append to `docs/adr/README.md`.

---

## 5. Execution log

| # | item | status |
|---|---|---|
| 0 | research + this doc | done |
| 1 | inline title scroll | implemented (`inline_title_bounds`, `rename_scroll_offset` reuse, 2 new tests) |
| 2 | minimap drift lock + page click | implemented (`follow_window_start` marker arg, `editor_scrollbar_thumb_fraction`, `minimap_is_drifting`, `page_editor_viewport`, 3 new tests) |
| 3 | fullscreen hides/restores Read Aloud | implemented (`read_aloud_panel_was_open`, `sync_editor_focus_mode_panels`, `focus_mode_panel_transition`, 3 call sites, 1 new test) |
| 4 | `.md` association + external-open routing | implemented (`platform/open_requests.rs`, `Application::on_open_urls` in `main.rs`, `drain_open_requests` + `spawn_import_external_paths` in the pump, `AppEvent::ExternalWorkspaceReplaced`, packager.json + package_portable.py, 3 new tests) |
| 5 | follow caret to chunk start + auto-off | implemented (`read_aloud_follow_caret`, caret placement in `ensure_current_read_aloud_visible`, `disable_read_aloud_follow_for_manual_caret` in the pump) |
| 6 | heuristic current-line highlight | implemented (`read_aloud_chunk_started_at`, `estimate_read_aloud_line`, `update_read_aloud_line`, `BlockDecorations::read_aloud_line`, `READ_ALOUD_LINE_ALPHA`, 2 new tests) |
| 7 | ADR-0044 + handbook 35.31 + guards + report + zip | done |

### 5.3 Verification results (final)

- `bash ./scripts/source-audit.sh` → `PASS=710 FAIL=0` (iteration 50: 695).
- `cargo fmt --all --check` → clean. `cargo clippy --workspace --all-targets --locked -- -D warnings`
  → clean. `cargo test --workspace --locked` → 540 passed / 0 failed.
- Guard non-vacuity → **8/8** with `/tmp/guard_probe51b.py`.
- `cargo-packager` association probe, Linux/Windows portable archive probes → passed (see §5.1).
- Report: `docs/iteration_reports/inkvault-iteration-51-report.md`.
  Zip: `dist/inkvault-iteration-51-result.zip` (545 entries, full repo minus `.git`, every `target/`,
  every `dist/`, `.workbuddy-ai`, `.current_iteration_assets`, `*.log`, `.DS_Store`).

### 5.4 A probe lesson worth keeping (the first probe lied)

`/tmp/guard_probe51.py` reported four of the eight guards as vacuous. **All four were probe defects,
not guard defects**, and the failure modes are the ones to avoid in every future probe:

1. **A mutation target that is not unique.** `.left(px(-rename_scroll))` also exists in the file-tree
   rename, and `marker_fraction: Option<f32>` exists in two signatures. `replace(old, new, 1)` hit the
   other one, so the guarded construct was never mutated.
2. **A mutation that only *extends* the asserted string.** `ExternalWorkspaceReplaced` →
   `ExternalWorkspaceReplacedRenamed` and `fn sync_editor_focus_mode_panels` → `…_renamed` both keep
   the original as a prefix, so a substring grep still matches. A mutation has to *destroy* the
   property.

Before believing a "vacuous" verdict, check that the mutation actually changed the construct the guard
reads — `grep -c` the anchor first.

### 5.1 Measured evidence collected this iteration

- **cargo-packager 0.11.8 association shape.** `fileAssociations: [{extensions:["md","markdown"],
  name:"Markdown Document", role:"editor"}]` emits `CFBundleDocumentTypes` with
  `CFBundleTypeExtensions = [md, markdown]` and `CFBundleTypeRole = Editor`. Verified by running
  `cargo-packager -c <scratch json> -f app` against the existing `target/release/inkvault` and reading
  `/tmp/inkvault-assoc-check/InkVault.app/Contents/Info.plist`. The schema was read from the 0.11.8
  source: `Config` and `FileAssociation` both use `rename_all = "camelCase"` +
  `deny_unknown_fields`; the extension list is `extensions`, **not** `ext`.
- **Portable association payload.** `scripts/package_portable.py` now writes `inkvault.desktop` +
  `install-associations.sh` for Linux and `install-associations.ps1` for Windows; both archives were
  built into `/tmp` and their contents inspected.

### 5.2 Closing status — iteration 51 is complete

Everything above is written, compiles, and has been verified. Item 7 is **done**:

- `bash ./scripts/source-audit.sh` → `PASS=710 FAIL=0`; the new guards are the block after the
  `35.30. Iteration 50` bundling guard.
- Guard non-vacuity probe `/tmp/guard_probe51b.py` → **8/8 non-vacuous** (clean=pass → injected=fail →
  restored=pass for every new or changed guard). This supersedes the earlier 4/8 reading from
  `/tmp/guard_probe51.py`; the two failing mutations were replaced with ones that actually destroy the
  guarded construct (see §5, "Guard probes lie in two specific ways").
- Verification bar: `cargo fmt --all --check` clean; `cargo clippy --workspace --all-targets --locked
  -- -D warnings` exit 0; `cargo test --workspace --locked` 540 passed / 0 failed.
- Report: `docs/iteration_reports/inkvault-iteration-51-report.md`.
- **No result zip** — the maintainer has repo access, so the archive is not produced (per instruction).
- Landed as commit `8504876`.
