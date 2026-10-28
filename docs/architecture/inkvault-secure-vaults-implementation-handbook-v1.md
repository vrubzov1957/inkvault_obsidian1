# InkVault Implementation Handbook v1

**Status:** proposed implementation constitution; requires maintainer approval before implementation starts  
**Snapshot reviewed:** `obs.zip` plus the three encrypted-vault supplements, 2026-10-27  
**Primary platform:** macOS (Apple Silicon)  
**Build-health platforms:** Windows x64 and Linux x64  
**Team assumption:** one or two maintainers  
**Scope:** the existing InkVault desktop application and the implementation path for an optional encrypted vault backend

## 0. How this document governs implementation

This is an implementation contract, not a menu of possible architectures. Once approved:

1. This document is the target architecture for new work and the integration contract for encrypted vaults.
2. `docs/architecture/inkvault-implementation-foundation-handbook-v1.md` remains the detailed reference for the existing editor, Markdown projection, GPUI UI, spelling, plugins, and plain-folder behavior where it does not conflict with this document.
3. `inkvault-encrypted-vault-supplement-v1.md`, its review, and the alternative review are research inputs. Their own-format proposal is superseded by the Cryptomator decision below unless the explicit go/no-go gate fails.
4. Source code and tests describe what the current build actually does. A mismatch between source and this handbook is a defect or an unimplemented requirement; it is not permission to invent a new design.
5. Any change to an invariant in section 24 requires an Architecture Decision Record (ADR) before implementation. A dependency pin or a bug fix that preserves the invariants does not require a new architecture decision.

The handbook does not claim that the encrypted backend already exists in `obs.zip`. The current project is the starting codebase; the implementation sequence below describes the changes required to add it safely.

## 1. Product contract and non-negotiable decisions

### 1.1 Product shape

InkVault is a local-first desktop Markdown workspace. The filesystem remains the durable source of truth. The editor works on the user's original Markdown source, not on a separate note database. The existing GPUI editor, Floem editor core, Markdown parser/projection, display map, tabs, navigation, and search semantics remain the product foundation.

There are two storage modes:

- **Standard vault:** an ordinary directory. Existing behavior and interoperability remain unchanged.
- **Encrypted vault:** an opt-in directory named `Name.inkvault/`, implemented as a standard Cryptomator Vault Format 8 vault. The extension is a naming convention only; the container is still a directory, not a single physical file.

A standard vault remains the default and must keep working if encrypted-vault work is disabled or removed.

### 1.2 Format decision

**Use Cryptomator Vault Format 8 through the in-process Rust API `oxcrypt-core`. Do not implement a new vault format by default.**

The reason is practical: Cryptomator already specifies the encrypted directory layout, encrypted names, key wrapping, file encryption, and format-version behavior. A compatible vault can be opened by other Cryptomator clients, which gives users an independent recovery path. The official format uses a `vault.cryptomator` configuration, a password-protected `masterkey.cryptomator`, and the encrypted data directory; its configuration supports `SIV_GCM` and `SIV_CTRMAC` cipher combinations. See the official [Cryptomator security architecture](https://docs.cryptomator.org/security/architecture/) and [vault cryptography documentation](https://docs.cryptomator.org/security/vault/).

`oxcrypt-core` is **not accepted as an unreviewed binary dependency**. The current upstream repository documents Format 8 support and exposes synchronous in-process APIs, but has no published GitHub release and explicitly says it has not received a professional cryptographic audit. Therefore:

- vendor the exact upstream commit into `vendor/oxcrypt-core/`;
- record the full 40-character commit, source URL, license, local patches, and rebase instructions in `vendor/oxcrypt-core/UPSTREAM.md`;
- use the synchronous API with default features disabled; do not add Tokio or another async runtime for this integration;
- patch or hard-disable upstream diagnostics that can emit decrypted names, logical paths, or vault paths;
- remove the environment-variable escape that can weaken the scrypt cost in production builds;
- verify durable writes and crash behavior rather than assuming the upstream atomic rename helper provides power-loss durability;
- run the interoperability, privacy, corruption, and cross-platform gates in section 17.

Upstream reference: [agucova/oxcrypt](https://github.com/agucova/oxcrypt). Its main branch is research material, not a dependency pin.

### 1.3 Deterministic go/no-go gate for `oxcrypt-core`

The first implementation stage is a small, blocking spike. It must pass every item below before the encrypted storage adapter is integrated into the UI:

1. Open and read a real Format 8 vault created by the official Cryptomator client.
2. Read and write official Format 8 fixtures for both `SIV_GCM` and `SIV_CTRMAC`.
3. Create a new vault in process and open it in the official Cryptomator client; then make a change in Cryptomator and read it back in InkVault.
4. Round-trip Unicode names, nested folders, empty folders, long names that use the `.c9s` shortening mechanism, Markdown, and binary attachments.
5. Demonstrate single-file save without a plaintext working directory, with detectable pre-save conflicts and no silent overwrite of a conflict already observed by InkVault.
6. Pass the no-plaintext-artifact and no-sensitive-logging tests, including SQLCipher cache/WAL/SHM behavior.
7. Build and pass tests on macOS, Windows, and Linux; pass `cargo deny check` and the existing source audit.
8. Permit a contained vendor patch for privacy, durability, API exposure, or bugs without changing Cryptomator's on-disk format or inventing cryptographic primitives.

**If any item cannot be met with a contained patch, stop the Cryptomator implementation and switch to the fallback format in section 1.4.** Do not quietly ship a partially compatible format, silently drop `SIV_CTRMAC`, weaken conflict handling, or add an unencrypted cache to keep the feature moving.

The go/no-go result, commit SHA, fixture provenance, failing tests, and decision must be recorded in an ADR. Do not begin the UI wizard before the gate passes.

### 1.4 Required fallback if the gate fails

The fallback is a minimal InkVault directory-container; it is not built in parallel with the Cryptomator backend. If the gate fails, create an ADR and implement this fixed design:

- `Name.inkvault/` directory with a minimal `header`, `key.envelope`, two encrypted manifest slots, and opaque `objects/<random-id>` files;
- Argon2id for password wrapping, HKDF-SHA-256 for domain-separated keys, and XChaCha20-Poly1305 for authenticated encryption, using maintained RustCrypto crates; no handwritten cipher or KDF;
- a random 256-bit vault master key; password change re-wraps the master key rather than re-encrypting every object;
- encrypted logical paths and folder metadata in the manifest; independent random object IDs, never derived from filenames;
- object commit before manifest commit; file sync before atomic replacement; parent-directory sync where the platform supports it; no object deletion until neither valid manifest slot references it;
- exclusive container lock before reading state-dependent manifest data; unknown versions fail closed; no automatic downgrade;
- SQLCipher derived search cache; no persistent plaintext work directory;
- public byte-level format specification, test vectors, and an independent offline recovery/export CLI before public release.

The fallback's byte layout, AAD encoding, nonce representation, KDF bounds, password normalization, manifest schema, and recovery state machine must be frozen in the ADR before code is written. The existing encrypted-vault supplement review contains the required failure and garbage-collection corrections. Do not start from its sketches and fill in security-critical gaps while coding.

### 1.5 Cryptomator decisions that replace the old custom-format sketch

When the Cryptomator path passes the gate:

- do **not** create `header.json`, `key.envelope`, `manifest.a.enc`, `manifest.b.enc`, or a custom object envelope;
- do **not** introduce Argon2id/XChaCha20-Poly1305 for vault content; those belong only to the fallback design, not to a Cryptomator vault;
- do **not** make up an `ObjectId`-based manifest. Cryptomator's encrypted directory tree and filename mapping are the storage format;
- use Cryptomator's password normalization and scrypt/key-wrapping rules for the vault itself;
- app-specific state such as Trash metadata may be stored as ordinary logical files inside the Cryptomator vault, so the standard format remains readable by other clients;
- derive the separate SQLCipher cache key from the unlocked Cryptomator master key using HKDF-SHA-256. This key is only for InkVault's disposable local cache, not for the vault file format.

### 1.6 Threat model and honest security promise

The encrypted mode protects note contents, logical filenames, and folder names from someone who only has a copy of the locked Cryptomator container and does not have its password or unlocked master key. It does not protect against malware or a process with sufficient permissions during an unlocked session, keyloggers, memory inspection, user-exported plaintext, weak passwords, or an administrator/root attacker.

Cryptomator format does not hide every side channel. The container's outer directory name, approximate/exact ciphertext sizes, file counts, update activity, and some filesystem timestamps can remain visible. Do not claim traffic-analysis resistance or complete metadata hiding.

InkVault's verifiable promise is:

> InkVault does not create app-managed persistent plaintext copies during normal encrypted-vault open, edit, save, search, or image display. The operating system may still write process memory to swap/hibernation or crash dumps; InkVault cannot promise absolute secure erasure. An explicit export is a user-requested plaintext result.

## 2. Repository layout and subsystem boundaries

The current workspace contains five Rust members: `inkvault-app`, `inkvault-core`, `inkvault-search-index`, `inkvault-plugin-runtime`, and `inkvault-markdown-cleanup`. Keep that shape. Do not create a new crate solely for the encrypted backend.

Target tree (existing files are marked `existing`; new files are marked `add` or `extend`):

```text
Cargo.toml                         existing workspace pins and lints
Cargo.lock                         existing, committed dependency graph
Justfile                           existing human-facing developer entry point
deny.toml                          existing license/source/advisory policy
about.hbs, about.toml              existing third-party notices generation
packager.json                      existing package metadata
rust-toolchain.toml                existing Rust 1.98.0 pin
scripts/source-audit.sh            existing source guards
scripts/package_macos.sh           existing macOS packaging
scripts/package_windows.sh         existing Windows packaging
scripts/package_portable.py        existing Linux/portable packaging

crates/app/src/
  bootstrap.rs                     extend: detect/open/create vault backend
  app_events.rs                    extend: storage versions and typed outcomes
  diagnostics.rs                   extend: hard privacy filter for oxcrypt-core
  models/vault_model.rs            extend: own storage handle and backend capabilities
  platform/                        existing native path/dialog/menu boundary
  ui/window/landing.rs             extend: create/open encrypted vault entry points
  ui/window/mod.rs                extend: common workspace actions, no direct encrypted fs access
  ui/window/                         existing GPUI screens and interaction helpers

crates/core/src/
  paths.rs                         existing path types; plain backend only resolves native paths
  save/state.rs                    extend: StorageVersion and encrypted conflict states
  save/worker.rs                   extend: delegate writes to VaultStorage
  vault/mod.rs                     extend: export storage boundary
  vault/model.rs                   existing logical tree snapshot and node model
  vault/scan.rs                    existing plain-folder scanner; reuse snapshot semantics
  vault/operations.rs              existing plain-folder operations; move behind adapter
  vault/lock.rs                    existing per-container lock; separate lock identity from cache identity
  vault/watcher.rs                 existing watcher; route hints through storage-aware reconcile
  vault/storage/mod.rs             add: narrow VaultStorage contract and handle
  vault/storage/types.rs           add: StorageEntry, StorageVersion, capabilities, typed errors
  vault/storage/plain.rs           add: adapter around existing PlainFolder behavior
  vault/storage/cryptomator.rs     add: Format 8 adapter around oxcrypt-core
  vault/storage/detection.rs       add: safe format detection before open
  vault/storage/trash.rs           add: encrypted internal Trash state machine
  vault/storage/import_export.rs   add: non-destructive import and safe export

crates/search-index/src/
  model.rs / reader.rs / schema.rs  existing; preserve current query and FTS semantics
  writer.rs                         existing; redact path-bearing logs and keep serialized writes
  encrypted.rs                      add: SQLCipher open/key setup and private-state storage
crates/core/tests/
  storage_contract.rs                add: shared plain/encrypted contract tests
  cryptomator_interop.rs             add: official Format 8 fixture tests
crates/search-index/tests/
  encrypted.rs                       add: SQLCipher keying, FTS5, WAL/SHM, private-state tests
crates/core/examples/
  bench_encrypted_vault.rs            add: repeatable encrypted workload benchmark

crates/markdown-cleanup/               existing workspace member; unchanged
crates/plugin-runtime/                 existing workspace member; unchanged
plugins/markdown-cleanup/              existing standalone plugin/sample tooling
plugins/read-aloud/                    existing standalone plugin/sample tooling
sdk/rust/inkvault-plugin-sdk/           existing experimental plugin SDK
scripts/audit-encrypted-vault.sh       add: plaintext artifact and log privacy scan

vendor/oxcrypt-core/                add only after the go/no-go spike
  UPSTREAM.md                       add: exact commit, license, patch list, rebase steps
  ...                               vendored upstream source; MPL-covered changes stay MPL

tests/fixtures/cryptomator-v8/      add: non-sensitive official Format 8 fixtures and provenance
  README.md                         add: fixture source, supported test password, regeneration steps

docs/architecture/
  inkvault-implementation-handbook-v1.md   this document
  ...                                     existing foundation/research documents

docs/adr/                                 add ADR for the gate result and dependency pin
```

### 2.1 Ownership rules

- `core::vault::storage` owns all user-data I/O, format detection, logical path validation, storage version calculation, encrypted Trash, and import/export.
- `core::save` owns the save state machine and intent/conflict protocol; it does not know Cryptomator's internal filenames or crypto primitives.
- `search-index` owns FTS5 schema, SQLCipher connection setup, and disposable derived index state. It does not own vault files or master keys.
- `app::bootstrap` coordinates detection, lock acquisition, password prompt/unlock, cache initialization, initial scan, and workspace construction. It does not implement encryption.
- `app::models::vault_model` owns runtime UI/session identities and a handle to storage. It must not resolve encrypted logical paths into OS paths.
- `app::platform` owns native file dialogs, reveal/open-with-system behavior, platform paths, and OS-specific integration. It never receives decrypted key bytes.
- GPUI UI code expresses user intent and renders state. It must not call `std::fs`, `oxcrypt-core`, SQLCipher, or crypto primitives for vault operations.
- `DocumentId`, `FileId`, `Revision`, and logical `VaultRelativePath` keep their existing roles. `StorageVersion` is a separate optimistic concurrency token. Do not overload SQLite rowids as file identity.

## 3. Storage API and data contracts

The abstraction is deliberately a small domain API, not a generic virtual filesystem.

### 3.1 Core types

Add these types in `core::vault::storage::types`:

```rust
use std::path::PathBuf;
use crate::{
    VaultRelativePath,
    save::{ContentFingerprint, SaveBase},
    vault::model::{ImageKind, VaultTreeSnapshot},
};

pub enum VaultStorageKind {
    PlainFolder,
    CryptomatorV8,
}

pub enum StorageVersion {
    Plain(ContentFingerprint),
    CryptomatorCiphertext { blake3: [u8; 32], len: u64 },
}

pub enum StorageEntryKind {
    Directory,
    Markdown,
    Image(ImageKind),
    OpaqueRegularFile,
    Symlink,
}

pub enum StorageLocation {
    PlainNative(PathBuf),
    VaultRelative(VaultRelativePath),
    External(PathBuf),
}

pub enum UnsupportedReason {
    Symlink,
    NonUtf8Path,
    UnsupportedFileType,
    PathCollision,
    Oversized,
    InvalidPath,
}

pub struct LoadedObject {
    pub bytes: std::sync::Arc<[u8]>,
    pub version: StorageVersion,
    pub kind: StorageEntryKind,
}

pub struct StorageEntry {
    pub relative_path: VaultRelativePath,
    pub kind: StorageEntryKind,
    pub size: u64,
    pub modified: Option<std::time::SystemTime>,
    pub version: Option<StorageVersion>,
    pub visibility: EntryVisibility,
}

pub enum EntryVisibility {
    Visible,
    PreservedButHidden,
    InkVaultInternal,
}

pub struct StorageCapabilities {
    pub can_open_external: bool,
    pub can_reveal_path: bool,
    pub supports_git: bool,
    pub supports_external_workspace: bool,
    pub supports_symlinks: bool,
    pub supports_live_multiwriter: bool,
}

pub enum StorageIoKind {
    PermissionDenied,
    NotFound,
    AlreadyExists,
    DiskFull,
    ReadOnly,
    Interrupted,
    Other,
}

pub enum StorageError {
    Io { kind: StorageIoKind },
    LockBusy,
    UnsupportedFormat,
    UnsupportedKdfParameters,
    AuthenticationFailed,
    CorruptContainer,
    CorruptObject,
    InvalidPath,
    Missing,
    Collision,
    UnsupportedEntry,
    ResourceLimit,
    ReadOnly,
    SyncIncomplete,
    RecoveryRequired,
    EncryptedCacheUnavailable,
    WorkerUnavailable,
}

pub enum StorageSaveError {
    Conflict { observed: Option<StorageVersion> },
    Missing,
    Failed(StorageError),
}

pub struct TrashId(pub [u8; 16]);

pub struct ExportReport {
    pub files: u64,
    pub directories: u64,
    pub bytes: u64,
    pub verified: bool,
    pub issues: Vec<ExportIssue>,
}

pub struct ExportIssue {
    pub location: StorageLocation,
    pub reason: UnsupportedReason,
}
```

`StorageVersion` is an opaque version token over exact bytes at the storage boundary. For a plain file it wraps the existing `ContentFingerprint` (BLAKE3 over exact raw bytes). For a Cryptomator file it is BLAKE3 plus length over the exact ciphertext file bytes returned by the backend's file mapping. Modification time is only a scan hint; it is never the save conflict authority. `StorageError` contains categories only, not user paths or upstream error strings; preserve the original source error only in a non-logged internal field if required for retry classification. Update the existing `UnsupportedEntry` model so it carries a `StorageLocation` and `UnsupportedReason`, not a required native `PathBuf`; an encrypted logical entry must never be represented by a fake OS path.

No persistent `ObjectId` is introduced for Cryptomator. Its directory IDs and encrypted filename mapping belong to the format implementation. InkVault's `FileId` remains a runtime snapshot identity, and the logical relative path remains the user-facing path identity.

### 3.2 Required trait behavior

The exact Rust signatures may be adjusted to fit current code, but the operations and semantics below are mandatory. Keep the trait object-safe and usable behind `Arc<dyn VaultStorage>`.

```rust
pub trait VaultStorage: Send + Sync {
    fn kind(&self) -> VaultStorageKind;
    fn capabilities(&self) -> StorageCapabilities;
    fn scan(&self, previous: Option<&VaultTreeSnapshot>) -> Result<VaultTreeSnapshot, StorageError>;
    fn read(&self, path: &VaultRelativePath) -> Result<LoadedObject, StorageError>;
    fn create_file(&self, path: &VaultRelativePath, bytes: &[u8])
        -> Result<StorageVersion, StorageError>;
    fn save_file(&self, path: &VaultRelativePath, bytes: &[u8], expected: SaveBase)
        -> Result<StorageVersion, StorageSaveError>;
    fn create_folder(&self, path: &VaultRelativePath) -> Result<(), StorageError>;
    fn rename_or_move(&self, from: &VaultRelativePath, to: &VaultRelativePath)
        -> Result<(), StorageError>;
    fn move_to_trash(&self, path: &VaultRelativePath) -> Result<TrashId, StorageError>;
    fn restore_from_trash(&self, trash_id: TrashId) -> Result<VaultRelativePath, StorageError>;
    fn empty_trash(&self, ids: &[TrashId]) -> Result<(), StorageError>;
    fn export(&self, destination: &std::path::Path) -> Result<ExportReport, StorageError>;
}
```

Add `read_import_source`/`import_tree` as separate service methods if the existing `VaultStorage` trait becomes too broad. Do not add arbitrary byte-stream, mount, or generic filesystem APIs just to mirror `std::fs`.

All mutating operations are serialized by a per-vault storage mutex. A method must not return success until its required commit steps have completed. `StorageError` is typed; it must not be converted to a string until the app maps it to a user-safe message.

### 3.3 Path contract

`VaultRelativePath` is a logical path, not a native absolute path. It must be relative, UTF-8, and contain no empty, `.` or `..` component, NUL, drive prefix, UNC prefix, or absolute root. Separators are canonicalized to `/` at the logical boundary.

For create/rename/import/export, use a conservative cross-platform collision key: NFC-normalized components with Unicode lowercase comparison. Existing names are not rewritten on open. A path that cannot round-trip on the destination platform causes a visible block/report; never silently rename, skip, or overwrite it.

For export, additionally reject Windows reserved device names, trailing dot/space, alternate data stream syntax, and case/normalization collisions. Do not follow symlinks. The export implementation writes into a newly created sibling staging directory and atomically renames it to the selected new destination after verification. The destination must not already exist. This avoids traversal through pre-existing destination symlinks and prevents accidental overwrite.

### 3.4 PlainFolderStorage

`PlainFolderStorage` wraps the current `VaultRoot`, scanner, watcher, operations, and `SaveWorker` behavior. It is a refactor, not a behavior rewrite. The standard vault must keep exact raw-byte fingerprints, current UTF-8/BOM/line-ending behavior, current `.git`/`.obsidian` visibility rules, current Trash/Recycle Bin semantics, and current conflict UI.

Move direct filesystem calls behind this adapter gradually. After the migration is complete, `root.resolve()` is allowed only inside `PlainFolderStorage` and explicitly plain-only platform actions. UI and editor code must not assume every logical path is a native path.

### 3.5 CryptomatorStorage

`CryptomatorStorage` owns:

- the canonical container root;
- the unlocked `oxcrypt_core::vault::operations::VaultOperations` value;
- a per-vault mutation mutex;
- the validated Format 8 configuration and vault `jti`;
- the SQLCipher-derived cache key lifecycle;
- the internal Trash metadata state machine.

It calls the synchronous `oxcrypt-core` API in-process. All calls, including list/read/write/rename/move, run off the GPUI foreground thread. Do not spawn `oxcrypt` as a subprocess and do not mount FUSE, FSKit, WebDAV, or NFS.

The adapter converts `oxcrypt-core` file entries into `StorageEntry`. It obtains `StorageVersion` from the ciphertext file path supplied by the library, including the `.c9s/contents.c9r` path for shortened names. Do not reconstruct encrypted filenames independently in InkVault.

The adapter must not expose raw `MasterKey` bytes. For SQLCipher only, derive a 32-byte cache key inside `MasterKey::with_raw_key` using HKDF-SHA-256. Use `salt = b"inkvault/sqlcipher-cache/v1"` and `info = b"inkvault/sqlcipher-cache/v1\0" || jti_utf8 || b"\0" || BLAKE3(canonical_native_path_bytes)`. Wrap the returned key in a zeroizing type, use it to initialize SQLCipher, then clear the temporary key buffer. The `jti` alone is not a local cache identity: two copies of one vault at different paths must use different cache directories.

### 3.6 File-size and memory limits

`oxcrypt-core` APIs buffer complete file contents. Set a v1 hard limit of **64 MiB per object** for read/edit/save/import. Check size before allocating or decrypting. Larger files may be listed as preserved-but-not-editable; InkVault must not attempt an unbounded allocation. Import/export that encounters an unsupported oversized object must stop with a report rather than silently omit it. Streaming support is deferred until measured user demand justifies the added complexity.

## 4. Cryptomator Format 8 integration rules

### 4.1 Detection and version handling

Detect the backend from the container contents, not only the `.inkvault` suffix:

- a directory with a valid `vault.cryptomator` marker is treated as a Cryptomator candidate;
- a `.inkvault` directory without the required Format 8 files is an incomplete/corrupt encrypted container and must not fall through to plain-folder mode;
- a normal directory without Cryptomator markers remains a plain folder;
- unknown format versions, unknown cipher combos, malformed configuration, invalid key URIs, or unsafe KDF parameters fail closed.

Before password derivation, read only the minimum untrusted config needed to identify the format and validate KDF bounds. Do not build a tree, open a cache, or make state-dependent decisions before the container lock is held.

### 4.2 KDF bounds and password policy

New InkVault-created vaults use the Cryptomator Format 8 defaults exposed by the accepted upstream API. Do not invent custom scrypt parameters. Patch out the upstream `OXCRYPT_FAST_KDF` environment-variable path from release behavior; test speedups may exist only behind test-only code that cannot be enabled in a packaged build.

Before invoking upstream unlock, validate untrusted scrypt parameters to prevent resource-exhaustion attacks. Accept only power-of-two `N` from `2^10` through `2^18`, `r = 8`, and `p = 1`; reject anything outside these bounds with an `UnsupportedKdfParameters` error before allocating KDF memory. New vaults always use the normal Format 8 default `N = 2^15`, `r = 8`, `p = 1`. If a legitimate Format 8 vault outside these bounds is found in the wild, document it and change the bounds only through an ADR and benchmark.

For vault creation, require at least 20 Unicode code points, allow spaces and arbitrary Unicode, permit paste/password managers, and do not require arbitrary uppercase/digit/symbol composition rules. Existing vaults may be unlocked with any passphrase accepted by Cryptomator, including shorter legacy passphrases. Cryptomator's passphrase normalization behavior is authoritative; cross-platform tests must cover NFC/NFD input.

The UI may offer a strength hint. A password generator is a P1 convenience, not a reason to delay the storage core. Never store the password in settings, the session file, logs, diagnostics, telemetry, or the keychain by default.

### 4.3 Vault creation

Creation is in-process and uses the accepted `oxcrypt-core` master-key/configuration helpers. It must not implement AES, scrypt, AES Key Wrap, or JWT signing in InkVault.

1. Validate that the final destination does not exist and that its parent is writable.
2. Collect and confirm the passphrase; show the unrecoverable-password warning before the user commits.
3. Create a random sibling staging directory with user-only permissions where the platform supports them.
4. Generate the Format 8 master key and standard `masterkey.cryptomator` content via `oxcrypt-core`.
5. Generate a Format 8 `vault.cryptomator` configuration with a random `jti`, the default shortening threshold, and `SIV_GCM` for newly created vaults. Use `masterkey.cryptomator` at the vault root and `kid = "masterkeyfile:masterkey.cryptomator"`, as shown in the official Format 8 documentation. If the upstream helper hardcodes another location, patch the helper and test the result with the official client.
6. Create the required `d/` data directory and write `vault.cryptomator` plus `masterkey.cryptomator` using the platform durability helper.
7. Reopen the staging vault through the same library and verify that the password unlocks it and that a create/read/delete round trip succeeds.
8. Atomically rename the complete staging directory to the requested `Name.inkvault` destination where the platform/filesystem supports it.
9. Acquire the normal vault lock, initialize the encrypted cache, and only then add the container to Recent.

On failure, delete only the staging directory created by this operation. Never remove or overwrite existing user content. If staging cleanup fails, show the exact staging location and mark it incomplete; do not silently leave a valid-looking vault.

### 4.4 Interoperability contract

Before release, test both directions:

- official Cryptomator creates -> InkVault opens, reads, edits, renames, moves, and exports;
- InkVault creates -> official Cryptomator opens and edits -> InkVault detects the resulting changes.

The test matrix includes `SIV_GCM`, `SIV_CTRMAC`, Cyrillic/CJK/emoji, long names, nested and empty folders, hidden files, `.git`, `.obsidian`, binary attachments, BOM, LF/CRLF, and file names that differ by case or Unicode normalization. InkVault must not create a private metadata structure that another Cryptomator client needs to understand to read normal files.

### 4.5 Upstream patches allowed

The vendored patch set may:

- remove or test-gate weak-KDF environment overrides;
- redact path/name/target fields from tracing;
- improve atomic write durability and expose typed error categories;
- expose missing synchronous API surface needed by the adapter;
- fix a reproducible Format 8 compatibility bug with a regression fixture.

It may not change Cryptomator's on-disk algorithms, key layout, filename encoding, cipher suite, or format version. If a required feature needs those changes, the go/no-go gate fails.

## 5. Encrypted derived data and session privacy

### 5.1 SQLCipher is mandatory

The current plain SQLite FTS5 index is not allowed for an encrypted vault. It stores note body, title, and path-derived metadata and would defeat encryption-at-rest if left on disk.

Use one `rusqlite` version across the workspace: upgrade the current `=0.40.2` pin to `=0.41.0` in the feature dependency PR and use `bundled-sqlcipher-vendored-openssl` for reproducible macOS/Windows/Linux builds. The review date's `0.41.0` bundled SQLCipher is accepted for this v1 only after the feature spike confirms FTS5 and no relevant release-blocking advisory. Do not silently move to another version; refresh `Cargo.lock`, `cargo metadata`, `cargo tree -d`, `cargo deny check`, notices, and all three platform builds in the same PR.

SQLCipher setup contract:

1. Open the DB connection.
2. Set the raw 32-byte key in SQLCipher's documented raw-key form before any schema, page, or metadata query. Encode it as hex in the SQLCipher key pragma; the encoded string must be generated from bytes, never interpolated from user input.
3. Immediately run a query that proves the key is correct; map failure to `EncryptedCacheUnavailable` without exposing the key or SQLite's sensitive context.
4. Configure WAL and `PRAGMA temp_store = MEMORY` only after the key is set.
5. Execute `CREATE VIRTUAL TABLE ... USING fts5` in CI on every supported target. Feature names alone are not proof that FTS5 is available.
6. On lock, stop the writer, flush pending index commands, close every connection, checkpoint only where safe, clear app-owned query results/snippets, and drop the derived key.

If SQLCipher+FTS5 cannot be made reliable on all three targets, encrypted vault is not release-ready. In-memory search is a spike fallback only, not the production solution for the 20k-note baseline.

### 5.2 Cache identity

Separate three identities:

- **container lock identity:** hash of the canonical container path; used to enforce one InkVault writer per path;
- **cryptographic vault identity:** Format 8 `jti` from `vault.cryptomator`;
- **cache identity:** canonical path hash plus `jti`.

Do not key the cache only by `jti`: copying a vault preserves its `jti` but the two copies can diverge. Do not put the lock only inside the `jti` cache directory: replacing a container at the same path must not let two processes take different locks.

The search DB and private per-vault session state live under the OS cache directory in this cache namespace. They are disposable and rebuildable. Corrupt cache state is discarded and rebuilt; source ciphertext is never changed to repair a cache.

### 5.3 Session persistence

For encrypted vaults, never serialize logical note paths, open tabs, recent files, cursor positions, expanded folder names, or search text to the normal plaintext `session.json`. Store encrypted-vault session data in a generic private-state table in the SQLCipher database, with the shape `app_private_state(namespace TEXT NOT NULL, state_key TEXT NOT NULL, value BLOB NOT NULL, PRIMARY KEY(namespace, state_key))`. `search-index` stores opaque serialized bytes and does not depend on the app's `VaultSession` type.

The global settings may retain the selected container path/name because the outer directory name is already visible. It must not retain logical paths inside the encrypted vault. If the encrypted cache is deleted, per-vault session state may be lost; the vault content remains authoritative.

### 5.4 Plaintext artifact rules

No normal open/edit/save/search/image path may write decrypted content to:

- an app-managed plaintext working directory;
- normal SQLite, SQLCipher sidecar, or unencrypted cache files;
- temporary files, crash-recovery files, or plugin workspaces;
- settings/session JSON;
- diagnostic logs, telemetry, or crash annotations.

`PRAGMA temp_store = MEMORY` is a mitigation, not proof. Tests must scan the DB, `-wal`, `-shm`, temp directories, logs, settings, and app-managed crash artifacts for known fixture strings and logical filenames. OS swap/hibernation and external process memory remain outside the promise.

## 6. Search, indexing, and background work

The search engine and user-visible query semantics stay the same: FTS5/BM25, existing literal-safe query construction, existing ranking and result behavior. Only the database opening and data source differ by backend.

- Plain vault: existing SQLite index remains unchanged in behavior.
- Encrypted vault: same schema and queries on a SQLCipher connection; logical paths and bodies exist in memory while unlocked and encrypted at rest in the DB.
- The index is derived state. Rebuild it from decrypted source objects after corruption or schema mismatch.
- Search results, snippets, and preview strings are cleared on lock.
- Query text and result paths are not logged.
- Index writer commands remain bounded and serialized; batch/coalesce as the existing writer does.
- Do not make `core::vault` depend on `search-index`.

The current performance baseline remains: 20,000 notes, 500 MB total text, a 5 MB note, and a 100k-line note. Measure encrypted indexing/search separately; do not move KDF, decryption, indexing, or full scans onto the GPUI foreground thread.

## 7. Bootstrap and lifecycle sequence

### 7.1 Open an existing path

The order is normative. For an encrypted container, bypass plain-vault metadata initialization. In particular, never call the existing `ensure_metadata`, `save_metadata`, `load_vault_decorations`, or any helper that writes `vault.json`, decorations, or other app metadata into the container root in plaintext. Per-vault metadata containing logical paths belongs in SQLCipher private state; the only root files written by InkVault are the standard Cryptomator Format 8 files and encrypted data objects.

The encrypted open state graph is fixed:

```text
Closed -> Detecting -> LockAcquired -> AwaitingPassword -> Unlocking
       -> Reconciling -> Ready -> Locking -> Locked

Detecting/LockAcquired/AwaitingPassword/Unlocking/Reconcile may fail to
Error or RecoveryRequired. Cancel before Ready returns to Closed and
releases the lock. A vault switch is not committed until the new vault
reaches Ready.
```

1. Receive the path from the landing screen or OS open request.
2. Canonicalize/validate the directory. Do not inspect note content.
3. Detect plain folder versus Cryptomator candidate from the minimal marker files.
4. Acquire the exclusive `VaultInstanceLock` for the canonical container path **before** password derivation, cache recovery, or any state-dependent scan.
5. For plain vaults, continue through the existing bootstrap path.
6. For encrypted vaults, validate Format 8 and KDF bounds, then show the password prompt.
7. Run unlock/KDF on a blocking worker. The UI remains responsive and cancellation releases the lock.
8. Verify the vault config with the unlocked master key and create the in-process `VaultOperations` session.
9. Derive the SQLCipher cache key from the master key, open the encrypted cache, and validate schema/FTS5.
10. Reconcile internal Trash state. If recovery is ambiguous, open read-only in a recovery state rather than guessing.
11. Scan logical entries through `CryptomatorStorage`; do not scan encrypted on-disk names as user-visible files.
12. Restore encrypted session state from SQLCipher, start storage-aware watcher/reconcile, and begin background indexing.
13. Publish the workspace to the foreground only after the storage, cache, and initial tree are valid. Add the vault to Recent only after successful open.

On any failure, release the lock and all temporary key material, leave the current workspace unchanged, and show a typed error. A wrong password and an authentication failure may share the user-facing message: "Could not unlock this vault. The password may be incorrect or the vault may be damaged." Unsupported format/KDF bounds and busy-lock states remain distinct.

### 7.2 Create a new encrypted vault

Follow section 4.3. Never change the currently open workspace until creation, self-check, rename, lock acquisition, and cache initialization have all succeeded.

### 7.3 Lock, close, and quit

`LockVault` is a domain command, not a screen transition:

1. Stop accepting new edits for the vault.
2. Flush every dirty document and wait for all in-flight saves.
3. If any document is in Conflict, Error, or dirty Missing state, keep the vault unlocked and offer Resolve / Save Copy / Cancel. Do not clear the only in-memory copy.
4. Stop watcher and indexing tasks; reject late worker results by session generation.
5. Flush and close the SQLCipher writer and every DB connection.
6. Clear search results/snippets, image decode caches, syntax/display snapshots, editor buffers, undo history, and app-owned plaintext caches.
7. Drop `VaultOperations`, master key handles, derived cache key, and password input buffers; use zeroization where available.
8. Release the container lock and return to the landing/locked screen.

Memory wiping is best-effort. Do not promise that all copies disappear from OS swap, hibernation, crash dumps, or other process memory. Auto-lock timers, biometric unlock, remembered passwords, and recovery keys are not part of v1.

## 8. Save state, versions, and conflict behavior

### 8.1 Version model

Replace assumptions that every saved document has a native `PathBuf` and `ContentFingerprint` with a storage-aware document backing:

```rust
pub enum DocumentBacking {
    Plain { native_path: PathBuf, relative_path: VaultRelativePath },
    Encrypted { relative_path: VaultRelativePath, version: StorageVersion },
    External { native_path: PathBuf },
}
```

The exact placement of this enum may be adjusted, but the distinction is mandatory. An encrypted document has no native plaintext path. App events such as `NoteLoaded`, `DiskReloaded`, and `ExternalObserved` carry a `StorageVersion` and logical path, not a fabricated decrypted path.

The existing `SaveState` transitions remain: Clean, Dirty, Saving, Conflict, Error, Missing. `NoteLoaded`, `DiskReloaded`, `ExternalObserved`, and `NoteLoadFailed` app events must carry a logical `VaultRelativePath`/`StorageLocation` plus a typed error category; they must not require a native plaintext `PathBuf` or a preformatted upstream error string. Change `SaveBase` to:

```rust
pub enum SaveBase {
    Existing(StorageVersion),
    Missing,
    ConflictConfirmed { observed: StorageVersion },
}
```

The plain variant of `StorageVersion` wraps the current `ContentFingerprint`, preserving exact plain-folder semantics. Do not compare ciphertext versions to plaintext fingerprints or treat mtime/size as a commit token.

### 8.2 Save algorithm

For a dirty encrypted document:

1. Capture an immutable source snapshot and `Revision` on the foreground thread.
2. Queue a bounded save request containing `DocumentId`, `FileId`, logical path, snapshot revision, exact raw source bytes, expected `StorageVersion`, and `SaveIntent`.
3. The storage adapter serializes the operation under its per-vault mutation mutex.
4. Re-read/hash the current ciphertext backing the logical path immediately before writing. If it differs from the expected version, return Conflict without writing.
5. Encrypt/write through `oxcrypt-core`; never write plaintext to a temporary file.
6. Ensure the vendor write helper has the required file sync and atomic replacement behavior; sync the parent directory where supported and documented. Do not claim universal power-loss durability beyond verified platform behavior.
7. Hash the committed ciphertext and return the new `StorageVersion`.
8. Update the document base only if the committed snapshot revision is still the current revision. If newer edits arrived, remain Dirty and schedule the latest snapshot.
9. Queue index update only after a successful storage commit.

The current plain save contract acknowledges a small cross-platform TOCTOU interval between final check and replacement. The encrypted adapter must be at least as safe and must not silently overwrite a conflict already observed. Cryptomator does not define a cross-client compare-and-swap lock; simultaneous writes by another Cryptomator client are unsupported. InkVault detects observed changes and pauses autosave, but must not claim a global multiwriter transaction guarantee.

### 8.3 Conflict actions

- **Keep Mine:** require a `ConflictToken` representing the latest observed storage version. Re-read immediately before commit; if it changed again, show a new conflict and require confirmation again.
- **Reload Disk:** destructive confirmation; read/decrypt current content, replace source through an external-reload transaction, and reset undo history only according to the existing external-reload contract.
- **Save Copy:** write to a new user-selected logical path with create-new semantics. Never overwrite an existing entry.
- **Retry:** only for an explicitly retryable I/O error. No rapid silent retry loop.
- **Close Without Saving:** explicit destructive confirmation.

### 8.4 Errors and recovery states

Use typed internal errors; UI messages must be concise and must not reveal keys, ciphertext paths, decrypted filenames in logs, or upstream debug text.

| Condition | Required behavior |
|---|---|
| Wrong password or key authentication failure | Do not open; generic unlock message; no file changes |
| Unknown Format 8 version/cipher/KDF bounds | `UnsupportedFormat`/`UnsupportedKdfParameters`; fail closed |
| Container already open in InkVault | Refuse second writer; show owner activation option if available |
| Missing or corrupted ciphertext object | Show a corrupt/missing state; do not open as text and do not autosave over it |
| Observed ciphertext version changed | Conflict; preserve dirty buffer and pause autosave |
| Disk full/permission/replace failure | Keep document dirty and key/session alive; show Retry/Save Copy/Cancel as appropriate |
| SQLCipher cache corruption/schema mismatch | Rebuild cache only; source vault remains authority |
| Internal Trash index invalid or recovery ambiguous | Disable Trash mutation/empty; preserve all objects; show recovery state |
| Missing objects during cloud-sync partial delivery | Treat as incomplete/external modification; pause writes to affected objects; do not auto-recreate |
| Lock/quit with unresolved dirty state | Stay unlocked until user resolves or explicitly discards |

## 9. Domain operations

All mutations pass through `VaultStorage`. UI code must not sequence direct filesystem calls.

### 9.1 Create note/folder

Use the existing localized naming rules (`Untitled.md`, `Untitled 2.md`, `New Folder`, etc.) and no-overwrite semantics. Check logical-path collisions before creating. A successful create returns the new storage version/tree entry before the model marks the item committed.

### 9.2 Rename and move

- Validate the destination as one logical component or a safe relative path.
- Refuse collisions; never replace an existing item implicitly.
- Flush dirty documents before renaming/moving them.
- Keep the runtime `DocumentId` and `FileId` for an app-initiated operation; update logical paths and index state after storage success.
- Rename/move a folder as a domain operation and update descendant logical paths together in the app model.
- Case-only renames and cross-platform normalization collisions must be tested. Use a temporary safe name only inside the storage adapter when the underlying filesystem requires it; never expose a half-renamed state.

### 9.3 Encrypted internal Trash

Cryptomator has no native InkVault Trash manifest. Do not move decrypted data to OS Trash and do not invent a root-level custom vault format. Implement Trash as ordinary encrypted logical files under a reserved hidden directory, `.inkvault-internal/`, with an encrypted `trash-index.json` inside the Cryptomator vault. The directory is hidden from the normal tree, search, and ordinary export. The files remain standard Cryptomator files, so another compatible client can still read the vault.

Reserve `.inkvault-internal` for InkVault. If a user vault already has that path and it is not valid InkVault metadata, refuse encrypted Trash initialization and ask the user to rename the collision; never overwrite it.

Each Trash entry records a random `TrashId`, original logical path, internal trash path, entry kind, deletion time, and state. The index is encrypted by Cryptomator like any other file. Implement the following recoverable state machine:

1. **Move to Trash:** commit an index entry in `PendingMove` state; move the item to a random opaque path under `.inkvault-internal/trash/`; commit `Trashed` state.
2. **Recovery of PendingMove:** if the original exists and the trash target does not, remove the pending intent; if the original is absent and trash target exists, finalize as Trashed; if both or neither exist, preserve all data and require user recovery.
3. **Restore:** check that the original path is still free; commit `PendingRestore`; move the item back; commit removal from the Trash index. If the destination collides, do not overwrite; ask for another destination.
4. **Empty Trash:** commit `Purging` state before deleting the ciphertext object. If a crash occurs, recovery resumes purge. Remove the index entry only after the object is absent. Empty Trash is explicit and irreversible.
5. **Orphan cleanup:** only after the index is valid and recovery completed. Never delete an object when the index is corrupt or the references are ambiguous.

A failure must preserve at least one recoverable copy. Trash-index corruption disables Empty Trash; it must never trigger automatic reinitialization of an empty index.

### 9.4 Import existing folder

Import is non-destructive and creates a new encrypted container at a different destination:

1. Preflight the complete source tree before writing anything.
2. Import regular files and empty directories, including hidden files, `.git`, `.obsidian`, and attachments not shown in the InkVault tree.
3. Do not follow symlinks. Report/block unsupported file types, non-UTF-8 paths, reserved path collisions, or files over 64 MiB; do not silently skip.
4. Preserve exact raw bytes and relative paths for supported entries. v1 does not promise ACL/xattr/hard-link/symlink or arbitrary permission metadata preservation.
5. Copy into a new temporary encrypted container, then verify entry count and BLAKE3 hashes by reading back the decrypted bytes.
6. Self-check and atomically rename the completed container to its final destination.
7. Leave the source folder untouched. Removing plaintext is always a separate user action.

### 9.5 Export decrypted copy

Export is an explicit operation with a clear warning that the destination is no longer protected by InkVault. It exports active user entries, not internal Trash or internal metadata, and preserves exact bytes and relative paths for supported entries.

- Destination must be a new folder; no implicit overwrite or merge.
- Validate every path for containment and cross-platform collisions before writing.
- Write into a visible sibling staging folder, verify count and hashes, then rename it to the destination.
- If export fails, leave the encrypted source unchanged and report any incomplete plaintext staging directory by exact user-visible path. Do not silently delete a failed plaintext export if cleanup fails.
- Unsupported entries cause a clear report/block; no lossy rename or silent skip.
- Before public release, the recovery path must be independently usable without a running InkVault GUI. For the Cryptomator route, the official Cryptomator client itself is the independent recovery path, and the app must also have a tested export operation.

### 9.6 Features gated by storage capabilities

For `CryptomatorV8`, v1 capabilities are fixed:

- supported: internal tree, editor, Markdown parsing/projection, internal links, in-memory image display, local FTS5 search, create/rename/move, encrypted Trash, import/export;
- disabled: Open Externally, Reveal native file, direct third-party editing, managed external workspace, Git operations, external workspace mirrors, plugin operations that persist decrypted content to disk, and any feature that creates plaintext temp files;
- no guarantee: simultaneous writable access from a second Cryptomator client, cloud-sync consistency, multi-device concurrent editing.

The UI must disable unsupported actions with a short explanation, not leave them clickable and fail after the fact. Do not pass an encrypted container root to `GitWorker` as though it were a plain source tree.

## 10. Concurrency and event model

Preserve the existing GPUI architecture: the foreground thread owns UI models and state transitions; blocking I/O, KDF, decrypt/encrypt, scans, parsing, and indexing run in workers.

- One `VaultStorage` handle per open vault; all mutations for that vault serialize through its internal mutex.
- Keep bounded channels. No per-keystroke unbounded save queue.
- Autosave debounce remains 500 ms; explicit save bypasses debounce. A save in flight is not duplicated; newer revisions remain Dirty and are queued after the result.
- The save worker receives immutable byte snapshots and revision tokens, not a mutable editor buffer.
- Search index writes remain serialized by the existing writer and batched/coalesced as today.
- Every async result includes a vault-session generation and relevant `DocumentId`/`Revision`/`QueryGeneration`. Ignore stale results after vault switch, lock, document close, or newer request.
- Watcher events are hints only. The storage backend's reconcile is the authority. On watcher overflow or error, perform a full storage-aware reconcile; if native watching is unavailable, use the existing polling fallback.
- Encrypted watcher events refer to ciphertext paths only. They must never be interpreted as user-visible logical paths.
- No second InkVault process may write the same canonical container path. The current `VaultInstanceLock` is retained and extended as needed.
- The lock does not coordinate with the official Cryptomator application. UI copy must say not to edit the same vault concurrently in another client. Observed external changes enter the normal conflict/reconcile flow.

## 11. UI foundation and interaction model

Use the current GPUI components, themes, keymaps, overlays, dialogs, and localization catalog. Do not add another UI framework or a new editor implementation.

### 11.1 Landing screen

Provide three clear actions:

- Open Existing Vault (detects a standard folder or Cryptomator Format 8 directory);
- Create Standard Vault (existing behavior);
- Create Encrypted Vault (new wizard).

The user must never be asked to choose an internal crypto suite or file format.

### 11.2 Create wizard

Steps: choose parent and name -> passphrase and confirmation -> irreversible-password warning -> create -> self-check -> open.

- The resulting path is a `Name.inkvault/` directory.
- Accept paste and password-manager autofill; do not enforce composition rules.
- Show the 20-code-point minimum for new vaults and a strength hint.
- Make the lost-password warning explicit: there is no server reset or InkVault recovery key in v1.
- Disable Create while validation or storage work is in progress; cancellation must clean up only its own staging directory.

### 11.3 Unlock dialog

- Prompt after acquiring the container lock.
- Do not freeze the UI during scrypt.
- Do not reveal whether a failure was a wrong password versus a damaged authenticated key envelope.
- Cancel releases the lock and clears the password field.
- Do not save the password or auto-unlock a vault on restart.

### 11.4 Workspace

The unlocked encrypted vault uses the same editor and tree UI. Add a persistent lock indicator and a Lock command in the application menu/context. The UI must not show an invented native path for encrypted files. Unsupported capability actions are visibly disabled.

### 11.5 Lock and close UX

Lock/close/quit share one flush-and-resolve flow. If dirty/conflict/error data exists, keep the workspace open until the user resolves it or explicitly chooses Close Without Saving. Do not clear the key or editor buffers before this decision.

### 11.6 Import/export UX

- Import names the source and destination and states that the source will not be changed.
- Show progress and a final report with counts, skipped/unsupported reasons, and verification result.
- Export warns that plaintext will exist at the selected destination and is not protected by InkVault.
- Never auto-open the exported folder in another app.
- Localization keys must be added through the existing i18n catalog/scripts; no hardcoded English strings in the core.

## 12. Platform-specific layer

The supported build matrix remains macOS Apple Silicon, Windows x64, and Linux x64. macOS is the primary UX platform; Windows/Linux must remain build/test healthy.

- Use `app::platform` for native open/save dialogs, path conversion, reveal/open-with-system, app menu, and activation behavior.
- `core::vault::storage` must not depend on GPUI or platform UI APIs.
- Keep unsafe Rust denied workspace-wide. Do not add platform FFI just to improve directory syncing unless the need is proven, isolated, reviewed, and approved by ADR.
- Durability helpers must use platform-appropriate semantics. On Unix, sync file contents before replacement and sync the parent directory where supported. On Windows, use a documented safe API/crate or a reviewed, isolated platform helper; do not pretend Unix `fsync` semantics map literally to NTFS.
- Validate Windows reserved names, drive/UNC paths, alternate data streams, trailing dots/spaces, and case-insensitive collisions during import/export.
- Do not assume macOS path normalization or case sensitivity. Collision validation is deliberately conservative and cross-platform.
- If native watcher support fails, preserve open/read/write and fall back to polling/reconcile. Watcher failure is a warning, not a reason to lose the vault.
- No platform-specific code may persist decrypted files to make image preview or external opening easier.

## 13. Diagnostics, logs, and privacy

The current app has rolling local logs and a `--diagnostics` mode. Keep diagnostics useful, but privacy-first.

Never log passwords, master keys, derived keys, plaintext bytes, note titles, logical paths, search queries, snippets, or decrypted filenames. For encrypted mode, also do not log ciphertext path strings, `jti`, or the exact container path unless the user explicitly exports a diagnostic bundle with informed consent.

Use safe structured fields: operation name, backend kind, duration, byte count, entry count, revision, error category, and a short random in-memory correlation ID. User-facing errors must be mapped from typed error variants; do not call `error.to_string()` on upstream errors in a log or UI path if it can contain filenames or paths.

`oxcrypt-core` currently instruments operations with path/name fields. The vendored build must prevent those events from reaching the app subscriber. Add a hard target filter for `oxcrypt_core` that cannot be overridden by `RUST_LOG`, and keep adapter-level safe events under InkVault targets. Add captured-log tests with known secret fixture names/content and `RUST_LOG=trace`; no secret may appear. Do not rely only on the default production log level.

`--clear-derived-cache` may remove only InkVault-owned derived cache after DB workers are closed. It must never delete or rewrite the vault content. Diagnostics and crash reports must not attach plaintext editor snapshots for encrypted vaults.

## 14. Developer workflow and `just` recipes

`Justfile` remains the human entry point. It already resolves the pinned toolchain through `scripts/cargo_toolchain.sh`; new recipes must use the existing `{{cargo}}` variable instead of calling an arbitrary `cargo` from `PATH`.

Existing primary recipes remain:

```text
just bootstrap
just dev [VAULT_PATH]
just debug-dev [VAULT_PATH]
just perf-dev [VAULT_PATH]
just fmt-check
just audit-source
just clippy
just test
just test-core
just test-search
just deny
just check
just build-release
just release-check
just package-current
just verify-macos
just verify-windows
```

Add these recipes when the backend lands:

```make
# Contract tests for both storage implementations.
test-vault-storage:
    {{cargo}} test -p inkvault-core storage_contract --locked

# Interoperability fixtures generated by the official Cryptomator client.
test-cryptomator-interop:
    {{cargo}} test -p inkvault-core --test cryptomator_interop --locked

# SQLCipher keying, FTS5, WAL/SHM, private session storage.
test-encrypted-index:
    {{cargo}} test -p inkvault-search-index encrypted --locked

# Privacy artifact scan and captured-log assertions.
audit-encrypted-vault:
    bash ./scripts/audit-encrypted-vault.sh

# Repeatable encrypted workload benchmark; output JSON to an ignored artifact directory.
bench-encrypted-vault:
    {{cargo}} run -p inkvault-core --release --example bench_encrypted_vault --locked
```

`just check` must include `audit-encrypted-vault`, all storage contract tests, SQLCipher tests, and interoperability tests once the feature is enabled. `just release-check` must run the full check, release build, and third-party notices generation.

Bootstrap requirements:

- use the Rust toolchain in `rust-toolchain.toml` (`1.98.0` at this snapshot);
- keep `Cargo.lock` committed and use `--locked` for CI, tests, and packaging;
- do not run `cargo generate-lockfile` in a release or feature implementation PR unless a deliberate dependency update is being made;
- install tooling only through the pinned `just bootstrap` recipe;
- inspect `cargo metadata`, `cargo tree -d`, and `cargo deny check` after adding the vendor crate and SQLCipher.

## 15. Test plan and acceptance criteria

### 15.1 Storage contract tests

Run the same logical contract suite against `PlainFolderStorage` and `CryptomatorStorage` where capabilities permit:

- create/read/save/rename/move folder and file;
- no-overwrite create and collision errors;
- exact raw-byte round trip for empty files, Unicode, BOM, LF/CRLF, binary attachments, and large supported files;
- stable logical paths and tree snapshots after reconcile;
- StorageVersion mismatch blocks save;
- clean external change reloads; dirty external change conflicts;
- no symlink traversal;
- empty directories survive import/export;
- app-initiated rename preserves runtime document identity;
- errors leave source data intact.

### 15.2 Cryptomator interoperability tests

Keep versioned, non-sensitive fixtures generated by the official Cryptomator client. Record the official client version, OS, Format 8 `cipherCombo`, fixture hash, and regeneration procedure. Fixtures must contain synthetic notes only.

Tests must cover:

- open official Format 8 `SIV_GCM` and `SIV_CTRMAC` vaults;
- create vault in InkVault and open it in official Cryptomator;
- edit in the other client, then detect/read the change in InkVault;
- Unicode/Cyrillic/CJK/emoji paths, nested folders, empty folders, long-name `.c9s` entries;
- regular text and binary files;
- password normalization and incorrect password;
- tampered config, tampered masterkey, truncated/corrupt object, missing object, and unsupported version;
- password change performed by the official client, followed by a fresh unlock in InkVault;
- no external mount, subprocess, or plaintext workspace is created.

### 15.3 Crash and failure injection

Inject failures at every write boundary:

- staging directory creation;
- masterkey/config file write and sync;
- final container rename;
- encrypted object temp write, sync, replace, and parent-directory sync;
- folder create/move/rename operations that touch multiple ciphertext files;
- each internal Trash index transition and each move/delete step;
- SQLCipher open, key pragma, schema creation, WAL checkpoint, and close;
- import/export write, verification, and final rename.

After each injected failure, reopen the vault and verify that data is either present in the old state, present in the committed new state, or explicitly surfaced in a recovery state. Never auto-create a new empty vault to replace a damaged one. Never garbage-collect ambiguous data.

### 15.4 Security and privacy tests

- Wrong password does not reveal names or create files.
- Bit flips in `vault.cryptomator`, `masterkey.cryptomator`, and encrypted object files fail safely.
- Known plaintext and fixture filenames are absent from the container's encrypted paths, SQLCipher DB, WAL/SHM, temp directories, normal settings/session files, logs, and app-managed crash artifacts.
- SQLCipher key is set before first page/schema access; wrong cache key fails; FTS5 creation succeeds on all targets.
- Lock closes DB connections and clears app-owned buffers/results.
- `RUST_LOG=trace` cannot enable unsafe `oxcrypt_core` path/name logs.
- `OXCRYPT_FAST_KDF=1` cannot cause production vault creation to use weaker parameters.
- Import/export path traversal, symlink, ADS, reserved-name, case-collision, and Unicode-normalization fixtures are rejected safely.
- Two copies of the same `jti` at different canonical paths do not share cache DB or lock state.
- Invalid Trash metadata never causes data deletion.
- No automatic save after an observed storage-version mismatch.

### 15.5 Performance gates

Keep the existing plain-vault baseline unchanged. For encrypted mode measure:

- unlock/KDF latency and peak memory on a reference Mac and the lower-bound supported Windows/Linux systems;
- scan and initial index time for 20k notes / 500 MB text;
- p50/p95/p99 search latency;
- save latency for a small note and the 5 MB fixture;
- memory peak for a 64 MiB object;
- cost of ciphertext fingerprinting and reconcile.

No performance target justifies moving blocking work to the UI thread, skipping authentication checks, or disabling conflict detection.

### 15.6 Release gate

Encrypted vault must not be publicly released until all of the following are true:

1. go/no-go gate passed and recorded;
2. storage contract and interoperability suites pass;
3. all three platform builds/tests pass;
4. SQLCipher/FTS5 and artifact privacy tests pass;
5. import/export exact-byte tests pass;
6. independent review of the adapter, key lifecycle, logs, crash behavior, and upstream patch set is complete;
7. third-party notices include the vendor code and all new dependencies;
8. user-facing password-loss and metadata-leakage warnings are reviewed;
9. a clean install/package smoke test is complete.

If any item fails, keep encrypted-vault UI disabled and do not describe the feature as production-ready.

## 16. Packaging, release, and update policy

The current release model remains: one stable/manual-download channel, no in-app auto-updater, signed/notarized macOS artifacts when credentials are configured, portable Windows/Linux packages when their packaging paths are validated.

- Bump `Cargo.toml` package version and `packager.json` version in the same release PR.
- Use the pinned Rust toolchain and `--locked` for all release builds.
- Generate `THIRD_PARTY_NOTICES.html` with the existing `cargo-about` template. Include MPL-2.0 notices and source availability instructions for `vendor/oxcrypt-core`.
- Do not publish an unsigned official macOS release when signing/notarization is expected; the release job must fail rather than silently downgrade.
- Package and verify the actual artifact through `just package-macos`, `just package-windows`, or `just package-linux`; do not treat a successful `cargo build` as package validation.
- The app does not add file associations or silently register `.md` as the system default editor.
- There is no in-app updater in v1. Updates remain manual downloads from the official release page.
- A future updater, cloud service, sync protocol, or key-recovery service requires a separate threat model and ADR.

## 17. CI/CD and branch policy

The current repository deliberately controls GitHub Actions spend; the workflow snapshot may be manual-dispatch-only. Do not claim that automated PR CI ran if it did not.

For every PR that touches `core::vault`, save logic, search-index, SQLCipher, `oxcrypt-core`, password handling, import/export, diagnostics, or dependencies, the merge checklist requires:

- `just check` on macOS Apple Silicon;
- `just check` on Windows x64;
- `just check` on Linux x64;
- `just build-release` on all three targets;
- the Format 8 interoperability suite on at least macOS and one other target;
- generated third-party notices and `cargo deny check`.

Prefer the existing official GitHub Actions and explicit runner labels rather than `*-latest`. PR jobs receive read-only repository permissions and never receive signing/notarization secrets. Release workflows run only on explicit `v*` tags in a protected release environment. No dependency auto-merge.

If CI automation is enabled later, its required matrix is macOS `macos-26`, Windows `windows-2025`, and Linux `ubuntu-24.04`, with the same pinned Rust toolchain and commands above. Scheduled jobs may run extended property/security tests and publish benchmark JSON as artifacts; harmless timing variance must not be treated as a correctness failure.

Branch protection requires green policy and platform checks. For a single-maintainer period, self-review plus recorded green manual matrix results is acceptable; do not invent a fake second approval.

## 18. Dependency and upstream strategy

### 18.1 Workspace dependency policy

Keep exact pins for foundation-critical crates and keep `Cargo.lock` committed. Avoid new git dependencies: `deny.toml` denies unknown Git sources and unknown registries. Do not add a second async runtime.

For SQLCipher, use one workspace `rusqlite` version (`0.41.0` for this feature decision) rather than maintaining separate 0.40.x and 0.41.x copies. The feature PR must audit the bundled SQLCipher/OpenSSL license graph, FTS5 support, Windows build, and `cargo-about` output. If a license is not already accepted by `deny.toml`, add it only after a documented license review.

### 18.2 Vendored `oxcrypt-core`

- Use a local path dependency from `vendor/oxcrypt-core`; never point Cargo at `main` or an unpinned branch.
- Record the exact upstream commit and SHA-256 of the vendored source archive in `UPSTREAM.md`.
- Preserve the upstream MPL-2.0 license and copyright notices. Changes to MPL-covered files remain under MPL-2.0; keep a patch list and upstream PR/issue links where applicable.
- Keep local changes small and separately named: privacy logging, KDF env override, durability helper, compatibility fixes, and missing API surface only.
- Rebase against upstream only as a dedicated PR with the full compatibility/privacy suite. Do not mix a rebase into UI or product work.
- Review all transitive licenses and advisories. A clean `cargo deny` result is mandatory.
- If the fork grows into a second crypto implementation or cannot be maintained by one or two people, the Cryptomator gate has failed; do not keep adding patches indefinitely.

### 18.3 Source-of-truth order for upstream

1. This handbook and accepted ADRs for InkVault's intended contract.
2. The exact vendored `oxcrypt-core` commit plus local patch list.
3. Format 8 fixtures and official Cryptomator compatibility tests.
4. Official Cryptomator documentation for format semantics.
5. Upstream `main` only as research, never as the build contract.

## 19. MVP, deferred scope, and explicit non-goals

### 19.1 Encrypted-vault v1 includes

- create/open/unlock/lock Cryptomator Format 8 directory vaults;
- ordinary Markdown source editing and current Markdown projection;
- file tree, internal links, in-memory image display, local FTS5 search via SQLCipher;
- storage-version conflict detection and safe save behavior;
- create/rename/move and recoverable internal Trash;
- non-destructive import and verified decrypted export;
- privacy-safe diagnostics and explicit lock behavior;
- tested interoperability with the official Cryptomator client.

### 19.2 Deferred

- password change UI (users can change the password with a compatible Cryptomator client);
- recovery key, password reset, biometric unlock, keychain auto-unlock;
- auto-lock timers;
- streaming/chunked objects larger than 64 MiB;
- Git integration for encrypted vaults;
- Open Externally, live mounts, WebDAV/FUSE/FSKit, third-party direct editing;
- plugins or integrations that persist decrypted content to disk;
- cloud sync guarantees, multi-device coordination, and concurrent multiwriter support;
- one-physical-file container, ZIP/7z/RAR as live storage, generic archive extraction;
- metadata padding, traffic-analysis resistance, or secure erasure guarantees;
- remote accounts, server storage, telemetry of vault content, or background auto-updates.

### 19.3 Explicit non-goals

- Do not build a custom crypto suite while Cryptomator passes the gate.
- Do not create a plaintext working directory as a shortcut to reuse `std::fs`.
- Do not keep a plaintext SQLite/FTS index for encrypted mode, even temporarily in a release build.
- Do not claim that a container directory is a single portable file.
- Do not auto-delete the source folder after import or overwrite a destination during export.
- Do not auto-repair a damaged vault by creating a new empty key/config/index.
- Do not silently downgrade format/cipher/KDF support or skip unsupported files.
- Do not ship the feature before the release gates pass.

## 20. Bootstrap implementation sequence

Implement in this order. Do not skip ahead to UI polish.

### Stage 0 - Baseline and audit

1. Confirm the current workspace passes `just check`, `just build-release`, and the existing three-platform build matrix.
2. Record current `Cargo.lock`, `cargo metadata`, `cargo tree -d`, source-audit output, and baseline benchmarks.
3. Add the encrypted-vault threat model and the gate ADR skeleton; do not add a custom storage implementation yet.

**Exit:** current plain-folder behavior has a green baseline and the gate has a reproducible test plan.

### Stage 1 - `oxcrypt-core` spike

1. Pin a specific upstream commit and vendor only `oxcrypt-core` plus required local source.
2. Disable default async features and confirm no Tokio runtime enters the graph.
3. Inspect the full source and dependency license graph.
4. Build read/list/write/rename tests against official Format 8 fixtures for both cipher combos.
5. Test create-vault configuration against the official Cryptomator client.
6. Patch weak-KDF environment override, unsafe logging fields, and durability behavior.
7. Capture all results in an ADR.

**Exit:** every gate in section 1.3 passes. If not, stop and activate section 1.4.

### Stage 2 - Storage contract with plain backend only

1. Add `StorageVersion`, typed errors, capabilities, and `VaultStorage` contract.
2. Wrap existing plain-folder scan/read/create/rename/move/trash/save in `PlainFolderStorage` without behavior changes.
3. Move `SaveWorker` from direct `PathBuf` writes to the storage contract.
4. Add contract tests that prove the refactor preserves the existing plain-vault behavior.

**Exit:** existing tests pass; no user-visible regression; direct filesystem calls are isolated behind the adapter for operations in scope.

### Stage 3 - Cryptomator adapter, no UI

1. Implement detection and unlock/open in `CryptomatorStorage`.
2. Implement scan/read/storage-version fingerprinting and save/create/rename/move.
3. Add per-vault serialized mutation and typed error mapping.
4. Implement safe path rules and internal Trash state machine.
5. Implement import/export and failure injection.

**Exit:** storage contract, interop, crash, and privacy tests pass without GPUI integration.

### Stage 4 - SQLCipher cache and encrypted session

1. Upgrade the single workspace `rusqlite` pin to the approved version/feature set.
2. Implement encrypted connection initialization and verify FTS5 on all targets.
3. Add encrypted cache identity (`canonical path hash + jti`) separate from the lock identity.
4. Store search index and private per-vault session state only in SQLCipher.
5. Add corrupt-cache rebuild and no-plaintext artifact tests.

**Exit:** SQLCipher/FTS5 builds pass on all targets; no path/body leaks from DB/WAL/SHM/session.

### Stage 5 - App and document integration

1. Replace the editor's implicit native path assumption with `DocumentBacking`.
2. Route load/save/reload/reconcile through `VaultStorage`.
3. Route image display through decrypted in-memory bytes.
4. Remove encrypted-vault access to native path actions, Git, external workspace, and plaintext-temp plugins.
5. Add storage-aware watcher and session-generation checks.

**Exit:** existing editor/Markdown/search behavior remains unchanged for plain vaults; encrypted mode does not create plaintext paths or artifacts.

### Stage 6 - UI workflows

1. Add create encrypted vault wizard and unlock dialog to the landing screen.
2. Add lock indicator, Lock command, password-loss warning, and flush-before-lock/quit flow.
3. Add explicit import/export progress and reports.
4. Disable unsupported capability actions in the UI.
5. Add localization and accessibility/keyboard behavior using existing GPUI conventions.

**Exit:** end-to-end user flows work without blocking the foreground or losing dirty data.

### Stage 7 - Release readiness

1. Run full three-platform checks, interoperability tests, failure injection, privacy artifact scans, and performance tests.
2. Obtain an independent review of the storage adapter, key lifecycle, logs, crash recovery, and vendored patch set.
3. Verify third-party notices and package artifacts.
4. Enable encrypted-vault UI for release only after every release gate passes.

**Exit:** all release-gate items in section 15.6 are documented and green.

## 21. Required ADRs

Create these ADRs as part of implementation; their decisions are not optional:

- **ADR: Cryptomator Format 8 go/no-go** - exact upstream commit, supported cipher combos, fixture provenance, patch list, gate results, and final accept/fallback result.
- **ADR: SQLCipher dependency update** - `rusqlite` version, SQLCipher version, OpenSSL vendoring/license review, FTS5 result, and three-platform build result.
- **ADR: Encrypted session and cache identity** - HKDF context, cache namespace, session tables, close/lock behavior, and corruption rebuild.
- **ADR: Encrypted Trash state machine** - schema version, transitions, crash recovery tests, and reserved path policy.

Do not create an ADR for every method name or local refactor. ADRs are for decisions that affect compatibility, security, data recovery, platform guarantees, or long-term maintenance.

## 22. Architecture rules maintainers must not break without an ADR

1. Plain-folder vaults remain the default and keep their existing source-of-truth behavior.
2. Cryptomator Format 8 is the primary encrypted format; no custom format unless the explicit gate fails.
3. Do not implement cryptographic primitives in InkVault. Use the accepted upstream API or maintained, reviewed crates in the documented fallback.
4. No FUSE/WebDAV/OS mount or external crypto subprocess in the primary implementation.
5. No persistent plaintext working directory and no unencrypted encrypted-vault index/session.
6. `VaultStorage` is the only user-data mutation boundary; UI/editor code does not write files directly.
7. `StorageVersion` is separate from `ContentFingerprint`, `FileId`, `DocumentId`, and database rowids.
8. The vault lock is acquired before KDF, cache recovery, and state-dependent reads. Lock identity is based on canonical container path, not `jti` alone.
9. Every save checks its expected version and never silently overwrites an observed conflict. `mtime + size` is never sufficient.
10. No automatic downgrade for unsupported format/cipher/KDF, and no auto-recreation of damaged vault state.
11. No garbage collection or Empty Trash when metadata/index recovery is ambiguous.
12. Import/export are non-destructive, path-safe, exact-byte for supported entries, and report unsupported entries instead of silently skipping them.
13. Do not log passwords, keys, note content, logical paths, search text, snippets, or upstream path-bearing errors.
14. The upstream `oxcrypt-core` commit is pinned and vendored; no floating Git dependency or unreviewed rebase.
15. SQLCipher+FTS5 and the privacy artifact scan are release blockers, not optional hardening.
16. No concurrent writable editing from a second Cryptomator client or cloud-sync consistency guarantee is promised.
17. The 64 MiB object limit remains until a measured requirement and a streaming design are approved.
18. No updater, cloud account, recovery service, or automatic secret persistence is added without a separate threat model and ADR.
19. Every new dependency must pass `cargo deny`, `cargo tree -d` review, notices generation, and the supported build matrix.
20. The encrypted feature remains disabled in public releases until the independent review and all release gates pass.

## 23. Primary references

The attached project documents remain the source for InkVault's existing editor, save, UI, and product contracts. The external references below were checked for this handbook on 2026-10-27 and are not substitutes for pinned source/tests:

- Cryptomator security architecture and Format 8 vault configuration: https://docs.cryptomator.org/security/architecture/
- Cryptomator vault cryptography: https://docs.cryptomator.org/security/vault/
- Cryptomator vault format history: https://docs.cryptomator.org/misc/vault-format-history/
- `oxcrypt-core` upstream repository, API, MPL-2.0 license, and current security caveat: https://github.com/agucova/oxcrypt
- Mozilla Public License 2.0: https://www.mozilla.org/en-US/MPL/2.0/
- `rusqlite` releases and bundled SQLCipher notes: https://github.com/rusqlite/rusqlite/releases
- SQLCipher key setup contract: https://www.zetetic.net/sqlcipher/sqlcipher-api/index.html
- Argon2 reference for the custom-format fallback only: https://www.rfc-editor.org/rfc/rfc9106.html

---

**Approval rule:** approving this handbook approves the implementation direction and gates, not an assertion that encrypted vaults are already safe or shipped. The first code deliverable is the Stage 1 spike and its recorded go/no-go ADR.
