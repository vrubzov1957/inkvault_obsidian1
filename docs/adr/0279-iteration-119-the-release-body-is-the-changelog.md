# ADR-0279: the release pipeline publishes the CHANGELOG section and a `v`-less tag

**Status:** accepted
**Date:** 2026-12-04
**Iteration:** 119 (item 3)
**Extends:** ADR-0223 (one manual release pipeline)

## Context

The manual release workflow already prepared the manifest version, ran platform gates and built
macOS, Windows and Linux on native runners. Two parts did not match the reader's request: the tag was
`v<version>` even though the release is `0.1.119`, and the release body was GitHub's
`--generate-notes` commit list, which is not a description of the release. Linux had never actually
been exercised in this environment, so its green state was an assumption.

## Decision

**The tag is the version, and the release body is the iteration's CHANGELOG section.**

- `prepare` still derives everything from `Cargo.toml` through `scripts/project_version.py` and still
  refuses a tag that disagrees or already exists, but the tag is `"${VERSION}"` — `0.1.119`, never
  `v0.1.119`.
- A new `scripts/release_notes.py` extracts the `## Iteration <N>` section from `CHANGELOG.md` and
  appends a short portable-download footer. `publish` writes it to `release-notes.md`, validates it
  with `--check`, and passes `--notes-file` to `gh release create`. A missing or empty section fails
  the release instead of publishing an empty description.
- The platform matrix stays three native packages: macOS arm64 (signed and notarized when secrets are
  configured, ad-hoc otherwise), Windows x86_64, Linux x86_64. The workflow and the packaging guide
  state that three packages are the deliberate first target; per-architecture archives are a later
  matrix expansion, not a hidden claim.
- `gates` runs on Ubuntu and therefore runs the Linux tests, clippy and release build before any
  artifact is uploaded. The Linux publish job builds the portable `.tar.gz`.
- The release stays `workflow_dispatch` only. No push, tag or schedule trigger can publish.

## Consequences

- A release body is reviewable in the repository before the button is pressed, and it names the same
  ADRs and reader-visible changes as the CHANGELOG.
- Tags sort as versions without a `v` modifier; installers that take a tag input are unaffected.
- The three-package matrix is explicit. Adding Windows/Linux arm64 or macOS x86_64 is a new matrix
  entry and must update the packaging guide and the report rather than silently changing asset names.
- The Linux path is proven by the workflow run recorded in the iteration report, not by a local
  cross-compile on macOS.
