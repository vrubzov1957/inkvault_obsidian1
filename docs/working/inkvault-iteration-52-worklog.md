# Iteration 52 — working doc (reconnaissance map + hypotheses + plan + execution log)

**Date:** 2026-10-01 

Written **before** any edit, so the work survives context loss. Read §0 (jurisdiction), then §2 (map)
for the item you are touching, then §6 (execution log) for what is already done.

---

## 0. Baseline / jurisdiction

- Repo: `/Users/user/Dev/inkvault_obsidian1` — InkVault, a Rust + GPUI 0.2.2 Markdown vault editor
  (Obsidian analog). Workspace members: `crates/{app,core,markdown-cleanup,plugin-runtime,search-index}`.
- Baseline commit: `8504876` ("feat: add system file association, inline title scroll, minimap drift
  lock, and Read Aloud improvements") — that **is** iteration 51. Tree was **clean** at start.
- This is **iteration 52**. Report → `docs/iteration_reports/inkvault-iteration-52-report.md`.
- **No result zip** — the maintainer has repo access, so no archive is produced.
- Constitution (unchanged):
  - `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` is **frozen** — append-only
    amendments (`## 35.NN.`) only; never edit existing text.
  - `docs/adr/NNNN-*.md` are frozen once accepted. Behaviour changes land as a **new** ADR.
    Next free ADR number: **0045** (highest existing is `0044-iteration-51-...`).
  - `docs/adr/README.md` is the one index file that gets appended to.
- Verification bar (all four, plus non-vacuity probes for every new/changed guard):
  - `bash ./scripts/source-audit.sh`  (`just` is NOT on the agent PATH)
  - `cargo fmt --all --check`
  - `cargo clippy --workspace --all-targets --locked -- -D warnings`
  - `cargo test --workspace --locked`
  - Toolchain: `export PATH="/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH"`.
  - Probe harness pattern: `/tmp/guard_probe51b.py` (asserts clean=pass → injected=fail →
    restored=pass). Never run the audit concurrently with a mutation probe.
- Iteration 51 carry-over status (verified this iteration, **all closed**):
  - release build `unused variable: rename_scroll` warning → **gone** (fresh `cargo build -p
    inkvault-app --release --locked` emits only the environmental `rust-objcopy`/libLLVM warning).
  - guard non-vacuity → **8/8** (`/tmp/guard_probe51b.py`), so the iteration-51 report's claim is true.
  - worklog §5.2 corrected to a closing status.

---

## 1. The four requested changes (user's own wording, kept verbatim)

1. **Spoken-line highlight must respect soft wrapping + be lighter.**
   «по эвристической подсветке читаемого — не учитывает переносы — если длинная строка. А визуально
   5 строк то подсвечивается 5 строк а должна одна строка, вычисленная какая эвристически по
   длительности… сначала вроде нормально разбивало, подсвечивая одну строку, затем в другом файле
   включили — там уже всю длинную строку (визуально несколько строк) начало подсвечивать. А также
   подсветку читаемой строки измени — сейчас сделал тёмно-жёлтым или прозрачным, темнее оригинала, а
   нужно сделать чуть светлее/прозрачнее — совсем еле-еле чтобы выделялось, подумай как сделать.»
2. **Pause/Play must resume inside the chunk.**
   «некоторая проблема с Пауза/воспроизведение механизмом ттс аудио. когда поставили на паузу, то
   потом когда жмём плей оно не продолжает с места, в каком остановился (хотя если пауза менее 5
   секунд между нажатиями была, может верно продолжить), а перескакивает на следующий чанк — что не
   верно. нужно доработать чтобы правильно запоминать в памяти и отслеживать верно и позицию внутри
   чанка (и для воспроизведения и подсветки строки из пункта 1) — чтобы не терять воспроизведение (но
   само собой чтобы сбрасывалось верно когда переход между чанками, завершение или стоп идёт — чтобы
   не мешал этот механизм ни в чём).»
3. **Tab context menu: "Unlock" → a state label.**
   «нужно немного изменить в контекстном меню нажатия правой кнопки мыши на таб — там lock/unlock
   есть — этот unlock переименовать в locked (так как галочка рядом и описывать состояние вернее чем
   действие).»
4. **Right pane (Obsidian-style) with an outline view.**
   «реализовать механизм правого pane как в obsidian — кнопочка вверху (справа от фулскрин эдитора)
   показывает/скрывает правый pane-sidebar, ширину которого можем настраивать мышкой как и основной
   левый сайдбар. Внутри в теории может быть несколько режимов, но сейчас фокусируемся на виде
   outline (заголовки, с навигацией к этому месту при клике на заголовок); переключение режимов —
   через мелкие иконки внизу этой панели (мелкие, размер как над vault переключателями
   создать/фокусировка; мелкие, отцентрованы по вертикали; активный цветом акцента — в классик
   сиреневый у нас — а не активный серый), пока только outline-иконка и один режим, но архитектурно
   нужно уже заранее проектировать, чтобы в будущем иной функционал легче реализовать (может чат-бот с
   ИИ, может содержимое плагина, который запросит pane).»

---

## 2. Map of the area (verified line numbers, `8504876`)

### 2.1 Read Aloud spoken-line highlight (items 1a / 1b)

`crates/app/src/ui/window.rs`

| What | Line |
|---|---|
| `read_aloud_chunk_started_at: Option<Instant>` field | 5029 |
| `read_aloud_started_index: Option<usize>` field | 5030 |
| `read_aloud_line: Option<(DocumentId, Revision, Range<SourceOffset>)>` field | 5034 |
| their initialisers | 5397–5399 |
| `SpeakEventKind::Started` handler — anchors the wall clock | 5643–5653 |
| pump call `changed |= self.update_read_aloud_line();` | 5753 |
| `estimate_read_aloud_line()` | 6118 |
| `update_read_aloud_line()` | 6153 |
| pure `read_aloud_offset_in_chunk(span_start, span_end, fraction)` | 32306 |
| pure `source_line_range_at(source, byte)` | 32321 |
| render: `read_aloud_line` filtered by document+revision | 29426–29432 |
| `editor_block_has_dynamic_decorations(... read_aloud_line ...)` | 28946 (param 28952, use 28964) |
| `BlockDecorations` built for the row | 29532–29539 |
| `render_editor_block` | 30574 |
| rich/wrapped text element (`StyledText` + `.whitespace_normal()` + `w_full()`) | 31132–31175 |
| caret canvas (proves child order == paint order) | 31176–31203 |

`crates/app/src/ui/editor_block.rs`

| What | Line |
|---|---|
| `const READ_ALOUD_LINE_ALPHA: f32 = 0.32;` | 19 |
| `BlockDecorations.read_aloud_line: Option<Range<SourceOffset>>` | 33 |
| `visible_read_aloud_line` (source range → visible range) | 216–233 |
| `HighlightOverlays.read_aloud_line: Option<&Range<usize>>` | 493 |
| band applied as a `HighlightStyle.background_color` | 573–577 |

Colour chain: `SEARCH_MATCH_BG` = `crates/app/src/ui/shell.rs:20` →
`ThemeColorRole::SearchMatchBackground` → `ThemeColors.search_match_background`;
**classic dark = `rgba(0x6f5d24ff)`** (`theme/model.rs:183`), light = `rgba(0xf2d96b99)` (`:227`).

### 2.2 TTS pause / resume (item 2)

`crates/app/src/plugins/read_aloud.rs`

| What | Line |
|---|---|
| `enum WorkerRequest { Queue, SkipTo, Pause, Resume, Stop }` | 162 |
| `struct PlayingChild { child, request, started_at, deadline, _prepared_audio }` | 173 |
| `struct WorkerState { playing, prepared, synthesis, waiting, paused, pause_started, last_boundary, next_segment, … }` | ~230–270 |
| `ReadAloudState` (UI mirror) + `deferred_finished` | 428 |
| `pause()` / `resume()` / `stop()` | 603 / 615 / 631 |
| `seek_preserving_buffer()` | 645 |
| `completed()` — defers `Finished` while `Paused` | 665 (679–683) |
| worker loop | 711 |
| `handle_worker_request` | 754 |
| `poll_playback` — early-returns while `state.paused` | 909 (913) |
| `start_prepared` — gated on `state.paused` | 1316 (1317) |
| `pause_worker` → `/bin/kill -STOP` | 1388 |
| `resume_worker` → `-CONT`, `deadline += paused` | 1403 |
| `spawn_system_speech` (macOS `/usr/bin/say`) | 1475 |
| `signal(child, "-STOP"/"-CONT")` | 1510 |

`crates/app/src/plugins/tts_host.rs`: `spawn_prepared_audio` 1156 → `spawn_audio_player` 1773
(macOS `/usr/bin/afplay`); Windows pause/resume via a control file 1166–1180.

`crates/app/src/ui/window.rs`: `toggle_read_aloud` 6812; `drain_media_session_events` 6722;
`sync_media_session` 6763 — **the comment at 6791 states outright that elapsed-within-chunk is not
tracked**; `close_read_aloud_panel` 6253; `move_read_aloud` ~7087; `stop_read_aloud` 7139.

### 2.3 Tab context menu (item 3)

- `crates/app/src/ui/window.rs:27870–27881` —
  `checked_row("context-tab-lock", if locked { "Unlock" } else { "Lock" }, locked)`.
- `toggle_tab_lock` at 17959.

### 2.4 Right pane (item 4)

`crates/app/src/ui/window.rs`

| What | Line |
|---|---|
| root layout: topbar / tabbar / **body = sidebar + editor column** | 30049–30140 |
| `render_sidebar` (rail + content + resize handle) | 20409 (handle 20564–20628) |
| `render_topbar` | 22326 (controls 22356–22390) |
| `render_editor_focus_control` (the "fullscreen" button) | 22806 |
| `top_toggle_sidebar_button` (button pattern to copy) | 21525 |
| `begin_sidebar_resize` / `update_sidebar_resize` / `end_sidebar_resize` | 16714 / 16731 / 16744 |
| `sidebar_resize_owns_cursor` | 16727 |
| `sidebar_resize_active` / `sidebar_resize_hovered` fields | 5172 / 5176 |
| `SIDEBAR_RESIZE_GRAB_WIDTH` / `_OUTSIDE` / `_GROUP` consts | 170 / 171 / 172 |
| `editor_focus_mode_active` / `toggle_editor_focus_mode` / `sync_editor_focus_mode_panels` | 22715 / 22748 / 22735 |
| root mouse-move / mouse-up fan-out (must gain the pane resize) | 30161 / 30169 / 30186 |

`crates/core/src/session.rs`: `SIDEBAR_MIN_WIDTH`/`MAX`/`DEFAULT` 13–15; `AppSettings` 261;
`sidebar_width` 275; `sidebar_visible` 276; `normalize()` 366; `APP_SETTINGS_SCHEMA = 13` (24).

Outline data source: `document.editor.source()` → `String`; navigate with
`document.editor.set_cursor(SourceOffset(byte), false)` + `self.editor.pending_scroll_source_line`
(the pattern used by `ensure_current_read_aloud_visible`, 6566–6606). Heading classification already
exists as `crates/core/src/markdown/projection.rs::classify_line` (99) → `LineStyle::Heading1/2/3/Heading`;
re-exported from `crates/core/src/markdown/mod.rs`.

Icons: `crates/app/src/ui/icons.rs` — constants + the `ALL` array (54–96), which the
`assets::tests::every_declared_icon_resolves_through_the_asset_source` test iterates; a new icon must be
declared **and** registered in `crates/app/src/assets.rs` **and** present as an SVG file.

### 2.5 Theme role plumbing (needed by 1b)

Adding a role touches: `ThemeColorRole` enum (`theme/mod.rs:32`), the `color()` match (`:110`), the
role list at `:356`, `ThemeColors` struct (`theme/model.rs:128`), `classic_dark()` (`:171`),
`light()` (`:215`), and the JSON `apply!` mapping (`:298`).

---

## 3. Hypotheses and root causes

### 3.1 Item 1a — why the whole wrapped line is banded (CONFIRMED by reading)

- A `VisualBlock` is **one source line** (`display_map/model.rs:129`, and
  `DisplayMap`'s doc comment at `:171`: "Editing mode normally has one visual block per physical source
  line"). The block text is rendered with `.whitespace_normal()` + `.w_full()`
  (`window.rs:31141–31150`), so **GPUI wraps it into several visual rows inside one block**.
- `estimate_read_aloud_line` (6118) converts the audio fraction to a byte offset and then
  `source_line_range_at` (32321) widens that byte to the **entire source line**. That range is painted
  as one `HighlightStyle` background (`editor_block.rs:573`) over the block's text, and GPUI replays it
  on **every** visual row the block wraps into → the whole wrapped paragraph is banded.
- In the file where it "worked", the source line did not wrap, so source-line == visual row by
  accident. That is exactly the user's "at first it split normally, then in another file it lit the
  whole long line".
- **Fix direction:** the band must be one **visual row**. The wrap geometry is only known from the
  shaped layout, which is produced *after* the highlight runs are decided — so the band cannot be
  narrowed by editing the `HighlightStyle` run. GPUI's `TextLayout` exposes
  `line_layout_for_index(byte) -> Option<Arc<WrappedLineLayout>>` and
  `position_for_index(byte) -> Option<Point<Pixels>>` (both public, `gpui-0.2.2/src/elements/text.rs`),
  which give the wrapped row and its `y`. Therefore: paint the band as an explicit quad **behind** the
  glyphs, from a canvas placed **before** the text child (child order == paint order; the caret canvas
  at 31176 proves the ordering, since it paints *over* the text).

### 3.2 Item 1b — why the band reads as "darker than the original"

`search_match_background` in classic dark is `#6f5d24`, a **dark** yellow. Composited at α=0.32 over
`#1c2127` it darkens the row. The user wants the opposite: a barely-visible *lighter* band. No existing
role is a light translucent yellow (`markdown_highlight_background` is `#5f5224cc` in dark — also
darker). **Fix direction:** add a dedicated theme role `ReadAloudLineBackground` whose value is a light
yellow at low alpha in both palettes, and paint the band with it.

### 3.3 Item 2 — pause/play advancing to the next chunk

Two independent defects, both consistent with the user's report:

1. **The UI wall clock never freezes.** `read_aloud_chunk_started_at` is set once on `Started` (5647)
   and read as `started_at.elapsed()` (6138). Pausing does not touch it, so the "position inside the
   chunk" keeps running while paused and jumps forward on resume — the spoken-line band and the media
   session both inherit the drift. `sync_media_session` even documents that elapsed is *not* tracked
   (6791).
2. **The chunk can be marked finished while paused, and `resume()` then advances the index.**
   `ReadAloudState::completed()` defers a `Finished` event into `deferred_finished` while the status is
   `Paused` (679–683), and `resume()` immediately replays it through `completed()`, which increments
   `index` (702). Any `Finished` that lands after the user's pause — a late player exit, or a chunk that
   was already at its end — therefore converts "resume" into "next chunk". The worker's own
   `state.paused` gate (`poll_playback` 913, `start_prepared` 1317) is correct; the defect is that the
   *UI* has no notion of "where inside the chunk we are" to distinguish "resume" from "advance".

**Fix direction:** track elapsed-within-chunk explicitly in the UI — freeze it on pause, continue on
resume, and reset it on chunk transition / completion / stop / seek. Use the same value for the
media-session elapsed and for the line estimate so the band cannot drift while paused. Re-examine
whether `resume()` should replay `deferred_finished` at all when the deferred chunk is the *current*
one (it should stay on the chunk and let the worker re-start it, not advance).

### 3.4 Item 3 — trivial

The row is a `checked_row`; with a checkmark the label should name the state, so `"Unlock"/"Lock"`
becomes `"Unlocked"/"Locked"` (the user's rationale — "describe the state, not the action" — applies to
both halves; flagged in the report as an interpretation).

### 3.5 Item 4 — architecture

Mirror the left sidebar exactly: a `right_pane_visible` + `right_pane_width` pair in `AppSettings`
(core), a toggle button in the topbar to the **right of** `render_editor_focus_control`, a resize grab
band on the pane's **left** edge reusing the `SIDEBAR_RESIZE_*` pattern, and a mode enum
(`RightPaneMode`) so future modes (AI chat, plugin panes) are additive. Only `Outline` ships now.

---

## 4. Plan

1. **1a/1b** — replace the source-line band with a paint-time single-visual-row band:
   - store the estimate as an **offset** (`Option<(DocumentId, Revision, SourceOffset)>`), not a range;
   - drop the `read_aloud_line` `HighlightStyle` run from `editor_block.rs`;
   - in `render_editor_block`, when the offset falls inside the block, capture the row's
     `EditorTextLayout` and paint one quad for `position_for_index(offset).y` with the row's
     `line_height`, from a canvas that precedes the text child;
   - add `ThemeColorRole::ReadAloudLineBackground` (light yellow, low alpha) and use it.
2. **2** — add `read_aloud_chunk_elapsed: Duration` + `read_aloud_pause_started_at: Option<Instant>`;
   freeze on pause, resume on play, reset on `Started`/stop/seek/completion; feed both the media
   session and the line estimate; fix `resume()` so a deferred `Finished` for the current chunk does not
   advance the index.
3. **3** — `"Unlocked"/"Locked"` in the tab context menu.
4. **4** — `RightPaneMode` + settings fields + topbar toggle + resizable pane + outline view +
   mode switcher strip.
5. Guards, ADR-0045, handbook `35.32`, ADR index line, report.

---

## 5. Verification plan

- Four-command bar (see §0) + `bash -n scripts/source-audit.sh` before every audit run.
- Non-vacuity probe for **every** new/changed guard, using the `/tmp/guard_probe51b.py` pattern.
  Remember the two ways probes lie (non-unique anchor; mutation that only extends the asserted string).
- For item 4 the pane is new UI with no headless harness — the honest verification is: the settings
  round-trip test, the pure outline-extraction tests, the pure mode-transition tests, plus the audit
  guards. Say so in the report rather than claiming a UI test that does not exist.

---

## 6. Execution log

**Final state: items 1–4 are functionally complete; item 5 (guards + ADR + handbook + report) is complete.**
Item 2's "worker half" is **decided, not open** — see the note under the row and §3.3.
**The rows for 1a, 1b and 4 below describe the state as of the first verification bar. The build then
rejected all three — the band's paint order and width, the band's alpha, and the pane toggle's side —
and they were corrected in §6.3 / ADR-0046. Read those rows as history, not as current behaviour.**

| # | Item | Status |
|---|---|---|
| 1a | spoken-line band narrowed to the visual row | **done** — `BlockDecorations.read_aloud_offset` (a point, not a range); the band is a paint-time quad built from the shaped layout (`position_for_index` + `line_height()`) and inserted as a child *before* the text, so it paints behind the glyphs. `estimate_read_aloud_line`→`…_offset`; `source_line_range_at` deleted; the `HighlightStyle` run removed from `push_composed_highlights`. |
| 1b | spoken-line band lighter (new theme role) | **done** — `ThemeColorRole::ReadAloudLineBackground` (dark `rgba(0xffe9a324)`, light `rgba(0xf2c94c38)`), token `READ_ALOUD_LINE_BG`, JSON override key `read_aloud.line_background`. Chosen over reusing `search_match_background`, which is a *dark* yellow in classic dark and therefore darkens the row at any alpha — the exact complaint. |
| 2 | pause/resume keeps the position inside the chunk | **done** — `read_aloud_chunk_elapsed` + `read_aloud_pause_started_at` + pure `read_aloud_position()`; `pause_/resume_/reset_read_aloud_clock()` wired into pause, resume, retry, stop, close, plan start, seek (after the no-op early return), the document-change auto-pause and the "keep old text" resume; `sync_media_session` publishes the real quantised in-chunk elapsed instead of `Duration::ZERO`. **Worker half decided, not open:** `resume()` keeps replaying a deferred `Finished`, because the worker has already committed irreversibly to `next_segment` and dropping the replay would desynchronise audio from highlight. What changed is that the *position* no longer crosses the boundary — `resume_read_aloud_clock` re-anchors only when `resume_keeps_the_chunk(started_index, index)` says the index did not move, and zeroes the accumulated time otherwise. Rationale + the reviewed-and-rejected alternative are in ADR-0045 §2. |
| 3 | tab lock menu label describes state | **done** — `checked_row("context-tab-lock", if locked { "Locked" } else { "Unlocked" }, locked)`. Both halves were relabelled: the user's rationale ("a checkmark is next to it, so describing the state is more accurate") applies to the checked half as much as the unchecked one. Flagged in the report as an interpretation. |
| 4 | right pane + outline + mode switcher | **done** — core: `markdown/outline.rs` (fence-aware ATX extraction, 8 tests), `RightPaneMode` + settings fields + `normalize()` clamp + tests. App: `ui/right_pane.rs` (geometry + the `RightPaneContent` host enum + 4 tests), topbar toggle right of the editor-fullscreen control, delta-based left-edge resize with hover affordance, outline list with click-to-navigate, bottom mode switcher strip, own scrollbar kind, three render-telemetry stages. |
| 5 | guards + ADR-0045 + handbook 35.32 + report | **done** — the iteration-51 spoken-line guard was *replaced* (it pinned `source_line_range_at` / `read_aloud_line` / `READ_ALOUD_LINE_ALPHA`, the very constructs this iteration deleted) by four new guards; ADR-0045, handbook amendment `## 35.32.`, the ADR index line and the iteration report are written. |

### 6.1 Environment notes picked up while working

- **BSD `grep` has no `\|` BRE alternation.** `grep -n 'a\|b' file` silently returns *nothing* on this
  host. Use `grep -E`, or the Grep tool. This cost a false "the edit is missing" reading of
  `session.rs` mid-iteration.
- `grep --include=*.rs` must be quoted under zsh or it is glob-expanded and errors out.
- **`MouseMoveEvent` carries no window size** (`gpui-0.2.2/src/interactive.rs:335`: only `position`,
  `pressed_button`, `modifiers`). The left sidebar can derive its width from an absolute x because it is
  anchored to the window's left edge; a right-docked pane cannot without the window width, so its resize
  is **delta-based** off the width captured at drag start.

### 6.2 Probe round 2 — three guards could not fail, and two new traps

The first probe run reported `non-vacuous 25/28`. All three holes were real, and each needed a
*different* fix — which is the point of running the probe rather than trusting the guards.

| Hole | Why it could not fail | Fix |
|---|---|---|
| band: theme override key | the guard asserted `"read_aloud.line_background" in model`, and the key is written **twice** (the serde rename on the refinement field, and the `apply!` call). Renaming only the `apply!` key left the other occurrence, so the assertion still held. | pin each site by its own shape: assert the `#[serde(rename = …)]` attribute *and* the whole `apply!(read_aloud_line_background, "read_aloud.line_background");` call. |
| clock: heading click resolves the source line | the mutation touched `activate_outline_heading`, but the **clock** guard never reads that function — the case was filed under the wrong guard. | moved the case to the right-pane guard and asserted the resolution (`source_line_index_at(&source, offset)`, `pending_scroll_source_line = Some(line)`) there. |
| pane: `outline_headings` visibility | the guard used `tree_grep_q -u "fn outline_headings"`, which still matches once `pub` is dropped. | search for `pub fn outline_headings`. |

Two fresh traps, both worth remembering because they cost a probe cycle each:

- **An apostrophe inside a `bash -c '…'` guard body closes the shell string.** A comment reading
  "the refinement field's serde rename" broke `bash -n scripts/source-audit.sh` at a line *twenty lines
  further down*, which is a misleading place to be told about it. `bash -n` before every run is what
  caught it. Same class of bug as a literal `'` in an assertion — use `\"` escaping, as `PY52C` already
  did.
- **A guard assertion can be wrong about the receiver and still look plausible.** I asserted
  `self.editor.set_cursor(offset, false)`; the code says `document.editor.set_cursor(offset, false)`.
  The guard then failed on the *clean* tree, and because the guard body is one `&&` chain plus a
  heredoc, all ten of its probe cases reported `BROKEN` rather than just one — a single wrong assertion
  is indistinguishable from a wholly broken guard until you read the body.

The harness ended up at `~/.workbuddy-ai/skills/inkvault-guard-probe/` (SKILL.md + `guard_probe.py` +
this iteration's 28-case list as a worked example) rather than in `/tmp`, which is wiped between
sessions. Verified by running it end to end against the real audit: `non-vacuous 28/28`.

### 6.3 Post-test corrections — the build rejected three of the four decisions

The packaged build was run, and three behaviours came back wrong. All three were *deliberate* in
ADR-0045, so they are corrections of decisions rather than bug fixes — which is why they land in
ADR-0046 (plus handbook `35.33`) instead of as edits to the frozen ADR-0045.

| # | Item | Status |
|---|---|---|
| 1a′ | the band must be visible over the chunk, and only as wide as the row's text | **done** — the band child moved from **before** to **after** the text child (so it composites over the opaque chunk highlight instead of being covered by it); new `EditorTextLayout::row_text_extent` sizes it from the shaped line's wrap boundaries and `LineLayout::x_for_index` instead of `bounds().size.width`; the two `ReadAloudLineBackground` alphas raised (dark `…3c`, light `…4d`) because the band now shifts an already-yellow background. |
| 2′ | a resume must not jump to the next chunk | **done** — root cause is that `SIGSTOP` stops the *process*, not the audio *device*: the queued samples drain, afplay exits **successfully**, and `poll_playback` read that as "chunk finished". `PlayingChild` gained `audio_seconds` / `paused_total` / `paused_at`; `audible_elapsed` + the pure `playback_ended_early` decide it; a drained exit re-queues the **same** chunk and publishes no `Finished`. An unmeasured duration is never second-guessed. |
| 4′ | the pane toggle belongs **left** of the fullscreen control | **done** — `render_topbar` order flipped to document-more → pane → fullscreen, so fullscreen stays rightmost. |

Probe round 3: **`51/52` first, then `52/52`.** The one hole was a *fifth* vacuity category, new to
this iteration: the guard's `body(name) = s[index("fn "+name) : index("\nfn ", start+10)]` slices to the
next top-level `fn`, so it **swallows the `struct PreparedSynthesis` that follows the predicate** — and
that struct has an `audio_seconds: Option<f64>` field, which satisfied the assertion even after the
*parameter* was mutated to a required `f64`. Fixed by asserting the whole signature. Recorded in
`SKILL.md` §5 as category 5.

The band guard also had to be re-scoped: it asserted `"bounds.size.width" not in band`, but that width
legitimately survives as the `unwrap_or` fallback used when the row extent is unavailable — so the
assertion now applies to the painted quad only. The case list grew from 28 to **52** cases.

---

## 7. Risky assumptions — status at the end of the iteration

- `TextLayout::position_for_index` returns **absolute** coordinates, so the quad can be handed
  straight to `paint_quad`. — **Verified in the gpui source** (`elements/text.rs:517–527`): it seeds
  `line_origin` from `bounds.origin` (the prepaint bounds) and returns a `Point<Pixels>` in that same
  space; `bounds()` (`:578`) and `line_height()` (`:583`) are absolute too. The band therefore takes
  `bounds.left()` for x, `bounds.size.width` for width, `position.y` for y and `line_height()` for
  height, with no conversion. This is exactly the pattern the caret canvas already uses
  (`caret_position_for_index` → `paint_quad(Bounds::new(position, …))`, `window.rs:31880–31902`), so
  the coordinate space is not a new assumption — it is a copied one.
- A canvas child placed **before** the text child paints behind it. — **Verified in the gpui source**:
  `Div::paint` iterates `self.children` in insertion order, and the caret canvas is the mirror-image
  proof — it is a *later* sibling and paints *over* the text. **This assumption was then contradicted by
  the build and reversed in ADR-0046:** being behind the text element also means being behind the
  *opaque* `search_match` highlight that element paints for the spoken chunk, so the band was invisible.
  The band is now a sibling **after** the text child, and the guard asserts that order instead. What
  survives unchanged is the gpui fact (insertion order is paint order); what was wrong was the
  conclusion drawn from it.
- The spoken row is always on the **rich** path. — **Verified by tracing the cache key**: the band's
  offset makes `editor_block_has_dynamic_decorations` true (`window.rs:29602–29623`), which takes the
  `dynamic_decorations` branch at `:30187` where `prepared_key` is `None`; `shaped_line` is
  `prepared_key.filter(…)` (`:30229`), so it is `None`, so `cached_line` is `None` (`:31803`) and the
  rich `else` branch — the one that builds the band — always runs for the spoken row. The
  placeholder/fast path cannot carry the band, and it does not need to.
- `AppSettings` gains fields under `#[serde(default)]`; no schema bump is required for additive fields.
  — **Confirmed** by the round-trip test added in `session.rs` plus the existing settings tests.
- **New assumption introduced this iteration, and *not* verified by execution:** the mode switcher's
  active/inactive colouring and the pane's resize feel are UI-only and have no headless harness. The
  audit pins the code shape (`if active { ACCENT } else { ICON_MUTED }`) and the pure geometry is unit
  tested, but "it looks right and drags right" needs the maintainer's eyes. Stated as a limitation in
  the report rather than claimed as tested.
