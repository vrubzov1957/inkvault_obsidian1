//! Storage boundary for user data.
//!
//! The editor-facing contract speaks in logical vault-relative paths and byte snapshots. A backend
//! owns all reads and mutations; callers must never turn an encrypted logical path into a native
//! path. `CryptomatorStorage` is generic over a narrow engine trait so the crypto implementation can
//! be replaced without changing the editor, save state machine, or GPUI screens.

mod cache_key;
mod cryptomator;
mod detection;
mod import_export;
mod operations;
mod oxcrypt;
mod path_validation;
mod plain;
mod types;

pub use cache_key::derive_sqlcipher_cache_key;
pub use cryptomator::{
    CryptomatorEngine, CryptomatorStorage, CryptomatorVaultFactory, EngineObject,
    OpenedCryptomatorVault, create_encrypted_vault, open_encrypted_vault, validate_new_passphrase,
};
pub use detection::{DetectedVaultFormat, detect_vault_format};
pub use operations::{create_folder_in_storage, create_note_in_storage};
pub use oxcrypt::{OxcryptFormat8Engine, OxcryptFormat8Factory, derive_cache_key_for_engine};
pub use path_validation::{collision_key, validate_export_component, validate_logical_path};
pub use plain::PlainFolderStorage;
pub use types::{
    EntryVisibility, ExportIssue, ExportReport, LoadedObject, MAX_OBJECT_BYTES,
    StorageCapabilities, StorageEntry, StorageEntryKind, StorageError, StorageIoKind,
    StorageLocation, StorageSaveError, StorageVersion, TrashId, UnsupportedReason,
    VaultStorageKind,
};

use crate::{VaultRelativePath, vault::VaultTreeSnapshot};
use std::path::Path;

/// Only interface through which the editor/storage layer should mutate user files.
pub trait VaultStorage: Send + Sync {
    fn kind(&self) -> VaultStorageKind;
    fn capabilities(&self) -> StorageCapabilities;
    fn scan(&self, previous: Option<&VaultTreeSnapshot>)
    -> Result<VaultTreeSnapshot, StorageError>;
    fn read(&self, path: &VaultRelativePath) -> Result<LoadedObject, StorageError>;
    fn create_file(
        &self,
        path: &VaultRelativePath,
        bytes: &[u8],
    ) -> Result<StorageVersion, StorageError>;
    fn save_file(
        &self,
        path: &VaultRelativePath,
        bytes: &[u8],
        expected: StorageVersion,
    ) -> Result<StorageVersion, StorageSaveError>;
    fn create_folder(&self, path: &VaultRelativePath) -> Result<(), StorageError>;
    fn rename_or_move(
        &self,
        from: &VaultRelativePath,
        to: &VaultRelativePath,
    ) -> Result<(), StorageError>;
    fn move_to_trash(&self, path: &VaultRelativePath) -> Result<TrashId, StorageError>;
    fn restore_from_trash(&self, id: TrashId) -> Result<VaultRelativePath, StorageError>;
    fn empty_trash(&self, ids: &[TrashId]) -> Result<(), StorageError>;
    fn export(&self, destination: &Path) -> Result<ExportReport, StorageError>;
}
