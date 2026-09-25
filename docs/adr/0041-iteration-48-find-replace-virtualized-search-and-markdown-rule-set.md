# ADR-0041: Iteration 48 in-note Find & Replace, a virtualized sidebar result list, editor-scoped zoom, external-reload revision advance and the published Markdown whitespace rule set

- Status: Accepted
- Date: 2026-09-25
- Supersedes: nothing. This record amends the frozen
  `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` in the append-only
  `35.28` amendment section, and it extends ADR-0017 (progressive global-search publication) rather
  than replacing it — the *publication* model is unchanged, only the *materialization* of the
  published rows.

## Context

Five field reports against the editor shell, plus two indirect reports against the Markdown cleanup
plugin's chooser. They do not share a single theme, so each is recorded with the defect it fixed.

### 1. The in-note Find bar had no replace, and Cmd+V pasted into the note

The Find bar was a single-field, read-only search. There was no replacement, and the platform paste
handler had exactly one destination: the editor. Pressing `Cmd+V` while the Find field had focus
therefore inserted the clipboard into the *document* — the text being searched for stayed empty and
the note was silently edited.

### 2. The sidebar result list dropped frames once a search returned more than ~10 hits

`render_global_search` built its rows inline, every frame, as children of a plain
`overflow_y_scroll` div. Two costs compounded:

- **Every hit was materialized on every frame.** With 200 hits the layout had to measure 200 rows
  regardless of how many were on screen.
- **Highlighting recompiled a regex per term, per row, per frame.** `snippet_highlights` was called
  from inside the render path, so a two-term query over 200 hits compiled 400 regexes per frame.

The editor also lagged whenever results existed, because the same render pass owns both surfaces.

### 3. `Cmd+=` / `Cmd+-` resized the whole interface while the editor was being used

The zoom actions were bound with no `key_context`, so they were global. A user editing a note who
wanted larger text got a larger *interface* — sidebar, tabs, dialogs and all.

### 4. Changing the open file crashed, and the editor did not refresh on an external change

Two symptoms, one cause. `Document::reload_from_decoded` rebuilt the `EditorAdapter` from scratch:

```rust
// before
self.editor = EditorAdapter::new(&decoded.text);
```

A fresh adapter starts at `Revision(0)`. Every revision-addressed cache in the view —
`source_snapshot`, `projection_for_language`, `document_stats_label` — is keyed on
`(document_id, revision)`, so after a reload those caches answered with the **pre-reload** text for
the new revision. The visible editor kept rendering the old content until some unrelated event
invalidated the cache. Refocusing the window did exactly that, which is why the report reads "it only
updates after refocusing".

The crash was separate and adjacent: the editor's `list()` closure indexed
`&map_for_list.blocks[index]`, and a row count spliced from one snapshot could be painted against a
shorter one.

### 5. The cleanup plugin left the artifacts the report named

`markdown.cleanup` normalized bullets, links and base64 payloads, but it did not touch the whitespace
artifacts a paste produces: runs of blank lines, trailing spaces, empty `- ` bullets, repeated
spaces inside a line, and marker padding. The published rule set (`markdownlint` / `rumdl`
MD009, MD012, MD030, MD047, MD064) was the reference the report asked to apply.

### 6. The full/partial chooser overflowed, and never said which file it would rewrite

The chooser applied its height bound only when `command_count > 4`, so a **two**-command plugin
overran the dialog — the reported case. The dialog also never named its target, so a user choosing
between "Full cleanup" and "Partial cleanup" could not see which note was about to be rewritten.

## Decision

### 1. Find owns a focus model, not just a query

`FindState` gains an explicit two-field model rather than a second ad-hoc string:

```rust
pub enum FindField { Query, Replace }
```

with `field`, `replace_visible`, `replace_query`, `query_caret` and `replace_caret` on `FindState`.
Every text entry goes through one of two methods that dispatch on the focused field —
`insert_into_focused` and `replace_in_focused` — and deletion, backspace and caret motion follow the
same dispatch (`backspace_focused`, `delete_focused`, `move_caret_left/right`,
`caret_to_start/end`). `FindField::toggled` is what `Tab` moves between the two fields. Caret offsets
are always clamped to a `char` boundary by `floor_char_boundary` / `next_char_boundary` /
`previous_char_boundary`, so a caret can never split a code point.

Replace is opt-in: the compact one-row Find bar stays the default, and `ToggleFindReplace`
(`Cmd+Alt+F` / `Ctrl+Alt+F` — the chord every replace-capable editor uses, and one that does not
collide with the macOS Hide binding) expands the second row.

The paste path is fixed at the dispatcher, not at the field: `on_paste` and `on_paste_plain_text`
ask `find_accepts_platform_input()` **first**, and when the find surface has focus they hand the
clipboard to `paste_find_clipboard` and return. The editor never sees the keystroke. This keeps one
authority for "where does platform input go" instead of teaching the editor to guess.

### 2. The result list is a virtualized list over a prepared page snapshot

`render_global_search` no longer builds rows. It runs four steps in order and then hands a
`ListState` to `list()`:

1. `reveal_search_results_page_when_visible()` — widen the load window if the viewport has reached
   the last loaded row;
2. `prepare_search_result_rows()` — build the `Arc<[SearchResultRow]>` snapshot for the current
   window, with navigation rows first and snippet highlights computed **once**;
3. `sync_search_results_list(...)` — tail-`splice` the `ListState` to the snapshot length (never
   `reset`, which would discard the scroll offset);
4. `reveal_selected_search_result()` — `scroll_to_reveal_item` for the keyboard selection.

`SearchResultRow` is the unit the list paints; `SearchResultRowKind::{Path, Content}` distinguishes a
navigation row from a hit. `PreparedSearchRows` records the `(paths_epoch, results_epoch,
display_epoch, visible_limit)` it was built for, so the snapshot is rebuilt only when one of those
changes rather than every frame. `SEARCH_RESULTS_PAGE = 50`.

The load window is grown **before** the snapshot is prepared, so a newly revealed row lands in the
same frame it was asked for. This ordering is load-bearing and is the reason the mechanism lives in
the render path rather than in a scroll callback:

- `ListState::set_scroll_handler` is unused in this repository; the wheel gesture is owned by
  `List::paint`, which runs **after** the whole tree has been laid out, so a `ListState` mutation
  made during paint is only observable on the next frame;
- `WindowInvalidator::invalidate_view` refuses to mark the window dirty during a draw phase, so
  `cx.notify()` inside a list closure is a no-op.

Doing the widening in the render path is therefore not a shortcut — it is the only point where the
decision is both observable and effective in the same frame.

Two defensive properties are required, not incidental:

- the closure reads `rows.get(index)` and degrades to an empty row instead of indexing, because the
  item count and the snapshot can be one splice apart;
- title and subtitle are excerpted through `trailing_ellipsis_to_width`, and the highlight ranges are
  re-clamped through `clamp_char_boundary` afterwards, because truncation moves the end of the string
  and a highlight range that no longer lies on a `char` boundary would panic the shaper.

`move_global_search_selection` clamps against `global_search_total_rows()` — the *total*, not the
loaded window — so `Down` keeps working past the first page, and it calls
`ensure_global_search_row_loaded` so the row it selects is always materialized.

### 3. The zoom shortcuts resize the editor text while the editor has focus

The bindings stay global; the *decision* is scoped in the handler. `zoom_shortcut_targets_editor()`
is consulted by both `on_zoom_in` and `on_zoom_out`, and when the editor owns focus they call
`step_editor_font_size(±EDITOR_FONT_SIZE_STEP)` instead of the interface zoom.

The scoping was deliberately put in the action handler rather than in a scoped `key_context`, because
GPUI dispatches **key bindings before `on_key_down`**: a scoped binding would have to win the
dispatch outright, and a context that is wrong for one frame silently does nothing. A handler that
reads the current focus cannot be wrong about it.

### 4. An external reload advances the revision instead of reusing it

`EditorAdapter::reload_source(&mut self, text: &str)` replaces the rope, resets cursor, undo/redo and
composition state, and **advances** `self.revision` with `wrapping_add(1)`.
`Document::reload_from_decoded` calls it instead of constructing a new adapter:

```rust
// after
self.editor.reload_source(&decoded.text);
```

Advancing is what makes the reload observable: every `(document_id, revision)`-addressed cache and
every revision-bound speech plan (ADR-0035) now sees a new key and recomputes. Reusing the revision
would have been the same defect with a different symptom.

Two supporting changes:

- `EditorSurface::render` guards the row index — `let Some(block) = map_for_list.blocks.get(index)
  else { … }` — so a stale item count degrades to an empty row instead of panicking.
- `revalidate_active_document_on_activation` is driven by `cx.observe_window_activation(window, …)`,
  so a file that changed while the window was in the background is re-read on activation even if the
  watcher's delta was coalesced away.

### 5. The cleanup plugin implements the published whitespace rule set

The rules are implemented as one pass each over a shared line model (`SourceLine`), and every rule
has exactly one owner per quantity:

| Rule | Owner | Behaviour |
| --- | --- | --- |
| MD009 | `collect_trailing_whitespace_edits` | Strip trailing whitespace. A run the parser reports as a `HardBreak` is rewritten to the **backslash form** (`\`), which is the same break written without trailing whitespace, rather than deleted. |
| MD012 | `collect_blank_line_run_edits` | At most one consecutive blank line, outside code blocks. |
| MD030 | `list_marker_padding_edit` | Exactly one space after a list marker, for 2–4 spaces of padding. |
| MD047 | the tail edit in `cleanup` | Exactly one trailing newline. |
| MD064 | `collect_horizontal_space_edits` | Repeated spaces inside a line collapse to one. |

Plus the two decisions the report asked for explicitly:

- **Empty list items.** A line holding nothing but a marker (`- `) is deleted *as a whole line*, not
  blanked, because blanking it would turn a tight list loose and change how it renders. It is kept
  when the item owns nested content: `- ` followed by a block indented to the marker's own content
  column is that block's **parent**, and removing the marker would re-parent the body — a structural
  rewrite, not a whitespace cleanup. The parent test is `bare_list_marker_len` plus the next content
  line's indentation.
- **Indentation is structural inside a list.** `common_line_indentation` removes the document's
  common leading indentation (the paste artifact, a uniform shift that cannot change nesting), and a
  line that is *not* inside a list span then loses whatever indentation is left. Lines inside a list
  are skipped by that second step, which is what stops the rule from flattening a sublist.
  `list_item_line_spans` is what tells the rule which lines those are.

MD030 carries an explicit safety guard, because tightening `-  parent` to `- parent` lowers the
item's content column from 3 to 2 and a line already sitting at column 2 would move from outside the
item to inside it. `block_indentation` precomputes, for each contiguous run of non-blank lines, the
set of indentations present in it; `block_occupies` then rejects the tightening whenever any line in
the same block occupies a column the change would open up. A run of **five or more** spaces is not
padding at all — CommonMark reads it as one space plus an indented code block — so it is left alone.

Ordering is part of the decision, not an implementation detail: trailing whitespace runs first (so a
whitespace-only line is already blank when the blank-line rule sees it), then the empty-item rule
(which can delete the very line the trailing-newline rule would treat as the end of the document),
then blank runs, then indentation. Deleted lines are reported through `dropped_line_starts`, which
`last_content_line_end` searches with `binary_search` rather than scanning per line.

### 6. The chooser names its target and is bounded by construction

`PluginCommandPicker` gains `target_file_name: Option<String>`, resolved by
`active_document_file_name()` from `document.relative_path.0.file_name()` — the storage name,
extension included, because `tab_label` deliberately shows the note stem the way Obsidian's tab
chrome does and the dialog must not reuse it. The name is rendered in the dialog header.

The height bound is unconditional and lives on two elements: the command list is a scroll viewport
with `.max_h(rems(400.0 / 16.0))` and the dialog card is bounded by `.max_h(relative(0.85))`. The
previous `when(command_count > 4, …)` threshold is gone: a count threshold cannot see a two-command
plugin overrunning a short window, and a fixed height alone cannot see a window shorter than it. A
bound on each is what keeps every command reachable in both cases.

## Consequences

- Find and Replace is a two-field surface with one focus authority; the platform paste path consults
  that authority before the editor. Any future text field in the find bar must join the same dispatch
  rather than reading the clipboard itself.
- The sidebar result list materializes at most one page (50 content rows) plus the navigation rows
  per frame, and compiles no regex per frame. The load window is monotonic within a result set and
  resets on a new one.
- The incremental-load ordering is coupled to GPUI's draw phases. A future reader who moves it into a
  scroll callback will reintroduce a one-frame lag, and `cx.notify()` there is a no-op — the
  reasoning is recorded in the doc comments so that is not rediscovered by experiment.
- An external reload is now a revision advance. Anything keyed on `(document_id, revision)` is
  correct by construction; anything that caches without the revision is now the only place a stale
  read can hide.
- The cleanup plugin is idempotent on already-clean input and converges after one pass — both are
  pinned by tests, because a rule that only settles on the second run makes the plugin's output
  depend on how many times the user ran it.
- Two audit guards were found to be **vacuous or malformed** during this iteration and were fixed:
  the virtualization guard was tripped by a *comment* naming the retired `overflow_y_scroll`
  mechanism, and the indentation guard carried a raw-string escape that was a Python `SyntaxError`
  rather than an assertion. Both now fail for the reason they claim.
