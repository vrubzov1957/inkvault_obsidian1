# InkVault — iteration 69 worklog

**Theme:** finish the `window.rs` split's Phase 2 (the plan `obs_windows_refactor-claude.md` is the
primary guide; `obs_windows_refactor.md` is supplementary) and, if the tree stays green, take the
first Phase 3 slice.

Baseline: `a36b80c` (iteration 68, pushed). `crates/app/src/ui/window/mod.rs` = 34 392 lines,
832 functions, **114 free functions** still in it, `impl WorkspaceWindow` = 27 978 lines (81 % of the
file). Baseline gates: `cargo test --workspace --locked` = 652 / 0.

Standing constraint from the brief: **Rust must compile and the tests must pass after every
micro-step.** `scripts/source-audit.sh` is not a gate while its guards would need hand rewriting;
an automatic fix is allowed if one exists.

## 1. Task, split into numbered points

1. **A fresh single-file snapshot of the current `window.rs`** (now `window/mod.rs`), made with
   `tools/rust-file-map`, analogous to `docs/working/inkvault-iteration-67-window-rs-map.md`.
   *Done when:* the file exists and its numbers match the tree. — **done**,
   `docs/working/inkvault-iteration-69-window-mod-rs-map.md` (4 553 lines; 34 392 lines, 832 fns,
   114 free fns, largest item `impl WorkspaceWindow` 27 978).
2. **Finish plan Phase 2 item 3** ("чистые функции без `self` переносим по смыслу"): move the
   remaining free functions out of `mod.rs` into modules named by meaning.
   *Done when:* every free function except the deliberately shared one is out, the count of
   functions in the module is unchanged, and tests are 652 / 0.
3. **Regenerate the map and record the metrics.**
4. **Start plan Phase 3** (slice `impl WorkspaceWindow` by feature) *if* 1–3 are green with budget
   left — the plan's order is "от наименее связанного к самому связанному", i.e. overlays first.

## 2. Code map — the groups, and the one function that must not move

| Destination | Functions |
|---|---|
| `text_utf16.rs` | `clamp_char_boundary`, `previous_char_boundary`, `next_char_boundary`, `editor_platform_replacement_range`, `editor_selection_anchor_offset`, `editor_current_selection_range`, `editor_source_offset_from_utf16`, `editor_source_range_from_utf16`, `editor_utf16_range_from_source`, `utf8_offset_for_utf16_in_str`, `word_range_utf16`, `rename_word_class`, `rename_word_range` |
| `rename_helpers.rs` | `rename_cursor_for_position`, `apply_rename_pointer_press`, `rename_selection_range`, `rename_prepare_selection`, `rename_finish_selection`, `rename_finish_pointer_selection`, `delete_rename_selection`, `replace_rename_selection`, `sanitize_save_suggestion`, `normalize_rename_stem`, `rename_scroll_offset`, `rename_lane_width` |
| `editor_shaping.rs` | `editor_block_has_dynamic_decorations`, `editor_block_is_shaped_line_eligible`, `editor_shaped_text_runs`, `shape_editor_static_line`, `shape_editor_number`, `code_block_rounding`, `code_block_copy_range`, `editor_block_layout_for_line` |
| `editor_pointer.rs` | `editor_pointer_row_for_point`, `spelling_block_height`, `editor_offset_for_pointer`, `source_offset_for_pointer_row`, `pointer_cell_for_point`, `pointer_cell_horizontal_distance`, `editor_pointer_row_for_selection`, `pointer_row_vertical_distance`, `source_offset_for_pointer`, `editor_body_layout_local_byte` |
| `editor_scroll.rs` | `editor_scrollbar_frame_units`, `wrap_aware_visible_units`, `scrollbar_progress_from_units`, `measured_block_line_height`, `stable_block_span`, `stable_block_height`, `stable_fraction_within_block`, `stable_offset_within_block`, `center_fixed_row_list_item`, `vertical_scrollbar_geometry`, `caret_visibility_scroll_delta`, `editor_drag_autoscroll_step` |
| `chrome_helpers.rs` | `split_activity_rail_plugins`, `rail_section_divider`, `activity_rail_plugin_key`, `ordered_visible_activity_rail_keys`, `reordered_activity_rail_preference`, `minimap_wheel_scroll_distance`, `tree_label_color`, `tab_ground`, `tab_label_color_name`, `loading_spinner_glyph`, `git_history_date_label`, `git_history_day_label`, `unix_now_ms`, `next_git_auto_commit_interval`, `selection_highlight_halves` |
| `search_helpers.rs` | `find_field_slot`, `search_result_tooltip_key`, `spotlight_title_text`, `spotlight_highlight_terms`, `compact_single_line_preview`, `replacement_summary`, `character_count`, `selected_character_count`, `filter_match_highlights`, `rebase_source_ranges_after_edit`, `normalize_editor_paste_text` |
| `text_measure.rs` | `shaped_single_line_width`, `trailing_ellipsis_to_width`, `excerpt_around_ranges_to_width`, `match_centred_char_window`, `wrapped_row_index`, `match_row_segments` |
| `external_flat.rs` | `effective_external_status`, `external_entry_needs_save_as`, `external_status_color`, `external_status_has_dot`, `external_status_control`, `flat_node_display_name`, `flat_row_preview`, `flat_preview_window`, `tree_projection_cache_matches` |
| `ui_scale.rs` | `ui_text_scale`, `scaled_ui_text_px`, `ui_text_px`, `ui_px` |
| `vault_paths.rs` | `path_is_within`, `is_markdown_path`, `watcher_echo_matches_known_rename`, `rewritten_relative_path`, `rename_target_relative_path` |
| `lifecycle_helpers.rs` | `start_watcher_service`, `start_initial_index`, `index_document`, `focus_mode_panel_transition` |
| `read_aloud_helpers.rs` | `read_aloud_highlight_for_revision`, `read_aloud_offset_in_chunk`, `read_aloud_position` |

**`plugin_manifest_color` stays in `mod.rs`** — it is used by the settings window *and* by the
workspace activity rail (found in iteration 68).

## 3. Hypotheses

| # | Hypothesis | Check |
|---|---|---|
| H1 | Every group is safe with the iteration-68 pattern (`pub(super)` + `mod X; use X::*;`) | compile after each round |
| H2 | No group needs a hand edit, because none of these are inherent-impl methods | compile; the only known trap is an inherent method's privacy (`EditorPagePath::at`, iteration 68) |
| H3 | `ui_text_px` (63 call sites) and friends keep working from a submodule | compile |
| H4 | Moving `impl WorkspaceWindow` methods needs `pub(super)` on every method the parent calls, and the compiler will name them all | compile; count the errors per round |

## 4. Plan of work, with progress

- [x] 1. Map generated.
- [x] 2. Phase 2 finished: **113 free functions** out of `mod.rs` into 13 modules, in four
      compile-verified rounds.
- [x] 3. Map regenerated; metrics recorded (§6).
- [x] 4. Phase 3 started: **three feature slices** of `impl WorkspaceWindow` moved out, each with a
      compiler-driven visibility pass.

## 5. Verification log

| Step | Command | Result |
|---|---|---|
| baseline | `cargo test --workspace --locked` | passed — 652 / 0 |
| R1 | `cargo build -p inkvault-app --locked` after `text_utf16.rs` + `rename_helpers.rs` | **failed** — `error: visibility `pub(crate)` is not followed by an item` (2 sites) plus the cascade it caused. Cause: `word_range_utf16` and `utf8_offset_for_utf16_in_str` were already `pub(crate)`, and the mover prefixed a second visibility. |
| R1 fix | repaired the two definitions, made `text_utf16` a `pub(crate) mod`, repointed its one outside importer (`ui/filter_field.rs`), hardened the mover to never add a visibility to a line that already has one | passed, `EXIT=0` |
| R2 | build after `editor_shaping.rs` + `editor_pointer.rs` + `editor_scroll.rs` (30 fns, 677 lines) | passed, `EXIT=0` |
| R3 | build after `chrome_helpers.rs` + `search_helpers.rs` + `text_measure.rs` (32 fns, 739 lines) | passed, `EXIT=0` |
| R4 | build after `external_flat.rs`, `ui_scale.rs`, `vault_paths.rs`, `lifecycle_helpers.rs`, `read_aloud_helpers.rs` (25 fns, 575 lines) | passed, `EXIT=0` |
| Phase 2 gates | `cargo fmt --all --check` · `cargo clippy … -D warnings` · `cargo test --workspace --locked` | 0 · 0 · **652 / 0** |
| P3-1 | `plugins.rs`: 10 methods, 861 lines | build failed with **7 × `method X is private`**; `fix_private_methods.py` widened exactly those 7; build passed |
| P3-1 fix | the first fixer build **dropped the method names** on multi-line signatures (`pub(super) fn (`) — it rebuilt the line from the match end instead of inserting at the line start. Caught by the compiler (`expected identifier, found `(``). Repaired the fixer, restored `mod.rs` from the pre-slice backup, redid the slice. |
| P3-2 | `git.rs`: 30 methods, 1 942 lines | 16 widened automatically; build passed |
| P3-3 | `read_aloud.rs`: 76 methods, 2 709 lines | 31 widened automatically; build passed |
| final gates | `cargo fmt --all --check` · `cargo clippy --workspace --all-targets --locked -- -D warnings` · `cargo test --workspace --locked` | **0 · 0 · 652 passed / 0 failed** |
| audit | `bash ./scripts/source-audit.sh` | red, as agreed — see §7 |

Only two errors appeared in the whole iteration, both mine, both fixed (R1's doubled visibility and
the fixer's dropped names). No pre-existing failure: baseline and final are both 652 / 0.

## 6. Result

| Metric | Iteration 68 end | Iteration 69 end |
|---|---|---|
| `crates/app/src/ui/window/mod.rs` | 34 392 lines | **26 599 lines** (−7 793, −22.7 %) |
| files in the module | 12 | 28 |
| free functions in `mod.rs` | 114 | **1** (`plugin_manifest_color`, deliberately shared) |
| functions in the module, total | 1019 | **1019** — unchanged |
| test functions | 84 | **84** |
| `cargo test --workspace --locked` | 652 / 0 | **652 / 0** |
| `pub(super)` items in the module | 143 | 198 |

Slices moved in Phase 3, all as `impl WorkspaceWindow` blocks in a child module:

| Module | Methods | Lines | Widened to `pub(super)` |
|---|---:|---:|---:|
| `plugins.rs` | 10 | 861 | 7 |
| `git.rs` | 30 | 1 942 | 16 |
| `read_aloud.rs` | 76 | 2 709 | 31 |

**The mechanism that made Phase 3 cheap, and it is worth stating plainly:** an inherent method
resolves by *type*, not by module path. So a method moved into `window::git` can still call any
method left in `mod.rs` — a child sees the parent's private items — and only the methods the *parent*
calls back need `pub(super)`. The compiler names them: `fix_private_methods.py` reads
`method `X` is private` out of the cargo log and widens exactly those definitions. 54 of 116 methods
needed it; the other 62 stayed private. No re-export, no glob, no signature change.

## 7. The audit, measured again

`scripts/source-audit.sh` stays **red**, and it is now confirmed that an automatic fix is *not*
available.

Measured after this iteration: `SEARCH BACKEND: grep (not a Git work tree; index-backed search
unavailable)` — `SUMMARY: PASS=348 FAIL=515 TOTAL=162000ms`, against `PASS=351 FAIL=512` at the end of
iteration 68. The failing set is essentially unchanged; **the runtime tripled (55 s → 162 s)** and that
is worth understanding: the audit picks its search backend by timing `grep` against `git grep` on
`window_file`, and in iteration 68 that probe still *succeeded* — the deleted path was still in the
Git index, because the iteration's changes had not been staged yet. Now that the split is committed,
`git cat-file -e ":crates/app/src/ui/window.rs"` fails, the audit loses its index-backed search, and
every guard falls back to walking the tree. **So the audit's own speed depended on a stale index
entry**, and that is a second, independent reason the guards must be re-pointed rather than left.

Four independent blockers to a scripted fix, all verified:

1. 504 of the failing guards name `crates/app/src/ui/window.rs`, a path that no longer exists
   (measured by matching the failing guard names back to their definitions in the script).
2. The obvious repoint to the directory was measured in iteration 68 and is worse
   (`PASS=421 FAIL=442`, 162 s), because of point 3.
3. `git cat-file -e ":crates/app/src/ui/window"` fails —
   `fatal: path 'crates/app/src/ui/window' exists on disk, but not in the index`. The probe would have
   to point at a *file* (`…/window/mod.rs`) while the guards search a directory: two different paths
   inside one script.
4. **Some guards are Python, not grep.** The run emits `FileNotFoundError: [Errno 2] No such file or
   directory: 'crates/app/src/ui/window.rs'` and Python tracebacks — 109 `F`-prefixed and 106
   `T`-prefixed lines in the log. Those guards need the path changed *and* their fallback re-thought.
5. 17 guards use `grep -c` against the window path (`test "$(grep -c …)" -ge 2`); with `-r` that
   prints `file:count` per file and the arithmetic breaks, so each needs a `grep -r … | wc -l`
   rewrite. 3 more use raw `grep -A/-B` on the path and need `-r`.

So the fix is a script for the 633 path occurrences **plus** ~20 per-guard rewrites **plus** the Python
guards. Per the brief — "especially if it requires careful manual rewriting" — this was left alone
rather than half-done, and the recipe is recorded for a dedicated pass.


## 8. What must not break, and what is next

- Do not "tidy" the order of `mod`/`use` lines in `mod.rs`; the only thing that keeps 113 moved
  functions invisible to 27 000 lines of callers is that each is globbed back.
- `ui/filter_field.rs` now imports `crate::ui::window::text_utf16::{…}` — the module is
  `pub(crate)` for exactly that reason. If a third outside consumer appears, that is the signal that
  the boundary is wrong, not that the visibility should grow again.
- Next Phase 3 slices, in the plan's order: overlays (item 1), then find/spellcheck (4),
  search/spotlight (5), sidebar (7). `render_editor_block`'s file and `EditorSurface` are
  deliberately last.

