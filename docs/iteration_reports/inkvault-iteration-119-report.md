# Iteration 119 report: per-file audio plans, host cleanup notices and a real release path

**Project:** InkVault · **Date:** 2026-12-04 · **Working document:** `docs/working/inkvault-iteration-119-worklog.md`

## Status

**PARTIAL**

All four requested groups are implemented and the local gates are green: the cleanup notice is
host-owned, each note keeps its own Read Aloud plan with a file-change guard, the version is
`0.1.119`, and the manual release workflow now tags `<version>` without `v` and publishes the
iteration's CHANGELOG section for the three platform packages. Release run
[47424679879](https://github.com/vrubzov1957/inkvault_obsidian1/actions/runs/47424679879) built all
three packages and published
[`0.1.119`](https://github.com/vrubzov1957/inkvault_obsidian1/releases/tag/0.1.119) at the built
commit `cda0df9`; the CI matrix is green in
[47409835522](https://github.com/vrubzov1957/inkvault_obsidian1/actions/runs/47409835522).

The iteration is **PARTIAL** for two honest reasons: the live window/pointer pass was not run against
the reader's running app and vault, and the macOS package is ad-hoc signed unless the repository
signing secrets are configured. Both are recorded with manual steps below.

## What was done

1. **A cleanup result is announced in one language — done.** The transform notice no longer inserts
   the plugin's free-text English summary into a translated sentence. Applying a plan reports
   `Plugin transform applied · {count} edit(s)` from `plan.edits.len()`; the no-change branch uses
   `Plugin transform found no changes`; the preview title is `Plugin transform preview`. The guest
   summary survives only as a `tracing::debug!` diagnostic, and the “one Undo step” tail is gone.
   Evidence: `apply_transform_preview` and `render_transform_preview` in
   `crates/app/src/ui/window/plugins.rs`; the three new ids in `crates/app/assets/locales/ru.json`;
   ADR-0280; source guard `PY119A`.
2. **Every note keeps its own Read Aloud plan — done.** `WorkspaceWindow` now owns one active
   `ReadAloudState` plus `HashMap<DocumentId, SuspendedReadAloudPlan>`. `ReadAloudState::suspend`
   takes the immutable plan and the chunk index out of the worker, `restore` puts them back paused
   with `restored_without_player` so Play queues the chunk instead of asking a worker to resume audio
   it never held. Switching tabs restores that tab's plan paused; opening Read Aloud on a note
   without a plan stores the background one; only one plan is ever audible. A stored plan is in
   `read_aloud_pinned_documents`, so closing its tab no longer lets prune destroy the document.
   Evidence: `crates/app/src/plugins/read_aloud.rs`, `suspend_active_read_aloud`,
   `promote_read_aloud_for_document`, `sync_read_aloud_to_active_document`,
   `read_aloud_pinned_documents` and `read_aloud_tab_marker` in
   `crates/app/src/ui/window/read_aloud.rs`; `prune_unreferenced_clean_documents(keep)` in
   `crates/app/src/models/vault_model.rs`; tests
   `a_suspended_plan_round_trips_without_playing`,
   `restoring_past_the_last_segment_is_refused`, and the tab-marker test; ADR-0281.
3. **Changing a tab's file asks before dropping its plan — done.** The navigation wrapper checks the
   lock, then the no-op, then asks whether the outgoing note has a plan. If it does, the request is
   held in `pending_read_aloud_navigation` and a modal names both notes. “Change file” drops that
   note's plan and then performs the navigation; “Cancel” keeps both. A locked tab returns before
   the guard, so it never asks a question its lock already answers. The same guard covers
   back/forward history. The status-bar speaker still goes straight to the playing note. Evidence:
   `navigate_to_file`/`navigate_to_file_now` and `navigate_history`/`navigate_history_now` in
   `crates/app/src/ui/window/mod.rs`; `confirm_read_aloud_file_change`,
   `cancel_read_aloud_file_change` and `render_read_aloud_file_change_prompt`; ADR-0281.
4. **The version is `0.1.<iteration>` — done.** `Cargo.toml` carries `version = "0.1.119"` and
   `iteration = 119`; `build.rs` and `scripts/project_version.py` both refuse a mismatch, and the
   release tag is the version with no `v` prefix. The About panel prints `0.1.119` once instead of
   `0.1.119 · iteration 119`. `packager.json`, `packager_config.py`, the Justfile, Cargo.lock and the
   plugin sample lock agree. Evidence: `crates/app/build.rs`, `crates/app/src/version.rs`,
   `crates/app/src/ui/window/about.rs`, `scripts/project_version.py`; ADR-0278; guards `PY103C` and
   `PY119D`.
5. **The manual release publishes a real release — done.** Dispatch reads the manifest, refuses a
   mismatched or existing tag, runs formatting/clippy/tests/deny on Linux and builds macOS arm64,
   Windows x86_64 and Linux x86_64. The README now links the release page and gives the download,
   launch and checksum steps per platform, including
   `xattr -dr com.apple.quarantine /Applications/InkVault.app` for the ad-hoc macOS app. Publish
   creates tag `0.1.119` and a release whose body is
   `scripts/release_notes.py --iteration 119` (the CHANGELOG section plus a portable-download
   footer), then uploads every versioned asset and checksums. Evidence: `.github/workflows/release.yml`,
   `scripts/release_notes.py`, `docs/release/cross-platform-packaging.md`; ADR-0279; guard `PY119C`.
6. **A formula cover no longer clips a neighbouring bracket — done.** The inline-formula source
   cover still bleeds 1–3 px to hide the source `\` corner and the spell wave, but only on a side
   that faces whitespace or a line edge. `($\sum |I + iQ|^2$)` keeps both parentheses; a spaced
   formula keeps the iteration-118 fix. Evidence: `inline_formula_bleed_sides` and the mask bounds
   in `crates/app/src/ui/window/inline_math.rs`; tests `the_cover_bleeds_only_into_whitespace` and
   the extended `the_formula_cover_bleeds_past_the_measured_run_without_growing_vertically`;
   ADR-0283.
7. **The dependency policy runs again — done, and it was required for a real gate.** The first
   `cargo deny check` in CI exposed drift hidden by the manual-only job. Compatible updates were
   taken (`url` 2.5.9, `async-executor` 1.14.1, `pin-project-lite` 0.2.19), internal path edges now
   carry versions, the allow list names the licences actually in the graph, and each remaining
   advisory from the pinned wasmtime/jsonwebtoken/rusqlite lines is ignored with its owner and the
   migration that removes it. Evidence: `deny.toml`, the five crate manifests,
   `plugins/markdown-cleanup/Cargo.lock`; ADR-0282.

## Changed and new files

| Path | Type | What changed and why |
|---|---|---|
| `crates/app/src/ui/window/read_aloud.rs` | modified | Per-file plan store, sync on tab change, guard modal, tab markers, status/rail routes |
| `crates/app/src/plugins/read_aloud.rs` | modified | `suspend`/`restore`, `restored_without_player`, round-trip tests |
| `crates/app/src/ui/window/mod.rs` | modified | Navigation guard wrapper, pending navigation, prune pinning, prompt overlay |
| `crates/app/src/models/vault_model.rs` | modified | `prune_unreferenced_clean_documents(keep)` honours pinned documents |
| `crates/app/src/ui/window/plugins.rs` | modified | Host-owned transform notices and preview title; guest summary diagnostic only |
| `crates/app/src/ui/window/inline_math.rs` | modified | Formula cover bleeds only into whitespace, keeping a flush bracket visible |
| `crates/app/assets/locales/ru.json` | modified | New host message ids; removed undo-tail id |
| `crates/app/build.rs`, `crates/app/src/version.rs`, `crates/app/src/ui/window/about.rs` | modified | `0.1.<iteration>` version, mismatch checks, About row |
| `Cargo.toml`, `Cargo.lock`, `packager.json`, `scripts/packager_config.py`, `Justfile` | modified | Version/patch scheme, internal path versions, compatible dependency updates |
| `crates/app/Cargo.toml`, `crates/search-index/Cargo.toml`, `plugins/markdown-cleanup/Cargo.lock` | modified | Versioned internal edges; sample lock follows the workspace version |
| `deny.toml` | modified | Licences, path edges, compatible fixes, named advisory ignores |
| `scripts/project_version.py`, `scripts/release_notes.py` | modified/new | Version resolution and CHANGELOG release body |
| `.github/workflows/release.yml`, `.github/workflows/release-macos.yml`, `.github/workflows/ci.yml` | modified | V-less tag at the built commit, notes file, three platforms, Linux gates, Windows Perl step |
| `scripts/package_macos.sh`, `scripts/package_windows.sh` | modified | Empty notarization variables dropped; Windows build pinned to its compiler and full Perl |
| `.gitattributes`, `crates/core/src/paths.rs`, `crates/core/src/vault/scan.rs`, `crates/core/src/external_workspace.rs`, `crates/core/src/vault/storage/oxcrypt.rs` | new/modified | Spelling data `-text`; logical Windows separators; writable-handle sync |
| `README.md` | modified | Download/install steps per platform, macOS quarantine command and checksum checks |
| `docs/release/cross-platform-packaging.md` | modified | The three native packages and the no-`v` tag |
| `docs/adr/0278…0283`, `docs/adr/0221-…`, `docs/adr/README.md`, `CHANGELOG.md` | new/modified | Decisions, amendment and user-visible log |
| `docs/working/inkvault-iteration-119-worklog.md` | new | Iteration memory |
| `scripts/source-audit.sh` | modified | Version/release guards plus iteration-119 notice, plan and guard guards |

## Key decisions

- The patch number **is** the iteration, and both the build and the scripts refuse a mismatch; a
  release keeps the same spelling, so a tag and a binary cannot disagree. ADR-0278.
- A plan that leaves the active slot is stored, not restarted: the immutable plan and chunk index
  survive, the worker is stopped, and returning restores it paused. One worker means one audible
  plan by construction. ADR-0281.
- The file-change guard is UI-level and comes after the lock and no-op checks. That ordering is why
  a locked tab never shows a modal it cannot honour and why re-clicking the current row is still a
  no-op. ADR-0281.
- Transform notices are host chrome; a guest's summary is a diagnostic string, never a UI sentence.
  ADR-0280.
- The release body is the CHANGELOG section, checked before `gh release create`; the tag has no `v`
  because the version already ends in the iteration. ADR-0279.
- Dependency advisories are not deleted from the gate. The pinned lines are named, the compatible
  fixes are taken, and every accepted risk has an owner and a removal path. ADR-0282.

## Verification

| Command | Result | Reason or details |
|---|---|---|
| `just check-compile` | passed | workspace, all targets |
| `just test` | passed | 1447 passed, 0 failed, 2 ignored (913 app, 275 core lib + 172 core integration, 36 cleanup, 50 search-index, 1 plugin-runtime) |
| `just clippy` | passed | `-D warnings`; only the pre-existing `block 0.1.6` future-incompat note |
| `just fmt-check` | passed | after the final edits |
| `just audit-source` | passed | `SUMMARY: PASS=1031 FAIL=0 TOTAL=22000ms` |
| `scripts/i18n_catalog.py --check --coverage` | passed | every catalog covers all 1012 message ids |
| `scripts/project_version.py --check` | passed | `0.1.119 (release 0.1.119, iteration 119)` |
| `scripts/release_notes.py --iteration 119 --check` | passed | body valid; 2665 bytes at publish |
| `cargo deny check` | passed | `advisories ok, bans ok, licenses ok, sources ok` |
| `cargo test --manifest-path plugins/markdown-cleanup/Cargo.toml --locked` | passed | the sample lock now names `inkvault-markdown-cleanup` 0.1.119 |
| GitHub Actions `ci.yml` | passed | [run 47409835522](https://github.com/vrubzov1957/inkvault_obsidian1/actions/runs/47409835522) on `bc3d848`: policy, plugin components and the macOS/Windows/Linux test matrix all green |
| GitHub Actions `release.yml` | passed | [run 47424679879](https://github.com/vrubzov1957/inkvault_obsidian1/actions/runs/47424679879): gates, macOS arm64, Windows x86_64 and Linux x86_64 all green, then tag and publish |
| Published release | passed | `0.1.119` at `cda0df9` (the built commit), with the CHANGELOG body and 9 assets (dmg, zip and tarball plus checksums and `INSTALL.txt`) |
| live visual/pointer pass | not run | the reader's running app and vault were left untouched |

**Pre-existing errors** (present in the base tree, not introduced here):
- The `policy` job's `cargo deny check` had never passed: `deny.toml` predates the plugin platform
  and the 2026-12 advisory batch (see ADR-0282). The first run of the iteration failed it, and the
  iteration made it green.
- The `plugin-components` job failed because `plugins/markdown-cleanup/Cargo.lock` still named
  `inkvault-markdown-cleanup` at `0.1.0`; the version bump made `--locked` refuse the graph. The lock
  was regenerated in the iteration.
- The first Windows release job failed inside `rustup`: `package_windows.sh` used the pinned
  toolchain's absolute `cargo` but left `rustc` to the PATH shim, so build scripts that call `rustc`
  by name resolved the runner's default channel and two of them started rustup installs at once.
  The script now exports the resolved `rustc` and puts its directory first, as
  `cargo_toolchain.sh --run` already did.
- The second Windows release job then failed in `openssl-src`: Git for Windows ships a stripped
  `perl` that cannot run OpenSSL's `Configure`. The workflow probes for the module OpenSSL needs,
  installs Strawberry Perl only when the probe fails, and `package_windows.sh` builds through
  `cargo_toolchain.sh --run`, which runs the same check for a developer.
- The macOS CI job failed two `NSSpellChecker` tests because that runner's spell service flags
  nothing, not even a known typo; the same tests pass on a developer Mac. Both tests now skip only
  when `CI` is set and a probe scan is empty, and print why, so a real regression on a machine with
  a working service still fails.
- The first macOS release package (ad-hoc, because no certificate is configured) died in
  `notarytool` with empty credentials: GitHub renders an unset secret as an empty string, and
  `cargo-packager` starts notarization when the variables exist rather than when they are non-empty.
  `package_macos.sh` now unsets the empty credential variables, so "not configured" means the same
  thing locally and in CI.
- The Windows CI job found four tests that encoded Unix assumptions: two git `PATH` tests hard-coded
  `:` as the separator, the inline-image temp directory embedded a test name containing `:`, the
  version test split `Cargo.toml` on LF only (a Windows checkout is CRLF), and the system
  spellcheck test expected a working spell service. The tests now use the host separator, sanitize
  the temporary label, normalise line endings, and skip the spell probe under `CI` only when an
  empty probe shows the service is absent.
- A second Windows CI run failed 32 spelling tests because `core.autocrlf` rewrote the bundled
  Hunspell `.dic`/`.aff` files and their embedded checksums rejected the bytes. That would also
  break spellchecking in the shipped Windows package, so `.gitattributes` marks the whole
  `crates/core/data/spelling` directory `-text` (the licence texts are checksummed too); neither is
  normalised at checkout.
- The same run showed `SyncIncomplete` for every encrypted-vault create: the provider flushed a
  just-written file through a read-only handle, and Windows refuses `FlushFileBuffers` there. The
  file is now opened for writing before `sync_all`, which the existing
  `cryptomator_provider` integration test covers on Windows.
- The macOS package then failed verification because `spctl` rejects an ad-hoc build by design. The
  workflow now distinguishes an ad-hoc signature (expected rejection, reported) from a Developer ID
  build (must pass), so an unsigned release can still be verified without pretending Gatekeeper
  accepted it.
- The publish job could not resolve `actions/download-artifact@v7.0.1` (no such release). It was
  moved to `v8.0.2`, the current major Dependabot already points at; the other Actions pins exist.
- The publish command itself was missing the `create` subcommand (`args=(release …)`), a latent
  error from the workflow's first version that no run had reached. After adding it, the first
  positional was still the asset glob, so `gh` named the release and tag after
  `release/INSTALL.txt`; that throwaway release was deleted and the command now passes `"$TAG"`
  explicitly. A source guard pins the tag position so it cannot regress.
- The first successful publish tagged `main` (iteration 118) because `gh release create` defaults
  its target to the default branch. The release was deleted and the command now passes
  `--target "$GITHUB_SHA"`, so the tag names the commit that was actually built; the guard pins it
  too.
- A third Windows CI run found that `Utf8PathBuf::from_path_buf` keeps the host separator, so a scan
  on Windows produced `notes\daily.md` and every backend rejected it as `InvalidPath`; nested notes
  could not be loaded. `VaultRoot::relative_utf8`, the scan and the external workspace now share
  `normalized_relative`, which replaces the separator on Windows and leaves a literal backslash
  alone on Unix.

**Fixed errors and their regression tests** (failed before the fix):
- `a_suspended_plan_round_trips_without_playing` covers a plan leaving and re-entering the active
  slot paused at the same chunk; `restoring_past_the_last_segment_is_refused` covers the stale index.
- The tab-marker test now asserts a stored plan keeps a muted speaker while another note is playing.
- Source guards `PY119A`–`PY119D` pin the host notice, the plan store, the v-less release and the
  patch-is-iteration rule.

## Commands

```bash
# gates
just check-compile
just test
just clippy
just fmt-check
just audit-source
cargo deny check
bash scripts/run-python.sh scripts/i18n_catalog.py --check --coverage
bash scripts/run-python.sh scripts/project_version.py --check
bash scripts/run-python.sh scripts/release_notes.py --iteration 119 --check

# plugin sample graph
bash scripts/cargo_toolchain.sh --run test --manifest-path plugins/markdown-cleanup/Cargo.toml --locked

# GitHub Actions
gh workflow run ci.yml --ref iteration-119
gh workflow run release.yml --ref iteration-119
```

**Manual verification:**
1. In the Russian UI, run Markdown Cleanup and apply a plan: the notice is one Russian sentence with
   the edit count; no English guest summary and no “one Undo step”. The preview title is Russian.
2. Start Read Aloud in note A, switch to note B and start B. A's tab keeps a muted speaker; returning
   to A shows its paused plan at the same chunk, and Play continues from there.
3. With a plan in A, click another file while A's tab is active: the modal names A and the target.
   Cancel keeps both; “Change file” navigates and removes A's plan.
4. Lock A's tab and click another file: no modal, only the lock notice (same for back/forward).
5. While B is playing and another tab is in front, press the status-bar speaker: it opens B and the
   player.
6. Write `($\sum |I + iQ|^2$)` in a note: both parentheses are fully visible and the formula is
   typeset between them. Write ` $\sum$ ` with spaces: the LaTeX fringe stays covered.
7. Settings → About shows `0.1.119` once, with no separate “iteration 119”.
8. Dispatch Release for `0.1.119`: the tag is `0.1.119` (no `v`), the release body is the CHANGELOG
   section, and the assets are the macOS dmg/zip, the Windows zip and the Linux tarball with
   checksums.

## Not done and limitations

| Item | Reason | Evidence |
|---|---|---|
| Live window/pointer verification of items 1–3 | No second GUI session was launched against the reader's running app | manual steps above |
| macOS system-spellcheck tests on the CI runner | The runner's spell service returns no misspellings; the tests skip under `CI` only after an empty probe, and run on a developer Mac | the two test helpers in `platform/macos*.rs` |
| macOS signing/notarization | No certificate secret is configured, so the shipped `.dmg`/`.zip` are ad-hoc signed and Gatekeeper asks for “Open”; the workflow reports that rejection without failing | `release.yml` “Import the Developer ID certificate” and “Verify the artifacts” |
| Removing the accepted dependency advisories | They belong to pinned runtime/crypto generations whose migrations are their own iterations | ADR-0282 |

## Notes for the next iteration

- A `wasmtime` generation migration is the largest remaining advisory item; the 2026-12 batch names
  the exact fixes, and the runtime is already isolated behind `inkvault-plugin-runtime`.
- The same applies to `jsonwebtoken` 10.2.0 (`rsa`, `crypto-bigint`, `curve25519-dalek`) and the
  SQLCipher 4.19 line; both pins were deliberate and should move together with their callers.
- If a future note needs a different chunk, the stored plan is deliberately immutable; the guard
  drops it rather than rewriting it, which keeps a resume from speaking stale text.
