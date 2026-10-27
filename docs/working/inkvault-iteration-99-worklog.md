# InkVault iteration 99 worklog (continued)

Date: 2026-10-27

## Scope and acceptance criteria

1. **Provider boundary and Cryptomator Format 8**
   - Keep `oxcrypt-core` references confined to the provider adapter.
   - Validate untrusted KDF parameters before unlocking and fail closed on weak-KDF overrides.
   - Add a provider round-trip test for create, reopen, Unicode Markdown, binary attachment, and wrong password.
   - Release criterion still includes vendored upstream commit, official-client fixtures for both cipher combinations, and cross-platform interop; these are not proven in this environment.
2. **Encrypted search cache**
   - Use SQLCipher only for encrypted vault cache/session state; never silently fall back to plain SQLite.
   - Set the raw key before schema access, verify the key, require FTS5, and redact query/path data from encrypted-mode logs.
   - Scan DB/WAL/SHM for a known plaintext canary in tests.
3. **Transparent editor data plane**
   - Editor and display-map code use logical paths and `VaultStorage`, not a fabricated native plaintext path.
   - Load/save/reload, search previews, flat-row previews, image display, create/rename/trash and save-copy operations must use the storage boundary.
   - Native-path features such as Git, Reveal, and external image opening are disabled for encrypted vaults.
4. **Verification and repository hygiene**
   - Run shell/static audits, validate TOML/JSON and archive integrity.
   - Rust formatting, compilation, clippy, Cargo dependency resolution and tests remain unrun because `cargo`, `rustc`, and `just` are unavailable in the execution environment.

## Code map

- `crates/core/src/vault/storage/`: `VaultStorage`, plain adapter, Cryptomator adapter, detection, cache-key derivation, Trash and import/export.
- `crates/core/src/vault/storage/oxcrypt.rs`: only module importing `oxcrypt_core`; KDF validation and Format 8 provider.
- `crates/core/src/save/`: storage-aware save intent/version/conflict protocol.
- `crates/search-index/src/encrypted.rs`: SQLCipher connection/key initialization; `reader.rs` and `writer.rs` own encrypted worker lifetimes and log redaction.
- `crates/app/src/inline_image.rs`, `ui/window/editor_render.rs`: in-memory image resolution via `VaultStorage`.
- `crates/app/src/ui/window/mod.rs`, `overlays.rs`, `lifecycle_helpers.rs`: document loading, search previews, indexing, native-action capability gates.

## Changes completed in this continuation

- Added `InlineImageSource::Vault` and context-aware logical path resolution. Encrypted image reads call `VaultStorage::read`; no native plaintext image path is constructed.
- Routed search-result previews and flat-list previews through `load_note_from_storage`.
- Replaced image/link insertion's native-path relative-link calculation with a logical vault path resolver and added regression tests.
- Disabled Git probing and Git initialization for backends without `supports_git`; guarded Reveal and external image opening by storage capabilities.
- Routed encrypted Save Copy through `VaultStorage::create_file` and a storage scan; the operation does not write the selected plaintext path. The native move picker is blocked for encrypted vaults because it cannot represent logical folders; an in-app folder picker remains outstanding.
- Changed `UnsupportedEntry` to carry `StorageLocation` and `UnsupportedReason`, and added encrypted scan entries for unsupported/oversized objects rather than silently treating them as editable notes.
- Corrected Cryptomator scrypt `scryptCostParam` validation to interpret the field as `log2(N)` and require `10..=18`, `r=8`, `p=1`; the provider rejects `OXCRYPT_FAST_KDF` on create and unlock.
- Made SQLCipher helper visibility explicit, enabled encrypted-mode log redaction in index workers, and changed encrypted-index tests to fail if SQLCipher/FTS5 is unavailable or a known plaintext canary is persisted in DB/WAL/SHM.
- Added provider create/reopen/wrong-password integration tests and focused Justfile recipes.
- Added a source-level encrypted-vault audit and updated source-audit expectations for the storage boundary. Restored Unicode search fixture filenames.

## Decisions and blockers

- The editor remains independent of `oxcrypt-core`; `VaultStorage` is the only storage contract exposed to app/editor code. A provider replacement should require changing only the Cryptomator adapter/factory and provider tests, not the editor.
- `Cargo.toml` declares `rusqlite = 0.41.0` with `bundled-sqlcipher-vendored-openssl`, but `Cargo.lock` could not be regenerated. It still contains the earlier rusqlite resolution and lacks newly introduced provider dependencies. `--locked` build/test commands therefore are not verified and may fail until the pinned toolchain regenerates and reviews the lock graph.
- The handbook requires vendoring a specific upstream `oxcrypt-core` commit. The current source has a provider adapter but no vendored upstream source/40-character commit or official Cryptomator fixtures. Do not treat the provider as release-approved until this is resolved.
- The landing-screen encrypted create/unlock wizard, in-app logical move picker, explicit lock command/flush UX, and official-client interoperability suite are not complete.

## Verification journal

- `bash scripts/audit-encrypted-vault.sh` — passed.
- `INKVAULT_AUDIT_SERIAL=1 bash scripts/source-audit.sh` — passed after updating the storage-boundary checks and restoring Unicode fixture names.
- TOML/JSON parsing — passed for workspace/crate manifests and the modified Russian locale catalog.
- ZIP integrity — verified after final packaging.
- `cargo fmt`, `cargo check`, `cargo test`, `cargo clippy`, `cargo deny check`, macOS/Windows/Linux builds — not run: toolchain commands are unavailable in this environment.
