# ADR-0200: Keep the editor behind a storage-neutral vault data plane

- Status: Accepted
- Date: 2026-10-27
- Scope: iteration 99

## Context

The editor and Markdown projection operate on logical note content and should not learn Cryptomator's encrypted filename mapping, ciphertext layout, or crypto API. A native path cannot represent a decrypted file in an encrypted vault, and fabricating one creates accidental plaintext reads/writes.

## Decision

`VaultStorage` is the single user-data I/O boundary. The app owns one storage handle per open vault. Documents use `DocumentBacking::Plain`, `DocumentBacking::Encrypted`, or `DocumentBacking::External`; encrypted backing contains only a `VaultRelativePath` and `StorageVersion`. Save workers use optimistic version checks. Image previews and search previews read through the storage contract. Native-path-only actions are gated by backend capabilities.

`CryptomatorStorage` is constructed through a provider factory and a `CryptomatorEngine` trait. Editor/rendering code must not import `oxcrypt_core` or use provider-specific types. A future crypto provider should implement the same factory/engine boundary and pass the shared storage contract suite.

## Consequences

- Existing editor and Markdown projection behavior stays shared between plain and encrypted vaults.
- Plain-folder operations remain implemented by `PlainFolderStorage` and retain native paths only within that adapter or explicit plain-only platform actions.
- Some platform integrations are disabled for encrypted vaults rather than being emulated with plaintext files.
- The encrypted create/unlock UI and logical folder picker still need completion before the UX acceptance criteria are met.

## Validation

The source audit and encrypted storage source audit pass. Rust compilation and the full contract suite were not run in this environment; this ADR records the architectural boundary, not a claim of release readiness.
