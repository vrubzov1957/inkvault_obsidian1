# Iteration 129 report: locked split tabs, caret-independent embeds, table find navigation and ignored-file dimming

**Project:** InkVault · **Date:** 2026-12-25 · **Version:** `0.1.129` · **Working document:**
`docs/working/inkvault-iteration-129-worklog.md`

## Status

**SUCCESS** (code and automated checks complete; visual confirmation on screen was not done)

## What was done

- **Locked tab refuses file changes in every pane (item 1).** Restored the CurrentTab lock gates in
  `navigate_to_file`, `navigate_to_file_now`, `navigate_history` and `navigate_history_now`: a
  locked tab shows the existing corner notice `Tab is locked — unlock it first` and returns
  `NavigationOutcome::RefusedLocked` instead of changing the active pane's file. `VaultModel`
  navigation and history (`navigate_active`, `go_back`, `go_forward`) have the same backstop.
  Switching focus between panes of a locked tab stays allowed; a new tab from quick open and
  navigating to the file already shown stay allowed. Test:
  `split_panes_open_activate_close_and_respect_the_tab_lock` covers locked navigation refusal,
  allowed focus switching, unlock restoration and locked history refusal.
- **Wikilink embeds are caret-independent in Live Preview (item 2).** `project_wikilink` now emits
  one `VisualRun::Image` for an embed (`![[…]]`) whenever `ImageReveal::Collapsed`, independent of
  caret reveal; global Source mode keeps `ImageReveal::Revealed` and shows raw Markdown only
  (matching Obsidian 2026 Source mode). The existing `</>` source pin still adds the source strip
  without hiding the picture, inline math still reveals on caret touch, and Left from the right edge
  of an embed steps to its start. Tests:
  `a_wikilink_embed_stays_an_image_while_the_caret_is_on_its_line`,
  `source_mode_shows_a_wikilink_embed_as_source`,
  `a_wikilink_embed_is_stepped_over_as_one_unit`.
- **Bottom find/replace navigation in rendered tables (item 3).** Added
  `table_segment_at_byte` / `editor_table_cell_at_byte` and `editor_visual_row_geometry`, which
  resolves a byte's painted visual row from `row.layout` when present or from the captured per-cell
  layouts of a table row. `editor_row_bounds_at_offset` and `editor_row_offset_in_block` now use
  this shared resolver, so find visibility, centring and refinement work for table cells.
  `apply_find_replacement` also cancels the caret reveal queued by `platform_edit_applied`, so
  single Replace does not scroll and Replace-and-Next reveals the next match from the worker's
  result without jumping back to the replaced row/table top. Test:
  `table_segment_at_byte_prefers_the_cell_that_opens_at_a_boundary`.
- **Complete and stronger Git-ignored dimming (item 4).** Kept `git.ignored_paths` for the context
  menu and added one batch worker query (`ignored_paths_for` →
  `git check-ignore --no-index -z --stdin`, `GitRequest::IgnoredTreePaths`,
  `GitResult::IgnoredTreePaths`) over all tree node paths. The full result set is stored in
  `GitUiState::ignored_tree_paths` with a generation guard and refreshed on repository ready, tree
  reconcile, ignore edits and entering the Git panel. Flat and tree rows now check this set for
  folders and files, dimming ignored folders, all descendants, globs and nested `.gitignore`
  matches. Added a derived theme-aware `text.ignored` role (`ThemeColors::text_ignored`,
  `ThemeColorRole::TextIgnored`, `TEXT_IGNORED`): `ignored_text_color` blends `text_muted` 50%
  toward `sidebar_background`, so ignored text is darker on dark themes and lighter on light
  themes; themes can override it through `text.ignored`. Rows only look up the precomputed token,
  adding no blending work to the render hot path. Tests:
  `ignored_paths_for_matches_folders_descendants_and_nested_gitignore_rules`,
  `ignored_text_moves_toward_the_sidebar_ground_in_both_appearances`.
- **Iteration packaging.** Version `0.1.129` / iteration `129` in `Cargo.toml`, `Cargo.lock`,
  `packager.json`; ADR-0297 and `docs/adr/README.md` row; CHANGELOG entry; this report; worklog;
  source-audit guard `PY129A`; older version assertions updated to `0.1.129`.

## Changed and new files

- `crates/app/src/models/vault_model.rs` — lock docs, `navigate_active`/`go_back`/`go_forward`
  backstops and tab-lock test expectations.
- `crates/app/src/ui/window/mod.rs` — navigation and history lock gates + notice, table segment and
  visual-row geometry helpers used by find visibility/centring, ignored tree/flat dimming from
  `ignored_tree_paths` with `TEXT_IGNORED`.
- `crates/app/src/ui/window/find.rs` — cancel queued caret reveal after a find replacement.
- `crates/app/src/ui/window/git.rs` — request/apply ignored tree paths on repo ready, tree
  reconcile, ignore edits and Git panel entry.
- `crates/app/src/git/command.rs`, `crates/app/src/git/worker.rs`,
  `crates/app/src/models/git_state.rs` — `run_with_stdin`, `ignored_paths_for`, ignored-tree
  worker request/result and state fields.
- `crates/app/src/theme/{model,mod}.rs`, `crates/app/src/ui/shell.rs` —
  `text_ignored` / `text.ignored`, derived colour, `TEXT_IGNORED` token and tests.
- `crates/core/src/display_map/builder.rs` — caret-independent wikilink embeds, Source mode
  behaviour and tests.
- `crates/app/src/ui/window/atomic_inline.rs` — wikilink embed arrow-step test.
- `crates/app/src/ui/window/tests.rs` — split tab lock and table segment tests.
- `Cargo.toml`, `Cargo.lock`, `packager.json` — `0.1.129` / iteration `129`.
- `docs/adr/0297-iteration-129-locked-split-tabs-caret-free-embeds-table-find-and-ignored-dimming.md`,
  `docs/adr/README.md`, `CHANGELOG.md`,
  `docs/working/inkvault-iteration-129-worklog.md`,
  `docs/iteration_reports/inkvault-iteration-129-report.md`, `scripts/source-audit.sh`.

## Key decisions

- Lock the **files** of every pane on a locked tab, not only the pane layout; enforce it both at
  the window navigation flows (with the existing corner notice) and as a `VaultModel` backstop. Pane
  focus switching, opening a new tab and navigating to the already-shown file stay allowed.
- Treat a wikilink embed like every other picture: caret reveal never applies to it, while global
  Source mode is the one presentation that shows raw Markdown (matching Obsidian 2026). The `</>`
  control remains the per-image source view.
- Resolve table find geometry through one shared helper that reads row layout or per-cell layouts,
  and let the find replacement own the viewport by cancelling the queued caret reveal instead of
  adding a special-case scroll path.
- Ask Git itself for the ignored set in one off-thread `git check-ignore --no-index -z --stdin`
  batch, keeping the exact-rule list for the context menu. Derive `text.ignored` once per theme as
  `text_muted` blended 50% toward `sidebar_background`, so the render hot path only reads a token.

## Verification

- `cargo test -p inkvault-core --locked image_reveal_tests` passed.
- Focused `inkvault-app` tests passed: `table_segment_at_byte`,
  `split_panes_open_activate_close_and_respect_the_tab_lock`, `ignored_paths_for_matches`,
  `ignored_text_moves`, `a_wikilink_embed_is_stepped_over_as_one_unit`.
- `cargo fmt --all --check` passed.
- `cargo test --workspace --locked` passed (exit 0).
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` passed (exit 0;
  only the future-incompat note for third-party `block`).
- `project_version.py --check` passed: `0.1.129`, iteration `129`.
- `i18n_catalog.py --check` passed: 1029 message ids, 1 catalog.
- `bash ./scripts/source-audit.sh` passed: 1047 guards, 0 failed (including `PY129A`).
- `check_report.py docs/iteration_reports/inkvault-iteration-129-report.md` passed: report complete,
  no contradictions.

## Commands

```bash
bash ./scripts/cargo_toolchain.sh --run fmt --all
bash ./scripts/cargo_toolchain.sh --run test -p inkvault-core --locked image_reveal_tests
bash ./scripts/cargo_toolchain.sh --run test -p inkvault-app --locked table_segment_at_byte
bash ./scripts/cargo_toolchain.sh --run test -p inkvault-app --locked split_panes_open_activate_close_and_respect_the_tab_lock
bash ./scripts/cargo_toolchain.sh --run test -p inkvault-app --locked ignored_paths_for_matches
bash ./scripts/cargo_toolchain.sh --run test -p inkvault-app --locked ignored_text_moves
bash ./scripts/cargo_toolchain.sh --run test -p inkvault-app --locked a_wikilink_embed_is_stepped_over_as_one_unit
bash ./scripts/cargo_toolchain.sh --run test --workspace --locked
bash ./scripts/cargo_toolchain.sh --run clippy --workspace --all-targets --all-features --locked -- -D warnings
bash ./scripts/run-python.sh ./scripts/project_version.py --check
bash ./scripts/run-python.sh ./scripts/i18n_catalog.py --check
bash ./scripts/source-audit.sh
```

## Not done and limitations

None.

## Notes for the next iteration

- Visual confirmation on screen is still pending for the four reader-visible changes; see the
  manual checklist below. The debug bridge and `tools/ux-probe/ux_probe.py` can drive a locked split
  tab, a table find/replace note and an ignored-folder vault if a live pass is wanted.
- Tab lock now checks both pane layout and pane files; any future navigation entry point should
  route through `navigate_to_file`/`navigate_history` or the model backstops so the lock and the
  notice stay consistent.

## Manual visual checks still needed

The application was not opened during this iteration, so the following need a look on screen:
locked split tab refusing tree/palette/history file changes with the corner notice while pane focus
still switches; `![[…]]` embed staying drawn under the caret, Left stepping to its start, `</>`
showing the source strip without hiding the picture, and global Show source showing raw Markdown;
bottom find/replace Next/Previous/Replace/Replace-and-next in a rendered table scrolling to the hit
and staying there; ignored folders, nested `.gitignore` entries and globs appearing visibly dimmer
than regular muted text in both flat and tree lists on a dark and a light theme.
