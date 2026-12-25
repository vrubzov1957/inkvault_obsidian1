# InkVault iteration 129 — locked split tabs, caret-independent embeds, table find navigation, ignored-file dimming

**Status:** in progress · **Version:** `0.1.129` · **Date:** 2026-12-25

## Task

1. Adapt tab lock to split tabs: when a tab is locked, the files shown in all its panes (one or
   several) must not change; every attempt to change a pane's file raises the existing corner
   notice `Tab is locked — unlock it first`. Pane focus switching stays allowed, and the quick-open
   palette keeps opening a new tab.
2. Make images caret-independent in Live Preview:
   - a caret touching an image must not hide the image or reveal its Markdown source, including
     `![[…]]` wikilink embeds;
   - Left from the right edge of an image moves the caret to the left edge (start of the line);
   - the existing `</>` control toggles source without hiding the picture;
   - inline math formulas keep revealing their source when the caret touches them;
   - global source mode ("Show source"): Obsidian 2026 Source mode shows raw Markdown only, so
     pictures remain source text there.
3. Bottom find/replace navigation in rendered tables: next/previous/replace-and-next must not
   scroll to a hit and then back to the top of the table. Table rows have no row-level text layout
   (only per-cell layouts), so the row visibility and offset queries must resolve table geometry.
4. Git-ignored dimming in both flat and tree file lists:
   - dim every path Git's ignore machinery matches, including ignored folders and all descendants
     inside ignored folders, plus nested `.gitignore` rules and globs;
   - make the dimming visibly stronger and theme-aware (lighter on light themes, darker on dark
     themes), without adding per-row work to the render hot path.

## Initial state

- HEAD `f907bc6` (`feat(app): ship iteration 128`), clean working tree.
- Tab lock was changed in iteration 123 to protect only the pane layout, not the file shown in a
  pane (`NavigationTab::locked` doc, `VaultModel::navigate_active`, split test).
- `project_markdown_link_or_image` renders `![]()` as caret-independent `VisualRun::Image`, but
  `project_wikilink` still falls back to source when `reveal.reveals(...)` is true for the caret.
- `editor_row_bounds_at_offset` and `editor_row_offset_in_block` only read `row.layout`, which is
  `None` for table rows (`EditorPointerRowLayout::cells` holds the per-cell layouts). In tables
  visibility therefore returns `None` (always scroll) and centring refinement cannot measure.
- `git.ignored_paths` is the exact root-`.gitignore` rule list used by the context menu; both file
  lists only check that exact list for files and paint ignored rows with `TEXT_MUTED`.

## Research notes

- Obsidian desktop 1.13.4 (2026-07-30) changed Live Preview image embeds: moving the caret onto an
  image no longer exposes its Markdown; images stay rendered and source is shown on request.
  Obsidian Source mode still shows raw Markdown and no rendered images.
- `git check-ignore --no-index --stdin` asks Git's real ignore rules (nested `.gitignore`, globs,
  negations, `core.excludesFile`) for a batch of paths; with `--no-index` tracked-but-matched paths
  are also answered, matching the existing `path_is_ignored` semantics.
- Theme colors are installed once per theme change through `ThemeColorToken`; a derived
  `text_ignored` role costs one blend per theme load and one table lookup per row (same as
  `TEXT_MUTED` today).

## Design

- **D1 — lock checks.** Restore the pre-iteration-123 gates in `navigate_to_file`,
  `navigate_to_file_now` and `navigate_history` (CurrentTab + locked tab + file change -> corner
  notice / `RefusedLocked`), and add model backstops in `navigate_active`, `go_back` and
  `go_forward`. Update lock docs, comments and the split test.
- **D2 — embeds.** `project_wikilink` renders `![[…]]` as `VisualRun::Image` whenever
  `reveal.images == ImageReveal::Collapsed`, independent of caret reveal; `show_source` keeps
  `ImageReveal::Revealed` (raw Markdown only). Existing atomic step (`image_step_target`) already
  moves Left from `span.end` to `span.start`; add coverage for wikilink embeds minus edits. Keep
  inline formula reveal behavior.
- **D3 — table row geometry.** Add one shared resolver that returns the painted visual row bounds
  and block-relative top for a byte in a block, using the row's `layout` when present and the
  cell segment layouts when the row is a table row. Use it in both `editor_row_bounds_at_offset`
  and `editor_row_offset_in_block`.
- **D4 — ignored files.** Keep `git.ignored_paths` as the exact-rule list for the context menu.
  Add a worker request that sends all tree paths (folders, notes, images) to
  `git check-ignore --no-index --stdin -z` and returns the matched set; store it as
  `GitUiState::ignored_tree_paths` and use it in flat and tree rows for folders and files. Refresh
  it when the tree changes, when the repository becomes ready, after ignore edits, and when the
  Git changes panel is entered. Add a `text.ignored` theme role derived by blending `text_muted`
  toward `sidebar_background` (overrideable through `text.ignored` in theme JSON), expose
  `TEXT_IGNORED`, and paint ignored rows with it.

## Verification plan

- Focused unit tests: vault model lock navigation; display-map wikilink embed caret-independence;
  atomic arrow step for wikilink embed; table row visibility/offset helper; gitignore batch parse;
  ignored color derivation (light/dark direction).
- `cargo fmt --all`, `just check`/pinned `cargo check`, focused tests, `just test`, clippy,
  `python3 scripts/project_version.py --check`, `python3 scripts/i18n_catalog.py --check`,
  `just audit-source`, `check_report.py` on the report.

## Step log

- Recon complete: code paths located for all four items; worklog created.

- Item 1 implemented: navigation/history lock gates in `window/mod.rs`, model backstops in
  `models/vault_model.rs`; split lock test extended with locked navigation refusal, allowed pane
  focus switching, unlock restoration and locked history refusal.
- Item 2 implemented: `project_wikilink` keeps an embed as `VisualRun::Image` under the caret and
  only global Source mode shows raw text; tests added in `display_map/builder.rs` and
  `window/atomic_inline.rs`.
- Item 3 implemented: shared table cell-segment / visual-row geometry resolver in `window/mod.rs`
  used by both row visibility and centring; `apply_find_replacement` now cancels the caret reveal
  queued by `platform_edit_applied` (covers single Replace and Replace-and-Next); geometry test
  added in `window/tests.rs`.
- Item 4 implemented: `run_with_stdin` + `ignored_paths_for` batch `git check-ignore --no-index -z
  --stdin`, worker request/result and `GitUiState::ignored_tree_paths`, refreshed on repo ready,
  reconcile, ignore edit and Git panel entry; flat/tree rows dim folders and files from the set.
  Added derived `text_ignored` / `text.ignored`, `ThemeColorRole::TextIgnored`, `TEXT_IGNORED`,
  and the dark/light direction test. Command test covers ignored folder, descendants, glob and
  nested `.gitignore`.
- Focused tests passed: core `image_reveal_tests`; app `table_segment_at_byte`,
  `split_panes_open_activate_close_and_respect_the_tab_lock`, `ignored_paths_for_matches`,
  `ignored_text_moves`, `a_wikilink_embed_is_stepped_over_as_one_unit`.
- Packaging updated to `0.1.129` / iteration 129; ADR-0297, README row, CHANGELOG, report and
  `PY129A` guard added; older version assertions updated.

## Verification log

| Command | Result |
|---|---|
| `cargo fmt --all --check` | Pass |
| `cargo test -p inkvault-core --locked image_reveal_tests` | Pass |
| Focused `inkvault-app` tests (table segment, split lock, gitignore batch, theme ignored colour, wikilink atomic step) | Pass, 5/5 |
| `cargo test --workspace --locked` | Pass (exit 0) |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | Pass (exit 0; future-incompat note for third-party `block`) |
| `project_version.py --check` | Pass: `0.1.129`, iteration `129` |
| `i18n_catalog.py --check` | Pass: 1029 message ids, 1 catalog |
| `just audit-source` (`bash ./scripts/source-audit.sh`) | Pass: 1047 guards, 0 failed |
| `check_report.py` on this iteration report | Pass: report complete, no contradictions |

## Notes

- Visual confirmation on screen is still pending (listed in the report); automated checks are the
  evidence recorded here.
