# ADR-0202: Cryptomator Format 8 provider boundary and release gate

- Status: Proposed; release gate not passed
- Date: 2026-10-27
- Scope: iteration 99

## Context

Cryptomator Format 8 is the intended interoperable encrypted directory format. The provider must remain replaceable without editor changes. The handbook requires a vendored exact upstream `oxcrypt-core` commit and official-client interoperability evidence; upstream source is not considered an audited binary dependency.

## Decision

The app-facing storage contract remains provider-neutral. `OxcryptFormat8Factory` and the `CryptomatorEngine` implementation are isolated under `crates/core/src/vault/storage/oxcrypt.rs`; only this module imports `oxcrypt_core`. New vaults use the standard Format 8 directory layout, and the adapter handles logical paths, ciphertext `StorageVersion`, bounded object reads, and encrypted Trash metadata. The provider rejects the `OXCRYPT_FAST_KDF` environment override and validates untrusted scrypt parameters before unlock.

This is a provisional implementation boundary, not approval to ship. The upstream source commit and SHA-256, local patch inventory, official Format 8 fixtures, and official-client bidirectional interoperability results have not been recorded. No source commit is fabricated to satisfy the ADR template.

## Required exit criteria

1. Vendor the exact upstream source commit and record commit SHA, archive hash, license, patches, and rebase steps.
2. Pass Format 8 `SIV_GCM` and `SIV_CTRMAC` fixtures, including Unicode, long-name `.c9s`, nested/empty folders, and binary objects.
3. Create in InkVault, open/edit in official Cryptomator, and re-open changes in InkVault.
4. Run corruption, no-plaintext-artifact, captured-log, and cross-platform tests.
5. Regenerate `Cargo.lock`, run `cargo deny check`, and update third-party notices.

## Consequences

The provider is behind a stable adapter and can be replaced without editor changes, but it is not release-approved until every exit criterion is documented and green.
