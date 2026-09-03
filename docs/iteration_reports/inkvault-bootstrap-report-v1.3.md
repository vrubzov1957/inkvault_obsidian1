# InkVault — Bootstrap Iteration Report v3

**Дата:** 2026-09-03  
**Артефакт:** `inkvault-bootstrap-v1.4-fixed.zip`  
**Архитектурный authority:** `docs/architecture/inkvault-implementation-foundation-handbook-v1.md`  
**Runtime evidence:** `boot-fix3.md` / `docs/build/evidence/boot-fix3-macos-2026-09-03.md`  
**UI authority:** `docs/ui/ink-ref.png`  
**Before screenshot:** `docs/ui/boot-screen3-before-v1.3.png`

---

## 1. Итог итерации

`boot-fix3` — первый предоставленный прогон, в котором `inkvault-core`, `inkvault-search-index` и `inkvault-app` полностью компилируются, dev build завершается и приложение реально запускается на macOS. В нём остаются две локальные warning и две future-incompatibility warning транзитивных dependency.

Эта итерация не меняет foundation stack и не обновляет зависимости ради косметики. Исправления сосредоточены на runtime/UI проблемах, которые стали видны только после первого реального запуска:

- рабочие mouse handlers для создания note/folder;
- создание в контексте выбранной папки;
- immediate reconcile/select/open после create;
- soft wrapping + bounded readable column;
- GPUI variable-height list вместо full-document scroll container;
- устранение принудительного redraw каждые 32 ms;
- integrated transparent macOS titlebar с native traffic lights;
- shell/layout, существенно приближённый к `ink-ref.png`;
- transient notices для placeholder controls;
- удаление `.md` из UI labels без изменения файлов на диске;
- исправление двух local warnings из `boot-fix3`.

**Вердикт:** это теперь гораздо более честный **runnable bootstrap candidate**, но не handbook-complete MVP. Fresh native compile/test этой именно v1.4 версии ещё обязателен. После него следующий архитектурный блокер — Gate 1 (`EntityInputHandler`/IME), затем Gate 2 (`MarkdownTree` как live projection authority).

---

## 2. Что показал `boot-fix3`

Реальный macOS лог подтверждает:

```text
Compiling inkvault-core v0.1.0
Compiling inkvault-search-index v0.1.0
Compiling inkvault-app v0.1.0
Finished `dev` profile
Running `target/debug/inkvault`
```

Локальные warnings:

1. `AppEvent::NoteLoadFailed.path` был не прочитан.
2. `VaultModel::path_item` не использовался.

Оба исправлены:

- `NoteLoadFailed.path` теперь показывается в user-facing error status;
- `path_item` удалён.

Upstream warnings:

- `block 0.1.6`;
- `proc-macro-error2 2.0.1`.

Они не блокируют текущий запуск. В соответствии с handbook foundation dependencies не обновлялись в этой bug-fix итерации. На native checkout нужно сохранить вывод:

```bash
cargo report future-incompatibilities --id 1
```

и разбирать dependency upgrade отдельно.

---

## 3. Не реагировали New Note / New Folder

### Root cause

В предыдущем UI mouse click на toolbar controls отправлял GPUI action через `dispatch_action`. Action resolution зависит от active window/focused dispatch path. Это подходящий механизм для keyboard/key-context routing, но плохая лишняя прослойка для кнопки, которая уже находится внутри `WorkspaceWindow` и знает точную domain operation.

GPUI documentation для mouse interaction рекомендует обычный click handler на rendered control. В v1.4 visible create/open/search/sidebar controls используют direct entity listeners.

### Исправлено

Visible New Note / New Folder:

```text
mouse click
  -> WorkspaceWindow::spawn_create(folder)
  -> core::vault::create_note/create_folder
  -> full_reconcile
  -> VaultReconciled event
  -> ItemCreated event
  -> select created node
  -> expand parent
  -> new note: open document tab
```

Create target выбирается так:

1. selected folder;
2. если selected node — note/image, его parent folder;
3. active document parent;
4. vault root.

После клика notice `Creating note…` / `Creating folder…` появляется сразу, поэтому UI больше не выглядит «мертвым» даже пока filesystem/reconcile работают в background thread.

Добавлен regression fixture `create_note_uses_the_selected_folder_as_parent`.

Conflict controls `Keep Mine`, `Reload Disk`, `Save Copy` также переведены на direct click handlers, чтобы не сохранять тот же focus-dependent defect в data-safety UI.

---

## 4. Переносы строк и фиксированная ширина текста

В старом screenshot editor content имел фактически неограниченную горизонтальную меру.

v1.4 фиксирует:

```text
EDITOR_CONTENT_MAX_WIDTH = 800 px
EDITOR_HORIZONTAL_PADDING = 32 px
normal Markdown = WhiteSpace::Normal
fenced code      = NoWrap + overflow clipping
```

Колонка центрируется внутри editor pane и перестаёт расти после 800 px. GPUI 0.2.2 при `WhiteSpace::Normal` выполняет soft wrapping по доступной ширине measured layout.

Это соответствует readable-line-length поведению reference: широкое окно увеличивает боковой воздух, а не длину абзаца.

---

## 5. Дёрганый scroll

### Root cause в предыдущем bootstrap

Старый editor path сочетал две плохие вещи:

```text
full source -> materialize every visual row -> one overflow_y_scroll div
```

и background event pump:

```text
every 32 ms:
    tick()
    cx.notify()   // всегда
```

То есть UI принудительно re-render'ился примерно 31 раз/сек независимо от того, менялось ли состояние. Это могло визуально конфликтовать с нативным scroll cadence и было особенно неприятно на ProMotion.

### v1.4

Editor теперь хранит GPUI `ListState` и рендерит `list(...)` с variable-height items. GPUI измеряет viewport + overdraw, а `splice()` сообщает только о строках, высота которых могла измениться.

Housekeeping timer оставлен только как coordination poll, но:

```text
if workspace.tick() changed state:
    cx.notify()
else:
    no redraw
```

Это устраняет известный искусственный redraw source. Настоящий scroll идёт через GPUI list primitive и хранит pixel offset.

**Важно:** это source-level fix, а не доказательство идеальной субъективной плавности. Нужна свежая native запись v1.4. Кроме того, projection пока перестраивается O(document) после edit — это отдельный Gate 2/3 performance gap, не scroll-layout gap.

---

## 6. Бесшовная macOS шапка

Использован штатный GPUI 0.2.2 API, без AppKit fork/Objective-C glue:

```rust
TitlebarOptions {
    title: None,
    appears_transparent: true,
    traffic_light_position: Some(point(px(16.0), px(16.0))),
}
```

GPUI документирует `appears_transparent` как скрытие default system titlebar для custom-drawn titlebar на macOS/Windows. Custom 48 px InkVault tab strip отмечен `WindowControlArea::Drag`, native red/yellow/green controls остаются системными и лежат поверх этой полосы.

Primary API references checked:

- https://docs.rs/gpui/0.2.2/gpui/struct.TitlebarOptions.html
- https://docs.rs/gpui/0.2.2/gpui/enum.WindowControlArea.html

Ожидаемый результат: одна dark application strip с traffic lights, а не native titlebar + второй InkVault tab bar под ним.

---

## 7. Визуальное сравнение с `ink-ref.png`

`boot-screen3.png` и reference были просмотрены side-by-side. Основные расхождения старого screenshot:

- отдельная native macOS titlebar;
- отсутствовала editor breadcrumb toolbar;
- sidebar/header слишком пустые;
- `.md` показывался в note tabs/tree;
- editor content занимал слишком большую ширину;
- нет bounded content measure;
- цвета editor/sidebar/tab strip заметно отличались;
- chrome controls/spacing были слишком условными;
- code/rules/live-preview выглядели как source, а не как reference presentation;
- bottom/status composition была проще reference.

### v1.4 geometry

```text
workspace             1380 x 860 logical px
activity rail           48 px
file tree              360 px
rail + tree            408 px = 29.6% workspace width
integrated tab strip    48 px
editor toolbar          40 px
status bar              24 px
readable column max    800 px
```

Эта пропорция sidebar почти точно соответствует supplied reference window.

### Reference palette sampled from image

```text
editor                 #1c2127
rail/tree              #181c20
tab/code surface       #282c34
selected tree row      #272b2f
primary text           #dadada
chrome text            #bfc6cf
pink accent            #ff82b2
blue accent            #2f80f2
code text              #e5c07b
separator              #35393f
```

Эти tokens находятся только в `crates/app/src/ui/shell.rs`.

### Chrome/content changes

- 48 px activity rail;
- dense 360 px tree;
- tree action toolbar;
- vault footer + help/settings placeholders;
- integrated tabs + New Tab;
- back/forward + centered breadcrumb + reading/more editor toolbar;
- status strip;
- note tabs/tree hide `.md` extension;
- placeholder controls show a 2.2 s transient notice;
- normal text wraps in a centered bounded column;
- horizontal Markdown rule renders as a rule outside active raw reveal;
- inactive fenced-code markers are hidden;
- pink strong/emphasis and blue link/H2/H3 accents target reference colors.

`docs/ui/reference-v1.4.md` records the visual contract and remaining verification boundary.

### Pixel-parity status

**NOT VERIFIED.** The artifact sandbox cannot run macOS GPUI, so no after-screenshot exists yet. v1.4 is tuned from the actual supplied reference values and geometry, but it would be dishonest to call it pixel-identical before the next native screenshot.

---

## 8. Placeholder controls

The following type of non-MVP chrome is allowed to exist visually now. Clicking it never silently fails: it shows a short notice and disappears automatically after ~2.2 s.

Examples include bookmark, right-sidebar, help, settings, sorting/collapse-all, back/forward history, reading mode and overflow menu.

This is deliberate: it lets the bootstrap shell match the reference without inventing product/domain subsystems before their handbook gate.

---

## 9. Search/index state

The old screenshot showed `Indexed 0 notes` despite visible notes. v1.4 retains the corrected indexing path added after that screenshot:

- initial index counts total Markdown nodes;
- unreadable notes are counted/reported instead of silently skipped;
- progress uses processed/total;
- watcher/save deltas enqueue incremental index updates;
- final status reports `Indexed X/Y notes` and unreadable count when non-zero.

A native smoke must explicitly verify that a non-empty test vault reaches its real count and that Cmd+Shift+F returns indexed content.

---

## 10. Handbook readiness audit

### Gate 0 — PARTIAL

Already evidenced:

- prior native `cargo run -p inkvault-app` compiled all three crates and launched.

Still required for **this v1.4**:

- resolver-generated `Cargo.lock` in delivered/working checkout;
- `cargo fmt --all --check`;
- clippy `-D warnings`;
- workspace tests;
- `cargo deny`;
- release build.

The artifact sandbox has no Rust toolchain, therefore these are NOT-RUN, not passed.

### Gate 1 — OPEN, earliest architecture blocker

Implemented foundation pieces:

- Floem editor adapter;
- source byte coordinates;
- UTF-16 conversion utilities;
- selection/clipboard/undo/redo paths.

Missing:

- GPUI `EntityInputHandler`/`ElementInputHandler`;
- marked-text composition;
- candidate bounds;
- real Japanese/CJK IME acceptance;
- shaped x/y hit testing.

Launching/ASCII typing does not satisfy this gate.

### Gate 2 — OPEN

Implemented:

- `tree-sitter-md` `MarkdownParser`/`MarkdownTree` worker;
- `SyntaxSnapshot` representation;
- source-preserving `DisplayMap`/reveal model.

Missing architectural wiring:

- `EditorViewState` still builds the live projection from source using `build_display_map(...)`;
- latest revision-matched `SyntaxSnapshot` is not yet projection authority.

### Gate 3 — PARTIAL, materially improved

Fixed in v1.4:

- GPUI `ListState` / `list` viewport;
- variable row heights;
- `splice` invalidation;
- no whole-document scroll element;
- no unconditional 32 ms repaint.

Still missing:

- bounded/incremental projection after editing; current projection rebuild remains O(document);
- authoritative 5 MiB / 100k-line benchmark;
- native scroll-jump and width-change acceptance.

### Gate 4 — PARTIAL

Implemented:

- atomic replacement;
- expected-base fingerprint guard;
- explicit conflict state;
- stale save revision protection;
- close-tab waits for save;
- Keep Mine / Reload Disk / Save Copy.

Missing:

- whole-window/whole-app should-close durable flush/interception;
- complete open-document external rename/delete transitions;
- native race/error filesystem matrix.

### Gate 5 — PARTIAL

Implemented:

- scan/reconcile;
- native watcher + 2 s polling fallback;
- Nucleo Quick Open;
- SQLite FTS5 worker;
- interrupt/generation stale-result suppression;
- incremental index wiring.

Missing evidence:

- 20k vault benchmark;
- event-storm acceptance;
- actual latency numbers on target Mac.

### Gate 6 — PARTIAL

Improved/implemented:

- reference-oriented shell;
- tabs/tree/editor/status;
- create note/folder;
- Open Vault;
- Quick Open/global search;
- autosave/conflict UI;
- placeholder notices.

Still missing:

- rename/move/trash user UI;
- real local-image painting;
- full rendered link/wikilink navigation;
- settings UI;
- final Gate-1 editor interactions.

### Gate 7 — OPEN

Signing/notarization/package/Gatekeeper/release smoke remain later.

### Readiness conclusion

**Нет, handbook foundation ещё нельзя объявить завершённым.** Но v1.4 уже устраняет видимые runtime/UI defects, которые мешали использовать bootstrap как реальную программу. Если fresh native v1.4 build + smoke green, репозиторий можно использовать как рабочую основу следующей bootstrap итерации. Следующую архитектурную разработку нужно начинать с Gate 1, а не с новых features.

---

## 11. Verification performed in artifact sandbox

### PASSED

- `bash -n scripts/source-audit.sh`;
- all workspace TOML manifests parse;
- `rust-toolchain.toml` parses;
- `about.toml` parses;
- `packager.json` parses;
- bundled reference and before screenshot decode successfully;
- archive preflight: no `target`, nested `.git`, SQLite/WAL/SHM, compiled libraries, `.DS_Store`;
- source audit: **47 PASS**;
- exact requested source patterns present for transparent titlebar, direct create handlers, bounded wrapping, GPUI List, conditional redraw, index/reconcile wiring.

### FAILED / OPEN

- source audit: **1 FAIL — `Cargo.lock` not present in artifact workspace**.

A lockfile is resolver output. It was not fabricated. The user's native checkout that ran Cargo may already contain one; preserve it.

### NOT-RUN

Because this environment has no `cargo`, `rustc`, `rustup`, `rustfmt`, `just`, `cargo-deny` or `cargo-packager`:

- v1.4 Rust compilation;
- rustfmt;
- clippy;
- tests;
- cargo-deny;
- release build;
- GPUI launch;
- macOS visual comparison after changes;
- IME tests;
- 20k/5 MiB benchmarks;
- package/sign/notarize.

The supplied `boot-fix3` native log is preserved as **previous-version native evidence**, not silently reused as proof that v1.4 compiles.

Evidence files:

```text
docs/build/evidence/boot-fix3-macos-2026-09-03.md
docs/build/evidence/source-audit-v1.4.log
docs/build/evidence/native-verification-v1.4.log
docs/build/evidence/handbook-static-audit-v1.4.log
docs/build/evidence/archive-preflight-v1.4.log
docs/ui/ink-ref.png
docs/ui/boot-screen3-before-v1.3.png
docs/ui/reference-v1.4.md
```

---

## 12. Exact next native commands

Run in the extracted v1.4 repository on the same Mac:

```bash
test -f Cargo.lock || cargo generate-lockfile
cargo metadata --format-version 1 --locked
cargo tree -d --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
cargo build -p inkvault-app --locked
cargo run -p inkvault-app --locked -- /absolute/path/to/disposable-vault
cargo report future-incompatibilities --id 1
```

Then execute the interactive smoke in `docs/build/verification.md` and capture a new screenshot at approximately the same window geometry as the supplied reference.

If the first native command exposes another pinned-GPUI API mismatch, fix that diagnostic before proceeding to visual tuning. If compile is green but the screenshot still differs, tune only `ui/shell.rs`, `ui/sidebar.rs`, `ui/editor.rs` and the shell render functions; do not redesign core/search/save to chase pixels.

---

## 13. Files materially changed in v1.4

```text
crates/app/src/bootstrap.rs
crates/app/src/models/app_model.rs
crates/app/src/models/editor_view_state.rs
crates/app/src/models/vault_model.rs
crates/app/src/app_events.rs
crates/app/src/ui/editor.rs
crates/app/src/ui/editor_block.rs
crates/app/src/ui/shell.rs
crates/app/src/ui/tab_bar.rs
crates/app/src/ui/window.rs
crates/core/src/display_map/builder.rs
crates/core/tests/display_map_golden.rs
crates/core/tests/vault_integration.rs
scripts/source-audit.sh
README.md
CHANGELOG.md
docs/build/verification.md
docs/ui/reference-v1.4.md
```

Some files in this list originated in the immediately preceding v1.3 UI preparation and are included here because v1.4 is the first delivered full-project artifact containing the complete runtime/UI correction set.

---

## 14. Known blockers deliberately not hidden

1. No artifact-side `Cargo.lock`.
2. No native compile of the changed v1.4 tree yet.
3. Gate 1 native IME/text-service implementation incomplete.
4. Gate 2 MarkdownTree is not live projection authority.
5. Projection rebuild after edit is still O(document).
6. Whole-window durable close is incomplete.
7. External rename/delete open-document semantics are incomplete.
8. Rename/move/trash UI is incomplete.
9. Local image syntax still paints a placeholder instead of the real image.
10. Pixel parity cannot be certified until the next native v1.4 screenshot.
11. Transitive future-incompatibility warnings need a controlled upstream/dependency follow-up.

None of these are described as passed in this report.

---

## 15. Final artifact verification

Final project artifact:

```text
inkvault-bootstrap-v1.4-fixed.zip
```

Archive verification performed after the final source/evidence update:

- `unzip -t inkvault-bootstrap-v1.4-fixed.zip` — **PASSED**, no compressed-data errors;
- forbidden archive entries check for `target/`, `.git/`, SQLite/WAL/SHM files and `.DS_Store` — **PASSED**, none found;
- archive entry count — **191**;
- `scripts/source-audit.sh` — **47 PASS / 1 FAIL**; the only static failure is the deliberately absent artifact-side `Cargo.lock` required by handbook Gate 0;
- native Rust verification for this modified v1.4 tree — **NOT-RUN** in the artifact sandbox because `cargo`, `rustc`, `rustup`, `rustfmt`, `just`, `cargo-deny`, and `cargo-packager` are unavailable;
- the latest real macOS evidence remains `boot-fix3`: the immediately preceding project compiled and launched successfully, with two local dead-code warnings and transitive future-incompatibility notices. Those two local warnings are corrected in v1.4 source, but that correction still requires the next native rerun.

ZIP SHA-256:

```text
ba6501bb440d66a03f0e5e30eb6a35eff74c4e2b8ede2f89543c555d7a8b342a
```

### Next native acceptance commands

Run these from the extracted repository on the same Apple Silicon macOS machine used for `boot-fix3`:

```bash
cargo fmt --all -- --check
cargo run -p inkvault-app --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
cargo build --workspace --release --locked
```

Then perform the interactive smoke in `docs/build/verification.md`, with special attention to:

1. create note and create folder buttons;
2. creating inside the currently selected folder;
3. wrapped body text staying inside the readable column;
4. smooth pixel scrolling on a long note;
5. transparent/integrated macOS titlebar and correct traffic-light placement;
6. initial indexing and global search;
7. visual screenshot comparison against `docs/ui/ink-ref.png`.

Until that rerun exists, v1.4 is a corrected **bootstrap candidate**, not a claimed native-green or pixel-identical release.
