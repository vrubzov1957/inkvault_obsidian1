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

Every change below carries a marker in the file it lives in — `INKVAULT-PATCH(<n>)`, in a comment —
and this table is the register of those markers. The audit guard *the vendored provider's patch
register matches the markers in its files* reads both and fails when they disagree, so a rebase
cannot silently drop a patch and a new patch cannot be added without a line here. The table is what
a rebase re-applies: read it top to bottom, restore each site, then run the checks at the end of
this file.

| n | Site | Marker in the file | What it does, and why it cannot be upstreamed |
|---|---|---|---|
| 1 | `Cargo.toml` | `INKVAULT-PATCH(1)` on `edition` and `rust-version` | Spells out the workspace-inherited keys (`edition`, `rust-version`, `license`, `repository`, `thiserror`, `tracing`) so the crate builds outside upstream's workspace, and drops `[lints] workspace = true`. Upstream's lint policy is not InkVault's, and `-D warnings` on third-party research code is a promise we would not keep. |
| 2 | `src/vault/master_key.rs` | `INKVAULT-PATCH(2)` above `is_fast_kdf_enabled` | `is_fast_kdf_enabled()` returns `false` unconditionally. Upstream read `OXCRYPT_FAST_KDF` from the environment, which let a variable weaken a vault created by the packaged application; handbook §4.2 and §15.4 forbid that. `FAST_SCRYPT_COST_PARAM_LOG2` stays for a future test-only feature gate. |
| 3 | `LICENSE` | — (a copied file carries no comment) | Copied from the upstream repository root, because the crate directory has no license file of its own. |
| 4 | `src/vault/password.rs` | `INKVAULT-PATCH(4)` on `ValidatedPassword::master_key` and on the accessor of the same name | `#[cfg_attr(not(feature = "async"), allow(dead_code))]` on both. The field and its accessor are read only by `VaultOperationsAsync::from_validated`, a module behind `#[cfg(feature = "async")]`; InkVault builds this crate with `default-features = false`, so rustc reported both as dead code on every `just check`. The attribute is conditional so the async build still warns if upstream stops reading the key. **Do not** replace it with a bare `#[allow(dead_code)]`. |

No other file differs from upstream. Re-check that at any time with:

```sh
git clone https://github.com/agucova/oxcrypt /tmp/oxcrypt
cd /tmp/oxcrypt && git archive 50e49e88244992ede0ca15718a0dc5010381c612 crates/oxcrypt-core | tar -x -C /tmp/oxcrypt-probe
diff -rq /tmp/oxcrypt-probe/crates/oxcrypt-core <path-to-this-repo>/vendor/oxcrypt-core
```

Expected differences: the four items above, plus upstream files that are not vendored (`benches/`
and `tests/` sources are vendored, their `test_vault/` fixture is not).

## Rebasing onto a newer upstream

A rebase is its own change, never mixed into product or UI work (handbook §18.2):

1. Clone upstream and pick the commit; record its 40-character SHA and the archive hash here first.
2. Extract `crates/oxcrypt-core/` over `vendor/oxcrypt-core/`, then re-apply the four local changes
   from the table above, in that order. Each one is a small edit at a site the table names, and each
   one leaves its `INKVAULT-PATCH(<n>)` marker behind — the guard compares the markers with the
   table, so a site that is forgotten is a failing audit, not a silent regression. (`LICENSE` is a
   copy, not an edit: it has no marker and is restored by copying the file.)
3. Run `just check`, `just audit-encrypted-vault` and `just test-cryptomator-provider`; the
   provider's create/reopen/wrong-password tests are the compatibility gate. `just check` must print
   no warning for `oxcrypt-core`: the two `dead_code` findings iteration 100 left behind are what
   local change 4 exists for, and a rebase that brings them back means the `async` gate moved.
4. If a rebase needs a patch beyond privacy, KDF, durability, API surface or a bug fix, the gate in
   handbook §1.3 has failed — stop and record an ADR rather than growing the patch list.

## Not proven here

Handbook §1.3 and §15.2 remain open and are not claimed by this snapshot: two-way
interoperability with the official Cryptomator client (official `SIV_GCM`/`SIV_CTRMAC` fixtures,
create-here/open-there, password change performed by the official client) has not been run, and
this vendored tree carries no official-client fixtures. Do not describe the provider as
release-approved until that suite exists and passes on the target platforms.
