# InkVault — Iteration 52 report

**Date:** 2026-10-01  
**Status: SUCCESS, after one round of post-build corrections.** Native gates all green: audit
`PASS=716 FAIL=0`, clippy clean, `cargo fmt --check` clean, `560 tests passed / 0 failed`, and every new
or changed audit guard proven non-vacuous — but only after the probe rejected guards on **both** rounds
(three on the first, one on the third; see "The probe rejected three guards" and "Post-test
corrections"). The packaged build was then run, and it **rejected three of the four behaviours** — each
one a deliberate decision in ADR-0045, each replaced by a different decision in ADR-0046. Everything is
source-verified and unit-tested; no GUI interaction was possible in this environment — see "Checks" and
"Known limitations".**

Baseline: commit `8504876` (iteration 51). Working doc written before the first edit:
`docs/working/inkvault-iteration-52-worklog.md`.

## Diagnosis

Four field reports from the same session with the packaged application. Each one was reproduced in the
source **before** any edit:

1. the "line being spoken" band was a `HighlightStyle` byte range over a **source line**, and a
   `VisualBlock` is one source line — so a line that wraps into five visual rows banded all five;
2. the same band reused `search_match_background`, which is a **dark** yellow (`#6f5d24` in classic
   dark), so lowering its alpha darkened the row instead of lifting it;
3. the application had **no clock for the position inside the spoken chunk at all** — ADR-0044 said so
   in as many words — so a pause left the estimate and the OS media session advancing;
4. the tab lock row carried a checkmark **and** a command label; and there was no right-hand pane, no
   place for the outline the report asked for, and no shape for the panes that will follow it.

## Что сделано

> **Note added after the packaged build was tested.** §1 and §4 below describe these features as they
> were *first* implemented. The build then rejected three things: §1's paint order (behind the glyphs →
> invisible over the chunk), §1's width (the container → the row's text), §1's alpha, and §4's toggle
> side. All are corrected in **Post-test corrections** below and in **ADR-0046**. Read §1's paint-order
> paragraph and §4's toggle sentence here as the first attempt, not as current behaviour.

### 1. The spoken-line band is one visual row (first shape: painted behind the glyphs)

The band could not stay in the row's highlight list. `VisualBlock` is one source line
(`crates/core/src/display_map/model.rs`), the row is rendered with `.whitespace_normal()` and
`.w_full()`, and GPUI wraps it into as many visual rows as the text needs — replaying a byte-range
highlight on every one of them. The wrap points only exist **after** shaping, so the band moved to
paint time:

- `BlockDecorations.read_aloud_line: Option<Range<SourceOffset>>` became
  `read_aloud_offset: Option<SourceOffset>` — a **point**, deliberately. A range invites the
  source-line widening back; a point cannot be widened without a deliberate edit.
- `prepare` maps that offset onto the row's *visible* text (`PreparedBlock.read_aloud_byte`), which is
  where the source→visible mapping already lived. A hidden `# ` marker cannot capture the band: the
  mapping falls back to the run start for a replacement, and a test pins that (`"# Title"` at offset 6
  → byte 4, the `T`, not byte 6).
- The rich row render paints one quad at `position_for_index(byte).y`, one `line_height()` tall,
  spanning the layout's width — as a canvas child inserted **before** the text child, so `Div::paint`
  (which iterates children in insertion order) puts it behind the glyphs. The caret canvas in the same
  function is the proof of the ordering in the other direction: it is added after the text because it
  must paint on top.
- `source_line_range_at` is deleted; the widening it performed was the defect.

The colour is a new role, not a reuse. `ThemeColorRole::ReadAloudLineBackground` is a light yellow at
low alpha in both palettes (classic dark `rgba(0xffe9a324)`, light `rgba(0xf2c94c38)`), wired through
the role enum, the `color()` match, the role-list test array, `ThemeColors`, both palette constructors
and the JSON override key `read_aloud.line_background`. The requirement's "very barely visible" is what
the alpha encodes, and the sign is the opposite of the search-match yellow: a lift in either theme.

### 2. The position inside the chunk is an explicit clock with three operations

`WorkspaceWindow` gained `read_aloud_chunk_elapsed: Duration` and
`read_aloud_pause_started_at: Option<Instant>`, with one pure function owning the arithmetic:

```rust
read_aloud_position(accumulated, running) = accumulated + running.unwrap_or_default()
```

`read_aloud_elapsed_in_chunk()` applies it to the frozen part and the still-growing part, where the
growing part is `None` exactly while a pause is outstanding:

- `pause_read_aloud_clock()` folds the running part into the frozen part — called **before** the worker
  is signalled, so the estimate and the media session stop advancing at the same instant the audio
  does;
- `resume_read_aloud_clock()` re-anchors at `Instant::now()`, so the clock continues from the frozen
  value rather than from the wall clock — but **only while the resume stays on the same chunk**. A
  resume that also applies a deferred `Finished` has moved to the next chunk, and the new chunk must
  not inherit the previous position; that decision is the pure predicate
  `resume_keeps_the_chunk(anchored_index, current_index)`;
- `reset_read_aloud_clock()` drops all three fields, and is called from every boundary the report
  named: stop, panel close, a fresh plan, and a real seek. `SpeakEventKind::Started` re-anchors from
  scratch, which is what makes the rule complete — a boundary does not have to *remember* to clear the
  clock, because the transition installs a new one.

Two details are deliberate and now guarded:

- **A no-op seek keeps its position.** `seek_read_aloud_to` returns early when the target index is
  already current, and the reset sits *after* that early return. A "seek" that moves nothing is not a
  boundary, and resetting there would lose the position for no reason.
- **The media session is told a quantised elapsed.** `sync_media_session` publishes
  `Duration::from_secs(elapsed.as_secs())` for both `Playing` and `Paused`, replacing the literal
  `Duration::ZERO` and the comment that admitted elapsed was not tracked. Whole seconds, because the
  publish is change-gated and a sub-second value would rebuild the framework dictionary every pump for
  a number the system renders as a scrubber.

**The deferred-`Finished` replay is kept, and the report says why.** `ReadAloudState::completed()`
defers a `Finished` for the current segment while the status is `Paused`, and `resume()` applies it.
The worker commits to the next chunk as soon as a chunk's player exits and cannot un-commit, so a UI
that ignored the deferred event would leave the audio on chunk *n + 1* while the UI still highlighted
chunk *n*. The replay is the synchronisation. What was broken is that the *previous* chunk's position
was carried across that boundary — and that is what the clock reset fixes. Making `resume()` stay on
the current chunk was reviewed and rejected: it cannot fire for a pause that lands mid-chunk, because
`poll_playback` returns early while `state.paused` and the bounded playback deadline (minimum 120 s) is
skipped entirely while paused.

### 3. The tab lock row names the state

`checked_row("context-tab-lock", if locked { "Locked" } else { "Unlocked" }, locked)`. Both halves
change, not just the one the report named: "Lock" next to a tick is the same contradiction as "Unlock"
next to a tick, and changing one of the pair would make the pair read as "the checked one is the
action". This is the rule ADR-0043 already set for the spelling rows.

### 4. The right pane is a host with modes; the outline is its first mode

**The pane is chrome, a mode is content**, and the split is enforced by types:

- `RightPaneMode` (`crates/core/src/session.rs`) — `ALL` is the switcher order, `label()` is the
  tooltip, and the persisted identity is its serde name (pinned by a test, because renaming a mode in
  the UI must not migrate an existing settings file);
- `RightPaneContent` (`crates/app/src/ui/right_pane.rs`) — what a mode contributes, today
  `Outline { headings, active }` or `Empty(reason)`;
- `right_pane_content` matches on the mode and `render_right_pane_body` matches on the content.
  **Those two matches are the extension seam.** A future mode — an AI chat, a plugin-contributed
  surface — is a variant in each plus a body renderer, and it inherits the toggle, the width, the drag
  band, the persistence, the header and the switcher unchanged.

`crates/app/src/ui/right_pane.rs` holds only what can be reasoned about without a window: geometry
constants, the mode→icon/id/empty-message mapping, the drag arithmetic and the indent rule, all with
unit tests. The pane's *methods* stay next to the fields they read, because private fields of
`WorkspaceWindow` are not reachable from a sibling module.

**Width, toggle, drag.** The width lives in `AppSettings` (`right_pane_visible`, `right_pane_width`,
`right_pane_mode`), is clamped by `normalize()` to its own range independently of `sidebar_width`, and
persists through the same path. The toggle is a topbar control placed after the editor-fullscreen
control, as asked. The pane is a sibling of the editor column in the root body, and focus mode hides it
the same way it hides the sidebar.

The drag is **delta-based**, unlike the sidebar's, and that is a measured decision:
`MouseMoveEvent` carries no window size (`gpui-0.2.2/src/interactive.rs`: `position`,
`pressed_button`, `modifiers`). The sidebar derives its width from an absolute pointer x because it is
anchored to the window's left edge; a right-docked pane's width is `window_width - pointer_x`, so
`begin_right_pane_resize` captures `(pointer_x, width)` and `right_pane::width_after_drag` does the
rest — one pure, tested function that clamps to the same range `normalize()` enforces.

There is deliberately **no runtime mirror** of the visibility flag: the sidebar keeps
`app.sidebar_visible` only because the settings window previews it, nothing previews the pane, and the
vault's `VaultPresentationSettings` deliberately does not carry it — the pane is app chrome, not vault
state.

**The outline.** `crates/core/src/markdown/outline.rs` is a pure, tested line scan: ATX headings only,
fence-aware (a `#` inside a fence is not a heading, and a `~~~` fence does not close on backticks),
closing-`#`-aware, `#hashtag`-rejecting, and offset-correct on non-ASCII text. Setext underlines are
deliberately **not** recognised — an underline is ambiguous with a thematic break and with front-matter
delimiters, and a wrong guess puts a navigation target where the document has no heading. A heading's
offset points at its *text*, not at the `#` markers.

The pane list is virtualized (`ListState`, spliced by heading offset so typing below a heading does not
reset the scroll), the headings are revision-cached in `EditorViewState::outline_snapshot` exactly like
`document_stats_label`, and the pane has its own `ScrollbarKind::RightPane` so the thumb is draggable
rather than decorative. Clicking a heading reuses the search-jump path — `set_cursor`, then
`pending_scroll_source_line`, then `invalidate_projection` and a caret-blink reset — so a heading click
lands exactly where a search-result click lands and the keyboard returns to the editor.

The mode switcher is the sidebar toolbar's control size (26 px box, 15 px icon), centred, the active
mode in `ACCENT` and the rest in `ICON_MUTED`. `PANEL_RIGHT` and `OUTLINE` are new icons, declared in
`icons.rs`, in the `ALL` array the asset test iterates, registered in `assets.rs`, and present as SVG
files.

## Изменённые / новые файлы

| path | what and why |
|---|---|
| `crates/core/src/markdown/outline.rs` *(new)* | `OutlineHeading`, `outline_headings`, `active_outline_index`, `source_line_index_at`; 8 tests |
| `crates/core/src/markdown/mod.rs` | re-exports the outline API |
| `crates/core/src/session.rs` | `RIGHT_PANE_MIN/MAX/DEFAULT_WIDTH`, `RightPaneMode` (+`ALL`, `label`), the three `AppSettings` fields, the independent `normalize()` clamp, 3 tests (one replacing the iteration-51 `id()` test with a serde-name pin) |
| `crates/app/src/ui/right_pane.rs` *(new)* | pane geometry constants, `RightPaneContent`, `width_after_drag`, `outline_row_indent`, `mode_icon`, `mode_button_id`, `empty_message`, `header`, `message_body`; 4 tests |
| `crates/app/src/ui/editor_block.rs` | `read_aloud_offset` (a point), `PreparedBlock.read_aloud_byte`, the source→visible mapping, the band removed from `HighlightOverlays`/`push_composed_highlights`, `READ_ALOUD_LINE_ALPHA` deleted; 1 new test, 4 literals renamed |
| `crates/app/src/ui/window.rs` | the band quad **after** the text child (ADR-0046 §1); `EditorTextLayout::row_text_extent`; `estimate/update_read_aloud_offset`; `source_line_range_at` deleted; `read_aloud_position`, the in-chunk clock fields and `pause/resume/reset_read_aloud_clock`, `resume_keeps_the_chunk`; the quantised media-session elapsed; the tab lock label; the right pane (fields, resize trio, toggle, `render_right_pane` + body + switcher + control, `sync_outline_list_rows`, `activate_outline_heading`, `ScrollbarKind::RightPane`); the topbar order (pane toggle **left** of fullscreen); 3 new tests, 1 replaced |
| `crates/app/src/plugins/read_aloud.rs` | the drained-player repair (ADR-0046 §2): `PlayingChild.audio_seconds` / `paused_total` / `paused_at`, the pure `audible_elapsed` and `playback_ended_early`, the replay branch in `poll_playback` that re-queues the same chunk and publishes no `Finished`; 1 new test |
| `crates/app/src/models/editor_view_state.rs` | `outline_snapshot` + `OutlineCache`; 1 new test |
| `crates/app/src/theme/mod.rs`, `theme/model.rs` | the `ReadAloudLineBackground` role end to end; both alphas raised for the new compositing order (`0xffe9a33c` dark, `0xf2c94c4d` light) |
| `crates/app/src/ui/shell.rs` | `READ_ALOUD_LINE_BG` token |
| `crates/app/src/ui/icons.rs`, `assets.rs`, `assets/icons/panel-right.svg`, `assets/icons/outline.svg` *(2 new)* | the two pane icons |
| `crates/app/src/ui/mod.rs` | registers `right_pane` |
| `crates/app/src/render_telemetry.rs` | `Stage::RightPaneBuild`, `Stage::RightPaneRowMaterialize`, `Counter::RightPaneRowsMaterialized`, and the report line now prints the pane's row count |
| `scripts/source-audit.sh` | the iteration-51 spoken-line guard is **replaced** by the iteration-52 shape (the old one pinned the construct this iteration removed); **7** iteration-52 guards in total — 5 from the first round, 2 added by the correction round (the drained player, the 0046 bundle) — with 2 of the existing ones rewritten for the corrected behaviour |
| `docs/adr/0045-…-right-pane.md` *(new)* | the architecture record |
| `docs/adr/0046-…-drained-player.md` *(new)* | the correction record (supersedes three rules of 0045) |
| `docs/adr/README.md` | index entries for both records |
| `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` | append-only `35.32. Iteration 52` and `35.33. Iteration 52 correction` amendments (nothing above them changed) |
| `docs/working/inkvault-iteration-52-worklog.md` *(new)* | the working doc |
| `docs/working/inkvault-iteration-51-worklog.md` | §5.2 closed out with the verified iteration-51 status |

## Важные архитектурные решения

- **A highlight is a byte range over the row's text; a wrapped row is a shaped fact.** Anything that
  must cover exactly one visual row has to be painted from the layout, not highlighted.
- **Being behind the text element means being behind everything that element paints.** A band that must
  be visible over an opaque `HighlightStyle` background has to be a sibling *after* the text child, and it
  then tints that row's glyphs. There is no ordering that is both behind the text and above its
  highlight.
- **A full-width row layout does not know how wide its text is.** `bounds().size.width` is the column;
  the row's text width is a shaped fact read from the wrap boundaries and `x_for_index`.
- **An alpha is only meaningful against the surface it composites over.** Changing a layer's compositing
  order is a change to its alpha.
- **`SIGSTOP` stops a process, not an audio device.** A pausable player can exit *successfully* because
  its queue drained, which is indistinguishable from finishing — so "clean exit means done" is wrong, and
  the measured length is what decides.
- **Compare against the measured length; never second-guess an unmeasured one.** An unknown duration is
  not evidence of truncation, and the predicate must return false rather than guess.
- **A repeat is not a boundary.** A replay must not publish a completion, or the consumer advances on the
  event the replay exists to suppress.
- **The control that changes what a strip means belongs at its edge.** Fullscreen stays rightmost; the
  pane toggle does not move it.
- **A position is a point; a range invites the wrong widening back.**
- **A band the reader must barely see cannot be built by lowering the alpha of a dark token.** It is a
  lift, so it is a role of its own.
- **A position inside a unit of work is state with three operations, not a timestamp.** Freeze before
  signalling the worker; re-anchor on resume; drop at every boundary.
- **A no-op is not a boundary.** The clock reset sits after the early return in `seek_read_aloud_to`.
- **A quantised publish keeps a change-gated subscription cheap.**
- **Do not "fix" a deferred event by ignoring it.** The worker's commit to the next chunk is
  irreversible; the replay is the synchronisation.
- **A checkmark row names the state, in both halves.**
- **A pane is chrome and its contents are modes.** Adding a mode is a variant plus a render arm.
- **A drag with no absolute reference is a delta** — the event carries no window size.
- **The settings are the single source of truth when nothing else previews them.**
- **A navigation surface must not re-scan the document per frame.**

## Checks

| command | result | note |
|---|---|---|
| `bash -n scripts/source-audit.sh` | **passed** | run before every audit invocation |
| `bash ./scripts/source-audit.sh` | **passed** | `PASS=716 FAIL=0` (TOTAL 84–94 s across runs; iteration 51: 710 guards). The first run after the corrections was `PASS=715 FAIL=1` — the band guard was over-broad; see "Post-test corrections" |
| guard non-vacuity probe (`inkvault-guard-probe` skill) | **passed** | `non-vacuous 52/52`, after `51/52` on this round's first run and `25/28` on the previous round's. Both holes were real, and they were different kinds of mistake — see below and "Post-test corrections" |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **passed** | clean |
| `cargo fmt --all --check` | **passed** | clean — after `cargo fmt --all` fixed the wrap of the new test's assertions |
| `cargo test --workspace --locked` | **passed** | 560 passed / 0 failed across 21 binaries (iteration 51: 540) |
| GUI traces for items 1, 2, 4 | **not-run** | this environment cannot run the GUI |
| `cargo deny check` | **not-run** | not installed on this host |

### The probe rejected three guards, and they were rewritten

The first probe run reported `non-vacuous 25/28`. This is recorded rather than quietly fixed because it
is the reason the guards are trustworthy at all — and because the three failures were three *different*
kinds of mistake, which is the useful part:

| guard | why it could not fail | fix |
|---|---|---|
| spoken-line band, theme key | the guard asserted the string `"read_aloud.line_background"` appears in `theme/model.rs`. It does — **twice**: the serde rename on the refinement field and the `apply!` call that binds it. Renaming only the `apply!` key left the other occurrence, so the assertion still held. | assert each site by its own shape: the `#[serde(rename = …)]` attribute *and* the whole `apply!(read_aloud_line_background, "read_aloud.line_background");` call. |
| in-chunk clock, heading resolution | the mutation broke `activate_outline_heading`, which the **clock** guard never reads. The case was filed under the wrong guard — a probe can be honest about the mutation and still be measuring nothing. | the case moved to the right-pane guard, which now asserts the resolution (`source_line_index_at(&source, offset)`, `pending_scroll_source_line = Some(line)`). |
| right pane, `outline_headings` | the guard searched for `fn outline_headings`, which still matches once `pub` is dropped — a mutation that only *removes* a prefix the pattern never required. | search for `pub fn outline_headings`. |

Two further traps were hit while closing these, both worth carrying forward:

- **An apostrophe inside a `bash -c '…'` guard body closes the shell string.** A comment reading "the
  refinement field's serde rename" made `bash -n scripts/source-audit.sh` fail on a line twenty lines
  *later* — a misleading place to be told. `bash -n` before every run is what caught it; use `\"` for
  quotes inside an assertion, as the tab-lock guard already did.
- **A guard body is one `&&` chain plus a heredoc, so a single wrong assertion looks like a wholly broken
  guard.** I asserted `self.editor.set_cursor(offset, false)`; the code says
  `document.editor.set_cursor(offset, false)`. All ten of that guard's probe cases then reported
  `BROKEN (fails on the clean tree)`, which reads as "the guard is destroyed" rather than "one line is
  wrong". The probe's clean-tree pass/fail split is what made it diagnosable.

## Post-test corrections

The packaged build was run, and three of the four Iteration-52 behaviours came back wrong. All three
were **deliberate** decisions in ADR-0045, so none is a regression in the usual sense — each is a
decision the build disproved, and each is replaced by a different decision in **ADR-0046** (append-only
`35.33` in the handbook; ADR-0045 is frozen and keeps its wording).

The report, verbatim:

> работает. но пару багов
> - немного поправь подсветку строки — сейчас она поверх желтого фона чанка не видна и занимает всю
>   ширину строки (не верно) — даже перед этим было лучше и понятнее (и виднее и ширину по тексту лишь
>   занимало. найди как
> - при воспроизведении после паузы — оно начинает воспроизволить с места где остановиоись но примерно
>   в течении секунды все равно перескакивает на следующий чанк воспроизводить — что-то мешает и
>   перехватывает управление воспризвдением. найди в чем дело и доработай чтоыб не было перескока а
>   после паузы воспроизводило ровно с места в чанке текущего чашнка на чем остановились
>
> а также иконку бокового правого pane можно чтобы была слева от фулскрин иконки а не справа как сейчас

### 1. The band is painted over the text and sized by the row's text

Root cause, read out of `gpui-0.2.2/src/elements/text.rs`: `TextLayout::paint` iterates rows and calls
`line.paint_background(…)` **before** `line.paint(…)`, so a row's `HighlightStyle` background is
painted *inside* the text element. The spoken chunk is exactly such a background —
`search_match_background` = `rgba(0x6f5d24ff)`, **fully opaque** — added to `search_matches` from
`segment.source_ranges` and painted by `push_composed_highlights`. ADR-0045 §1 inserted the band as a
sibling **before** the text child, so the opaque chunk covered it completely: the band was invisible
for precisely the rows it exists to mark.

Second half: the band was sized from `bounds().size.width`, and the row is rendered `.w_full()`, so
that is the **column**, not the text — a short spoken line banded the whole width.

Fix, in the rich row render of `crates/app/src/ui/window.rs`:

- the band canvas is now added **after** `row = row.child(text)`, so `Div::paint` (children in
  insertion order) paints it over the text element and therefore over the chunk highlight;
- a new `EditorTextLayout::row_text_extent(index) -> Option<(Pixels, Pixels)>` returns the row's real
  `(start_x, width)` relative to the layout's left edge, computed from
  `line_layout_for_index` → `position_for_index` → `wrap_boundaries()` → `LineLayout::x_for_index`;
- the quad is `Bounds::new(Point::new(bounds.left() + start_x, position.y), size(width, line_height()))`;
- `theme/model.rs` raises the band alpha, because it now composites over an already-yellow opaque quad
  rather than over the editor background: dark `rgba(0xffe9a324)` → `rgba(0xffe9a33c)`, light
  `rgba(0xf2c94c38)` → `rgba(0xf2c94c4d)`.

The band now tints the glyphs of the one row it marks. That is the accepted cost of being visible at
all: no ordering is both behind the text element and above the highlight that element paints.

### 2. A drained player is not a finished chunk

Root cause: on macOS the player is `/usr/bin/afplay`, spawned **directly** (`tts_host.rs`) so that
`/bin/kill` reaches afplay itself; pause/resume is `SIGSTOP`/`SIGCONT`. **`SIGSTOP` stops the process,
not the audio device** — the already-queued samples keep draining, and when the queue empties afplay
reaches the end of its input and exits with a **success** status, indistinguishable from a real
completion. `poll_playback` treated any successful exit as "the chunk finished" and advanced
`next_segment`, which is what started the next chunk about a second after resuming. The bounded
deadline cannot catch it — its floor is `120 s`.

ADR-0045 §2 had explicitly argued this case away ("a pause that lands mid-chunk cannot produce a
`Finished` at all"), and that argument was correct about the UI and wrong about the player.

Fix, in `crates/app/src/plugins/read_aloud.rs`:

- `PlayingChild` gains `audio_seconds: Option<f64>`, `paused_total: Duration`, `paused_at: Option<Instant>`;
- `audible_elapsed(active, now)` = wall time since start, minus every interval spent stopped;
- `playback_ended_early(audible, audio_seconds)` is the pure predicate: a clean exit more than
  `EARLY_EXIT_TOLERANCE_SECONDS` (1.5 s) short of the chunk's measured length is a drained player, not
  a finished chunk. `None` / `0.0` / `NaN` / `INFINITY` all return `false`, so a provider that reports
  no duration keeps the old behaviour;
- `pause_worker` records `paused_at`; `resume_worker` folds it into `paused_total` (and keeps the
  existing `deadline` extension);
- `poll_playback` reads both the audible clock and `audio_seconds` before dropping the child, and on a
  drained exit sets `next_segment = Some(request.segment_index)`, re-`Queue`s the **same** request and
  publishes **no** `Finished` — so the UI keeps the chunk it is on, and the replay's `Started`
  re-anchors the in-chunk clock.

Honest limit, stated rather than hidden: the position inside the chunk is **not** recoverable after a
long pause, because `afplay` has no seek. The repair repeats the current chunk from its beginning
instead of skipping to the next one.

### 3. The pane toggle moved left of fullscreen

`render_topbar` now orders document-more → `render_right_pane_control` →
`render_editor_focus_control`, so fullscreen stays the rightmost control and does not move as the pane
opens and closes.

### Guards, and the probe round

- **PY52A** (spoken-line band) was rewritten: it now asserts `row_text_extent(byte)`,
  `size(width, band_layout.line_height())`, that `bounds.size.width` is **absent** from the band,
  `bounds.left() + start_x`, that the band child is added **after** the text child, that
  `row_text_extent`'s body reads `wrap_boundaries()`/`x_for_index`, and the two new alpha literals.
- **New guard** `Iteration 52 correction a drained player is not a finished chunk` asserts
  `playback_ended_early` / `audible_elapsed`, the `_ => false` arm, the `paused_at` bookkeeping, and
  that in `poll_playback` the early-exit test precedes the advance, re-queues the same chunk, publishes
  no `Finished`, and reads the clock before the child is dropped.
- **PANE** guard: the topbar assertion flipped to
  `topbar.index("self.render_right_pane_control(cx)") < focus`.
- **New bundle guard** pins this decision record, the handbook amendment, the ADR index line and this
  section together.

The band guard is the one that had to be *re-probed*: its first form asserted
`"read_aloud.line_background"` appears in `theme/model.rs`, which is true **twice**, so renaming only
the `apply!` key left the assertion holding. It now pins each site by its own shape.

Two tooling traps cost real time in this round and are recorded in ADR-0046's Consequences:

- **An apostrophe anywhere inside a `bash -c '…'` guard body closes the shell string — comments
  included.** A comment reading "the row's own text" made `bash -n scripts/source-audit.sh` fail at an
  unrelated token twenty lines later. `bash -n` before every audit run is what catches it.
- **BSD `grep` has no `\|` BRE alternation.** `grep -n "a\|b"` silently matches the literal and returns
  nothing — which looks exactly like "the construct is absent" and would have been written up as a
  defect. Use `grep -nE`.



```bash
export PATH="/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH"
bash -n scripts/source-audit.sh
bash ./scripts/source-audit.sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo run -p inkvault-app --locked            # or: just dev
# guard non-vacuity (52 cases; the case list is the iteration-52 worked example)
python3 ~/.workbuddy-ai/skills/inkvault-guard-probe/guard_probe.py \
    scripts/source-audit.sh \
    ~/.workbuddy-ai/skills/inkvault-guard-probe/cases.iteration-52.json --root .
```

The probe harness moved out of `/tmp` (which is wiped between sessions) into the
`inkvault-guard-probe` skill, together with the 52-case list above and the five ways a guard can be
vacuous. The iteration-51 and iteration-52 `/tmp` copies are superseded by it.

Manual verification of the four items (needs a GUI):

1. Open a note with a very long paragraph (one source line that wraps into several visual rows), start
   Read Aloud, and let it reach that paragraph — **one** visual row is banded, the band is visible
   *over* the yellow chunk highlight, and it spans only the text of that row, not the column. Repeat in
   the light theme. The band leaves a faint tint on the glyphs of that one row; that is expected and is
   the accepted cost of ADR-0046 §1.
2. Start Read Aloud on a long note. Pause mid-chunk, wait longer than the player's buffered tail (ten
   seconds is plenty), press play — the **same** chunk is spoken again from its start, and the highlight
   stays on that chunk instead of skipping ahead. Then let a chunk end normally: the band and the media
   scrubber reset at the new chunk.
3. Right-click a tab: the row reads "Locked" / "Unlocked" and the tick agrees with it.
4. Press the panel button, which is now **to the left of** the editor-fullscreen control: the right pane
   appears with an outline of the note's headings, and fullscreen stays the rightmost control in the
   strip as the pane opens and closes. Click a heading — the editor jumps there and the caret lands on
   the heading text. Drag the pane's left edge — it resizes, and the width survives a restart. Press the
   button again — the pane hides. Enter editor fullscreen — the pane is hidden and returns on exit.

## Known limitations

- **The spoken-line band is still a heuristic.** It is derived from the chunk's measured audio duration
  and a fraction, it is wrong at chunk boundaries, and it is absent whenever the provider reports no
  audio duration (MP3 payloads today). It is painted inside the authoritative chunk highlight, never
  instead of it.
- **A resume after a pause no longer skips to the next chunk, but it cannot resume *inside* the chunk.**
  The platform player (`afplay`) has no seek, so a drained exit is repaired by speaking the **same** chunk
  again from its beginning — the listener hears a few seconds twice. That is a real loss of position and it
  is the honest limit of the fix; closing it needs an in-process audio path that can seek. See ADR-0046 §2.
- **The right pane's outline has no keyboard navigation, no drag-to-reorder and no sticky current
  heading.** It scrolls with the wheel and its thumb, and clicking navigates. Nothing else in
  Obsidian's outline is implemented.
- **The pane has exactly one mode.** The extension seam exists and is guarded, but no second mode has
  been written, so "adding a mode is cheap" is an argument from the code shape, not from a second
  implementation.
- **`cargo deny check` is still not installed on this host** and no new crate was added, so the
  previous dependency evaluation stands unchanged.

## Что важно следующей итерации

1. **Run the corrected GUI verification list above on a target host.** The build has been run once, and
   it rejected three of the four behaviours; all three are now corrected, and none of the corrections has
   been seen working either. Items 1 and 2 are the two that were reported wrong the first time, and both
   are now *decisions reversed* rather than bugs fixed — exactly the kind of change that needs a second
   look on a real host.
2. **Second mode in the right pane.** The cheapest honest test of the architecture is a second mode —
   even a trivial one (backlinks, or the current file's front-matter). If adding it needs anything
   beyond a variant and a render arm, the seam is wrong and should be fixed before a plugin depends on
   it.
3. **Outline interactions**: keyboard navigation (arrow keys, Enter to jump), a sticky current-heading
   row, and following the caret as it moves.
4. **The `.md` association lifecycle from iteration 51 is still unverified end to end** (install →
   launch → repeated open → save-back). It is unchanged this iteration and still needs a real host.
5. **The three copies of the virtual-list splice** (`sync_tree_list_rows`, `sync_flat_list_rows`,
   `sync_outline_list_rows`) are now three near-identical bodies. A shared helper would be a small,
   contained cleanup — deliberately not done here to keep this diff focused.
