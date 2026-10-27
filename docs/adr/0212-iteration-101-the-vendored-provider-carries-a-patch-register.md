# ADR-0212: The vendored provider carries a patch register

- Status: Accepted
- Date: 2026-10-28
- Scope: iteration 101

## Context

`vendor/oxcrypt-core` is a path dependency excluded from the workspace (ADR-0204), consumed with
`default-features = false`. Iteration 100 left two `dead_code` warnings behind: `ValidatedPassword`'s
`master_key` field and its accessor are read only by `VaultOperationsAsync::from_validated`, and that
module is behind `#[cfg(feature = "async")]`. In InkVault's build the consumer is compiled out, so
rustc reports both on every `just check`.

`UPSTREAM.md` already recorded the three local changes as prose. Prose is a register a human can
follow and a machine cannot check, so a rebase that dropped a patch would be discovered by a reader
of the diff rather than by the audit.

## Decision

Two halves, one answer:

* every local change carries an `INKVAULT-PATCH(<n>)` marker in the file it lives in — a comment, on
  the line or above the item;
* `UPSTREAM.md` carries the register as a table: the number, the site, the marker, and what the change
  does and why it cannot be upstreamed. A change that is a copied file rather than an edit (`LICENSE`)
  has a row and no marker, and the row says so.

The audit guard *the vendored provider patch register matches the markers in its files* reads both:
every registered marker must be present in the file the row names, and every marker found under
`vendor/` must have a row. A patch without a row fails, and a row without its patch fails.

The dead-code silence itself is `#[cfg_attr(not(feature = "async"), allow(dead_code))]` — conditional
on the configuration that drops the consumer, never a bare `#[allow(dead_code)]`. The guard pins the
conditional form and rejects the bare one, because a bare attribute would also hide the warning in the
async build, where a genuinely unused key would be a real finding.

## Consequences

`just check` is quiet for `oxcrypt-core`, and a future rebase that loses a patch fails the audit with
the file name and the patch number instead of surfacing as a warning nobody reads.

The register is also the rebase recipe: read the table top to bottom, restore each site, and the
markers come back with it.

Upstream's own lints stay off (the `Cargo.toml` row), so nothing here promises that third-party
research code is warning-free — only that InkVault's build of it is.

Pinned by the audit guard *Iteration 101 the vendored provider patch register matches the markers in
its files*.
