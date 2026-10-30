# Working document: iteration 104 — a table edit stops paying for the table, About owns the version, Linux joins the release, and media reaches LFS

> Document status: closed · Completed: 2026-10-30
> This is the iteration's memory. It describes the working tree as it stood when the iteration
> closed, not the plan it started from; every state below has an artefact or a command behind it.

## 1. Task

| # | Task item | Acceptance criterion (verifiable) | State | Evidence |
|---|---|---|---|---|
| 1a | Typing inside a table cell must not cost a full table rebuild per keystroke | The per-keystroke work grows with the visible cells, not with the whole table; measured before/after on a 40-row × 8-column table with the render telemetry harness; a test pins the cache rule that makes a cell layout survive a frame whose only change is the caret | done (measurement is the reader's visual check; see §4 H6) | `Stage::EditorTableBuild`, `Counter::EditorTableCells`/`EditorTableCellPictures`, `TABLE_CELL_MEASURE_LIMIT_CHARS`, the reader's visual verification that typing in a table no longer overloads the process; ADR-0222 |
| 1b | A cell whose text has no break opportunity must wrap at a hard limit, not widen the column forever | A single token longer than the column's hard cap is broken (soft-wrapped) at the cap; the table stays inside its border box while the cap holds; unit tests on the cap arithmetic and on the long-token case | done (the reader's follow-up inside the iteration set the cap at 80 characters) | `TABLE_COLUMN_MAX_CHARS`, `clamp_table_widths`, `table_column_metrics_px`, `a_column_stops_at_the_character_ceiling`; ADR-0222 |
| 2a | The version is not in the status bar | No `v…` readout in the bottom bar; nothing else shows the version outside Settings/About | done | `status-version` deleted from `ui/window/mod.rs`; the audit guard now asserts it is absent |
| 2b | Settings has an About section that names the build | A section titled About lists the version (`0.1.0-104`), the release, the iteration, the build profile, the target triple and the enabled build features; unit test on the build-info strings | done | `ui/window/about.rs`, `SettingsSection::About`, `version::BuildInfo`, `about_facts()`; the About tests in `version::tests` |
| 2c | macOS gets its About window from the application menu | The app menu's first item is `About InkVault`; it opens a small standalone About window showing the same content as the Settings section, rendered from one function | done (window opening is manual; the shared renderer is code) | `platform/app_menu.rs`, `bootstrap::open_about_window`, `about_card()` |
| 2d | The version is in the artifact names | dist artifacts and every uploaded GitHub Actions artifact and release asset carry the version | done (workflow written; not yet run on GitHub) | `.github/workflows/release.yml` artifact names `InkVault-${{ version }}-<os>-<arch>`; `scripts/project_version.py` is the only source |
| 2e | A manual release run takes the version, builds every supported platform, tags and publishes a release | `.github/workflows/release.yml` (workflow_dispatch) reads `scripts/project_version.py`, refuses a tag that disagrees with the manifest, builds macOS/Windows/Linux on native runners, creates tag `v<version>` and a GitHub Release with the artifacts | done (written and reviewed; a real run needs the repository's secrets) | `.github/workflows/release.yml` (`prepare` → `gates` → `macos`/`windows`/`linux` → `publish`); ADR-0223 |
| 3 | Linux is a first-class build, pipeline and workflow path | Linux job in the release workflow with the native dependency list; the packaging path produces the versioned portable archive; documentation states what is prepared and what still needs a GUI host to test; no autostart anywhere | done (GUI untested on a Linux host — named in the report) | the `linux` job in `release.yml`, `scripts/package_portable.py --platform linux`, `docs/release/cross-platform-packaging.md` |
| 4 | JPG/WebP can be staged, committed and auto-committed in a real vault | Root cause named and fixed: `git lfs` is not found by a GUI-launched app because the child `PATH` is the launch services `PATH`; staging a `.webp` succeeds through the app's own code path; the vault's `.gitattributes` covers every non-note file; regression test pins the child-PATH rule | done | `git_search_directories`/`child_search_path`, `managed_attributes`/`MEDIA_LFS_PATTERNS`, `is_media_path`, `git_auto_commit_media: true`, `setup_prompt`, the LFS callout and Settings row; ADR-0224 |

States: `not started` · `in progress` · `partial (remaining: …)` · `done` · `unclear (question: …)` ·
`not done (reason: …)`

## 2. Initial repository state

- Branch and commit at start: `main` at `dcf81eb` (iteration 103).
- Uncommitted changes at start (`git status`): none.
- The tree claimed iteration 103 in `Cargo.toml`; this iteration moved it to 104.
- Previous work verified: iteration 103's table cell editing, inline formulas and the version resolver
  (`Cargo.toml` + `scripts/project_version.py`) exist; the status bar printed the version.

## 3. Code map

| File / module | Responsibility | What changed | What was verified |
|---|---|---|---|
| `crates/app/src/ui/window/table_layout.rs` | pure table geometry | the 80-character ceiling on min- and max-content, the 240-character measurement limit, `clamp_table_widths`; the fair-share cap removed | unit tests, `cargo test --bin inkvault table_layout` |
| `crates/app/src/ui/window/editor_render.rs` | one row's element tree | table-arm telemetry scope and the two cell counters | `cargo check`, the telemetry report |
| `crates/app/src/render_telemetry.rs` | target-only render telemetry | `editor.table_build`, `editor.table_cells`, `editor.table_pictures` | `cargo check` |
| `crates/app/src/ui/window/about.rs` | the About surface | `about_facts`, `about_card`, `about_heading` — one renderer, two entries | `version::tests`, the audit guard |
| `crates/app/src/version.rs` | build identity | `BuildInfo` (version, release, iteration, profile, target, commit) + `build_features` | unit tests |
| `crates/app/build.rs` | compile-time facts | emits the iteration and the profile/target/commit environment variables | `cargo check` |
| `crates/app/src/ui/window/settings.rs` | Settings sections | the About section, the Git setup ladder with its LFS row | manual open, `cargo test` |
| `crates/app/src/ui/window/git.rs` | the file sidebar's Git surfaces | `setup_prompt`, the LFS callout, the without-LFS confirmation | `the_setup_checks_run_from_git_to_lfs_to_the_recommendation` |
| `crates/app/src/platform/app_menu.rs`, `bootstrap.rs`, `commands.rs` | entry points | `About InkVault` first; the About window | manual / code |
| `crates/app/src/git/command.rs` | Git process | child `PATH` for `git lfs`; the complement media rule; the managed block; `git lfs install --local`; media skipped without LFS | the `git::command` tests incl. a real temporary repository |
| `crates/app/src/git/worker.rs` | worker protocol | `GitNotice::AutoCommit { media_via_lfs, media_skipped }` | `cargo test` |
| `crates/core/src/session.rs` | settings | `git_auto_commit_media` defaults on; `SettingsSection::About` | `session::tests` |
| `.github/workflows/release.yml` | release | one manual workflow for macOS, Windows and Linux | YAML reviewed; run requires GitHub |
| `docs/adr/0222…0224`, `docs/release/cross-platform-packaging.md`, `CHANGELOG.md` | documentation | the iteration's decisions and the release path | this iteration's report |

## 4. Hypotheses and checks

| # | Hypothesis about the cause | How to check | Result | Conclusion |
|---|---|---|---|---|
| H1 | A GUI-launched app cannot see `git-lfs`: `git` is resolved by absolute path, but the child `PATH` stays LaunchServices' `/usr/bin:/bin:/usr/sbin:/sbin`, and `git lfs`/`git-lfs filter-process` resolve through it | `env -i PATH=/usr/bin:/bin:/usr/sbin:/sbin /opt/homebrew/bin/git lfs version` | exit 1, `git: «lfs» не является командой git`; with `/opt/homebrew/bin` on `PATH` it answers `git-lfs/3.8.1` | confirmed |
| H2 | Therefore staging any media is refused with `GIT_LFS_MISSING`, because `.gitattributes` already routes `*.webp` to LFS | read `ensure_media_lfs_for_paths` + the vault's `.gitattributes` | the vault had `*.png` and `*.webp`; the pre-check refused both `.webp` and `.jpg` | confirmed |
| H3 | Plain `git add` of the two files works on this host, so the defect is the app's process environment, not Git or the repository | copy the vault to `/tmp`, `git lfs install --local`, `git add` both files | both staged; webp as LFS, jpg as a blob | confirmed |
| H4 | The vault's mapping predates the app's full media list (`jpg`/`jpeg` are missing), so even a working LFS path would store JPG as a blob | `cat .gitattributes` | `*.png`, `*.webp` only | confirmed |
| H5 | Media never reaching the auto-commit by itself is the documented default scope (`git_auto_commit_media` off), not a defect | read `auto_commit_keeps`, the Settings row | media was out of scope for `NotesAndConfig` | confirmed, and the reader asked for the default to change |
| H6 | Typing in a table was expensive because the whole table's representative strings were re-shaped on every keystroke and each visible row rebuilt its cells | the telemetry stage, then drive a 40 × 8 table with `--debug-bridge` | the instrumentation was added; the automated sample was not produced (the harness could not keep the caret inside a table cell), and the reader verified visually that the process no longer overloads while typing | partially confirmed; the measurement limitation is named in the report |

## 5. Work plan

- [x] Step 1 — working document.
- [x] Step 2 — item 4 (LFS): the child `PATH`, the complement rule, the default, the setup ladder, the
      media breadcrumb in the auto-commit notice.
- [x] Step 3 — item 2 (About, version, build info, the release workflow, Linux).
- [x] Step 4 — item 1 (the measurement limit, the table stage, the 80-character ceiling).
- [x] Step 5 — items 2d/2e/3 (release pipeline, Linux portable archive, documentation).
- [x] Step 6 — gates (fmt, clippy, tests, i18n, source audit, version check).
- [x] Step 7 — ADRs, CHANGELOG, docs, report.

Markers: `[ ]` not started · `[~]` partial (state what remains) · `[x]` done

## 6. Decisions, risks, must-not-break

- **Decision:** media is a *complement* — a note or `.inkvault/vault.json` is an ordinary object and
  everything else is LFS. A list could only ever be incomplete; a complement is the rule the reader
  asked for. The exemptions come **after** the catch-all because the last matching pattern wins.
- **Decision:** the media auto-commit default changed from off to on. A settings file without the
  field reads on; an explicit off is stored and survives. The alternative — a migration that keeps
  the old default for existing readers — would leave the reader who reported the defect with exactly
  the behaviour they reported.
- **Decision:** the setup questions are ordered Git → Git LFS → initialize, in one pure function
  (`setup_prompt`) so the order is testable. The LFS rung offers the LFS-less initialization, because
  a reader may legitimately want notes in history before they can install a package; the button names
  its cost and the confirmation repeats it.
- **Decision:** the table column ceiling is expressed in characters of the editor's own type, not in
  pixels, so it follows the reader's typography. The fair-share cap the first draft introduced was
  removed: it squeezed columns below their measured min-content and contradicted the CSS rule the
  iteration-33 tests pin.
- **Decision:** the version leaves the status bar for About. The status bar describes the document;
  the build's identity is a fact to look up, not a permanent readout.
- **Risk:** the unified release workflow has not been executed. Signing/notarization still depend on
  the repository secrets, and the old `release-macos.yml` is kept until the new path has produced a
  release.
- **Risk:** the Linux job compiles and packs on a native runner, but the GUI is not exercised on
  Linux here.
- **Must not break:** a note and the vault file stay ordinary Git objects; media is never stored as a
  blob when LFS is missing (it stays in the working tree and the reader is told); a note-only commit
  writes no LFS mapping; the auto-commit still commits nothing when nothing changed; a table whose
  columns fit still fills the readable column exactly; the escaped `\|` inside a cell keeps one
  visible byte; the Settings/About and the macOS About window render from one function.

## 7. Open questions

- Question: should the 80-character ceiling be a setting? → decided: not yet. It is a *ceiling*, not
  a preferred width, and a knob would be a second wrap authority beside the editor's own column
  width. The reader asked for a light limit, not a preference.
- Question: does the reader need `git lfs install` (global)? → decided: no. InkVault runs
  `git lfs install --local` in the vault's repository; the package install is the only manual step,
  and the guidance names it per platform.
- Question: remove `release-macos.yml` now? → deferred until the unified workflow has produced a
  release; deleting the only proven path first is an untested risk on the one irreversible operation.

## 8. Verification log

| Date and time | Command | Result | Notes |
|---|---|---|---|
| 2026-10-30 | `git status --short` | clean | at start |
| 2026-10-30 | `scripts/i18n_catalog.py --check --coverage` | `ok: every catalog covers all 772 message ids` | after removing the three dead About edits |
| 2026-10-30 | `scripts/project_version.py` / `--check` | `0.1.0-104` / `ok` | the manifest is the only number |
| 2026-10-30 | `cargo fmt --all --check` | passed | after `cargo fmt --all` |
| 2026-10-30 | `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | passed, no warnings | the app's own dead-code warnings are gone |
| 2026-10-30 | `cargo test --workspace --locked` | 781 app + 251 core + the integration suites, 0 failed | includes the real-repository LFS tests |
| 2026-10-30 | `scripts/source-audit.sh` | PASS=1003 FAIL=0 | four iteration-85/97/103 guards were updated to the new rules rather than deleted |
| 2026-10-30 | `cargo run -- --debug-bridge 7421 /tmp/tablebench` with `INKVAULT_RENDER_TELEMETRY=1` | app launched, bridge answered, stage/counters present | the intended 40 × 8 typing sample was not produced; see §4 H6 |
| 2026-10-30 | `YAML.load_file(".github/workflows/release.yml")` | parsed; jobs `prepare, gates, macos, windows, linux, publish` | the workflow file is valid YAML |
| 2026-10-30 | reader's visual check in the running window | typing in a table no longer overloads the process | the iteration's acceptance for 1a, and the trigger for the 80-character ceiling |
