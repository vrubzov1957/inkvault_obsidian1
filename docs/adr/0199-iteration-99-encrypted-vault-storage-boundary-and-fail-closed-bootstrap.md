# ADR-0199: Iteration 99 — encrypted vaults use a storage boundary and fail closed until the Format 8 engine is pinned

- Status: Accepted for the storage-boundary and safety changes; Format 8 engine integration remains incomplete
- Date: 2026-10-27

## Context

InkVault currently treats a selected vault as a normal directory. The bootstrap path creates or updates `vault.json`, decorations, and other app metadata in that directory. If a Cryptomator container is selected, treating it as a plain folder risks exposing app metadata outside Cryptomator encryption and presenting encrypted filenames as user files.

The supplied implementation handbook selects Cryptomator Vault Format 8 through an in-process Rust adapter, with a pinned and vendored `oxcrypt-core` source snapshot only after the compatibility, privacy, durability, and cross-platform gates pass. The upstream project documents Format 8 support and synchronous operations, but also states that it has not received a professional cryptographic audit. The repository archive contains no vendor snapshot, and this environment has no Rust toolchain or network-capable source checkout from which to pin and vendor the exact source.

## Decision

1. Keep plain folders as the default and preserve their raw-byte fingerprints.
2. Introduce `core::vault::storage::VaultStorage`, typed storage versions/errors, a plain-folder adapter, and a policy-enforcing Cryptomator adapter that is independent of the crypto engine.
3. Put Format 8 creation and unlock behind `CryptomatorVaultFactory`; the provider must use the standard Cryptomator format and must not write plaintext working files.
4. Validate logical paths, serialize mutations, enforce the 64 MiB object limit, and compare storage versions before encrypted saves.
5. Add transactional staging/self-check workflows, passphrase validation, path-based locking before unlock/KDF, and a separate cache namespace derived from canonical container path plus Cryptomator `jti`.
6. Add SQLCipher open logic that verifies `PRAGMA cipher_version` and refuses to initialize an ordinary SQLite database as an encrypted cache.
7. Detect Cryptomator marker files before plain-folder metadata initialization. Until a concrete pinned engine and encrypted cache are integrated, opening a Format 8 candidate fails closed and does not modify the container.

## Explicitly not decided

This ADR does **not** accept the `oxcrypt-core` dependency for release, does not claim that the Format 8 gate passed, and does not enable encrypted vaults in the UI. The generic adapter and factory contract are not a substitute for the concrete cryptographic provider.

## Consequences

- Existing plain vaults continue through the same workspace behavior; cold initial scans now pass through `PlainFolderStorage`.
- An encrypted container cannot accidentally be opened as a plain folder and receive plaintext InkVault metadata.
- The code now has testable seams for replacing the crypto provider without changing editor-facing storage contracts.
- Iteration 99 is not release-ready for encrypted vaults until the vendor snapshot, SQLCipher build feature, concrete `CryptomatorVaultFactory`, editor load/save integration, private session state, encrypted Trash, import/export, and cross-platform gates are complete.
