# ADR-0297: Iteration 129 — locked split tabs, caret-independent embeds, table find navigation and ignored-path dimming

- Status: Accepted
- Date: 2026-12-25
- **Refines:** ADR-0249 (caret-independent images), ADR-0290 (split panes and locked layout),
  ADR-0257 (find anchors on the caret and centres its row).

## Context

Iteration 129 addresses four defects reported against the split-tab model and the editor:

1. Tab lock was adapted to the split-pane model in iteration 123 by protecting only the pane
   layout. Changing the file shown in a pane (tree click, palette, history, Read Aloud) was still
   allowed on a locked tab, because the old navigation gates were removed instead of moved to the
   pane model. A locked tab must pin the files of **every** pane, while pane focus switching remains
   allowed.
2. `![[…]]` wikilink embeds still ran through the caret-reveal branch and turned back into source
   text when the caret touched them, unlike `![]()` images which had already become
   caret-independent in ADR-0249. Obsidian desktop 1.13.4 (2026-07-30) keeps Live Preview images
   rendered under the caret, while Source mode still shows raw Markdown only.
3. Rendered Markdown table rows have no row-level `EditorTextLayout`; their painted geometry lives
   in per-cell `EditorPointerRowLayout::cells`. The find row-visibility and centring helpers read
   only `row.layout`, so a table hit was always "unmeasurable": find scrolled to the table top
   instead of the hit. In addition, `platform_edit_applied` queued a caret reveal after every
   replacement, so once the find tween landed the caret reveal could pull the viewport back to the
   replaced table row.
4. The file lists dimmed only paths that appeared literally in the root `.gitignore` rule list
   (`git.ignored_paths`), never ignored folders or their descendants and never rules from nested
   `.gitignore` files. The colour (`TEXT_MUTED`) was also too close to normal muted text.

## Decision

- **D1 — lock the files of every pane.** Restore the navigation gates in `navigate_to_file`,
  `navigate_to_file_now` and `navigate_history`/`navigate_history_now` for
  `NavigationDisposition::CurrentTab` on a locked tab: a changed file shows the existing corner
  notice `Tab is locked — unlock it first` and returns `NavigationOutcome::RefusedLocked`. Add model
  backstops in `VaultModel::navigate_active`, `go_back` and `go_forward`. Switching the active pane
  of a locked tab stays allowed; opening a new tab (palette `NewTab`) and navigating to the file the
  tab already shows stay allowed. The split test asserts the locked refusal, pane focus switching,
  unlock restoration and locked history refusal.
- **D2 — wikilink embeds are images under the caret.** In `project_wikilink`, an `embed` (`![[…]]`)
  emits one `VisualRun::Image` whenever `reveal.images == ImageReveal::Collapsed`, independent of
  caret reveal. `show_source` keeps `ImageReveal::Revealed` (raw Markdown only, no rendered
  images), matching Obsidian Source mode. The existing atomic step already moves Left from the
  image's end to its start; a new test pins that for wikilink embeds. The existing `</>` image
  source pin keeps showing the source strip without hiding the picture.
- **D3 — table rows resolve through their cells, and find owns the viewport.**
  `editor_visual_row_geometry` returns the painted visual-row bounds and block-relative top for a
  byte in a block, using `row.layout` when present and `table_segment_at_byte` /
  `editor_table_cell_at_byte` over the captured cell segments when it is a table row. Both
  `editor_row_bounds_at_offset` and `editor_row_offset_in_block` use it, so table find visibility,
  centring and refinement work like plain rows. `apply_find_replacement` also cancels the caret
  reveal queued by `platform_edit_applied`: Replace leaves the viewport alone, and
  Replace-and-Next reveals the next match from the worker's result.
- **D4 — Git's own ignore rules feed the dimming set.** Keep `git.ignored_paths` as the exact
  root-rule list for the context menu. Add `ignored_paths_for(root, paths)` which runs one
  `git check-ignore --no-index -z --stdin` batch for all tree node paths (folders, notes, images),
  with `GIT_LITERAL_PATHSPECS` removed. Store the result in `GitUiState::ignored_tree_paths` via the
  `GitRequest::IgnoredTreePaths` / `GitResult::IgnoredTreePaths` worker pair with a generation
  guard. Refresh it on repository ready, tree reconcile, ignore edits and when the Git panel is
  entered. Flat and tree rows check the full set for both folders and files.
- **D5 — a dedicated theme-aware ignored colour.** Add `text_ignored` to `ThemeColors` and the
  `text.ignored` refinement key. When not overridden, `ignored_text_color` blends `text_muted` 50%
  toward `sidebar_background`, so ignored names are darker than muted text on dark themes and
  lighter on light themes; the classic dark/light fallbacks carry the precomputed values
  (`0x595f65ff` / `0xafb4baff`). `ThemeColorRole::TextIgnored` resolves the token once per theme
  install; rows only look up `TEXT_IGNORED`, so the render hot path adds no blending work.

## Consequences

- A locked split tab can no longer be navigated through any file-change path; pane focus still
  moves. History, tree, palette and Read Aloud all pass the same notice/refusal rule.
- Wikilink embeds behave like Markdown images: caret touches never hide the picture, Left steps
  across the whole construct, `</>` shows the source strip and Source mode shows raw text.
- Find navigation in rendered tables lands on the hit's cell row and stays there after a
  replacement; single Replace no longer scrolls to the replaced text.
- Ignored folders, nested rules and globs dim in both lists; the colour direction follows the
  theme's appearance. The batch check runs off the UI thread once per tree/ignore change, not per
  row or per frame.

## Tests and verification

- `crates/app/src/ui/window/tests.rs`: `split_panes_open_activate_close_and_respect_the_tab_lock`
  (locked active-pane refusal, allowed focus switch, unlock, locked history),
  `table_segment_at_byte_prefers_the_cell_that_opens_at_a_boundary`.
- `crates/core/src/display_map/builder.rs`: `a_wikilink_embed_stays_an_image_while_the_caret_is_on_its_line`,
  `source_mode_shows_a_wikilink_embed_as_source`.
- `crates/app/src/ui/window/atomic_inline.rs`: `a_wikilink_embed_is_stepped_over_as_one_unit`.
- `crates/app/src/git/command.rs`:
  `ignored_paths_for_matches_folders_descendants_and_nested_gitignore_rules`.
- `crates/app/src/theme/mod.rs`: `ignored_text_moves_toward_the_sidebar_ground_in_both_appearances`.
- Full workspace tests, clippy and source audit results are recorded in
  `docs/iteration_reports/inkvault-iteration-129-report.md`.
