# ADR-0204: The vendored provider is a path dependency, and `scryptCostParam` is N

- Status: Accepted
- Date: 2026-10-27
- Scope: iteration 100

## Context

Two facts about the `oxcrypt-core` integration were unsettled when iteration 99 closed.

**Where the source lives.** Handbook §1.2 and §18.2 require the exact upstream commit to be
vendored and consumed as a local path dependency. Vendoring it under `vendor/oxcrypt-core` makes it
an implicit member of any Cargo workspace that contains it, and a member is built by
`--workspace --all-targets` and tested by `just test`. Its benches and integration tests
`include_str!` upstream's `test_vault/` fixture vault, which is not part of the snapshot, so
`cargo check --workspace --all-targets` failed on four missing files before reaching InkVault code.

**What the KDF field means.** `masterkey.cryptomator` carries `scryptCostParam`. The iteration-99
report and changelog recorded it as `log2(N)` with accepted bounds 10–18, and the encrypted-vault
audit pinned the literal `10..=18`. The vendored source says otherwise: `MasterKeyFile` documents
the field as "Scrypt cost parameter N (must be a power of 2), standard Cryptomator default 32768",
writes it as `1i32 << log2_n`, and derives `log2_n` itself before calling `scrypt::Params::new`.
Handbook §4.2 asks for "power-of-two `N` from `2^10` through `2^18`, `r = 8`, `p = 1`". A reader
that treats 32768 as a log2 value would compute `log2(32768) = 15` — correct by accident for the
default — and would reject every vault that stores a different N.

## Decision

`vendor/oxcrypt-core` is a **path dependency excluded from the workspace**:

```toml
exclude = ["vendor/oxcrypt-core"]
oxcrypt-core = { path = "vendor/oxcrypt-core", default-features = false }
```

It keeps concrete dependency versions instead of inheriting InkVault's pins, and its own benches and
tests stay out of `--workspace`, which `vendor/oxcrypt-core/UPSTREAM.md` records as a deliberate
consequence of the snapshot rather than an omission.

The adapter validates the untrusted field as N: a power of two in `1024..=262_144`, with `r = 8` and
`p = 1`, rejected before any KDF allocation. `p` may be absent (older writers omit it) and defaults
to 1; a present field must still say 1. The audit guard pins that whole condition, not a numeric
range in isolation, so a change to any one of the four clauses fails it.

## Consequences

`cargo check`, `clippy` and `test` with `--locked` resolve and pass, and `Cargo.lock` carries the
vendored graph. The provider is not compiled as a workspace member, so a change inside `vendor/`
cannot be validated by `cargo test --workspace` alone; `UPSTREAM.md` names the compatibility gate
(`just test-cryptomator-provider`) and the rebase procedure.

The KDF reading is now the vendored source's own, and the iteration-99 report and changelog entry
that stated the log2 reading are corrected in place with a dated note rather than silently
rewritten.

What this does **not** establish: two-way interoperability with the official Cryptomator client
(handbook §1.3, §15.2) is still unrun, and ADR-0202's release gate remains open.
