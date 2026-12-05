# ADR-0282 — iteration 119: the dependency policy names its accepted risks

**Status:** accepted · **Date:** 2026-12-04

## Context

The `policy` job in CI runs `cargo deny check`, and the release workflow used the same command as a
gate. The `deny.toml` in the tree was written before `gpui-pre`, `wasmtime` and the vendored
Cryptomator provider joined the graph, and the job has been manual-only, so the drift was never
exercised. Its first real run failed on five different kinds of finding:

- three permissive licences the allow list did not name (`CC0-1.0` on `hexf-parse` and `notify`,
  `blessing` and `WTFPL` on the vendored SQLCipher build), and the workspace's own
  `LicenseRef-Proprietary`;
- wildcard edges from the internal path dependencies, which carried no version;
- two yanked crates that had a newer compatible release (`async-executor`, `pin-project-lite`);
- a stack overflow in `url` 2.5.8, fixed in 2.5.9;
- the 2026-12 advisory batch for `wasmtime` 48.0.8, `jsonwebtoken` 10.2.0's `rsa`/
  `crypto-bigint`/`curve25519-dalek` chain, and `sqlcipher-src`, plus unmaintained transitive crates
  (all through the pinned GPUI, runtime and SQLCipher lines).

Fixing the last group means a runtime-generation or crypto-stack migration, which is its own
iteration: `wasmtime` 48 is pinned as a generation (see `Cargo.toml`), and `jsonwebtoken` /
`rusqlite` are pinned exactly because their APIs and threat models are part of the design.

## Decision

The policy is made explicit and the release gate can run it:

1. Compatible updates are taken where they exist: `url` 2.5.9, `async-executor` 1.14.1 and
   `pin-project-lite` 0.2.19.
2. Internal path dependencies carry their version, so `wildcards = "deny"` keeps its meaning for
   the crates.io graph instead of firing on every workspace edge.
3. The allow list names the permissive licences actually in the graph, including
   `LicenseRef-Proprietary` for the five workspace crates.
4. Unmaintained advisories stay in scope (`unmaintained = "all"`) and the known set is ignored
   one id at a time with the dependency that owns it.
5. Vulnerability ignores are allowed only when the owning dependency is pinned exactly and no
   fixed release exists inside that line. Every ignore names the owner and the migration that will
   remove it:
   - `wasmtime` / `wasmtime-wasi` 48.0.8 — the 2026-12 abort/DoS batch, fixed in the next runtime
     generation. Plugins are untrusted; these cannot disclose host memory.
   - `jsonwebtoken` 10.2.0 — `rsa`, `crypto-bigint`, `curve25519-dalek`; the JWT stack migration owns
     the fix.
   - `rusqlite` 0.41.0 / `sqlcipher-src` — the SQLCipher 4.19 line has no patched release.
6. A future finding is not covered by these ids: a new advisory fails the gate until someone
   decides about it.

## Consequences

- `cargo deny check` is green on the base graph: `advisories ok, bans ok, licenses ok, sources ok`.
  The release workflow's `gates` job now runs a check that actually passes and can guard a release.
- The accepted risks are visible in `deny.toml` with reasons, rather than hidden by deleting the
  job. The migration work that removes them is named, not forgotten.
- `publish = false` was not added: the workspace crates are proprietary by their license metadata,
  and the explicit allowance records that fact without changing how Cargo would publish them.

## Amendment — iteration 120, 2026-12-05

The 48 line did receive a compatible patched release: `wasmtime` / `wasmtime-wasi` `48.0.11` fixes
the December 2026 component/Cranelift batch and the earlier 48.0.9/48.0.10 advisories. The workspace
moved to `48.0.11` through the pinned toolchain, and the wasmtime ignore group left `deny.toml`
because the patch fixes it. No runtime-generation migration was needed, and the policy in this ADR
is unchanged.
