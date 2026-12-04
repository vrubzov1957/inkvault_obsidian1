# InkVault iteration 119 worklog

**Started:** 2026-12-04 · **Status:** complete (report PARTIAL for the live GUI pass) · **Base:** `b0bd9ec` (iteration 118)

## Task intake

The user asked for three groups of work in the next iteration, plus a versioning change:

1. **Cleanup notice language.** The notice after a plugin cleanup mixes languages
   (`Partial cleanup … · один шаг отмены`). It must be entirely in the UI language, and the
   "one Undo step" tail is unwanted.
2. **Independent Read Aloud (TTS) plans per file/tab.** Closing or minimising a tab must not remove
   another file's plan. Starting playback in one plan pauses every other plan, including one already
   playing in the background. The status-bar speaker must take the reader to the file whose audio is
   playing. A guard modal must appear when a tab's file is changed while that tab has a TTS plan
   (confirm changes the file and removes the plan; cancel keeps both). A locked tab never shows the
   guard because the lock already refuses the file change.
3. **Release automation and Linux.** A manually dispatched GitHub Actions release pipeline that runs
   the platform matrix, builds the three platform packages, publishes a release with a description,
   and ships `0.1.119` with no `v` prefix on the tag. Linux build/tests must finally run and be
   recorded, not assumed.
4. **Version scheme.** `0.1.118` (iteration as the patch number), not `0.1.0-118`. This applies to the
   binary, scripts, packaging, About panel, workflows and the core-facing documentation.

Constraints from the user and the repository:

- cargo and the toolchain stay pinned; every cargo call goes through `scripts/cargo_toolchain.sh` /
  `just`.
- process: recon → this worklog → implementation → gates → ADRs/CHANGELOG/report → memory.
- long builds and tests go to the background while other work continues.
- the user's running app and vault are read-only; do not launch a second GUI against them.
- a supplied reference project exists outside this repository. It is a hint only and must not be named
  in InkVault code, docs, comments, CHANGELOG or the report.

## Recon map

### 1. The cleanup notice

- `crates/app/src/ui/window/plugins.rs` (`apply_transform_preview`) formats
  `"{label} · one Undo step"`, where `label` is the **guest** summary
  (`"Partial cleanup: N source edit(s)"`) returned by `crates/markdown-cleanup`. The host translated
  only the tail, producing the mixed sentence. The no-change branch also prints the guest summary.
- The preview header prints the same guest summary (`render_transform_preview`).
- Conclusion: the alert must be host-owned text. Keep the guest summary out of user-facing notices;
  build the count from `plan.edits.len()`.

### 2. Read Aloud state

- `WorkspaceWindow` owns exactly one `ReadAloudState`, one `ReadAloudWorker`, one
  `read_aloud_panel_open`, and one revision-bound `SpeechPlan`. `ReadAloudState` lives in
  `crates/app/src/plugins/read_aloud.rs`.
- The player row is visible only when the plan's document is the active document
  (`read_aloud_player_visible`). Switching tabs therefore hides the row but leaves the plan/audio
  alive; starting any other plan calls `ReadAloudState::start`, which overwrites the plan and the
  worker (`start` + `queue`), so the previous plan is lost.
- Tab markers, the status-bar speaker, the media session and the document-change prompt all read the
  single active plan.
- Tabs are `NavigationTab { current_file, back, forward, locked, color }` in
  `crates/app/src/models/vault_model.rs`; changing the file inside the active tab goes through
  `navigate_active`, `go_back`/`go_forward`. The UI entry points are
  `WorkspaceWindow::navigate_to_file`, `navigate_history`, and `activate_tab_flow`.
- A document is pruned when no tab references it (`prune_unreferenced_clean_documents`), and the pump
  stops Read Aloud when its document disappears. A plan that must survive a closed tab therefore has
  to pin its document.
- Conclusion: add a per-document suspended-plan store. At most one plan is *active* (owned by the
  worker); suspended plans hold their immutable plan and chunk index and are restored paused. Make the
  play/panel gestures target the active **document**, not the single global session.

### 3. Release pipeline, Linux, versioning

- `.github/workflows/release.yml` already exists from iteration 104: manual dispatch, prepare/gates/
  macos/windows/linux/publish, native runners, `gh release create --generate-notes`, tag `v<version>`.
- `.github/workflows/ci.yml` already has a macOS/Windows/Linux test matrix and a plugin job, but it is
  manual-only. Linux native packages exist (`just package-linux`, `scripts/package_portable.py`).
- Gaps against the request: tag carries `v`; release notes are GitHub's commit list instead of the
  iteration's CHANGELOG; Linux has never actually been run/recorded in this environment; the version
  is `0.1.0-118`, not `0.1.118`.
- `crates/app/build.rs`, `crates/app/src/version.rs`, `scripts/project_version.py`,
  `scripts/packager_config.py`, `Justfile`, `packager.json` and the about panel all encode the
  `release-iteration` join. ADR-0221 records that decision and must be amended; a new ADR records the
  patch-is-iteration scheme.
- The reference project (outside this tree) confirms a manual release with a platform matrix and
  per-platform archives; its installer is deliberately not copied — InkVault stays portable.

## Plan

| # | Change | Files |
|---|---|---|
| 1 | Host-owned cleanup notice, no guest summary, no undo tail | `ui/window/plugins.rs`, locales |
| 2a | Suspended-plan store + state suspend/restore | `ui/window/mod.rs`, `plugins/read_aloud.rs`, `ui/window/read_aloud.rs` |
| 2b | Target play/panel/stop at the active document; swap on tab activation | `ui/window/read_aloud.rs`, `ui/window/mod.rs` |
| 2c | Keep plan documents loaded when their tab closes | `models/vault_model.rs`, `ui/window/mod.rs` |
| 2d | File-change guard modal for `CurrentTab` navigation and history | `ui/window/mod.rs`, `ui/window/read_aloud.rs`, locales |
| 2e | Tab markers for suspended plans; status speaker route stays | `ui/window/read_aloud.rs` |
| 3a | Version scheme `0.1.<iteration>` in build/scripts/about/Justfile/packager | `Cargo.toml`, `build.rs`, `version.rs`, `about.rs`, `scripts/*`, `packager.json` |
| 3b | Release notes from CHANGELOG; tag without `v`; document the pipeline | `.github/workflows/release.yml`, `scripts/release_notes.py`, `docs/release/*` |
| 3c | Run Linux CI, fix what it finds, then run the release for `0.1.119` | GitHub Actions |
| 4 | ADRs, CHANGELOG, report, memory | docs |

## Decisions taken during the iteration

- **Version.** The patch is the iteration (`0.1.119`); the build and `project_version.py` both refuse
  a mismatch, and the release tag is `<version>` without `v` (ADR-0278). The iteration is still a
  separate compile-time fact for the Windows resource block and About, but it is not printed twice.
- **Transform notices.** Host message ids replace guest free text in notices and in the preview
  title; the guest summary remains for diagnostics (ADR-0280).
- **Read Aloud.** One active plan plus a `HashMap<DocumentId, SuspendedReadAloudPlan>` of paused
  plans. A stored plan pins its document through prune. Starting/pressing Play targets the active
  note; switching tabs restores that tab's plan paused. The file-change modal is UI-level, after the
  lock check, so locked tabs never see it (ADR-0281).
- **Release.** The existing manual three-platform workflow stays the one path; it now tags without
  `v`, extracts the release body from the CHANGELOG and validates it, and runs Linux tests in
  `gates`. Linux is preferred but not a reason to restructure platform-neutral code (ADR-0279).
- **Branching.** Iteration work happens on `iteration-119`; GitHub Actions runs are used to debug the
  Linux/Windows jobs before the branch is merged and released.
- **Dependency policy.** The first real `cargo deny check` in CI showed drift the manual-only job had
  hidden. Compatible updates are taken, path edges carry versions, and the remaining pinned-runtime
  advisories are ignored with the owner and the migration that removes them (ADR-0282). The plugin
  sample's own lockfile is refreshed because it names a workspace crate whose version moved.
- **Release-matrix debugging.** The first real release runs fixed six latent problems: the plugin
  sample lock, the Windows compiler shim, the missing Strawberry Perl, empty notarization variables
  rendered as set, `download-artifact@v7.0.1` (never published), and `gh release create` missing its
  tag/subcommand. They are listed in the report's “Fixed errors” section; the workflow now passes
  `--target "$GITHUB_SHA"` so the tag names the built commit.
- **Windows portability.** The matrix also exposed `core.autocrlf` changing checksummed spelling data,
  a read-only flush for encrypted files, host separators in scanned paths, and four Unix-only tests.
  `.gitattributes` marks the spelling data `-text`; `normalized_relative` gives every native path the
  logical spelling. These are product fixes, not test-only ones.
- **Formula cover.** The iteration-118 bleed painted over a bracket written flush against `$…$`; the
  cover now bleeds only into whitespace (ADR-0283).
- **Post-release Actions policy.** Every workflow is `workflow_dispatch`-only and Dependabot is fully
  commented out while this is the temporary public repository; each header says where the event
  triggers return (ADR-0284). Guard `PY119F` refuses a new automatic trigger or an active Dependabot
  config.

## Verification log

| Date | Command | Result | Notes |
|---|---|---|---|
| 2026-12-04 | recon (`repo_recon.py`, targeted grep) | done | base `b0bd9ec`, clean tree |
| 2026-12-04 | `just check-compile` | passed | after the version bump and TTS changes |
| 2026-12-04 | `just fmt` / `just fmt-check` | passed | — |
| 2026-12-04 | `i18n_catalog.py --check --coverage` | passed | 1012 message ids |
| 2026-12-04 | `project_version.py --check` | passed | `0.1.119` |
| 2026-12-04 | `just clippy` | passed | `-D warnings`; only the pre-existing `block 0.1.6` future-incompat note |
| 2026-12-04 | `scripts/release_notes.py --iteration 119 --check` | passed | 2665-byte release body |
| 2026-12-04 | `cargo deny check` | passed | `advisories ok, bans ok, licenses ok, sources ok`, after ADR-0282 |
| 2026-12-04 | `just test` (final) | passed | 1447 passed, 0 failed, 2 ignored |
| 2026-12-04 | `just audit-source` (final) | passed | `SUMMARY: PASS=1032 FAIL=0`, including the README install guard |
| 2026-12-04 | GitHub Actions `ci.yml` | passed | run 47409835522 on `bc3d848`: policy, plugins and macOS/Windows/Linux tests |
| 2026-12-04 | GitHub Actions `release.yml` | passed | run 47424679879: three builds and publish; tag `0.1.119` at `cda0df9` |
| 2026-12-04 | README install instructions | added | release link, three archives, quarantine command and checksums; guard `PY119E` |
| 2026-12-05 | Actions manual-only audit | passed | all five workflows `workflow_dispatch`-only, Dependabot commented; guard `PY119F`, `PASS=1033 FAIL=0` |
