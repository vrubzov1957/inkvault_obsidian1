# InkVault iteration 104 report: a table stops growing, the version moves inside, and media belongs to Git LFS

**Project:** InkVault · **Date:** 2026-10-30 · **Working document:** `docs/working/inkvault-iteration-104-worklog.md`

## Status

**PARTIAL**

All nine task items are implemented and every gate that can run on this host is green: formatting,
clippy with `-D warnings`, the whole workspace test suite (781 app tests, 251 core tests and every
integration suite), the i18n catalog check (772 ids, all translated), the source audit (1003 guards,
0 failures) and the version drift check. The status is PARTIAL for four reasons, none of which is a
half-finished feature:

1. The **numeric before/after sample** the reader asked for on a 40 × 8 table was not produced. The
   instrumentation exists and the app runs, but the GUI-driving harness could not keep the caret
   inside a table cell reliably enough to type into one. What stands in its place is the reader's
   own visual check of the running build — typing in a table no longer overloads the process — plus
   the tests listed below. The claim is not upgraded to a measurement.
2. The **unified release workflow has not been executed**. It is written, its gates are the same ones
   this host ran, and it is the release path from now on, but a real run needs the repository's
   signing secrets and GitHub's runners. The old `release-macos.yml` stays in the tree until the new
   workflow has produced a release.
3. **Linux is built and packaged but not exercised as a GUI** on a Linux host. The job compiles the
   binary and produces the portable archive on a native runner; nothing in this build has opened a
   window on Linux.
4. **Official-client interoperability** (handbook §1.3, §15.2) and `cargo deny` were not run here —
   the same two gaps iterations 100, 101 and 103 reported.

## What was done

1. **A table column stops at 80 characters of the editor's own type** — **done** (item 1b). A cell
   with no break opportunity used to widen its column without bound; the row then scrolled sideways
   and the rest of the table left the viewport. `table_column_metrics_px` resolves the font's `ch`
   advance for the current typography and clamps **both** the min-content and the max-content width
   of every column to `80 × ch`. The min-content clamp is what makes a long token wrap: GPUI's line
   wrapper breaks a word at the character that overflows when no break opportunity exists. The
   max-content clamp is what stops the same token widening the column as soon as the window has room
   for it, because the CSS distribution grows a column up to its max-content width. The limit follows
   the reader's typography instead of a pixel constant, and a table whose columns still do not fit
   keeps its old behaviour — it scrolls. Evidence: `a_column_stops_at_the_character_ceiling`,
   `a_fitting_table_keeps_its_distributed_widths`, and the iteration-33 CSS tests that the first
   draft's fair-share cap had broken (ADR-0222).
2. **Typing in a table is instrumented, and the measurement is bounded** — **done** (item 1a). The
   table arm of `render_editor_block` now runs inside `Stage::EditorTableBuild` and counts the cells
   it materialized and the cell pictures among them (`EditorTableCells`, `EditorTableCellPictures`),
   so a table's cost is a number in the telemetry report rather than a guess folded into
   `editor.row_materialize`. The representative strings that decide column widths are shaped only to
   `TABLE_CELL_MEASURE_LIMIT_CHARS` (240) characters: past the ceiling a longer token cannot widen
   its column, and the string was being re-measured on every keystroke because it is part of the
   metrics cache key. The reader's visual check of the running build is the acceptance for this item;
   the numeric sample is the limitation above, not a claim.
3. **The version lives inside the program** — **done** (items 2a–2c). The status-bar readout and the
   Settings → General row are gone. `ui/window/about.rs` owns one renderer — `about_facts`,
   `about_card`, `about_heading` — and both entries paint it: the new Settings → **About** section,
   and the small standalone window opened by the macOS application menu's **About InkVault**, which
   is now the menu's first item. The rows are: version, release · iteration, build (profile ·
   target), platform, commit, and the compiled-in Cargo features. Every one is a compile-time fact
   (`version::BuildInfo`, emitted by `build.rs`), so two runs of one binary cannot print two answers.
   Evidence: `every_cargo_feature_is_reported_when_it_is_compiled_in`,
   `the_packager_manifest_agrees_with_the_workspace_release`, and the audit guard that the status bar
   has no `status-version` again (ADR-0223).
4. **One manual release workflow, with Linux as a first-class job** — **done** (items 2d, 2e, 3).
   `.github/workflows/release.yml` is `workflow_dispatch` only. `prepare` reads
   `scripts/project_version.py`, refuses a requested tag that disagrees with the manifest, and refuses
   a tag that already exists; `gates` runs fmt, clippy, the workspace tests and `cargo deny`;
   `macos`, `windows` and `linux` build on native runners in parallel, each uploading artifacts whose
   names carry the version; `publish` creates `v<version>` and the GitHub Release only after all three
   succeeded. macOS keeps its existing signing rule: credentials present means notarized, absent means
   an ad-hoc build that says so. Linux builds the release binary and the portable archive with the
   same native dependency list the other Linux jobs use, and that archive is published alongside the
   `.dmg` and the Windows package. Evidence: the workflow file; `docs/release/cross-platform-packaging.md`;
   ADR-0223.
5. **Media is everything that is not a note or the vault file, and it goes through Git LFS** —
   **done** (item 4). The managed `.gitattributes` block is now a complement: the catch-all
   `* filter=lfs diff=lfs merge=lfs -text`, then exemptions for `*.md`, `.inkvault/vault.json`,
   `.gitattributes` and `.gitignore`, in that order, because the last matching pattern wins. The
   block is rewritten as a whole, so an older extension-list mapping becomes the new rule instead of
   accumulating a second contradictory line; the migration finds the block's own end marker rather
   than scanning ahead for any close marker, which is how a file carrying both shapes keeps the
   reader's own lines between them (`a_legacy_block_before_a_current_one_keeps_the_lines_between_them`,
   `the_managed_block_is_idempotent`).
6. **`git-lfs` is found from a GUI launch** — **done** (item 4, root cause). `git` was resolved by
   absolute path, but the child process inherited LaunchServices' `PATH`, and `git lfs` — a
   subcommand *looked up on `PATH`* — was therefore invisible. `git_program` now builds the child
   `PATH` from the resolved Git's own directory, Git for Windows' sibling `bin` trees, the desktop
   install directories the app already searches, and finally the inherited `PATH`. Pinned by
   `a_git_child_finds_git_lfs_next_to_the_git_that_was_resolved` and the path-deduplication tests.
7. **Media joins the automatic commit by default, always through LFS** — **done** (item 4, reader's
   follow-up). `git_auto_commit_media` defaults to `true`; a settings file written before the field
   existed reads the new default, and an explicit `false` is stored and survives
   (`media_auto_commit_defaults_on_and_off_survives_a_round_trip`). The auto-commit configures
   `git lfs install --local` and the mapping *before* staging media. With `git-lfs` genuinely absent
   it commits the notes and leaves media in the working tree — never a silent blob — and the notice
   distinguishes committed, committed-with-LFS and committed-with-media-skipped. Manually staging
   media goes through the same setup and refuses with `GIT_LFS_MISSING`, which the window turns into
   one actionable sentence.
8. **Setup is a ladder, not one prompt** — **done** (reader's follow-up). `setup_prompt` answers, in
   order: install Git; install Git LFS (Git present, no repository); recommend initializing
   (everything present). The file sidebar and Settings → Files and links both paint it. In the LFS
   rung the callout names the platform's own install command, offers **Get Git LFS**, and offers
   **Initialize without Git LFS** with the warning that such a repository keeps notes but not media;
   after that initialization the confirmation repeats the cost, because "repository ready" alone
   reads as "everything saved". InkVault never runs the global `git lfs install` — it runs
   `git lfs install --local` in the vault's own repository — and the guidance says so, because the
   package install is the reader's manual step and the local activation is not.
9. **Russian is complete.** `scripts/i18n_catalog.py --check --coverage` → `ok: every catalog covers
   all 772 message ids`; three keys that the About work left dead were removed rather than kept.

## Changed and new files

New:

- `crates/app/src/ui/window/about.rs` — the one About renderer.
- `.github/workflows/release.yml` — the unified manual release workflow.
- `docs/adr/0222-iteration-104-a-table-column-stops-at-a-character-ceiling.md`
- `docs/adr/0223-iteration-104-the-version-lives-inside-the-program.md`
- `docs/adr/0224-iteration-104-media-is-everything-that-is-not-a-note.md`
- `docs/iteration_reports/inkvault-iteration-104-report.md`

Changed:

- `Cargo.toml` — iteration 104 (the only version number that moved).
- `crates/app/build.rs`, `crates/app/src/version.rs` — the compile-time build facts.
- `crates/app/src/bootstrap.rs`, `commands.rs`, `platform/app_menu.rs`, `ui/window/mod.rs` — the
  About entry points, the About window, the status-bar removal, the Settings nav group.
- `crates/app/src/ui/window/settings.rs` — the About section and the Git setup ladder.
- `crates/app/src/ui/window/git.rs`, `ui/window/git.rs`'s notices — `setup_prompt`, the LFS callout,
  the media-skipped notice, the without-LFS confirmation.
- `crates/app/src/git/command.rs` — the child `PATH`, the complement rule, the managed block and its
  migration, the media predicate, the LFS-less commit path.
- `crates/app/src/git/worker.rs` — `GitNotice::AutoCommit { media_via_lfs, media_skipped }`.
- `crates/app/src/git/mod.rs` — the LFS re-exports.
- `crates/core/src/session.rs` — `git_auto_commit_media` defaults on; `SettingsSection::About`.
- `crates/app/src/ui/window/table_layout.rs` — the character ceiling and the measurement limit.
- `crates/app/src/ui/window/editor_render.rs`, `crates/app/src/render_telemetry.rs` — the table stage
  and counters.
- `crates/app/assets/locales/ru.json` — the new strings, three dead keys removed.
- `scripts/source-audit.sh` — four guards updated to the rules this iteration changed.
- `docs/adr/README.md`, `CHANGELOG.md`, `docs/release/cross-platform-packaging.md`,
  `docs/working/inkvault-iteration-104-worklog.md`.

## Key decisions

- **Media is a complement, not a list.** A list of extensions can only be incomplete, and a vault
  ends up with two answers to "is this media". The exemptions come after the catch-all because the
  last matching pattern wins; the ordering *is* the rule and a test pins it (ADR-0224).
- **The auto-commit default flipped to on.** A reader who reported "pictures never reach history" is
  not helped by a migration that preserves the old default for the files that already existed. Media
  is never stored as a blob, so the flipped default cannot fold raw bytes into history.
- **The setup order is the requirement.** Git, then Git LFS, then the repository recommendation; the
  LFS-less initialization exists but names its cost twice — on the button's warning and in the
  confirmation. The order is one pure function so it can be tested without a window.
- **The table ceiling is in characters, not pixels** — 80 of the editor's own `ch`, so it moves with
  the reader's font size. The first draft's fair-share cap was removed: it squeezed columns below the
  measured min-content and contradicted the CSS rule the project has pinned since iteration 33.
- **The version belongs to About.** The status bar describes the document; the build's identity is a
  fact to look up. One renderer answers both entries so Settings and the native window cannot
  disagree (ADR-0223).
- **One release path, manual by design.** The version comes from the manifest, a mismatched tag is
  refused before anything is built, and nothing is published until every platform has succeeded.

## Verification

| Gate | Command | Result |
|---|---|---|
| Formatting | `cargo fmt --all --check` | passed |
| Lints | `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | passed, no warnings |
| Tests | `cargo test --workspace --locked` | 781 app + 251 core + every integration suite, 0 failed |
| i18n | `scripts/i18n_catalog.py --check --coverage` | `ok: every catalog covers all 772 message ids` |
| Source audit | `scripts/source-audit.sh` | `PASS=1003 FAIL=0` |
| Version | `scripts/project_version.py --check` | `ok: 0.1.0-104` |
| Workflow parse | `YAML.load_file(".github/workflows/release.yml")` | parsed; jobs `prepare, gates, macos, windows, linux, publish` |
| Live run | `cargo run -- --debug-bridge 7421 /tmp/tablebench` with `INKVAULT_RENDER_TELEMETRY=1` | the app launched, the bridge answered, `editor.table_build` and the cell counters appeared in the report |
| Visual check | the reader, in the running window | typing in a table no longer overloads the process; no other visual regression reported |

Tests that hold the behaviours specifically named above:

- `a_column_stops_at_the_character_ceiling`, `a_fitting_table_keeps_its_distributed_widths`
- `the_setup_checks_run_from_git_to_lfs_to_the_recommendation`
- `media_lfs_is_configured_once_and_only_when_git_lfs_answers`,
  `a_non_note_attachment_is_media_and_goes_through_lfs`,
  `media_without_git_lfs_is_skipped_rather_than_stored_as_a_blob`,
  `a_note_only_commit_does_not_configure_lfs`
- `the_media_rule_exempts_notes_and_the_vault_config_after_the_catch_all`,
  `an_older_extension_block_is_replaced_without_touching_other_lines`,
  `a_legacy_block_before_a_current_one_keeps_the_lines_between_them`,
  `the_managed_block_is_idempotent`
- `a_git_child_finds_git_lfs_next_to_the_git_that_was_resolved`
- `media_auto_commit_defaults_on_and_off_survives_a_round_trip`
- `every_cargo_feature_is_reported_when_it_is_compiled_in`,
  `the_packager_manifest_agrees_with_the_workspace_release`

## Not done and limitations

- **The numeric 40 × 8 table measurement is absent.** The harness runs, the telemetry reports, but
  the automated sample failed to keep the caret in a cell and the run that was attempted edited the
  table's delimiter row instead. The reader's visual check is recorded as what it is — a visual
  check — and no before/after number is claimed.
- **The release workflow has not run.** A real run needs the repository's secrets and runners; the
  macOS signing path is unchanged but unexercised by this iteration.
- **Linux is not GUI-tested.** The job compiles and packages; no window was opened on a Linux host.
- **`cargo deny` and official-client interoperability** were not run here.
- **`release-macos.yml` is still present**, deliberately: it is the only release path that has
  actually produced artifacts, and it is removed once the unified workflow has.

## Research addendum — typing latency in a large note (living section)

> This section is written while the investigation runs and is updated as findings land. It records
> what has been *verified in code* separately from what is still a hypothesis, so the next iteration
> can pick it up without re-deriving anything.

### The reader's report

The note is `годот-графика-клод-3-20261029.md`: 748 213 bytes, 7 490 lines, more than twenty tables.
Typing in it — in a table or anywhere else — drives the process to about 130 % CPU and the latency
from key press to glyph is said to reach ~100 ms, while a small note stays responsive. Adding a
column to a table with the `+` control and then typing is the case that first exposed it, but the
reader confirms the whole file is being recomputed on every edit, not just the table.

So the table work of items 1a/1b was a real fix to a real hotspot, but it is not the whole cost.
The cost is proportional to the **document**, not to the edited row.

### Pipeline, as it exists today

One keystroke, in order:

1. `EditorAdapter::edit` bumps the revision (`crates/core/src/document/editor_adapter.rs`).
2. The window notifies, and the next frame asks `EditorViewState::projection_for_language` for the
   projection (`crates/app/src/models/editor_view_state.rs:248`). The cache is keyed by
   `(document_id, revision, reveal_line, reading_mode, show_source, language, reveal_spans)`; an
   edit changes `revision`, so every keystroke is a **miss**.
3. On a miss the whole source is re-projected by `build_display_map_with_source_mode` — a full
   Markdown parse of all 748 KB on the UI thread (`crates/core/src/display_map/builder.rs:61`).
4. `prepare_editor_surface` and the row closure build the visible rows. The virtual list keeps the
   *row count* bounded, but both caches are keyed by `revision`:
   `EditorPreparedBlockKey { document_id, revision, projection_generation, block_index, theme_generation }`
   and `EditorShapedLineKey { prepared: prepared_key, typography_generation }`
   (`crates/app/src/ui/window/mod.rs` around the row closure). A keystroke therefore invalidates
   **every materialized row's** prepared block *and* shaped line, and shaping is the expensive half.
5. Per-frame, revision-addressed whole-document scans also miss on every keystroke:
   `outline_snapshot` (full line scan for the outline pane, `editor_view_state.rs:229`) and
   `document_stats_label` (`source.split_whitespace().count()` over the whole note,
   `editor_view_state.rs:187`). Both are correct-by-revision caches; both are O(n) per keystroke.
6. Spellcheck is dispatched on every revision (`maybe_dispatch_spellcheck`,
   `crates/app/src/ui/window/spellcheck.rs:79`). It runs on its own thread with an incremental
   window and a floor between passes, but each request still clones the whole 748 KB `Arc<str>` and
   the worker's `changed_window` is an O(n) prefix/suffix diff of the full text.

### Verified finding: the invalidation unit is the revision, and the revision is the document

This is the architectural statement the reader is asking for. In the current design a keystroke is a
*new document*: projection, prepared blocks, shaped lines, outline, word count and spellcheck window
all key on `revision`, and the projection is a function of the whole source. GPUI's virtual list
saves us on *scroll*, not on *edit*: after an edit it re-materializes and re-shapes every row that is
on screen, and the projection rebuild is linear in the note.

What is *not* yet established, and is being measured next:

- which term dominates the ~100 ms — the full `build_display_map` pass, the shaping of ~40–80 rows,
  or the platform text system's per-row work;
- whether the spellcheck worker's full-text diff and its `NSSpellChecker` calls (macOS checks
  in-process on the worker thread, not in a separate process, `crates/app/src/spellcheck.rs:516`)
  account for part of the 130 %;
- whether the workspace's per-frame tree rebuild does other O(n) work we have not spotted yet.

### Hypotheses to test, in order of expected payoff

1. **Incremental projection.** `build_display_map` is a whole-document function. A block-local
   projection keyed by the edited byte range would turn per-keystroke work into per-block work.
2. **Revision-free cache keys for untouched blocks.** The prepared/shaped caches could be keyed by a
   per-block projection hash instead of the document revision, so an edit in line 3 400 does not
   invalidate line 1.
3. **Incremental statistics.** Outline and word count should be rebased by the edit delta, not
   recomputed.
4. **Spellcheck on demand.** A debounce longer than the key-repeat interval, plus a diff without a
   full-text clone, so typing does not queue a full scan per character.
5. **GPUI-level reuse.** What the vendored GPUI already offers for shaped text, element reuse and
   virtualization, and what the Warp terminal does architecturally for the same problem (see below).

### Reference: what a GPU-terminal does differently (terminal_warp2, to be filled)

The terminal emulator in `/Users/user/Dev/terminal_warp2` is also built on GPUI and solves the same
shape of problem — a long, continuously edited buffer that must repaint in well under a frame. The
investigation records which of its decisions transfer to a Markdown editor and which do not:

- (pending) block model / virtualized paint;
- (pending) incremental shaping and glyph caches;
- (pending) off-thread work and invalidation granularity.

## Notes for the next iteration

- Run the unified `Release` workflow once end to end (draft is enough) before deleting
  `release-macos.yml`; if the artifact collection step trips, it will trip on the versioned-vs-stable
  name mapping, not on the builds.
- The 80-character ceiling is a first, light limit. If readers want narrower cells, the next lever is
  a per-vault preferred column width — not a second wrap authority beside the editor's column.
- Windows has no About entry outside Settings. The macOS menu item is native; a Windows/Linux
  equivalent would need a platform menu item, which the design deliberately avoided (the Settings
  entry is the cross-platform path).
- After the first release under the new workflow, add a short "release day" checklist to
  `docs/release/` naming the bump, the button and where the artifacts land.
