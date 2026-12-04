# ADR-0278: the patch number is the iteration, and the version has no suffix

**Status:** accepted
**Date:** 2026-12-04
**Iteration:** 119
**Amends:** ADR-0221 (the version and the iteration are configuration)

## Context

ADR-0221 made `Cargo.toml` the only place the version and iteration are written, and joined them as
`<release>-<iteration>` for development builds (`0.1.0-118`). The reader asked for the last number to
be the iteration itself (`0.1.118`), and for the release to be `0.1.119` with no `v` prefix. The join
also produced two spellings of the same build: `0.1.0-118` in the binary and `0.1.0` in
`packager.json`, kept together only by a drift check.

## Decision

**`[workspace.package] version` carries the iteration in its patch component, and the build injects
it unchanged.**

```toml
[workspace.package]
version = "0.1.119"

[workspace.metadata.inkvault]
iteration = 119
```

- `build.rs` hands `CARGO_PKG_VERSION` to the compiler as `INKVAULT_VERSION`; there is no suffix and
  no second half.
- A positive `iteration` must equal the patch component, or the build fails with a message naming
  both numbers. `iteration = 0` is a release and accepts any version, so a future `0.2.0` is not
  forced to invent an iteration.
- A negative or non-integer iteration fails the build instead of being silently treated as a release.
- `scripts/project_version.py` returns the manifest version unchanged and enforces the same
  patch/iteration agreement. `packager.json` carries the same version, so the bundled `.app`, the
  binary and the tag are one string.
- The About panel prints the version once; it no longer appends “iteration N” to a number that
  already ends in N.
- The release tag is `<version>` (`0.1.119`), without a `v` prefix.

## Consequences

- Bumping an iteration edits two lines that must agree; both the Rust build script and the Python
  resolver refuse drift, and the source audit checks the agreement.
- The Windows `VERSIONINFO` still carries the iteration as its fourth component, because Explorer
  asks for four numbers; the displayed product version is the manifest version.
- History keeps `<release>-<iteration>`: ADR-0221 and the iteration reports are not rewritten.
- A release tree keeps the same spelling; there is no "release mode" that changes the number.
