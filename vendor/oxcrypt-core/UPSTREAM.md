# Vendored `oxcrypt-core`

Everything the handbook (§1.2 and §18.2) requires recorded in one place: where this snapshot came
from, what it is, what InkVault changed in it, and how to take a newer upstream without losing
those changes.

## Provenance

| | |
|---|---|
| Upstream | <https://github.com/agucova/oxcrypt> |
| Commit | `50e49e88244992ede0ca15718a0dc5010381c612` — *fix(core): record the lock metrics the report displays* |
| Vendored subtree | upstream `crates/oxcrypt-core/` → `vendor/oxcrypt-core/` |
| License | MPL-2.0 (`vendor/oxcrypt-core/LICENSE`, copied from the upstream repository root) |
| Version | `0.3.0` |
| SHA-256 of the source archive | `a7a37f985b34b73340107554b73e379c6227f99c350e13050c83c55a419769e4` (`git archive 50e49e88244992ede0ca15718a0dc5010381c612 crates/oxcrypt-core \| shasum -a 256`) |

How the commit was pinned: the snapshot was diffed against every recent upstream revision until it
matched exactly. `crates/oxcrypt-core` is byte-identical from `50e49e88244992ede0ca15718a0dc5010381c612`
through `916864f66184dae6f97b0e97e02b879144fcfed6` (the `HEAD` at the time of vendoring), so the
recorded commit is the earliest revision whose subtree is this snapshot; the later commits touched
other crates (`oxcrypt-fuse`, `oxcrypt-webdav`). Verified on 2026-10-27 with
`git ls-remote` and a per-commit `diff -rq` of the extracted subtree against `vendor/oxcrypt-core`.

## How InkVault consumes it

- A **path dependency** from the workspace manifest (`oxcrypt-core = { path = "vendor/oxcrypt-core", default-features = false }`), never a branch or an unpinned registry version.
- `default-features = false`, so the `async` feature (and with it Tokio) is **not** enabled: the adapter in `crates/core/src/vault/storage/oxcrypt.rs` uses the synchronous API only, as handbook §1.2 requires.
- The crate is listed in the workspace's `exclude`, so it is not a workspace member. Its own benches and integration tests are written against upstream's `test_vault/` fixture vault, which is *not* part of this snapshot; leaving them out of `--workspace` keeps `just check` honest instead of compiling fixtures that do not exist here.
- `oxcrypt_core` is imported by exactly one file in this repository: `crates/core/src/vault/storage/oxcrypt.rs`. The rest of the app only ever sees the `VaultStorage` contract.

## Local changes

MPL-2.0 is file-level: these edits stay under MPL-2.0, and InkVault's own adapter remains outside
it.

1. **`Cargo.toml`** — the workspace-inherited keys are spelled out so the crate builds outside
   upstream's workspace: `edition = "2024"`, `rust-version = "1.98.0"`, `license = "MPL-2.0"`,
   `repository = "https://github.com/agucova/oxcrypt"`, `thiserror = "2"`, `tracing = "0.1"`;
   upstream's `[lints] workspace = true` section is dropped (InkVault's lint policy is for its own
   crates, and `-D warnings` on third-party research code would be a promise we do not keep).
2. **`src/vault/master_key.rs`** — `is_fast_kdf_enabled()` now returns `false` unconditionally.
   Upstream read `OXCRYPT_FAST_KDF` from the environment, which let a variable weaken a vault
   created by the packaged application; handbook §4.2 and §15.4 forbid that. The
   `FAST_SCRYPT_COST_PARAM_LOG2` constant is kept so a future test-only feature gate can reach it,
   but no release path reads the environment any more.
3. **`LICENSE`** — copied from the upstream repository root; the crate directory carries no license
   file of its own.

No other file differs from upstream. Re-check that at any time with:

```sh
git clone https://github.com/agucova/oxcrypt /tmp/oxcrypt
cd /tmp/oxcrypt && git archive 50e49e88244992ede0ca15718a0dc5010381c612 crates/oxcrypt-core | tar -x -C /tmp/oxcrypt-probe
diff -rq /tmp/oxcrypt-probe/crates/oxcrypt-core <path-to-this-repo>/vendor/oxcrypt-core
```

Expected differences: the three items above, plus upstream files that are not vendored (`benches/`
and `tests/` sources are vendored, their `test_vault/` fixture is not).

## Rebasing onto a newer upstream

A rebase is its own change, never mixed into product or UI work (handbook §18.2):

1. Clone upstream and pick the commit; record its 40-character SHA and the archive hash here first.
2. Extract `crates/oxcrypt-core/` over `vendor/oxcrypt-core/`, then re-apply the three local changes
   above (they are small and listed in that order).
3. Run `just check`, `just audit-encrypted-vault` and `just test-cryptomator-provider`; the
   provider's create/reopen/wrong-password tests are the compatibility gate.
4. If a rebase needs a patch beyond privacy, KDF, durability, API surface or a bug fix, the gate in
   handbook §1.3 has failed — stop and record an ADR rather than growing the patch list.

## Not proven here

Handbook §1.3 and §15.2 remain open and are not claimed by this snapshot: two-way
interoperability with the official Cryptomator client (official `SIV_GCM`/`SIV_CTRMAC` fixtures,
create-here/open-there, password change performed by the official client) has not been run, and
this vendored tree carries no official-client fixtures. Do not describe the provider as
release-approved until that suite exists and passes on the target platforms.
