# InkVault — Iteration 48 report

**Date:** 2026-09-25  
**Status: COMPLETE (native compile + tests + audit verified; GUI gesture traces still pending)**

## Diagnosis

Seven field reports in three groups. Two are the defect class this repository has already recorded
twice — *a quantity two consumers need, computed twice* (ADR-0039 for scroll geometry, ADR-0040 for
spoken text) — and one is its cache-identity sibling: *a key that does not change when the thing it
describes does.* All seven were confirmed in the source before any edit.

### 1. The Find window had no replace, and `⌘V` went to the document

`FindState` was one query string and one caret; the Find row was one field. Every platform text-input
callback on the window — `replace_text_in_range`, `replace_and_mark_text_in_range`, `on_paste` —
resolved to the editor's selection. With the Find field visually focused, paste inserted into the
**document** instead of the field the user was looking at.

### 2. A sidebar search with more than ~10 hits dropped frames

`render_global_search` appended one `div` per hit to a plain `overflow_y_scroll` container, every
frame. Three costs scaled with the result count:

- every hit materialized an element tree per frame, on screen or not;
- `snippet_highlights` compiled **one regex per matched term per row per frame** — a 500-hit search
  with two terms compiled a thousand regexes every frame. This is why *scrolling* was slow rather than
  just the first paint, and it is also why the editor felt slow while results were on screen: the frame
  budget was being spent in the sidebar;
- `display_name_for_search_path` and `display_path_item_detail` each did a **linear scan of the
  external-workspace entry list** per row per frame.

### 3. `⌘=` / `⌘-` resized the whole interface

`on_zoom_in` / `on_zoom_out` moved `settings.ui_zoom`, which scales the rail, sidebar, tab bar and
editor together.

### 4. An external change left stale text on screen, and could crash

`Document::reload_from_decoded` rebuilt the editor adapter at `Revision(0)`. The view's caches —
`EditorViewState::source_snapshot`, `projection_for_language`, `document_stats_label` — are
**revision-addressed**, so they answered from the revision they were built for; after the reload the
document claimed revision 0, which is exactly the revision those caches already held. The editor kept
rendering pre-reload content until something else invalidated the caches — refocusing the window,
which is the reported "only updates after refocusing".

The crash is the same area, one frame wide. The editor's virtual list is synced from
`map_for_list.blocks.len()` in `prepare_editor_surface`, but its row closure read the block by index
during prepaint. A reload that shortens the document between the two — a large external rewrite while
read-aloud is streaming rows, or while the search list is also rebuilding — leaves the item count one
frame ahead of the projection and the index out of bounds. A panic inside prepaint takes the window
down mid-frame.

### 5. The cleanup plugin did not clean what people actually paste

No trailing-whitespace removal, no blank-line-run collapse, no single trailing newline, `- ` artifacts
left in place. Worse, the indentation rule stripped leading whitespace from **every** non-protected
line, so `- a` + `  - nested` became two siblings: the nested list was flattened. The rule that was
implemented as "remove leading indentation" is MD023, which is about *headings*.

### 6. The plugin chooser let its second card run past the dialog

`render_plugin_command_picker` only made the command list scrollable when `command_count > 4`, and the
dialog card had no height bound. A two-command plugin — Markdown Cleanup is exactly that — rendered
both cards at intrinsic height with nothing to stop them, so on a short window the second card ran past
the bottom edge. The dialog also never named the note it was about to transform.

## Что сделано

1. **Find & Replace.** `FindState` gains `FindField { Query, Replace }`, `replace_visible`,
   `replace_query`, `replace_caret` and a focused-field accessor set (`focused_text`, `focused_caret`,
   `set_focused_caret`, `insert_into_focused`, `replace_in_focused`, `backspace_focused`,
   `delete_focused`, `move_caret_left/right`, `caret_to_start/end`). Every platform text-input callback
   asks `find_accepts_platform_input()` first, so paste is one case of one rule rather than a special
   case. `render_find_field` + `focus_find_field` build the two-field strip; `⌥⌘F`
   (`ToggleFindReplace`) toggles the replace row; `replace_active_find_match` /
   `replace_all_find_matches` apply it as one undo transaction. `replace_in_focused` floors a stale
   platform range onto character boundaries instead of trusting it.
2. **Virtualized sidebar results.** The list moves to `list()` / `ListState`. `SearchResultRow` +
   `SearchState::rows` (an `Arc<[...]>` snapshot) carry the display name, the single-line snippet and
   the highlight ranges, rebuilt only when `rows_key()` changes: navigation epoch, result epoch,
   display-name epoch, load window. `prepare_search_result_rows` runs once per page, not once per row
   per frame. `reveal_search_results_page_when_visible` grows the window a page at a time from the
   render path; `move_global_search_selection` widens it to cover the row the arrow keys land on, so
   selection is bounded by the full result count. Titles and snippets are excerpted with
   `trailing_ellipsis_to_width`, and excerpted highlight ranges are re-clamped onto character
   boundaries. The scroll-distance telemetry survives on a wrapper div.
3. **Editor-scoped zoom.** `zoom_shortcut_targets_editor()` decides whether the editor owns `⌘=` /
   `⌘-` / `⌘0`; when it does, `step_editor_font_size` moves `settings.editor_font_size` between
   `EDITOR_FONT_SIZE_MIN` and `EDITOR_FONT_SIZE_MAX`.
4. **Reload identity.** `EditorAdapter::reload_source` replaces the buffer and **advances** the
   revision; `Document::reload_from_decoded` calls it. The editor list's row closure resolves through
   `get(index)` and degrades to an empty row. Window activation re-routes through
   `request_external_observation` via `revalidate_active_document_on_activation`, so a missed change
   event still gets one fingerprint comparison per focus.
5. **Markdown cleanup.** The whitespace half now follows the published lint set, one rule each: MD009
   (`br_spaces = 0`; a real hard break is rewritten to the backslash form, never deleted), MD012,
   MD030 (with a block-indentation guard against re-parenting), MD047, MD064, MD004. Three structural
   rules are this repository's own: a **uniform dedent** (the common indentation is removed from every
   touchable line, which cannot change relative nesting; lines inside a list keep their own
   indentation), **empty list items removed unless they own nested content** (a setext underline is
   excluded through the parser's heading ranges), and **one owner per trailing run** (trailing
   whitespace owns the end of a line, single-trailing-newline owns the end of the file, and the
   consecutive-space rule skips a run that reaches the end of its line). A removed base64 embed that sat
   alone on its line now takes the line with it and records its offset, so the tail anchor cannot land
   on a line that is about to vanish.
6. **Plugin chooser.** The command list is always a scroll viewport with its own bound; the card is
   bounded relative to the window (`max_h(relative(0.85))`); the header shows the target's full file
   name from `active_document_file_name`.
7. **Plugin README** carries the rule table and states the two decisions no published rule covers.

## Изменённые / новые файлы

- `crates/app/src/models/find_state.rs` → `FindField`, `replace_visible`, `replace_query`,
  `replace_caret`, `focused_text`, `focused_caret`, `set_focused_caret`, `insert_into_focused`,
  `replace_in_focused`, `backspace_focused`, `delete_focused`, `move_caret_left`, `move_caret_right`,
  `caret_to_start`, `caret_to_end`, `floor_char_boundary`, `next_char_boundary`,
  `previous_char_boundary`, four tests.
- `crates/app/src/models/search_state.rs` → `SearchResultRow`, `SearchResultRowKind`,
  `PreparedSearchRows`, `SEARCH_RESULTS_PAGE`, `rows`, `prepared_rows`, `paths_epoch`, `display_epoch`,
  `set_global_results`, `clear_global_results`, `mark_paths_changed`, `mark_display_changed`,
  `rows_key`, `global_search_total_rows`, `global_search_loaded_rows`, `reveal_next_result_page`,
  `ensure_global_search_row_loaded`, seven tests.
- `crates/app/src/models/mod.rs` → the new re-exports.
- `crates/app/src/commands.rs` → `ToggleFindReplace`.
- `crates/app/src/keymap.rs` → the `⌥⌘F` binding.
- `crates/app/src/ui/window.rs` → `EDITOR_FONT_SIZE_STEP` / `_MIN` / `_MAX`,
  `zoom_shortcut_targets_editor`, `step_editor_font_size`, `set_editor_font_size`,
  `search_captures_keyboard`, `open_find_replace`, `toggle_find_replace_row`, `handle_find_key`,
  `replace_active_find_match`, `replace_all_find_matches`, `apply_find_replacement`,
  `find_accepts_platform_input`, `paste_find_clipboard`, `insert_find_text`, `replace_find_text`,
  `render_find_field`, `focus_find_field`, `on_toggle_find_replace`,
  `search_results_list` / `search_results_revealed`, `prepare_search_result_rows`,
  `reveal_search_results_page_when_visible`, `sync_search_results_list`,
  `reveal_selected_search_result`, `activate_search_result_row`, `move_global_search_selection`,
  `revalidate_active_document_on_activation`, `_window_activation_subscription`,
  `active_document_file_name`, `PluginCommandPicker::target_file_name`, the bounded chooser, the
  `relative` import.
- `crates/core/src/document/editor_adapter.rs` → `reload_source`, two tests.
- `crates/core/src/document/model.rs` → `reload_from_decoded` calls `reload_source`.
- `crates/markdown-cleanup/src/lib.rs` → `SourceLine`, `source_lines`, `RangeCursor`,
  `last_content_line_end`, `collect_trailing_whitespace_edits`, `collect_blank_line_run_edits`,
  `collect_empty_list_item_edits`, `bare_list_marker_len`, `list_item_line_spans`, `line_containing`,
  `common_line_indentation`, `block_indentation`, `block_occupies`, `line_index_containing`,
  `list_marker_padding_edit`, `push_removed_embed`, `deletion_covering_line`, the list-aware
  indentation rule, the single-tail rule, 28 tests.
- `plugins/markdown-cleanup/README.md` → the rule table and the two local decisions.
- `scripts/source-audit.sh` → thirteen new Iteration-48 guards.
- `docs/adr/0041-iteration-48-find-replace-virtualized-search-and-markdown-rule-set.md`,
  `docs/adr/README.md`, handbook §35.28, this report.

## Важные архитектурные решения

1. One owner per quantity. A quantity two consumers need is computed once, by one function, from one
   source. Applied this iteration to: the trailing run at the end of a line (trailing-whitespace rule),
   the tail at the end of a file (single-trailing-newline rule *or* the Links appendix, never both), and
   the row order of the sidebar result list (`SearchState::rows`, in one place).
2. A cache key must change when the thing it describes changes. `EditorAdapter` reused `Revision(0)`
   for different content; prepared search rows carry resolved display names and therefore carry a
   `display_epoch` with a stated invalidation.
3. Route the general rule, not the reported case. Paste into Find is one case of "the platform input
   callbacks ask the Find surface first"; a `⌘V`-only special case would have left IME, marked text and
   `replace_text_in_range` still editing the document.
4. A stale platform range is clamped, never trusted. `replace_in_focused` floors onto character
   boundaries.
5. A load window follows the selection, not the other way round. Selection is bounded by the full
   result count so the keyboard can reach every hit.
6. Reveal from the render path, before the element tree is built. It is the only place that sees wheel,
   scrollbar and keyboard scrolling, and mutating before the tree keeps the new rows in the same frame
   because the draw phase refuses `cx.notify()`.
7. A transient must not be a panic. An item count one frame ahead of the projection degrades to an
   empty row.
8. A uniform shift cannot change structure. Indentation is dedented by one common amount so relative
   nesting is preserved; per-line stripping was the bug.
9. A rule set needs citations. Each whitespace behaviour names the published rule it implements, or
   says why no published rule covers it.
10. A chooser that runs before a transform names its own target, and is bounded in both dimensions.
11. No new dependencies, no persisted-state change, no document-format change, no plugin ABI change.

## Checks

- `cargo fmt --all --check` → **passed**.
- `cargo check -p inkvault-app --locked --all-targets` → **passed**, 0 warnings.
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` → **passed** (only the
  pre-existing future-incompatibility notice for the `block` / `proc-macro-error2` pair, not a lint).
- `cargo test --workspace --locked` → **481 passed; 0 failed; 0 ignored**, including the 28 cleanup
  tests, the seven `search_state` tests, the four `find_state` tests and the two
  `editor_adapter` reload tests.
- `cargo test -p inkvault-markdown-cleanup --locked` → **28 passed; 0 failed**.
- `just --justfile plugins/markdown-cleanup/Justfile build` → **passed** (`wasm32-wasip2`), so
  `dist/markdown-cleanup.wasm` matches the new engine. The artifact is gitignored.
- `bash scripts/source-audit.sh` → see below.
- `cargo deny check` → **NOT RUN**: `cargo-deny` is not installed on this host
  (`error: no such command: 'deny'`), so `just check` cannot complete here. Reported as not-run rather
  than as passing.
- GUI traces (paste into Find, scrolling a large result set, editor zoom, external edit while
  read-aloud runs, both cleanup modes over a pasted note, the chooser on a short window) → **not-run**:
  they need a GPU host and a human at the pointer.

## Точные команды проверки

```bash
export PATH="/opt/homebrew/bin:$HOME/.cargo/bin:$PATH"
cargo fmt --all --check
cargo check -p inkvault-app --locked --all-targets
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
just --justfile plugins/markdown-cleanup/Justfile build
cargo deny check
bash scripts/source-audit.sh
```

## Известные ограничения

- **No GUI run happened in this session.** All seven fixes are verified at the compile, unit-test,
  plugin-build and audit level only. The two performance claims (sidebar virtualization, regex
  caching) are structural — a row is no longer materialized and a regex is no longer compiled per
  frame — but the actual frame times were not measured. `just perf-dev` with
  `INKVAULT_RENDER_TELEMETRY=1` prints `search.global_row`, `search.global_build` and the materialized
  row counter, which is the instrument to confirm them.
- **The reveal-on-render path depends on last frame's list geometry.** `bounds_for_item` answers from
  the previous layout, so the very first page reveal after opening a search lags one frame. The
  convergence is bounded: each pass adds at most one page and the loop stops as soon as the last loaded
  row is off screen.
- **`display_epoch` invalidation is wired to two choke points**, `mark_session_dirty` and
  `refresh_external_quick_open_items`. A future external-catalog mutation that reaches neither would let
  an open search panel keep showing a renamed mirror's old title until the query changes. The handbook
  amendment states the requirement.
- **MD030 is not applied to multi-line list items, and MD010 is not applied inside a code fence.** Both
  would require re-indenting or rewriting a body, which is a structural rewrite rather than a whitespace
  cleanup. Recorded as a deliberate exclusion rather than as an oversight.
- **List indentation is not canonicalized.** A top-level list pasted at a three-space indent keeps that
  indent when the document's common indent is zero. Canonicalizing it means re-indenting each item's
  whole body (mdformat's approach), which is out of scope here.
- **`cargo deny check` did not run** — the tool is not installed on this host, so the dependency-policy
  half of `just check` is unverified this iteration.
- The `⌘=`/`⌘-` step, minimum and maximum (`1.0 px`, `12 px`, `28 px`) are reasoned, not measured. They
  are pure-function inputs and can be tuned from a trace without touching the ownership model.

## Следующей итерации важно

- Run the seven gestures on a real GUI, and in particular measure the sidebar search frame times with
  `just perf-dev` on a vault with several hundred hits before and after the virtualization, so the
  performance claim becomes a measurement rather than a structure argument.
- Change the open file from another editor **while read-aloud is running and while the search list is
  open** — the two conditions the crash report named — and confirm no panic and an immediate refresh
  without refocusing.
- Review both cleanup modes over a note pasted from a browser and confirm the diff contains no
  structural surprise: nesting preserved, one blank line between blocks, one trailing newline.
- If `display_epoch` staleness ever shows up, the fix is to add the missing choke point rather than to
  move display-name resolution back into the frame.
