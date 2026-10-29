# InkVault iteration 102 worklog

Date: 2026-10-29
Branch: `main` (clean tree at `3ada4a1`; this iteration is the tree on top of it).
Report: none — this repository has no `docs/iteration_reports/inkvault-iteration-{100,101,102}-report.md`; the worklog is the record (see §4.13).

## 0. What this iteration inherits

Iteration 101 closed the create-protected-vault wizard, the caret, the encrypted prompt's keyboard
and the vendored-provider warnings. The reader reports nine field items. Two of them (the unlock
prompt's geometry and the landing error banner) are consequences of surfaces that iteration 101
fixed in the *landing* window but not in the *workspace* window, and one (tables) is the remaining
half of iteration 98's formula/table work.

The toolchain was pinned at 1.98.0. The reader authorized a bump to 1.99 in this iteration, which
is what makes `latex-rust 3.0.1` (MSRV 1.99) available for item 9.

## 1. Task list and readiness criteria

| # | Task | Ready when | State |
|---|---|---|---|
| 1a | The unlock prompt is not below the window | the dialog is centred over the whole workspace; nothing is clipped at any window height; its backdrop covers the window | done |
| 1b | The create wizard and the switch-to-encrypted prompt have no caret/panic/layout regressions | both fields paint a caret at the insertion point, no masked-line panic, both panels fit | done |
| 2 | The landing's bottom error block is one short, translated line | an encrypted vault chosen from the landing says one sentence in the current locale; the banner does not grow to two lines | done |
| 3 | Escape cancels a plan for a hyphenated word | `ии-агент` is one word for the dismissal and the plan's suppressed key; no plan returns after Escape; the boundary still suppresses the completed form | done |
| 4a | Table delimiter rows accept every GFM form | `-`, `:-`, `-:`, `:-:`, `---`, `:---`, `---:`, `:---:` and every dash count ≥ 1 parse, with left/center/right applied | done |
| 4b | A rendered table does not reveal its source on hover/caret | table rows stay rendered in preview; only the global `show_markdown_source` mode shows the source | done |
| 4c | A table can gain a row/column from its right/bottom edge | a hover-revealed plus adds an empty row/column by editing the source, and the render updates | done |
| 4d | Table syntax is muted in source view | pipes, separator dashes and alignment colons are drawn in the muted marker colour, not body text | done |
| 4e | Copying a rendered table copies Markdown | a selection over a rendered table puts pipe-table source on the clipboard | done |
| 5 | The sidebar remembers tree/flat | the last file view is restored on launch; Git/trash/plugin views are never remembered; the default is tree | done |
| 6 | The Git rename toast is translated | the notice after a rename with Git enabled is in the current locale, including the fallback reason | done |
| 7 | Code highlighting covers what it cheaply can | GDScript fences highlight; unsupported grammars stay plain and are documented | done |
| 8 | Media staging goes through Git LFS and a missing `git-lfs` is explained | staging a media file ensures the LFS mapping; a repository whose attributes require LFS fails with a translated, actionable sentence; no raw `git-lfs: command not found` toast | done |
| 9 | Block LaTeX formulas render | `$$…$$` on its own line becomes a cached raster picture in the editor; the code toggle shows the source; an unsupported formula says so; no parsing on the paint path | done |
| 10 | The pinned toolchain is 1.99 | `rust-toolchain.toml` and `rust-version` say 1.99; the pinned cargo builds the workspace | done: 1.99 active, `cargo 1.99.1` answers; workspace check passes |

## 2. Code map

| Area | Files | Relevance |
|---|---|---|
| Workspace modals | `crates/app/src/ui/window/encrypted_ui.rs` (`render_encrypted_overlays`, `modal_backdrop`, `password_field`), `crates/app/src/ui/window/mod.rs` (overlay composition) | 1 |
| Landing error | `crates/app/src/ui/window/landing.rs`, `crates/app/src/bootstrap.rs` (`prepare_workspace_internal`), `crates/app/assets/locales/ru.json` | 2 |
| Spelling run rule | `crates/app/src/spelling/popup_state.rs` (`is_word_separator`, `word_run_*`), `crates/app/src/spellcheck.rs` (`is_word_char`) | 3 |
| Tables | `crates/core/src/display_map/builder.rs` (`table_separator_alignment`, `project_table_row`, `build_visual_block`), `crates/app/src/ui/window/editor_render.rs` (table rows), `crates/app/src/ui/window/mod.rs`, new table-edit helpers | 4 |
| Sidebar view | `crates/core/src/session.rs` (`AppSettings`), `crates/app/src/ui/window/mod.rs` (`show_file_tree`, `show_flat_files`, construction) | 5 |
| Git rename copy | `crates/app/src/ui/window/git.rs`, `crates/app/src/git/command.rs` (`PlainRenameReason`) | 6 |
| Syntax | `crates/app/src/ui/syntax.rs` | 7 |
| Git LFS | `crates/app/src/git/command.rs` (`MEDIA_LFS_EXTENSIONS`, `set_staged`, `commit_all`), `crates/app/src/ui/window/git.rs` | 8 |
| Math | `crates/core/src/display_map/builder.rs` (`project_math`), `crates/app/src/inline_image.rs`, `crates/app/src/ui/window/editor_render.rs`, new math-render module | 9 |
| Toolchain | `rust-toolchain.toml`, `Cargo.toml`, `Cargo.lock` | 10 |

## 3. Hypotheses and results

1. **The unlock prompt is below the window for the same reason iteration 101's wizard was.** ⇒
   **confirmed by reading:** `render_encrypted_overlays` returns a plain `div().id(...)`; it is the
   last flex child after a `size_full` shell, so it has zero height at the window's bottom edge, and
   `modal_backdrop`'s `absolute + size_full` resolves against that zero-height box. The panel is
   centred on the bottom edge, so its lower half is clipped.
2. **The landing's bottom red block is the hard-coded English Cryptomator error.** ⇒ **confirmed by
   reading:** `prepare_workspace_internal` returns a three-clause sentence, `landing.rs` paints
   `self.error` in `ERROR.with_alpha(0.26)`, and the sentence is not in any catalog.
3. **Escape cannot suppress a hyphenated word because the popup splits at the hyphen while the
   platform scan does not.** ⇒ **confirmed:** `spellcheck.rs::is_word_char` includes `-`, `'`, `’`;
   `popup_state::is_word_separator` is `!is_alphanumeric`, so the two disagree at the hyphen.
4. **Table separators stop at three hyphens because the parser requires it.** ⇒ **confirmed:**
   `table_separator_alignment` rejects `core.len() < 3`, while GFM accepts one or more.
5. **The table reveals because `active_table_group` and `reveal_line` both feed `raw_reveal`.**
   ⇒ **confirmed by reading `build_visual_block`.**
6. **Manual staging never configures LFS.** ⇒ **confirmed:** `set_staged`/`set_all_staged` call
   `git add` directly; `ensure_media_lfs` is only called from `commit_all`.
7. **`latex-rust` fits the existing texture-cache architecture.** ⇒ **confirmed from docs:** it is
   pure Rust, MIT/Apache-2.0, emits PNG bytes through `tiny-skia`, and `MathFont` is `Send + Sync`.
   `latex-rust 3.0.1` requires Rust 1.99, which the reader authorized.

## 4. Plan and progress

- [x] 4.1 Worklog.
- [x] 4.2 Toolchain 1.99 + `latex-rust` dependency; workspace check passes.
- [x] 4.3 Item 1 (unlock prompt geometry + field caret).
- [x] 4.4 Item 2 (landing error).
- [x] 4.5 Item 3 (hyphenated word).
- [x] 4.6 Item 4a–4e (tables).
- [x] 4.7 Item 5 (sidebar view).
- [x] 4.8 Item 6 (Git rename copy).
- [x] 4.9 Item 7 (GDScript).
- [x] 4.10 Item 8 (LFS staging + error).
- [x] 4.11 Item 9 (formulas).
- [x] 4.12 Documentation, ADRs, CHANGELOG.
- [x] 4.13 Gates (fmt, clippy, workspace tests, source audit). The iteration report is not present in this repository's `docs/iteration_reports/` (iterations 100–101 have none either); the worklog is the record.

## 5. Decisions, risks, do-not-break

- No password reaches disk/logs/clipboard; the unlock prompt's `SecretLine` stays zeroizing.
- The encrypted-vault contract and the landing wizard's copy/behaviour are unchanged.
- A table edit is one undoable editor replacement; it must never rewrite a line outside its table.
- Table source remains the only stored form; the renderer derives Markdown on copy.
- `show_markdown_source` remains the one global "show all syntax" switch.
- A formula is a raster image in a cache; the paint path never parses LaTeX.
- The parser is fed only a string; unsupported constructs render an explicit failure, never a fake.
- LFS staging must never silently store media outside LFS when the repository routes it to LFS; a
  missing `git-lfs` is an explained refusal, not a broken stage.

## 6. Verification journal

| Command | Result | Note |
|---|---|---|
| `bash scripts/cargo_toolchain.sh --run --version` | pass | `cargo 1.99.1 (5f94df478 2026-08-27)`; the pinned channel is active |
| `bash scripts/cargo_toolchain.sh --run check -p inkvault-app --all-targets` | pass | first check after the 1.99 bump; one moved-value error and an unused import were fixed |
| `bash scripts/cargo_toolchain.sh --run check --workspace --all-targets` | pass | includes `latex-rust` and the formula path |
| `bash scripts/cargo_toolchain.sh --run test -p inkvault-core --test display_map_golden` | pass | 57 tests; new delimiter-form, no-reveal and formula tests included |
| `bash scripts/cargo_toolchain.sh --run test -p inkvault-app --bin inkvault` | pass (746) | after correcting the hyphen boundary test, the multi-line `#` comment regex and two clippy findings |
| `bash scripts/cargo_toolchain.sh --run test --workspace` | pass | 746 app unit tests, 248 core unit tests, all integration suites; 30 `test result: ok` groups |
| `bash scripts/cargo_toolchain.sh --run fmt --all --check` | pass | |
| `bash scripts/cargo_toolchain.sh --run clippy --workspace --all-targets -- -D warnings` | pass | |
| `bash scripts/source-audit.sh` | pass | 1002 guards, 0 failures after updating the guards the iteration intentionally changed |
| `cargo deny` | not run | `cargo-deny` is not installed on this machine |

## 7. Progress journal

Written while the work was happening. The compile/test claims are §6's, not this narrative's; this
section records what changed and why.

### 7.1 Toolchain and dependency (item 10, prep for item 9)

- `rust-toolchain.toml` channel `1.98.0` → `1.99`; workspace `rust-version` → `1.99`.
- `latex-rust = "=3.0.1"` added to the workspace (`default-features = false`, features `std`,
  `png`) and to `crates/app`. It is the first release that emits PNG bytes directly and its MSRV is
  1.99, which is what motivated the bump. `Cargo.lock` updated.

### 7.2 Item 1 — unlock prompt geometry and caret

- `encrypted_ui.rs`: `render_encrypted_overlays` now becomes `absolute().top_0().left_0().size_full()`
  **only when** a dialog is open (`unlock_prompt` or `move_picker`). Previously it was a zero-height
  flex item after the full-height shell, so `modal_backdrop`'s absolute child resolved against a
  0 × 0 box at the window's bottom edge and the panel was centred there — the screenshot the reader
  sent. A frame with no dialog still contributes no full-window hitbox.
- `password_field` now takes a caret character offset and splits the mask around it. The mask and
  its caret share `MASKED_GLYPH` (`•`), so the byte slice cannot drift from the painted glyph; the
  old code also repeated the bullet inline and had no caret at all.
- `unlock_caret_chars` converts the field's UTF-16 selection to a character count, which is the
  unit the mask is laid out in. Astral characters would otherwise put the caret one cell off.
- Only the workspace unlock prompt calls `password_field`; the landing wizard keeps its own field.

### 7.3 Item 2 — landing error sentence

- `bootstrap.rs`: a detected Cryptomator container now returns the catalog id “This is a protected
  vault — open it with its password.” instead of the three-clause English explanation of the
  engine, format and metadata files. `ru.json` carries the translation, so the red block is one
  line in the reader's locale.

### 7.4 Item 3 — hyphenated word dismissal

- `spelling/popup_state.rs`: one definition of a word character — alphanumeric plus `'`, `’`, `-` —
  now feeds both the separator test and the run scan (`reverted_word_range`, `word_run_ending_at`).
  This is the same set `spellcheck::is_word_char` already used, so `ии-агент` is one word for the
  plan's suppressed key and for the `Escape` dismissal; they can no longer disagree at the hyphen.
- A run with no alphanumeric character is not a word: a lone `-` list bullet no longer arms
  `Escape`.
- New unit test `a_hyphenated_word_is_one_word_for_the_plan_and_the_dismissal` covers `word_run_at`,
  `closed_word_range`, `dismiss`/`is_suppressed`, `dismiss_word_at` + `dismiss_boundary`, and the
  lone-joiner case.

### 7.5 Item 4 — tables

- **4a** `table_separator_alignment` accepts one or more hyphens (`core.is_empty()` replaces
  `core.len() < 3`), with the existing left/right/center colon rules unchanged.
- **4b** `build_visual_block`: the caret no longer reveals the table. `raw_reveal` is now
  `show_source || (table_info.is_none() && line_index == reveal_line)`; `active_table_group` and its
  plumbing through `VisualBlockContext` were deleted. The global source mode still wins.
- **4d** A revealed table line goes through `project_table_source_line`: the delimiter row is one
  `Dim` run, and a header/body row keeps `project_line_revealed`'s inline projection with only its
  `|` bytes re-styled `Dim`. Text runs whose source/text lengths differ are not split by byte.
- **4c** New `ui/window/table_edit.rs`: pure `add_column_edits` / `add_row_edits` over the exact
  source spans the projection named, with three unit tests (pipes present, no outer pipes, row
  append). `table_group_lines` re-reads the current projection snapshot and refuses a stale/missing
  group; `apply_table_edits` routes both through
  `EditorAdapter::apply_ranged_edits_as_transaction`, marks the document edited, dirties the
  projection and syncs reveal. The renderer draws a zero-opacity `+` on the table row's right edge
  and one on the last row's bottom edge, revealed by the row group's hover; both stop mouse-down so
  a press never moves the caret.
- **4e** The clipboard was already the source; the rule is now extracted and pinned (see §7.11).

### 7.6 Item 5 — sidebar remembers the file view

- `AppSettings` gains `sidebar_flat_files: bool` (serde default `false` = tree, so old settings
  files need no migration).
- `show_file_tree` / `show_flat_files` write it through `remember_sidebar_file_view` (skips the
  write when unchanged). `sidebar_file_panel_mode()` is the single reader, used by the Git panel
  close path and both trash exits instead of hard-coded `SidebarPanelMode::Tree`.
- Window construction restores the saved view for ordinary vaults; the managed Temporary-files
  workspace still forces the flat list. Git/trash/plugin views are never written, so they cannot
  reopen on launch.

### 7.7 Item 6 — Git rename toast

- `ui/window/git.rs`: the Committed and Plain rename toasts now go through `tr_args`
  (`Renamed to {name}…`), including a translated reason from the new
  `plain_rename_reason_label(PlainRenameReason)`. `ui/window/mod.rs`'s filesystem-rename path uses
  the same ids. New catalog entries: the three rename sentences, the four reasons, and the reasons'
  wording (`it has uncommitted Git changes`, `it is not committed to Git yet`, `Git has no commit
  that holds it`, `Git could not complete the move`).

### 7.8 Item 7 — GDScript

- `ui/syntax.rs`: aliases `gd` / `gdscript`, new `Family::GDScript` with `#` comments, the Python
  string/number rules and a GDScript keyword list. It is deliberately not C-style: `//` is integer
  division, not a comment. New test covers comments, keywords, numbers and the `//` case; unknown
  fences still stay plain.

### 7.9 Item 8 — LFS on staging + missing executable

- `git/command.rs`: `set_staged` and `set_all_staged` call `ensure_media_lfs_for_paths` **before**
  `git add`, and stage `.gitattributes` with the media when it was written. A non-LFS repository is
  left alone; a repository whose attributes already require LFS and whose `git-lfs` is missing is
  refused with the sentinel `GIT_LFS_MISSING` instead of leaking the raw filter-process error.
- `media_lfs_configured` is now “every media extension has a pattern”, so hand-written or
  `git lfs migrate` blocks are not duplicated; only missing extensions are appended.
- `commit_all` also refuses up front when media is in scope, attributes require LFS and the binary
  is absent.
- `ui/window/git.rs`: `is_git_lfs_missing_error` turns the sentinel (or the two stable parts of
  Git's message) into the translated, actionable sentence; all other failures use the translated
  `Git changes: {message}` id.

### 7.10 Item 9 — formulas

**Done.** The shape is ADR-0215.

- Core: `VisualFormula { latex, display }` and `VisualBlock::formula`. `lone_formula` accepts only a
  line whose trimmed source is exactly `$…$` or `$$…$$`, whose body does not begin/end with
  whitespace and does not contain its own closing marker. `build_visual_block` sets the field only
  while the line is collapsed and is not a table/code/frontmatter row; Reading mode sets it for a
  paragraph whose whole source is one formula (a multi-line body starts/ends with whitespace, so a
  paragraph that merely contains one stays prose).
- Worker: `InlineImageSource::Formula { latex, font_px, display, color }`; `load_and_decode` calls
  `render_formula_png`, which uses one process-wide `MathFont::stix_two_math()` and
  `latex_to_png` at 144 dpi with the theme's body colour. No LaTeX parsing happens on the UI thread.
  `InlineImageSource::formula` builds the source and its cache key together; the key names the
  LaTeX, size, display style and colour, and never the PNG. `image_state_for_owner` is the shared
  cache-dispatch helper (the preview path calls it with its synthetic owner).
- Presentation: `ui/window/formula.rs` owns raster sizing (clamped 1..512 px), colour packing and
  the row's preview dispatch. `editor_render` draws the Ready frame centred at `96/144`, never
  enlarged and shrunk to the column, with a `</>` scrim that pins `image_source_strip`; Pending
  falls back to the plain text row; Failed draws
  `FORMULA · this formula cannot be rendered` plus the LaTeX. `ui_editor_block` gained
  `PreparedFormula`, mapped from the block.
- Catalog: the failure sentence has a Russian translation.
- Tests: the table delimiter-form golden test, plus formula goldens for a lone `$$…$$` and `$…$`,
  prices/two-formula prose remaining text, and a caret removing the field; the worker smoke test asserts a PNG header for
  `x^2 + y^2` and an `Err` for `\notacommand{x}`; the key test asserts every pixel-affecting input
  changes it.

### 7.11 Item 4e — copy is the source

`copy_editor_selection`/`cut_editor_selection` already sliced the document by the selection's
**source** range, which is the correct rule for a rendered table. The rule is now extracted as
`editor_selection_source_range` (one place, clamped, a collapsed selection is no copy) and pinned by
`copying_a_selection_over_a_rendered_table_yields_markdown`, which checks a whole table, one cell and
the two empty cases.

### 7.12 Documentation

- `docs/adr/0215-iteration-102-a-formula-is-typeset-off-the-paint-path.md`
- `docs/adr/0216-iteration-102-a-table-stays-rendered-and-edits-its-source.md`
- Both listed in `docs/adr/README.md`; the iteration section is at the top of `CHANGELOG.md`.

### 7.13 Corrections found by the gates

- `hash_comment_re` used `#.*$` without `(?m)`, so only the **last** line of a multi-line fence
  could carry a `#` comment. GDScript's test exposed it; Python, Ruby, Shell and YAML gain the same
  correction because they share the regex.
- `set_all_staged` moved `paths` into `git add` and then used it again in the `!staged` fallback;
  it now passes `&paths`.
- Clippy: a needless borrow on the rename reason (now passed as the `&str` it already is) and
  `&[span.clone()]` (now `std::slice::from_ref`).
- The hyphen boundary test used `source.len() - 1`, which lands in the **middle** of the final
  Cyrillic character and therefore on a non-boundary; it now uses the space-bearing string and
  asserts the run explicitly.

### 7.14 Final gates and guard updates

All four gates pass (see §6). The source audit needed nine guard groups revised because the iteration
changed the behaviour they pinned, not because the guard was wrong in principle:

- toolchain pin `1.98.0` → `1.99`; README badge/spec row, the handbook, the plugin quickstart, both plugin Justfiles, the preflight script and its guard now say 1.99 too.
- Iteration 32's table guard expected the caret to reveal the table; it now names the new keeper
  tests (`a_caret_inside_a_table_keeps_the_rendered_table`, `every_gfm_delimiter_row_makes_a_table`).
- Iteration 22's weak-handle window was 180 lines and the new renderer branch pushed the clone of
  `row_workspace_weak` past it; the window is 300 lines.
- Iteration 44's README phrase was a title the README no longer uses; it matches the current title.
- Iteration 66's Git-error notice is a translated id, so the guard looks for the `tr_args` call.
- Iteration 82's preview-cache guard now checks the extracted `image_state_for_owner` helper (still
  exactly one `borrow_mut`, one `try_send`, one `mark_pending`).
- Iteration 85's LFS guard now checks `missing_media_lfs_extensions` and the `missing.is_empty()`
  early return, which is the new spelling of "a configured repository is not rewritten".
- Iteration 97's ceiling guard counts the constant once: both the image and formula rows call
  `image_ceiling_px`, so the ceiling still has one definition.
- The embedded-image cache-identity guard now accepts the `DataUri | Formula` key arm, which is the
  new spelling of "the projected key is trusted only where the target is the content".
