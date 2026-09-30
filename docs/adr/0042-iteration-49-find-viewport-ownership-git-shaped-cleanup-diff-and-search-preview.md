# ADR-0042: Iteration 49 find-bar viewport ownership, a git-shaped cleanup diff, the separator command, launchable links, search progress and preview, and editor-only zoom and scroll

- Status: Accepted
- Date: 2026-09-30
- Supersedes: nothing. This record amends the frozen
  `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` in the append-only `35.29`
  amendment section. It extends ADR-0041 §1 (the Find focus model), §2 (the virtualized sidebar
  result list) and §3 (editor-scoped zoom), and ADR-0039 (viewport ownership and the sidebar resize
  dead zone). None of those is replaced; the *publication*, *focus* and *virtualization* models are
  unchanged, and this iteration adds the rules they left implicit.

## Context

Eleven field reports against the editor shell, the sidebar search and the Markdown cleanup plugin.
They fall into four groups: viewport ownership (1, 8), a surface that lies about what it is showing
(2, 5, 6), a command that did not exist or did not reach the right target (3, 4, 9, 11), and two
crashes/wrong-scope defects in code the earlier iterations had already touched (7, 10).

### 1. Typing in the note yanked the viewport to the active Find hit

The Find bar re-runs its search whenever the **document** revision changes, not only when the query
does. `apply_find_result` then unconditionally re-anchored `active_index` on the caret and called
`scroll_to_active_find_match()`. So a writer who left the bar open and typed in the note was scrolled
to the active hit on every keystroke — the note moved under the caret that was editing it.

The same function has to serve two callers with opposite needs: a *query* change, where moving the
viewport to the first hit at or after the caret is exactly what was asked for, and a *document*
change, where the match set must be refreshed in place and the viewport must not move at all.

### 2. The cleanup plugin clipped its last card, and its diff columns drifted

Two independent defects in one surface.

**(a) The chooser clipped its bottom item.** `#plugin-command-picker-scroll` was a flex child of the
dialog card. A flex item's default `min-height: auto` refuses to shrink below its content, so the
viewport was pushed out of the card and the card's own `overflow_hidden` cut the last command off
rather than the viewport scrolling. The reported case was the *second* card of a two-command plugin,
which no command-count threshold can see.

**(b) The diff preview paired the two sides by raw index.** `TransformPreviewDiff` held
`before_lines` and `after_lines` as two independent vectors and the render closure read
`before_lines.get(index)` against `after_lines.get(index)`. As soon as an edit changed the line
count, every later row was offset by one: a deleted line was drawn opposite an unrelated line and the
two columns "ran away from each other". This is not a rendering bug — the two vectors simply do not
describe the same thing at the same index.

### 3. There was no separator command

Obsidian's "Insert horizontal rule" had no equivalent. Nothing in the app could insert a thematic
break, and there was no research recorded on what shape such an insertion should take.

### 4. Links were colour-only, and a URL link could not be opened

Two reports, one surface.

- A link was marked by colour alone. Colour is not a cue every reader can see, and on a light-on-light
  theme it is the *only* cue — so the link became invisible.
- `internal_link_at` resolves a Markdown destination against the vault. A destination that is a URL
  (`https://…`, `mailto:…`) resolved to nothing, and `open_internal_link_at` therefore reported
  "Link target not found" for every web link. `Cmd+Enter` on a web link did nothing.

### 5. The sidebar search showed nothing while it worked, and gave no way to see the hit

Four separate gaps in one surface.

- **No progress.** A content query runs on the search worker. While it ran the panel kept showing the
  previous rows and said nothing, so a slow query and a query with no hits looked identical.
- **The second line did not show the hit.** The result row's subtitle was clipped by
  `trailing_ellipsis_to_width`, which keeps the **head** of the string. A match in the middle of a
  snippet was therefore pushed off the right edge: the row named the file and then showed text that
  did not contain what the user had searched for.
- **No hover preview.** The file list has a hover card; search results did not. There was no way to
  see the note (or the match in its context) without opening it.
- **No word or line click.** The sidebar search field is a custom one-line text surface with a UTF-16
  selection model, and it answered only a plain press and a drag. Double-click did not select a word
  and triple-click did not select the query, in the sidebar field or in the in-note Find field.

### 6. The sidebar resize handle flashed the accent

`#sidebar-resize-indicator` used `ACCENT` — the saturated brand colour. A one-pixel line that
flashes the accent every time the pointer crosses the sidebar seam reads as an event rather than as
chrome the pointer is about to grab.

### 7. `Cmd+=` still rescaled the whole interface in focus mode

ADR-0041 §3 moved the zoom chords off the application scale and onto the editor text, guarded by
`zoom_shortcut_targets_editor()`. That predicate did not know about focus mode: in focus mode the
sidebar is hidden, and if the sidebar search field had been focused before the toggle it was still
holding the keyboard from behind a hidden panel, so the predicate returned `false` and the handler
fell back to application zoom. The user asked for larger text and got a larger interface.

### 8. In-document scroll jumps were instant

Only the scroll-to-top animation existed. A find hit, a search result, a link target and a restored
viewport all teleported the editor, so the reader lost their bearings — the distance travelled is
invisible in a jump.

### 9. A new note opened with the caret in the title

`AppEvent::ItemCreated` called `begin_rename_on(file_id, RenameSurface::Header)` for every new note,
which opened the inline-title rename editor and gave it the first keystrokes. The name had already
been chosen by the vault and validated on disk; typing into the body is the only thing the gesture
asked for.

### 10. Committing to Git sometimes crashed the app

`render_git_changes_sidebar` and the Git history list each spliced their `ListState` item count from
one snapshot (`git.changes`, `history_entries`) while the row closure read a **clone** of it. A commit
replaces both snapshots from the worker result, so for exactly one frame the count and the snapshot
could disagree — and `rows[index]` inside paint is a panic when they do. The commit itself was
already saved, which is why the report reads "the commit seems to be saved anyway".

### 11. Standard editing chords did not reach the search fields

`Cmd+A`, copy and cut resolved their target through `on_select_all` / the clipboard handlers, which
knew about the rename field, the vault switcher and the editor. The sidebar search field and the
in-note Find field were not in that dispatch, so `Cmd+A` in a focused search field selected the whole
**note** behind it, and copy took the note's text.

## Decision

### 1. A viewport move is requested, never inferred

`FindState` gains `navigate_on_result: bool`. It is set by exactly the three paths that mean "take me
to a hit" — `find_query_mutated`, `set_find_options`, and the replacement path — and consumed once by
`apply_find_result` through `std::mem::take`:

```rust
let navigate = std::mem::take(&mut self.find.navigate_on_result);
```

Only the `navigate` branch re-anchors `active_index` and calls `scroll_to_active_find_match()`. The
other branch clamps `active_index` into a match set that may have shrunk, and touches nothing else.
A result that arrived because the document changed under an open bar therefore refreshes the match
set in place and never moves the viewport.

The general rule: **a re-application triggered by the data a surface is displaying must not change
where the reader is looking.** Only a request from the reader may.

### 2. The cleanup preview is aligned like a diff, and the chooser is bounded by construction

`TransformPreviewDiff` now holds one `rows: Arc<[TransformPreviewRow]>`, and a row is one *change*:

```rust
pub struct TransformPreviewRow {
    pub before: Option<TransformPreviewLine>,
    pub after: Option<TransformPreviewLine>,
}
```

Either half may be `None` — a deleted line has no `after` partner and an inserted line has no
`before` partner — and the render closure draws a gap rather than the next line. The rows are produced
by expanding each edit to whole lines, merging the expansions into hunks, and aligning each hunk's
removed lines against its inserted lines with an LCS. That is the shape `git diff` produces: unchanged
lines pair up, and a line-count change becomes an explicit gap instead of a shift.

The alignment is **bounded, not best-effort-unbounded**: `PREVIEW_ALIGNMENT_CELL_LIMIT` caps the
line-count product for which the hunk-local LCS runs. A cleanup that touches every line of a long note
produces one hunk whose middle is the whole document, and an O(n·m) table there would cost more than
the transform itself. Above the budget the middle is paired positionally, which is what a same-length
hunk wants anyway.

The chooser's command list becomes a scroll viewport with `.flex_initial().min_h(0).max_h(400/16)`
and `.overflow_y_scroll()`. `flex_initial` (grow 0, shrink 1, basis auto) plus an explicit `min_h(0)`
is what makes the bound work: shrinking is allowed, growing is not, so a two-command dialog still hugs
its content on a tall window.

### 3. The separator is a command in the core editor, bound and menu-visible

`EditorAdapter::insert_markdown_separator` owns the shape, not the UI:

- A non-empty selection is replaced by the break itself. "Turn this into a rule" means the selected
  text becomes the rule, not that a rule is inserted next to it.
- Otherwise the break is written on its own paragraph with a blank line above and below, because that
  is the only shape CommonMark reads as a thematic break in every context: a `---` directly under a
  paragraph is a setext heading underline, and a `---` directly under a table row is a delimiter row.
- The command is a **no-op when the caret's line already holds a break**, so the gesture cannot stack
  two rules on top of each other. `is_thematic_break_line` implements the CommonMark rule (three or
  more `-`, `*` or `_`, all the same, spaces allowed between) rather than a prefix test.
- The caret ends on the break line, and the whole thing is one undoable transaction.

The chord is `Cmd+Alt+H` / `Ctrl+Alt+H`, in the same `Cmd+Alt+` family as the heading shortcuts and
colliding with none of them. It is also a menu item, because the chord is not guessable and the
command has no toolbar button.

### 4. A link is underlined, and a web destination goes to the system handler

`base_highlight` gives `TextStyleId::Link` a plain `UnderlineStyle` (thickness 1px, the link colour,
`wavy: false`). The underline carries the link colour rather than the text colour so the two cues
agree, and it is the plain underline the misspelling overlay later replaces with its red wave — so a
misspelled link still reads as a misspelling.

The destination lookup is split. `internal_link_at` keeps its vault meaning, `external_link_at` is its
complement, and `is_external_target` is a **positive** list — `http://`, `https://`, `mailto:` — so
`javascript:`, `data:` and `file:` can never reach a launcher. `open_internal_link_at` becomes
`open_link_at`, which returns a `LinkDestination` and, for an external one, calls `cx.open_url(&url)`.

`App::open_url` is GPUI's own platform hook: macOS goes through `NSWorkspace openURL:`, Windows
through `open_target`, Linux through `open_uri`. The destination never passes through a shell, so this
needs no new dependency and **no second `unsafe_code` exception** — the workspace's only exception
stays where ADR-0038 put it.

### 5. The sidebar search reports progress, shows the match, and previews the note

- **Progress.** `SearchState` gains `search_in_flight`, set when a content query is dispatched and
  cleared by `apply_search_result` in every terminal arm (`Results`, `InvalidQuery`/`Failed` and
  `Cancelled`, each under its own generation guard). The panel reserves room for a glyph only while it
  is on screen and paints it after the query text so it is not clipped. The glyph advances through
  `loading_spinner_glyph()`, which is now the workspace's single spinner implementation.
  **Frame demand is explicit**: `tick` reports a change while `search_in_flight` is set. This cannot
  spin forever, because the only thing that clears the flag is a terminal worker result.
- **The match stays on screen.** `excerpt_around_ranges_to_width` replaces the head-anchored clip for
  the result subtitle. `match_centred_char_window` picks a character budget from the measured average
  advance and places the match a third of the slack from the left, then the slice is still clipped
  through `trailing_ellipsis_to_width` and the ranges are rebased. Centring first and clipping through
  a tail-only helper second means the match cannot be lost even when the character budget
  over-estimates. The title keeps the head-anchored clip, which is right for a file name.
- **The hover card carries the note.** The index does not keep note bodies, so
  `begin_search_result_tooltip` opens the standard file card (headline = file name, detail = the
  vault-relative path) and reads the note off the main thread with `cx.background_spawn` while the
  hover delay elapses. `search_preview_excerpt` then builds the preview: the match with context of at
  most `SEARCH_PREVIEW_CONTEXT_CHARS` (200) characters *and* at most `SEARCH_PREVIEW_CONTEXT_LINES`
  (5) newlines on each side, line structure preserved, with the match ranges reported for
  highlighting. A read that lands before the card opens is held in
  `file_tooltip_pending_preview` and taken by `begin_file_tooltip` when the generation matches, so a
  fast disk cannot lose the preview and a stale read cannot overwrite a newer card.
- **Word and line clicks.** Both one-line fields share `word_range_utf16`, which delegates to the
  existing `rename_word_range` segmenter and converts the answer back into the field's UTF-16 offsets
  — one notion of what a word is, not two. The sidebar field answers a second click with the word
  under the pointer and a third with the whole query; the Find field does the same through
  `FindState::select_all_focused` and `set_focused_selection`.

### 6. The resize handle uses existing neutral chrome

`#sidebar-resize-indicator` uses `SCROLLBAR_THUMB` instead of `ACCENT`. The token already exists and
is already tuned to be visible against the sidebar background in both themes, so the line still shows
up without shouting. The `ResizeLeftRight` cursor affordance is unchanged — it is the signal, and the
line is only its visual echo.

### 7. The zoom chords have no second target, and focus mode cannot give them one

`set_ui_zoom` is **deleted**, not merely left unused. `on_zoom_in`, `on_zoom_out` and `on_zoom_reset`
now have exactly one branch each: consult `zoom_shortcut_targets_editor()` and resize the note text.
There is no fallback, so the chord is inert while a modal or a text field owns the keyboard instead of
silently rescaling the shell. `toggle_editor_focus_mode` additionally clears `search.input_focused`,
because focus mode hides the sidebar and a hidden field must not keep owning the keyboard. The
application's rem scale stays reachable from Settings ▸ Appearance ▸ Interface zoom, where the change
is explicit and the percentage is visible.

### 8. Every editor scroll is animated from the frame pump

A pending scroll names a place the reader asked to be taken to. `request_animated_editor_scroll`
**queues** the target rather than starting the tween, because the caller is the editor's render and a
render phase must not spawn a task that will invalidate the view it is building. `tick` then calls
`start_pending_editor_scroll_tween`, which spawns the frame loop. The one exception is a list that was
just rebuilt for a different document or revision: there is no "from" position that belongs to this
note, and tweening out of the previous note's line would read as a scroll of the wrong document. That
case is decided by `list_was_current`, computed **before** `sync_editor_list` resets the list.

Any manual scroll gesture cancels the tween, and so does a newer jump: a tween is a suggestion about
where the viewport should be, and the moment the user moves it themselves the suggestion is wrong.

### 9. A new note puts the caret in the body

`AppEvent::ItemCreated` calls `focus_editor_body_start()` instead of opening the header rename editor.
The caret is placed **explicitly**, because a note restored from a tab keeps that tab's saved caret,
which is not where a freshly created file should start. `F2` and a click on the header still rename,
and managed unsourced mirrors are left alone: their opaque UUID filename is hidden, their visible title
comes from content, and their body may open on generated text.

### 10. A virtual list degrades instead of indexing

Both Git lists resolve through `get` and degrade to an empty row of the right height:

```rust
let Some(change) = rows.get(index) else {
    return div().h(rems(34.0 / 16.0)).w_full().into_any_element();
};
```

This is the same rule the editor, the sidebar search and the transform preview already follow. The
general statement, which the handbook already carries for the editor list: **a virtual list whose item
count is spliced from one source and whose rows are read from another must degrade on a stale index.**
An item count one frame ahead of the snapshot is a transient; a panic inside paint is not.

Separately, `temp_repo()` in the Git command tests now includes a process-wide `AtomicU64` sequence in
its directory name. The clock alone did not separate two tests running in parallel — macOS's
`SystemTime::now` granularity is coarser than a nanosecond — so back-to-back calls returned the same
instant and the two tests shared a repository, racing on `.git/index.lock` roughly one run in three.
That was a test defect, not a product defect, but it made the suite untrustworthy.

### 11. The editing chords resolve through one dispatch, search fields included

`on_select_all` keeps a single ordered dispatch, and both search fields are in it ahead of the editor:

```
rename field → vault switcher → sidebar search → in-note Find → editor
```

Copy and cut follow the same order through `copy_search_input_selection` /
`cut_search_input_selection` and `copy_find_selection` / `cut_find_selection`. `FindState` grows the
selection model that makes this possible — `query_anchor` / `replace_anchor`, `focused_selection`,
`focused_selection_text`, `set_focused_selection`, `select_all_focused` — and every mutation collapses
the selection onto the new caret, so a caret alone is never asked to describe a selection it cannot
express.

## Consequences

- A surface that re-runs its query because its *data* changed must not move the reader. The rule is
  now stated in the doc comments and pinned by an audit guard, because the two callers of
  `apply_find_result` will keep having opposite needs.
- The cleanup preview is a diff, not two parallel vectors. Anything that wants to add a third column
  to that view adds a field to `TransformPreviewRow`; it must not reintroduce a second index.
- The separator command is a core editor operation with tests, and the UI layer only decides whether
  the editor is the target. A future caller (a slash command, a toolbar button) gets the correct shape
  for free and must not reimplement it.
- Link launching is split by scheme, positively. Adding a scheme to `is_external_target` is the only
  way a new kind of destination becomes launchable; a default-allow rule would hand `javascript:` and
  `file:` to the system handler.
- The sidebar search is a progress-reporting surface with a preview. The preview read is off the main
  thread and generation-guarded; a future reader who moves it onto the render path reintroduces a
  per-frame file read on hover.
- The zoom chords can no longer rescale the interface from any path. `set_ui_zoom` is gone, and an
  audit guard asserts its absence from the whole file rather than only from the three handlers.
- Editor scrolling is animated by default. The queue/`tick` split is not an implementation detail: a
  tween started inside render would hit `WindowInvalidator`'s refusal to `cx.notify()` during a draw
  phase. That reasoning is in the doc comments so it is not rediscovered by experiment.
- Two guards from earlier iterations were found to be **describing retired code** and were re-pointed
  rather than deleted: the link guard named `open_internal_link_at`, the caret guard named
  `focus_active_editor_start_after_rename`, and three transform guards named the retired
  `before_lines`/`after_lines` pair. Each was rewritten to assert the invariant it exists for against
  the current identifiers, and the zoom guard was strengthened to assert the absence of the fallback
  it was written to prevent. The four guards that were already failing at the baseline commit are
  recorded in the iteration report with their baseline evidence; they are not caused by this
  iteration.
- A defect the new tests found: `insert_markdown_separator` wrote `"\n\n"` after the break on every
  path, opening a **second** blank line below the rule and making the insertion asymmetric with the
  single blank line it writes above. The insertion point sits before the caret line's own newline, so
  that newline is still there afterwards and the suffix only has to end the break line. The suffix is
  now `""` when the source already has a blank line below and `"\n"` otherwise. The unit tests written
  alongside the command are what caught it, which is the reason the command has unit tests at all.
