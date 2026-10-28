# InkVault iteration 99 report

- **Status: PARTIAL**
- Date: 2026-10-27

## Summary

This continuation moves additional editor-facing I/O behind `VaultStorage`, strengthens encrypted search privacy, corrects the Cryptomator scrypt parameter check, and adds provider/SQLCipher regression tests. The architecture keeps `oxcrypt-core` confined to the provider adapter so a future provider can be swapped without rewriting the editor.

## What changed

1. **Storage boundary/editor bridge**
   - Encrypted image display uses logical vault paths and reads bytes through `VaultStorage`.
   - Search-result and flat-list previews use storage reads instead of `std::fs` on native paths.
   - Relative links are computed from logical vault paths.
   - Encrypted Save Copy creates a new logical object through storage; it does not write plaintext to the selected OS path.
   - Git probing/initialization and native Reveal/external-image actions are disabled or guarded for encrypted vaults.
   - Unsupported and oversized encrypted entries are reported as `StorageLocation::VaultRelative`, not fake native paths.

2. **Cryptomator provider**
   - Added a Format 8 provider create/reopen round-trip test and a wrong-password non-mutation test.
   - Corrected `scryptCostParam` interpretation (`log2(N)` in the accepted range 10–18), requires `r=8` and `p=1`, and fails closed when `OXCRYPT_FAST_KDF` is set.
   - Provider remains provisional: no vendored upstream commit or official-client fixture matrix is available in the current repository state.

3. **SQLCipher/index privacy**
   - Encrypted index workers redact queries, scopes and logical paths in diagnostics.
   - Tests now require SQLCipher/FTS5 and inspect the database/WAL/SHM for a known plaintext canary.
   - Added focused Justfile recipes and a static encrypted-vault audit.

4. **Repository audit**
   - Restored actual Unicode filenames in search evaluation fixtures.
   - Updated source-audit assertions to recognize the storage-neutral link, rename, and Trash boundary.

## Changed files

- `crates/app/src/inline_image.rs`, `crates/app/src/ui/window/editor_render.rs`, `crates/app/src/ui/window/mod.rs`, `crates/app/src/ui/window/overlays.rs`, `crates/app/src/ui/window/git.rs`, `crates/app/src/ui/window/lifecycle_helpers.rs` — editor data-plane integration and native-action capability guards.
- `crates/app/Cargo.toml` — direct `blake3` and `zeroize` dependencies used by the app.
- `crates/app/src/image_media.rs` — logical relative-link resolver and tests.
- `crates/core/src/vault/model.rs`, `crates/core/src/vault/scan.rs`, `crates/core/src/vault/storage/oxcrypt.rs` — location-safe unsupported entries, provider bounds, encrypted scan reporting and tests.
- `crates/search-index/src/encrypted.rs`, `lib.rs`, `reader.rs`, `writer.rs`, `tests/encrypted.rs` — SQLCipher connection setup, module visibility, log redaction, and required encrypted-at-rest tests.
- `crates/core/tests/cryptomator_provider.rs` — provider smoke tests; these are not official-client interoperability tests.
- `scripts/audit-encrypted-vault.sh`, `scripts/source-audit.sh`, `Justfile`, `crates/app/assets/locales/ru.json`, `fixtures/search-eval/corpus/русский/` — audits, focused recipes, translations and Unicode fixtures.
- `docs/architecture/inkvault-secure-vaults-implementation-handbook-v1.md` — copied the user-provided implementation contract into the repository.
- `docs/working/inkvault-iteration-99-worklog.md`, `docs/adr/0200-*`, `docs/adr/0201-*`, `docs/adr/0202-*`, this report and `CHANGELOG.md` — decisions and work record.

## Checks

- `bash scripts/audit-encrypted-vault.sh` — passed.
- `INKVAULT_AUDIT_SERIAL=1 bash scripts/source-audit.sh` — passed after updating stale path assumptions and restoring Unicode fixtures.
- TOML/JSON validation — passed for workspace/crate manifests and the modified Russian locale catalog.
- ZIP integrity — passed for the final archive (all entries readable).
- `cargo fmt`, `cargo check`, `cargo test`, `cargo clippy`, `cargo deny check`, official-client interop, and macOS/Windows/Linux builds — **not run**; `cargo`, `rustc`, and `just` are unavailable in this environment.

## Remaining blockers

- `Cargo.lock` could not be regenerated; it still reflects the earlier dependency resolution and does not contain all newly introduced provider dependencies. Commands using `--locked` are not verified.
- The handbook-required exact vendored `oxcrypt-core` commit and official Cryptomator fixtures are absent; the provider gate remains open.
- Landing-screen encrypted create/unlock wizard, logical in-app move picker, explicit Lock/flush-before-lock UX, full import UX, and official-client interoperability suite remain incomplete.
- SQLCipher/FTS5 tests and the new provider tests must run on macOS, Windows and Linux before release.

## Next actions

1. On a machine with the pinned Rust 1.98.0 toolchain and network access, vendor the exact upstream commit, review patches, regenerate `Cargo.lock`, run `cargo metadata`, `cargo tree -d`, `cargo deny check`, and update notices.
2. Run the new provider and SQLCipher tests; add official-client Format 8 fixtures and bidirectional interoperability checks.
3. Complete the landing create/unlock UI, logical folder picker, Lock lifecycle, and end-to-end dirty-document/conflict tests.
