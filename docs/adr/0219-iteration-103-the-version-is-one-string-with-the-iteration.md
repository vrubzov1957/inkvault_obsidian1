# ADR-0219: The version is one string, and the development channel appends the iteration

- Status: Accepted
- Date: 2026-10-30
- Scope: iteration 103, item 3

## Context

Nothing in the running application named its own version. `Cargo.toml` carried `0.1.0`,
`packager.json` carried `0.1.0` again, and a bug report from the development channel could not say
which build it came from — which is precisely the moment when telling two builds apart matters
most.

The reader asked for one place, duplicates tolerated only where they cannot be avoided, and for a
version that ends with the current iteration while the project is in development: `0.1.0-103`.

## Decision

**One module, `crates/app/src/version.rs`, with two inputs and one answer.**

- `SEMVER` is `env!("CARGO_PKG_VERSION")`. Cargo resolves it from the **workspace** `version` in the
  root `Cargo.toml`, which every crate inherits (`version.workspace = true`), so the release number
  exists once in the source and nowhere else.
- `ITERATION` is a `u32` constant in that module. A constant rather than manifest metadata because
  a build script would have to parse the manifest to find it, and a parse that can silently fail is
  a worse single source of truth than a number a reader can see.
- `version()` joins them: `0.1.0-103`, or plain `0.1.0` when `ITERATION` is zero. Zero is the
  convention for "this is a release", and it is the only branch in the function.

**The one unavoidable duplicate is checked, not trusted.** `packager.json` is read by the bundler,
which cannot interpolate anything, so its `"version"` stays a literal. A test compares it with
`SEMVER` and fails on a drift — a red test rather than a silently mislabelled `.app`.

**The status bar shows it.** The readouts strip ends with `v0.1.0-103`, so a screenshot is a bug
report that names its build without anyone having to ask.

## Consequences

- The release number is written once. Bumping a release is one edit in the workspace manifest, plus
  the one literal in `packager.json` that the test watches.
- Landing an iteration is one edit to `ITERATION` in the same commit as the work, so the binary and
  the report that describes it always agree.
- A build from a checkout says `0.1.0-103` everywhere it is asked, including the About panel and the
  status bar, because both call `version()`.
- Pinned by `version::tests`: the suffix shape, the release-mode branch by construction (`ITERATION`
  is the only input), and `packager.json` agreeing with the workspace version.
