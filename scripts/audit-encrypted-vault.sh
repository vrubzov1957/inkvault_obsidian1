#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

fail() { printf 'encrypted-vault audit: FAIL: %s\n' "$1" >&2; exit 1; }
pass() { printf 'encrypted-vault audit: PASS: %s\n' "$1"; }

grep -Fq 'bundled-sqlcipher-vendored-openssl' Cargo.toml || fail 'workspace rusqlite dependency is not built with bundled SQLCipher'
grep -Fq 'pub(crate) mod encrypted;' crates/search-index/src/lib.rs || fail 'encrypted SQLCipher connection helper is not visible to encrypted workers'
grep -Fq 'PRAGMA key' crates/search-index/src/encrypted.rs || fail 'SQLCipher key pragma is missing'
grep -Fq 'oxcrypt_core=off' crates/app/src/diagnostics.rs || fail 'oxcrypt-core path/name diagnostics are not hard-disabled'
grep -Fq 'ensure_no_weak_kdf_override()?' crates/core/src/vault/storage/oxcrypt.rs || fail 'provider does not fail closed on OXCRYPT_FAST_KDF'
# The whole condition, not a numeric range: Cryptomator stores N (not log2 N), and the bound is
# only meaningful together with the power-of-two test and the fixed r and p. A guard on `10..=18`
# passed for a reading that would have rejected every non-default vault — see ADR-0204.
grep -Fq 'if !(1024..=262_144).contains(&n) || !n.is_power_of_two() || r != 8 || p != 1 {' crates/core/src/vault/storage/oxcrypt.rs || fail 'Cryptomator scrypt N bounds (power of two in 2^10..=2^18, r=8, p=1) are missing or weakened'
grep -Fq 'InlineImageSource::Vault' crates/app/src/inline_image.rs || fail 'encrypted image bytes do not use the storage boundary'
grep -Fq 'load_note_from_storage(storage.as_ref(), &relative)' crates/app/src/ui/window/overlays.rs || fail 'search-result preview bypasses VaultStorage'
if rg -n 'std::fs::read_to_string\(root\.resolve|std::fs::read\(root\.resolve' crates/app/src/ui/window/mod.rs crates/app/src/ui/window/overlays.rs; then
    fail 'a workspace UI path still reads note data directly from a native path'
fi
pass 'SQLCipher configuration, KDF guard, diagnostics redaction, and storage-backed editor reads are present'
