# ADR-0201: SQLCipher-only cache and privacy-safe encrypted indexing

- Status: Accepted, implementation verification pending
- Date: 2026-10-27
- Scope: iteration 99

## Context

The plain SQLite FTS index contains note bodies, titles, and logical paths. Reusing it for an encrypted vault would leak plaintext despite encrypted source files.

## Decision

The workspace pins `rusqlite` to `0.41.0` with `bundled-sqlcipher-vendored-openssl`. Encrypted DB connections set a raw 32-byte SQLCipher key before any schema/page query, verify the key, configure WAL and in-memory temp storage, and require FTS5. The key is derived from the unlocked Cryptomator master key with HKDF-SHA-256 and the vault path/JTI namespace. The encrypted cache is disposable and is never a source of truth.

Encrypted index workers redact query strings, scopes, logical paths, and path-bearing errors. The `oxcrypt_core` tracing target is hard-disabled in the application subscriber. Tests use a known plaintext canary and inspect the database and any WAL/SHM sidecars.

## Consequences

- There is no fallback to unencrypted SQLite for encrypted vaults.
- Cache corruption must rebuild only the derived cache, never alter source ciphertext.
- `Cargo.lock` still needs to be regenerated with the pinned Rust toolchain, and SQLCipher/FTS5 tests need to run before this decision is release-verified.

## Validation

Source-level privacy audit passes. SQLCipher integration tests were added but not run because Cargo/rustc are unavailable in this environment.
