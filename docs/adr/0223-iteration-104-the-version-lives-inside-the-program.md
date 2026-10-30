# ADR-0223: The version lives inside the program, and one manual workflow ships every platform

- Status: Accepted
- Date: 2026-10-30
- Scope: iteration 104, items 2a–2e and 3

## Context

The version readout was in the status bar. The reader rejected that placement: the status bar is a
place for the document and the view, not for a build's identity, and a version that is always on
screen is a version nobody can find when they actually want it. The request was to move it *into*
the program — a proper About surface, reached the way every desktop application is asked.

At the same time the release path was macOS-only (`release-macos.yml`) and the version was stamped
into artifact names by three separate scripts. Linux had a portable package in the *manual packages*
workflow but was not a first-class part of a release, and the repository had no single button that
produced the same artifacts a release would, for every platform, without tagging anything.

## Decision

**About is one renderer with two entries.** `crates/app/src/ui/window/about.rs` owns
`about_facts()`, `about_card()` and the heading; the Settings → About section and the small
standalone window opened by the macOS application menu's **About InkVault** both paint those. The two
entries can therefore never disagree about which build is running. The application menu's first item
is the native `About InkVault`, and `WorkspaceWindow::open_about_window` opens a small window beside
the vault rather than replacing it.

**Every fact on the panel is a compile-time fact.** `crates/app/build.rs` emits the joined version, the
iteration, Cargo's `PROFILE`, the target triple and `INKVAULT_BUILD_COMMIT` (first twelve
alphanumerics of the commit the release workflow passes in, `unknown` otherwise). `version.rs`
re-exports them as `BuildInfo`, and the panel also reads the enabled Cargo features. Nothing on About
reads a vault, a setting or the clock, so two runs of one binary cannot print two answers.

**The status bar no longer carries the version.** The readout and the Settings → General row are
gone; a test and the audit guard *the version and the iteration are configuration and every path
reads them* now assert that `status-version` does not come back.

**One manual release workflow is the release path, and the platform-specific one is deprecated.**
`.github/workflows/release.yml`
(`workflow_dispatch`) reads `scripts/project_version.py`, refuses a requested tag that disagrees with
the manifest, refuses a tag that already exists, runs the same gates a pull request runs (fmt, clippy,
tests, `cargo deny`), builds macOS, Windows and Linux on their native runners in parallel, and only
then creates `v<version>` and a GitHub Release. The macOS job keeps the existing signing and
notarization rules: a build with credentials is notarized, a build without them is ad-hoc signed and
says so. The Linux job builds the release binary and the portable archive with the same native
dependency list the other Linux jobs use. Every uploaded artifact's name carries the version.

**Linux is a build path, not a footnote.** The portable archive is produced by
`scripts/package_portable.py --platform linux` in the release workflow, has its own artifact name,
and is included in the published release. There is no autostart, no service and no daemon: the
archive is a binary, a desktop entry and an install script, exactly as the packaging document says.

## Consequences

- `release-macos.yml` is superseded by the unified workflow. It is kept in the tree until the first
  unified release is run, because deleting the only proven path before its replacement has produced a
  release would be an untested change to the one operation that cannot be repeated.
- A version bump is still one line of TOML plus a commit and the button; nothing in the workflow
  spells a number.
- The Linux GUI has not been exercised on a Linux host in this iteration. The job compiles and packs
  the binary on a native runner, and the documentation says plainly what that does and does not
  prove.
- About is only as honest as the build script. A local build reports `unknown` for the commit rather
  than inventing one, and the profile/target rows come from Cargo's own environment.
