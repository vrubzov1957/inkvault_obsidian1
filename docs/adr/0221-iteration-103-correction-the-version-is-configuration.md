# ADR-0221: Correction — the version and the iteration are configuration, and every path reads them

- Status: Accepted
- Date: 2026-10-30
- Scope: iteration 103, item 3 (correction of ADR-0219)
- Amended by: ADR-0278 (iteration 119) — the patch number is now the iteration (`0.1.119`), the
  version has no `-<iteration>` suffix, and the release tag has no `v` prefix. The configuration
  principle and the single-resolver rule below still hold; the join described here is historical.
- Supersedes: ADR-0219 ("the version is one string, and the development channel appends the
  iteration"), whose decision clause read: "**One module, `crates/app/src/version.rs`, with two
  inputs and one answer.** … `ITERATION` is a `u32` constant in that module. A constant rather than
  manifest metadata because a build script would have to parse the manifest to find it, and a parse
  that can silently fail is a worse single source of truth than a number a reader can see."

## Context

ADR-0219 was accepted and executed inside iteration 103: `crates/app/src/version.rs` carried
`SEMVER` and a `u32` constant `ITERATION = 103`, and `version()` joined them for the status bar.
The reader rejected the placement in the same iteration, and the objection is structural rather
than aesthetic:

*"где-то в конф файшах должны указываться версия и итерация а не в раст коде, и должно
использоваться при dev и особенно при запуске package рецептов и скриптов"* — the version and the
iteration belong in configuration files, not in Rust source, and must be used by dev runs and
especially by the package recipes and scripts.

A number in `.rs` is unreadable to every consumer that is not the compiler. So the packaging path
had to be told the same number a second and third time: `packager.json` carried `0.1.0`,
`scripts/package_portable.py` re-parsed `[workspace.package]` with its own regex, and
`scripts/packager_config.py` kept a third copy of that regex. That is exactly the duplication
ADR-0219 set out to remove — moved from the app into the scripts rather than deleted, and worse,
because the iteration never reached the scripts at all: a `.dmg` was named `0.1.0` while the binary
inside it said `0.1.0-103`.

## Decision

**`Cargo.toml` holds both numbers, and it is the only place either is written.**

```toml
[workspace.package]
version = "0.1.0"

[workspace.metadata.inkvault]
iteration = 103
```

`version` is Cargo's own workspace key, so every crate already inherits it (`version.workspace =
true`). `iteration` lives under `[workspace.metadata.inkvault]`, a table Cargo parses and ignores,
which makes it configuration a tool can read rather than a comment a human has to keep honest.

**The binary reads them through its build script.** `crates/app/build.rs` parses the `iteration` key
(line-oriented, table-bounded, no TOML dependency), joins it with `CARGO_PKG_VERSION`, and hands
**one** string to the compiler as `INKVAULT_VERSION`. `crates/app/src/version.rs` re-exports it and
spells nothing. Exactly one environment variable is emitted: the two halves are not exported
separately, because an exported constant nothing reads is dead code with a `pub` in front of it —
which is precisely what the compiler reported for `RELEASE` and `ITERATION` once the status bar
started showing the joined string.

**The scripts read them through one resolver.** `scripts/project_version.py` answers `release()`,
`iteration()` and `version()` from the same two keys. `scripts/packager_config.py` and
`scripts/package_portable.py` import it instead of parsing the manifest themselves, so the number a
package is named with, the number `packager.json` is checked against, and the number in the status
bar cannot disagree. The Justfile asks the same resolver: `just version` prints it, `just
version-check` runs the drift check, and `just dev` prints it before the editor starts, so a dev run
and a package run can prove they are the same build.

**Only a positive iteration names a build.** `0`, a negative value and an absent key are all "this
is a release": the suffix is dropped and the binary reports the release alone. A value that is not an
integer warns (`cargo:warning`) and builds as a release. The rule is enforced in the one place that
performs the join, guarded by `> 0`, because the alternative — appending whatever is there — ships
`0.1.0-` or `0.1.0--1`: a version with a hole in it, carried by the status bar, the `.dmg` name and
the Windows `VERSIONINFO` alike.

## Consequences

- Bumping an iteration is one line of TOML, and every consumer follows: the binary, `just version`,
  the package artifact names, the `packager.json` drift check and the Windows file properties, where
  the iteration is the fourth `VERSIONINFO` component.
- A release tree deletes the key. Nothing panics, nothing needs a placeholder, and no suffix
  appears — the case the reader asked for explicitly.
- `packager.json` keeps a copy of the **release** alone. It is the one copy that cannot be derived:
  cargo-packager reads the file from disk and cannot interpolate, and it receives the full
  `release-iteration` from `packager_config.py` at package time, so a committed file naming the
  iteration would be wrong between the edit and the package.
- The build script parses one integer out of a TOML file by hand. That is the price of not adding a
  TOML dependency to a build script, and it is bounded: the table ends at the next `[` header, and a
  key in a different table cannot be mistaken for this one. Both parsers — Rust and Python — are
  pinned to the same two constants and are checked against each other by the audit guard *the
  version and the iteration are configuration and every path reads them*.
- The guard from ADR-0219 that pinned `pub const ITERATION: u32 = 103;` is replaced by one that
  fails if either number reappears in Rust source, if a packaging script grows its own parser, or if
  the join loses its `> 0` guard.
