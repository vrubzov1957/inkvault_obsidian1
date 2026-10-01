# InkVault — Iteration 49 report

**Date:** 2026-09-30  
**Status: COMPLETE (native compile + tests + audit + guard non-vacuity probes verified; GUI gesture traces still pending)**

## Diagnosis

Eleven field reports in four groups: viewport ownership (1, 8), a surface that lies about what it is
showing (2, 5, 6), a command that did not exist or did not reach the right target (3, 4, 9, 11), and
two defects in code the earlier iterations had already touched (7, 10). Every one was reproduced in
the source before any edit, and two turned out to be the same defect class this repository has
recorded before: **a surface reacting to its own data as though the reader had asked for it**, and
**a quantity two consumers need, read at one index**.

### 1. Typing in the note jumped the viewport to the active Find hit

The Find bar re-runs its search whenever the **document** revision changes, not only when the query
does. `apply_find_result` then unconditionally re-anchored `active_index` on the caret and called
`scroll_to_active_find_match()`. So a writer who left the bar open and typed in the note was scrolled
to the active hit on **every keystroke**. One function was serving two callers with opposite needs.

### 2. The cleanup plugin clipped its last card, and its diff columns drifted

**(a)** `#plugin-command-picker-scroll` was a flex child of the dialog card. A flex item's default
`min-height: auto` refuses to shrink below its content, so the viewport was pushed out of the card and
the card's `overflow_hidden` cut the last command off instead of the viewport scrolling. The reported
case was the *second* card of a two-command plugin — invisible to any command-count threshold.

**(b)** `TransformPreviewDiff` held `before_lines` and `after_lines` as two independent vectors and the
render closure read `before_lines.get(index)` against `after_lines.get(index)`. As soon as an edit
changed the line count every later row was offset by one: a deleted line was drawn opposite an
unrelated line and the columns "ran away from each other". Not a rendering bug — the two vectors
simply do not describe the same thing at the same index.

### 3. There was no separator command

Obsidian's "Insert horizontal rule" had no equivalent anywhere in the app.

### 4. Links were colour-only, and a URL link could not be opened

`base_highlight` marked a link with colour alone — invisible on a light-on-light theme. And
`internal_link_at` resolves a destination against the vault, so `https://…` and `mailto:…` resolved to
nothing: `⌘↵` on a web link reported "Link target not found".

### 5. The sidebar search showed nothing while it worked, and gave no way to see the hit

Four gaps. **No progress**: a content query runs on a worker, and a slow query looked identical to a
query with no hits. **The second line did not contain the match**: the subtitle was clipped by
`trailing_ellipsis_to_width`, which keeps the **head**, so a mid-snippet match was pushed off the
right edge — the row named the file and then showed text that did not contain the query. **No hover
preview**: the file list has a hover card, search results did not. **No word or line click**: the
sidebar search field and the in-note Find field answered only a plain press and a drag.

### 6. The sidebar resize handle flashed the accent

`#sidebar-resize-indicator` used `ACCENT`, the saturated brand colour. A one-pixel line that flashes
the accent every time the pointer crosses the sidebar seam reads as an event, not as chrome the
pointer is about to grab.

### 7. `⌘=` still rescaled the whole interface in focus mode

ADR-0041 §3 moved the zoom chords off the application scale, guarded by
`zoom_shortcut_targets_editor()`. That predicate did not know about focus mode: focus mode hides the
sidebar, and if the sidebar search field had been focused before the toggle it still owned the
keyboard from behind a hidden panel, so the predicate returned `false` and the handler fell back to
application zoom. The user asked for larger text and got a larger interface.

### 8. In-document scroll jumps were instant

Only the scroll-to-top animation existed. A find hit, a search result, a link target and a restored
viewport all teleported the editor.

### 9. A new note opened with the caret in the title

`AppEvent::ItemCreated` called `begin_rename_on(file_id, RenameSurface::Header)`, which gave the
inline-title rename editor the first keystrokes of a note whose name the vault had already chosen and
validated on disk.

### 10. Committing to Git sometimes crashed the app

`render_git_changes_sidebar` and the Git history list each spliced their `ListState` item count from
one snapshot while the row closure read a **clone** of it. A commit replaces both snapshots from the
worker result, so for exactly one frame the count and the snapshot could disagree — and `rows[index]`
inside paint is a panic when they do. The commit itself was already saved, which is why the report
reads "the commit seems to be saved anyway".

### 11. Standard editing chords did not reach the search fields

`on_select_all` and the clipboard handlers knew about the rename field, the vault switcher and the
editor — not the two search fields. `⌘A` in a focused search field selected the whole **note** behind
it, and copy took the note's text.

## Что сделано

1. **Find owns a navigation request, not a reaction.** `FindState::navigate_on_result` is set by the
   three paths that mean "take me to a hit" (query edit, option change, replacement) and consumed once
   by `apply_find_result` through `std::mem::take`. Only that branch re-anchors and scrolls; the other
   branch clamps the index into a possibly-shorter match set and touches nothing else.
2. **The cleanup preview is a diff.** `TransformPreviewDiff { rows: Arc<[TransformPreviewRow]> }`, one
   row per *change*, with `before`/`after` halves that may be `None` and are drawn as a gap. Rows come
   from line-expanding each edit, merging into hunks and running a bounded hunk-local LCS
   (`PREVIEW_ALIGNMENT_CELL_LIMIT`) — the shape `git diff` produces. The chooser's list is a scroll
   viewport with `.flex_initial().min_h(0).max_h(400/16)`: shrinking allowed, growing not.
3. **`EditorAdapter::insert_markdown_separator`.** Replaces a non-empty selection with the break;
   otherwise writes the break as its own paragraph with a blank line above and below; is a **no-op on
   a line that already holds a break** (`is_thematic_break_line`, the CommonMark rule rather than a
   prefix test); leaves the caret on the break line; one undoable transaction. Bound to `⌘⌥H` /
   `Ctrl+Alt+H` and exposed as an Edit-menu item.
4. **Links are underlined and launchable.** `base_highlight` gives `TextStyleId::Link` a plain
   underline in the link colour (`wavy: false`, so the misspelling wave still reads as a misspelling).
   `core::links::external_link_at` is the complement of `internal_link_at`, `is_external_target` is a
   **positive** list (`http://`, `https://`, `mailto:`), and `open_internal_link_at` became
   `open_link_at`, which routes an external destination through GPUI's own `cx.open_url`.
5. **The sidebar search reports, shows and previews.** `search_in_flight` + a shared
   `loading_spinner_glyph()`, with frame demand from `tick`. `excerpt_around_ranges_to_width` +
   `match_centred_char_window` keep the match on screen. `begin_search_result_tooltip` opens the
   standard file card and reads the note with `cx.background_spawn`, then `search_preview_excerpt`
   builds ≤200 chars **and** ≤5 lines of context per side with the match highlighted, held in
   `file_tooltip_pending_preview` when the read wins the race. Both one-line fields answer a double
   click with the word and a triple click with the whole value, through one `word_range_utf16`
   segmenter.
6. **`#sidebar-resize-indicator` uses `SCROLLBAR_THUMB`** instead of `ACCENT`; the `ResizeLeftRight`
   cursor is unchanged.
7. **`set_ui_zoom` is deleted**, not merely unused. The three zoom handlers have exactly one branch
   each and no fallback. `toggle_editor_focus_mode` clears `search.input_focused`, so a hidden field
   cannot keep owning the keyboard.
8. **Every pending editor scroll animates.** `request_animated_editor_scroll` queues the target (a
   render phase must not spawn a task that invalidates the view it is building); `tick` starts the
   tween. The one exception is a list just rebuilt for another document or revision, decided by
   `list_was_current` computed before `sync_editor_list`. Manual scrolls and newer jumps cancel it.
9. **A new note starts in the body.** `AppEvent::ItemCreated` calls `focus_editor_body_start()`, with
   the caret placed explicitly (a tab-restored note keeps that tab's caret). `F2` and a header click
   still rename; managed unsourced mirrors are left alone.
10. **Both Git lists degrade instead of indexing** (`rows.get(index)`, `entries.get(index).cloned()`,
    each with an empty row of the right height). Separately, `git::command::tests::temp_repo()` gained
    a process-wide `AtomicU64` sequence — the clock alone collided on macOS and made the suite flaky
    about one run in three.
11. **The editing chords resolve through one ordered dispatch** — rename field → vault switcher →
    sidebar search → in-note Find → editor — for `⌘A`, copy and cut. `FindState` gained the selection
    model that makes it possible (`query_anchor` / `replace_anchor`, `focused_selection`,
    `focused_selection_text`, `set_focused_selection`, `select_all_focused`).

**A defect this iteration's own tests caught:** `insert_markdown_separator` wrote `"\n\n"` after the
break on every path, opening a *second* blank line below the rule and making the insertion asymmetric
with the single blank line it writes above. The insertion point sits before the caret line's own
newline, which is still there afterwards; the suffix only has to end the break line. Fixed to `""`
when a blank line already follows and `"\n"` otherwise.

## Изменённые / новые файлы

- `crates/core/src/links.rs` → `markdown_destination_at`, `external_link_at`, `is_external_target`.
- `crates/core/tests/link_resolution.rs` → two tests (complement of the vault lookup; non-web schemes
  refused).
- `crates/core/src/document/editor_adapter.rs` → `insert_markdown_separator`, `is_thematic_break_line`,
  seven tests.
- `crates/app/src/commands.rs` → `InsertSeparator`.
- `crates/app/src/keymap.rs` → `cmd-alt-h` / `ctrl-alt-h`.
- `crates/app/src/platform/app_menu.rs` → the Edit-menu "Insert Separator" item.
- `crates/app/src/models/find_state.rs` → `query_anchor`, `replace_anchor`, `navigate_on_result`,
  `focused_anchor`, `focused_selection`, `focused_selection_text`, `set_focused_selection`,
  `select_all_focused`, the selection-aware mutators, five tests.
- `crates/app/src/models/search_state.rs` → `search_in_flight`.
- `crates/app/src/ui/search_panel.rs` → `SEARCH_PREVIEW_CONTEXT_CHARS`, `SEARCH_PREVIEW_CONTEXT_LINES`,
  `search_preview_excerpt`, `locate_preview_match`, `context_start`, `context_end`, ten tests.
- `crates/app/src/plugins/transform.rs` → `TransformPreviewRow`, `TransformPreviewDiff::rows`,
  `align_preview_rows`, the hunk builder, `PREVIEW_ALIGNMENT_CELL_LIMIT`, three tests.
- `crates/app/src/ui/editor_block.rs` → the `TextStyleId::Link` underline.
- `crates/app/src/ui/window.rs` → `SPINNER_GLYPH_STEP`, `loading_spinner_glyph`,
  `search_result_tooltip_key`, `excerpt_around_ranges_to_width`, `match_centred_char_window`,
  `FileTooltipPreview`, `file_tooltip_pending_preview`, `attach_file_tooltip_preview`,
  `begin_search_result_tooltip`, `word_range_utf16`, `search_input_word_utf16`,
  `LinkDestination`, `open_link_at`, `focus_editor_body_start`, `request_animated_editor_scroll`,
  `start_pending_editor_scroll_tween`, `cancel_editor_scroll_tween`, `on_insert_separator`,
  `apply_markdown_separator`, the aligned diff render, the spinner render, the resize-handle colour,
  the zoom-handler simplification, the two Git-list degrades, nine tests.
- `scripts/source-audit.sh` → fifteen new Iteration-49 guards, six guards re-pointed at the renamed
  identifiers, one guard strengthened, and **four stale guards fixed** (see *Checks*).
- `docs/adr/0042-iteration-49-find-viewport-ownership-git-shaped-cleanup-diff-and-search-preview.md`,
  `docs/adr/README.md`, handbook §35.29, `docs/architecture/inkvault-iteration-49-worklog.md`, this
  report.

**Not changed:** `crates/markdown-cleanup/src/lib.rs`. The cleanup *engine* is untouched this
iteration — only the preview that displays its output — so no plugin rebuild is required and
`dist/markdown-cleanup.wasm` still matches its source.

## Важные архитектурные решения

1. **A re-application caused by the data a surface displays must not move the reader.** Only a request
   from the reader may. This is now stated in the doc comments and pinned by a guard, because the two
   callers of `apply_find_result` will keep having opposite needs.
2. **A side-by-side comparison is one aligned sequence, not two vectors read at one index.** Adding a
   third column means adding a field to `TransformPreviewRow`; it must not reintroduce a second index.
3. **A scroll viewport inside a flex column needs an explicit shrink allowance.** `min-height: auto`
   is why the last card was clipped, and `flex_initial()` + `min_h(0)` is what fixes it.
4. **The separator command is a core editor operation**, so a future caller (a slash command, a
   toolbar button) gets the correct CommonMark shape for free and must not reimplement it.
5. **Link launching is split by scheme, positively.** Adding a scheme to `is_external_target` is the
   only way a new destination becomes launchable; a default-allow rule would hand `javascript:` and
   `file:` to the system handler.
6. **The zoom chords have one target and no fallback.** `set_ui_zoom` is gone and a guard asserts its
   absence from the whole file, not just from the three handlers.
7. **A pending scroll is queued and drained by the pump.** The queue/`tick` split is not an
   implementation detail: a tween started inside render would hit `WindowInvalidator`'s refusal to
   `cx.notify()` during a draw.
8. **A virtual list whose count is spliced from one source and whose rows are read from another must
   degrade on a stale index.** The two Git lists were the last two that did not.
9. **A test that shares a scratch directory with a parallel test is a flaky test.** The clock is not a
   unique name.
10. **Guards describe the code that exists.** Six guards were re-pointed rather than deleted, one was
    strengthened, and four that could never pass were fixed. A guard that fails because an identifier
    was deliberately renamed is not evidence of a regression; a guard deleted to make the run green is
    worse than one that never existed.

## Checks

- `cargo fmt --all --check` → **passed** (clean).
- `cargo clippy --workspace --all-targets --locked -- -D warnings` → **passed**, 0 lints. The only
  output is the pre-existing future-incompatibility notice for `block v0.1.6` /
  `proc-macro-error2 v2.0.1`, which is a notice about third-party crates, not a lint.
- `cargo test --workspace --locked` → **519 passed; 0 failed; 0 ignored** across 21 test binaries.
- `bash ./scripts/source-audit.sh` → **PASS=695 FAIL=0** (695 guards; 15 new, 6 re-pointed, 4 stale
  guards fixed).
- Guard non-vacuity probe (`/tmp/guard_probe49.py`) → **21/21 guards proven non-vacuous**. For each:
  run clean (pass), inject the regression (fail), restore (pass). Covers all 15 new guards and the 6
  re-pointed ones.
- Audit baseline, for the comparison: `git worktree add /tmp/inkvault-baseline HEAD` at `6b7007f` →
  `PASS=676 FAIL=4`. This iteration's tree before the guard work → `PASS=670 FAIL=10`. So 6 guards
  were newly red, all six from deliberate renames, and 4 were already red at the baseline.
- `just audit-source` → **not-run as such**: `just` is not on this host's PATH for the agent session.
  The recipe's body (`bash ./scripts/source-audit.sh`) was run directly instead, which is what the
  Justfile does.
- `cargo deny check` → **NOT RUN**: `cargo-deny` is not installed on this host
  (`error: no such command: 'deny'`), so the dependency-policy half of `just check` is unverified this
  iteration. Reported as not-run rather than as passing.
- Plugin rebuild → **not required**: `crates/markdown-cleanup/src/lib.rs` is unchanged this iteration,
  so `dist/markdown-cleanup.wasm` still matches its source.
- GUI traces (typing with the Find bar open, the separator chord, `⌘`-click on a web link, the search
  spinner and hover card, focus-mode zoom, a Git commit) → **not-run**: they need a GPU host and a
  human at the pointer.

### The four stale guards that were fixed

All four were failing at the baseline commit, and all four were defects in the **guard**, not in the
code. Each was re-pointed at the invariant it exists for rather than deleted:

1. `search click preserves pending jump` looked for `this.search.pending_jump = Some(pending.clone())`;
   the code sets `PendingSearchJump { relative_path, terms, range_hint }`.
2. `Iteration 22 small plugin command pickers fit complete cards without scrolling` asserted
   `when(command_count > 4` — the mechanism **Iteration 48 deliberately deleted**, whose absence the
   Iteration-48 chooser guard asserts. The two guards contradicted each other.
3. `Iteration 48 sidebar search results are virtualized over a prepared row snapshot` asserted the
   fixed string `list(self.search_results_list.clone()`, but the call spans two lines, so the guard
   could never pass.
4. `Iteration 48 markdown cleanup keeps indentation structural and one owner per trailing run` was a
   **shell-quoting defect**: its payload contained a Python single-quoted string inside a single-quoted
   `bash -c` argument, so the shell terminated the argument early and Python received
   `assert r\ in body` — a `SyntaxError`, not an assertion. It reported nothing, ever. The needle is
   now built with `chr(34)` / `chr(92)`.

## Точные команды проверки

```bash
export PATH="/Users/user/.rustup/toolchains/1.98.0-aarch64-apple-darwin/bin:$PATH"
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
bash ./scripts/source-audit.sh
python3 /tmp/guard_probe49.py          # 21/21 non-vacuous
cargo deny check                       # NOT RUN: cargo-deny is not installed on this host
```

## Известные ограничения

- **No GUI run happened in this session.** All eleven fixes are verified at the compile, unit-test and
  audit level only. The hover card's off-thread read, the spinner's frame cadence, the diff alignment
  and the animated scroll are all structural arguments plus unit tests; none of them was observed on
  screen.
- **`match_centred_char_window` is unit-tested; the shaping half is not.** `excerpt_around_ranges_to_width`
  measures the average advance with `shaped_single_line_width`, which needs a text system, so only the
  placement rule has tests. The safety property that makes this acceptable is structural: the slice is
  still clipped through the head-anchored helper, which only ever removes the tail, so the match cannot
  be lost even when the character budget over-estimates.
- **The hover preview is bounded by the file read, not by the index.** A very large note is read whole
  off the main thread and then excerpted. The read is generation-guarded so a stale result cannot
  overwrite a newer card, and it happens while the hover delay elapses — but it is still one full file
  read per hover.
- **The separator's `⌘⌥H` chord is not in any `key_context`.** It is a global action, like the heading
  shortcuts beside it, and `formatting_targets_editor()` is what decides whether the editor is the
  target. A future modal that should swallow the chord has to join that predicate, not add a scope.
- **`is_external_target` is a positive list of three schemes.** A new kind of launchable destination
  (`obsidian://`, a custom protocol handler) will not open until it is added. That is the intended
  trade: a default-allow rule would hand `javascript:` and `file:` to the system handler.
- **The diff alignment is bounded, not exact, above `PREVIEW_ALIGNMENT_CELL_LIMIT`.** A cleanup that
  touches every line of a very long note pairs the middle of its single hunk positionally rather than
  by LCS. That is what a same-length hunk wants anyway, but it is an approximation and the guard's
  third test pins the bound rather than the alignment.
- **`cargo deny check` did not run** — the tool is not installed on this host, so the dependency-policy
  half of `just check` is unverified this iteration.
- **`SPINNER_GLYPH_STEP` (140 ms), `SEARCH_PREVIEW_CONTEXT_CHARS` (200) and
  `SEARCH_PREVIEW_CONTEXT_LINES` (5) are reasoned, not measured.** They are plain constants and can be
  tuned from a trace without touching any ownership model.

## Следующей итерации важно

- Run the eleven gestures on a real GUI, and in particular: type in the note with the Find bar open
  (the viewport must not move), `⌘⌥H` on a content line and on a line that already holds a rule, and
  `⌘`-click on an `https://` link (the system browser must open).
- Measure the sidebar search's frame cadence with `INKVAULT_RENDER_TELEMETRY=1` while a content query
  is in flight, so the spinner's "the pump already wakes" argument becomes a measurement. If the glyph
  stutters, the fix is `Window::request_animation_frame` while `search_in_flight` — **not** a faster
  pump interval, which would wake the whole shell.
- Reproduce the Git commit crash path on a vault with a large working tree and confirm both lists
  degrade instead of panicking, since the degrade is a structural guard and the crash was
  intermittent.
- If the diff preview ever needs a third column, add a field to `TransformPreviewRow`. Do not
  reintroduce a second index.
- Tune `SPINNER_GLYPH_STEP`, `SEARCH_PREVIEW_CONTEXT_CHARS` and `SEARCH_PREVIEW_CONTEXT_LINES` from a
  real trace if the preview card looks cramped or the spinner looks frantic.
