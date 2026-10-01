# Iteration 49 — working doc (research map + execution log)

**Date:** 2026-09-30  

> This is the **working document** for iteration 49. It exists so the task survives context
> compression: it records where every reported problem lives, what the fix is, and how far it got.
> It is not the frozen handbook and not an ADR. The iteration report is
> `docs/iteration_reports/inkvault-iteration-49-report.md`; the architecture decision is
> `docs/adr/0042-*.md` + handbook amendment `35.29. Iteration 49`.

## 0. Baseline / jurisdiction

- Repo: `/Users/user/Dev/inkvault_obsidian1` (git `main`, HEAD `6b7007f`). This *is* the baseline
  "current" — there is no separate archive. Working from the repo itself.
- Stack: Rust 2024, cargo workspace, GPUI 0.2.2 (`gpui = "=0.2.2"`), 5 members:
  `crates/app` (UI/GPUI), `crates/core` (document/display-map/vault), `crates/markdown-cleanup`
  (plugin engine), `crates/plugin-runtime` (wasmtime host ABI), `crates/search-index` (SQLite FTS).
- Constitution: `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` (frozen,
  append-only, amendment sections `35.N`), `docs/adr/*` (frozen once accepted; next free number is
  **0042**). Research: `docs/architecture/inkvault-foundation-research-v2.md`.
- Verification gate (`Justfile`): `just audit-source` (scripts/source-audit.sh, ~650 guards),
  `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo fmt --all --check`,
  `cargo test --workspace --locked`. Guards must be **non-vacuous** (probe by injecting the
  regression and confirming the guard fails).
- Last iteration: 48 (ADR-0041). Next report number: 49. Next ADR: 0042.

## 1. The 11 reported items — location map and plan

Legend: **[ ]** todo, **[~]** in progress, **[x]** done, **[!]** blocked/partial.

### 1. [x] Editor typing jumps the viewport to the find match
**Symptom.** With the in-note find bar open and a query that has hits, typing in the *editor*
scrolls the viewport to the active match. Only typing in the *find field* should navigate.

**Where.**
- `crates/app/src/ui/window.rs:12350 fn apply_find_result` — after every applied result it does
  `self.find.active_index = ranges.position(|r| r.start.0 >= cursor)` and then **unconditionally**
  calls `self.scroll_to_active_find_match()` (line 12383).
- `fn maybe_dispatch_find` (12315) keys the request signature on
  `(document_id, revision, query, options)` — so an *editor* edit (revision change) re-dispatches
  find, the result lands, and `apply_find_result` scrolls. That is the jump.
- `fn find_query_mutated` (12103) never scrolls; `fn navigate_find_match` (12400) scrolls directly.
- `fn scroll_to_active_find_match` (12415) sets `editor.pending_scroll_source_line`, consumed in
  `prepare_editor_surface` at 21883.

**Fix.** Add `FindState.navigate_on_result: bool`. Set it in `find_query_mutated` (query changed →
jump to the first match at/after the caret), in `set_find_options`, and in
`apply_find_replacement` (replace → "replace and find next" needs the re-anchor). In
`apply_find_result`, re-anchor + scroll **only** when the flag is set; otherwise keep the current
`active_index` clamped to the new match count and do not touch scroll.

### 2. [x] Markdown-cleanup plugin: chooser layout + diff-preview line alignment
**(a) Bottom command clipped.** `window.rs:25183 fn render_plugin_command_picker`. The command list
div (`#plugin-command-picker-scroll`, 25190–25202) is `.flex().flex_col().max_h(rems(400/16))
.overflow_y_scroll()` but has **no `flex_none()` / `min_h(0)`** inside the card's flex column
(25273–25275, card `.max_h(relative(0.85)).overflow_hidden()`). A flex item's default
`min-height:auto` lets the scroll viewport be compressed instead of scrolling, and the card's
`overflow_hidden` then clips the last card — the reported defect.
**Fix.** `.flex_none()` + explicit `.min_h(0)` on the scroll viewport, and keep the card bound.
Also give the list a `flex_1().min_h(0)` on the preview scroll (`#plugin-transform-diff-scroll`,
25624–25632) where the same class can appear.

**(b) Diff preview columns drift apart.** `crates/app/src/plugins/transform.rs:178
fn build_preview_diff` builds **two independent line vectors** (`before`, `after`) and the UI
(`window.rs:25371` list closure) pairs them **by index**. Any edit that changes the line count
(inserted "Links:" appendix, removed blank line, removed empty list item) shifts every later index,
so a deleted line in the left column is shown opposite an unrelated line on the right — the
"columns lag behind each other, каша" report.
**Fix.** Replace the two parallel vectors with **one aligned row list**:
`TransformPreviewDiff { rows: Arc<[TransformPreviewRow]> }` where
`TransformPreviewRow { before: Option<TransformPreviewLine>, after: Option<TransformPreviewLine> }`.
Alignment algorithm (git-style, no new dependency):
1. expand every edit to whole-line boundaries and merge adjacent/overlapping expanded regions into
   hunks;
2. unchanged regions emit identity rows (same line on both sides);
3. each hunk runs a **line-level Myers/LCS alignment** between the removed lines and the inserted
   lines (trim common prefix/suffix first, then a bounded LCS with a size guard and a positional
   fallback), so a deleted line gets a `None` partner rather than pushing the columns out of step.
This is what `git diff` produces for the same input: paired rows with explicit gaps.
Renderer updated to read `rows.get(index)`; `transform_diff_list.reset(rows.len())`.

### 3. [x] Separator / horizontal-rule insert command
No such command exists (`editor_block.rs:300` only *renders* a `---` line). Add:
- `commands.rs`: `InsertSeparator` action.
- `keymap.rs`: `cmd-alt-h` / `ctrl-alt-h` (Obsidian's own "Insert horizontal rule" chord is
  `Cmd+Alt+H`; the same chord family as the existing `cmd-alt-1/2/3` headings, no collision).
- `window.rs`: handler + `apply_markdown_separator` (mirrors `apply_markdown_code_block` 16169).
- `crates/core/src/document/editor_adapter.rs`: a new `insert_markdown_separator` that writes
  `\n\n---\n\n` with correct newline normalization (reuse the newline logic of
  `insert_markdown_newline` 305).
Semantics: ensure a blank line above and below the `---`, and collapse redundant blank lines so
the result is idempotent (pressing it twice in a row must not produce a double separator).

### 4. [x] Links: underline + Cmd/Ctrl+click opens the system browser
- Underline: `crates/app/src/ui/editor_block.rs:418 fn base_highlight` sets colour per
  `TextStyleId`; add a non-wavy `UnderlineStyle` for `TextStyleId::Link` (the only existing
  underline is the red wavy misspelling at 517). Use the link colour for the underline.
- Click: `window.rs:27998` already detects `platform || control` + click and calls
  `open_internal_link_at` (12435). That function resolves **vault files only** —
  `crates/core/src/links.rs:73 is_internal_target` explicitly rejects `http/https/mailto/file/
  obsidian/data/javascript`. So an external URL click currently does nothing.
**Fix.** Add an external-URL branch: a new `crates/app/src/platform/links.rs` (or an addition to
`platform/mod.rs`) that opens a URL with the **system handler** — macOS `NSWorkspace.openURL`
(already have `objc2-app-kit` in the tree for `rich_clipboard`), Windows `ShellExecuteW`/`cmd
start`, Linux `xdg-open`. **No new dependency, no shelling out on macOS.** `open_internal_link_at`
gains: if the target is an external scheme → hand it to the system opener and return true; else
the existing vault resolution. `core::links` gains a small public
`external_link_at(source, offset) -> Option<String>` so the scheme decision stays in core and is
unit-testable.

### 5. [x] Sidebar search: spinner, second-line focus+highlight, hover tooltip, click-select
- **Spinner.** No in-flight flag exists. `SearchState` has only `indexing: Option<(usize,usize)>`
  (index build, not query). Add `search_in_flight: bool`; set at dispatch
  (`maybe_dispatch_search`, 11449, at the `try_send`), clear in `apply_search_result` (11554) for
  the terminal variants (`Results`/`Cancelled`/`Failed`) gated on generation. Render a spinner
  glyph next to the search field — reuse the existing read-aloud spinner idiom
  (`["◐","◓","◑","◒"]` + `request_animation_frame`, window.rs ~22385) so it animates without
  inventing a new mechanism.
- **Second line: focus + highlight the found text.** `prepare_search_result_rows` (20189) builds
  `subtitle = single_line_snippet(&hit.snippet)` and `highlights = snippet_highlights(subtitle,
  hit.terms)`. The snippet already carries highlights; what is missing is that the snippet is not
  *centred on* the match. Fix: build the second line from the hit's own snippet with a window
  around the matched term (the FTS snippet already is centred, but `single_line_snippet` collapses
  whitespace and can cut the term); guarantee the matched span is present and highlighted by
  deriving the excerpt from `terms` + `range_hint` and clamping highlight ranges to the excerpt.
- **Hover tooltip.** Reuse the file-tree tooltip system (`FileTooltipOverlay` /
  `begin_file_tooltip` 15209 / `render_file_tooltip_overlay` 15264, `FileTooltipPlacement::Sidebar`
  places it to the right of the sidebar). Extend the overlay payload to carry, for a search row:
  line 1 = file name, line 2 = vault-relative path, then a snippet block with the match highlighted
  and up to 200 chars / 5 lines of context before and after. Attach `on_hover` to each result row.
- **Double-click selects a word, triple-click selects all** in (a) the sidebar search field and
  (b) the find/replace fields. Sidebar: `begin_search_input_pointer` (10449) ignores
  `event.click_count`; mirror `begin_editor_click_selection` (8513) using the existing
  `input_selection_utf16` model. Find bar: `FindState` has **no selection model at all** — see #11;
  adding the selection model there is what makes this possible.

### 6. [x] Sidebar resize handle hover colour
`window.rs:19161–19171` `#sidebar-resize-indicator` uses `.bg(ACCENT)` (magenta `0xff82b2` in
Classic Dark). The colour-theme supplement defines no resize/separator token, and `BORDER` would be
invisible (the indicator sits on the sidebar's own border line).
**Fix.** Use the existing neutral chrome token **`SCROLLBAR_THUMB`** (`0x70778099` dark /
`0x7b849080` light) — a gray designed to be visible yet unobtrusive against the sidebar
background. Keep the `CursorStyle::ResizeLeftRight` affordance and the hover/active visibility
logic untouched. No theme-schema change.

### 7. [x] Cmd +/-/= still zooms the whole app in focus ("fullscreen") mode
`on_zoom_in/out/reset` (12543–12565) fall back to `set_ui_zoom` whenever
`zoom_shortcut_targets_editor()` (12576) is false. In editor-focus mode the sidebar is hidden
(28165–28170) but **`toggle_editor_focus_mode` (21176) never clears `search.input_focused`**, so a
search field that was focused before entering focus mode keeps `search_captures_keyboard()` true →
the predicate is false → the shortcut changes the app rem scale.
**Fix.** Two parts, both required:
1. `toggle_editor_focus_mode` clears the focus of surfaces it hides (`search.input_focused = false`
   and `search.mouse…` anchor) so a hidden field cannot capture the keyboard;
2. the zoom **shortcuts never change the application zoom** — when
   `zoom_shortcut_targets_editor()` is false they do nothing. `set_ui_zoom` is deleted; the app rem
   scale stays reachable only from Settings ▸ Appearance ▸ Interface zoom (which already writes
   `settings.ui_zoom` + `apply_to_workspace` directly, window.rs 2925–2954).
Audit guard `Iteration 48 the zoom shortcuts resize the editor text rather than the interface`
(scripts/source-audit.sh:1803) is extended to assert the fallback is gone.

### 8. [x] Animated scrolling for in-document position changes
Only `scroll_editor_to_top` (21734) animates (9 frames × 14 ms, cubic `(1-t).powi(3)`,
cancellable by generation). Every other position change goes through
`editor.pending_scroll_source_line` / `pending_scroll_line`, drained instantly in
`prepare_editor_surface` (21883–21914).
**Fix.** Extract the animation into a reusable
`fn animate_editor_scroll_to_source_line(&mut self, target_line, generation_slot, cx)` and route
the pending-scroll application through it: when a pending scroll is taken, instead of
`scroll_to` immediately, start an eased tween from the current top line to the target. Keep
`scroll_editor_to_top` behaviour (it is a separate "to the very top" gesture) and keep the
`SCROLL_TO_TOP_FRAMES` / `powi(3)` idiom so the existing guard still describes the code. The tween
is cancelled by any user scroll gesture (wheel/drag/scrollbar) and by a newer pending scroll, so
dragging the scrollbar never fights an animation.
Guard at scripts/source-audit.sh:891 (`scroll-to-top uses a short cancellable animation`) is kept
passing; a new guard pins the shared tween.

### 9. [x] New note: caret in the body, not the title field
`window.rs:7000–7006` (`AppEvent::ItemCreated`) calls `begin_rename_on(file_id, RenameSurface::Header)`
+ `select_all_rename()` for every normal note — so the caret lands in the inline virtual title.
**Fix.** For a normal note, do **not** open the rename editor; instead focus the editor surface and
place the caret at the start of the body (offset 0 of the source), with
`editor.pending_scroll_source_line = Some(0)`. Keep the existing behaviour for unsourced external
mirrors (they already skip the rename). The user can still rename with `F2` / the header click.

### 10. [x] Git commit sometimes crashes
`crates/app/src/ui/window.rs:18521` — `let change = &rows[index];` is the **only raw vector index**
on the commit/UI path (`render_git_changes_sidebar`, list closure). The item count is synced from
`self.git.changes` at 18510–18511 and from `apply_git_result` at 13578, but the closure reads a
*cloned* `Arc<[GitChange]>`; if the list's item count is one splice ahead of the snapshot the
closure has, the index is out of bounds → panic inside prepaint. The commit result path replaces
`git.changes` asynchronously, which is exactly when the two can disagree.
**Fix.** Resolve through `rows.get(index)` and degrade to an empty row (the same defensive rule the
editor list and the search result list already use — ADR-0041 §2). Re-check every other raw index
in the git sidebar render.

### 11. [x] Hotkeys inside the search inputs
- Sidebar search field: already has a UTF-16 selection model and `Cmd+A`/copy/cut/paste
  (`select_all_search_input` 16374, `copy_search_input_selection` 16350, …) — verify it works and
  add double/triple click (#5).
- **Find bar: no selection model at all.** `on_copy` (16452), `on_cut` (16471) and `on_select_all`
  (16522) deliberately `return false` for the find surface with the comment "the find fields keep a
  caret but no selection" — so `Cmd+A`/`Cmd+C`/`Cmd+X` do nothing there.
**Fix.** Add a per-field selection anchor to `FindState` (`query_anchor`, `replace_anchor`),
exposed as `focused_selection()` / `set_focused_selection()`; make insertion, backspace, delete and
typing replace the selection; add `select_all_focused`; route `on_copy`/`on_cut`/`on_select_all`
through it; report the real selection from `selected_text_range` (26674/26697) so the platform's
own copy path agrees. Same model is what enables double/triple-click in #5.

## 2. Cross-cutting notes / invariants to respect

- `unsafe_code` is `deny`, relaxed only for `rich_clipboard.rs`. The macOS `NSWorkspace.openURL`
  for #4 needs either the same in-process route (objc2, already a dependency) — preferred — or a
  second `#[allow(unsafe_code)]`. Prefer objc2 and extend the single exception's file only if
  unavoidable; the audit guard pins the exception to one file.
- Do not run `just audit-source` concurrently with a mutation probe.
- The handbook and accepted ADRs are append-only. New ADR = `0042-*.md`; handbook gets a new
  `35.29. Iteration 49` section at the tail; `docs/adr/README.md` is the one index that is appended.
- `scripts/source-audit.sh` gains an Iteration-49 guard block at the tail (before the summary).

## 3. Execution log

| # | Item | Status | Notes |
|---|------|--------|-------|
| 1 | find jump | [x] | `navigate_on_result` flag; `apply_find_result` re-anchors + scrolls only under it |
| 2a | chooser clipping | [x] | `flex_initial()` + `min_h(0)` on `#plugin-command-picker-scroll`; `#plugin-transform-diff-scroll` already had `flex_1().min_h(0)` |
| 2b | diff alignment | [x] | aligned row model + LCS hunks in `transform.rs` |
| 3 | separator command | [x] | action + keymap (`cmd-alt-h`) + core adapter |
| 4 | link underline + open | [x] | `base_highlight` underline + `core::links::external_link_at` + GPUI `App::open_url` (no new dep, no new unsafe) |
| 5a | search spinner | [x] | `search_in_flight` + `loading_spinner_glyph()`; frames from `tick` |
| 5b | second line on the match | [x] | `excerpt_around_ranges_to_width` + `match_centred_char_window` |
| 5c | hover tooltip | [x] | `FileTooltipPreview` + `search_preview_excerpt` + off-thread read |
| 5d | double/triple click | [x] | `word_range_utf16`; find bar already had it |
| 6 | resize hover colour | [x] | `SCROLLBAR_THUMB` |
| 7 | focus-mode zoom | [x] | clear hidden focus + drop app-zoom fallback |
| 8 | animated scrolling | [x] | shared eased tween + `list_was_current` gate |
| 9 | new-note caret | [x] | `focus_editor_body_start()`, no rename |
| 10 | git commit crash | [x] | `rows.get(index)` in both git lists |
| 11 | input hotkeys | [x] | find selection model + `Cmd+A/C/X/V` routed |
| — | git test flake | [x] | `temp_repo()` collided on the clock; counter added |

### Late decisions worth keeping (found while implementing, not in the original map)

- **Spinner frame demand.** The sidebar spinner is driven by `tick` (which already wakes at
  `EVENT_PUMP` = 32 ms and notifies on `true`), not by `Window::request_animation_frame`. The
  read-aloud panel needs the frame request because nothing else wakes it; the pump already does,
  and routing through it means the glyph cannot spin forever if a query is somehow never answered —
  the redraw is gated on `search_in_flight`, which only a terminal worker result clears. The glyph
  itself is now one shared `loading_spinner_glyph()` used by both surfaces.
- **Second-line excerpt.** `trailing_ellipsis_to_width` keeps the *head* of a string, so a match in
  the middle of a snippet was pushed off the right edge. The replacement centres the window on the
  match, biased a third of the slack to the left, and then still clips through the head-anchored
  helper — which only ever removes the tail, so the match cannot be lost even when the character
  budget over-estimates. Only `match_centred_char_window` is unit-tested; the shaping half needs a
  text system.
- **Hover preview is read off the UI thread.** The index does not keep note bodies, so the excerpt
  needs a file read. It runs on the background executor while the 450 ms hover delay elapses and
  attaches under the existing tooltip generation, with a pending slot for the case where the read
  lands first. `FileTooltipOverlay` gained an optional `preview`; the placement estimate counts its
  wrapped lines.
- **`rename_word_range` is shared.** The sidebar field's double-click reuses the rename/find
  segmenter rather than growing a second notion of a word; `word_range_utf16` bridges UTF-16 field
  offsets and byte segmentation.
- **Test fixes that were real bugs, not noise.**
  `find_state::insertion_and_deletion_follow_the_focused_field` set `query_caret` without
  `query_anchor`, which under the new selection model describes a selection of the whole field.
  `git::command::tests::temp_repo()` built its path from `SystemTime::now().as_nanos()` alone; macOS
  clock granularity is coarser than a nanosecond, so two parallel tests shared a repository and
  raced on `.git/index.lock` (reproduced ~1 run in 3). Both fixed.
- **`insert_markdown_separator` had an off-by-one newline, found by the tests written with it.**
  Every path wrote `"\n\n"` after the break, so the result carried a *second* blank line below the
  rule and the insertion was asymmetric with the single blank line it writes above. The insertion
  point sits before the caret line's own newline, which is still there afterwards and already
  terminates what the insertion leaves open; the suffix only has to end the break line. Now `""`
  when the source already has a blank line below, `"\n"` otherwise. This is the concrete reason the
  command got unit tests at all — it was the only defect this iteration's own tests caught.
- **Cross-cutting note corrected:** the `NSWorkspace` question resolved the other way. GPUI already
  exposes `App::open_url` (macOS `NSWorkspace openURL:`, Windows `open_target`, Linux `open_uri`), so
  the system-browser launch needs no objc2 code and **no second `unsafe_code` exception**. The one
  exception stays pinned to `rich_clipboard.rs`.

## 4. Verification and guard reconciliation

### 4.1 The audit baseline, established by comparison rather than assumption

`git worktree add /tmp/inkvault-baseline HEAD` (HEAD = `6b7007f`), audit run in the worktree:

- baseline: `PASS=676 FAIL=4` over 680 guards
- this iteration's tree, before any guard work: `PASS=670 FAIL=10`

So **6 guards were newly red** — every one of them because this iteration deliberately renamed or
replaced the identifier it named, not because of a behaviour regression:

| guard | retired identifier | now asserts |
|---|---|---|
| `plugin transform comparison uses one paired virtualized preview list` | `before_lines.get(index)` / `after_lines.get(index)` | `let row = rows.get(index);` + `row.and_then(\|row\| row.before.as_ref())` |
| `internal link detection and navigation …` | `open_internal_link_at` | `fn open_link_at` + `LinkDestination::Vault` |
| `plugin modals skip the fully occluded workspace …` | `before_lines: Arc<[TransformPreviewLine]>` | `rows: Arc<[TransformPreviewRow]>` |
| `transform diff is host-derived once paired in one ListState …` | `before_lines: Arc` | `rows: Arc<[TransformPreviewRow]>` |
| `Iteration 25 inline filename title …` | `begin_rename_on(file_id, RenameSurface::Header)` inside `AppEvent::ItemCreated` | `focus_editor_body_start()` + a `! grep` proving the new-note rename is gone, plus a positive assertion that the header rename still exists |
| `Iteration 41 caret and input features …` | `focus_active_editor_start_after_rename` | `focus_editor_body_start` |

The Iteration-48 zoom guard was additionally **strengthened** rather than re-pointed: its Python body
now asserts `"set_ui_zoom" not in body` and `"set_rem_size" not in body` for the three handlers, so it
fails if the application-zoom fallback is ever reintroduced.

### 4.2 The four baseline failures were stale guards, not regressions

All four were failing at `HEAD`, and all four are defects in the guard rather than in the code. Each
was re-pointed at the invariant it exists for:

1. `search click preserves pending jump` looked for `this.search.pending_jump = Some(pending.clone())`.
   The code is `self.search.pending_jump = Some(PendingSearchJump { relative_path, terms,
   range_hint })`. Now asserts the struct, the assignment and `range_hint: hit.match_range`.
2. `Iteration 22 small plugin command pickers fit complete cards without scrolling` asserted
   `when(command_count > 4` — the mechanism **Iteration 48 deliberately deleted**, whose absence the
   Iteration-48 chooser guard asserts. The two guards contradicted each other. Re-pointed to the
   current construction (`flex_initial`, no `flex_1`/`flex_grow`, the `max_h` bound), which is what
   makes the original invariant true.
3. `Iteration 48 sidebar search results are virtualized over a prepared row snapshot` asserted the
   fixed string `list(self.search_results_list.clone()`. The call is `list(\n
   self.search_results_list.clone(),` — the two are on separate lines, so the guard could never pass.
   Now asserts `let results = list(` and `self.search_results_list.clone(),`.
4. `Iteration 48 markdown cleanup keeps indentation structural and one owner per trailing run` was a
   **shell-quoting defect**: the payload contained a Python single-quoted string (`r'"\\"'`) inside a
   single-quoted `bash -c` argument, so the shell terminated the argument early and Python received
   `assert r\ in body` — a `SyntaxError`, not an assertion. It reported nothing, ever. The needle is
   now built with `chr(34)` / `chr(92)`, so no quote or backslash appears in the payload.

Result: `PASS=694 FAIL=1`, where the one remaining failure is this iteration's own docs/report guard
(the report did not exist yet at that point).

### 4.3 Non-vacuity probe

`/tmp/guard_probe49.py` — for each guard: run clean (must pass), inject the regression, run again
(must fail), restore, run a third time (must pass). It sources the audit's own prologue so the
`gq` / `grep_q` helpers exist, then drops `set -euo pipefail` because the real guards run in a child
bash with default options. **21/21 guards proven non-vacuous**, covering all 15 new Iteration-49
guards and the 6 re-pointed ones.

Two probe lessons worth keeping: a mutation that only *extends* an identifier (`open_link_at` →
`open_link_at_probe`) is invisible to a substring guard, and a comment inserted before a function is
outside a function-body slice. Both produced a false "vacuous" reading until the mutation was made
to actually break the asserted property.
