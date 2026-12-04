//! Concrete Cryptomator Format 8 provider.
//!
//! This module is the only place in InkVault that knows the `oxcrypt-core` API. The editor, save
//! worker, search index and GPUI layers use `VaultStorage` and logical paths only. Replacing the
//! provider therefore does not require changing editor code.

use super::{
    cache_key::derive_sqlcipher_cache_key,
    cryptomator::{CryptomatorEngine, CryptomatorVaultFactory, EngineObject},
    path_validation::{collision_key, validate_export_component, validate_logical_path},
    types::{
        ExportIssue, ExportReport, MAX_OBJECT_BYTES, StorageEntryKind, StorageError,
        StorageLocation, StorageVersion, TrashId, UnsupportedReason,
    },
};
use crate::{
    FileId, VaultRelativePath,
    vault::{
        ImageKind, UnsupportedEntry, VaultNode, VaultNodeFlags, VaultNodeKind, VaultTreeSnapshot,
    },
};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use jsonwebtoken::{Algorithm, Header};
use oxcrypt_core::{
    crypto::keys::MasterKey,
    vault::{
        DirId,
        config::{extract_master_key, validate_vault_claims},
        master_key::create_masterkey_file,
        operations::VaultOperations,
    },
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};
use unicode_normalization::UnicodeNormalization;
use uuid::Uuid;
use zeroize::Zeroizing;

const CONFIG_FILE: &str = "vault.cryptomator";
const MASTER_KEY_FILE: &str = "masterkey.cryptomator";
const DATA_DIR: &str = "d";
const MASTER_KEY_KID: &str = "masterkeyfile:masterkey.cryptomator";
const DEFAULT_SHORTENING_THRESHOLD: usize = 220;
const INTERNAL_DIR: &str = ".inkvault-internal";
const TRASH_DIR: &str = ".inkvault-internal/trash";
const TRASH_INDEX: &str = ".inkvault-internal/trash-index.json";
const CONFIG_LIMIT: u64 = 64 * 1024;
const CIPHERTEXT_OVERHEAD_LIMIT: u64 = 1024 * 1024;

/// One entry of the engine's *complete* logical namespace, as the walk sees it: the logical path,
/// what kind of entry it is, the ciphertext file that backs it (files only) and the directory id
/// (directories only).
///
/// It is a named type rather than an inline tuple because three call sites — the walk itself, the
/// Trash reconciler and the export — pass the same four-field shape around, and an inline tuple
/// that long is unreadable at the point of use.
type ListedEntry = (
    VaultRelativePath,
    StorageEntryKind,
    Option<PathBuf>,
    Option<DirId>,
);

/// The production provider for Cryptomator Format 8. The unlocked library handle is protected by a
/// mutex because its API is synchronous and all operations for one vault must serialize. The
/// master key never leaves the provider except through its scoped, zeroizing cache-key derivation.
pub struct OxcryptFormat8Factory;

pub struct OxcryptFormat8Engine {
    root: PathBuf,
    jti: String,
    operations: Mutex<VaultOperations>,
    trash_available: Mutex<bool>,
}

impl OxcryptFormat8Engine {
    pub fn vault_jti(&self) -> &str {
        &self.jti
    }

    /// Derive the disposable SQLCipher key inside the library's scoped master-key callback. The
    /// path namespace is separate from the cryptographic `jti`: copies of one vault must not share
    /// local caches.
    pub fn derive_cache_key(
        &self,
        canonical_container: &Path,
    ) -> Result<Zeroizing<[u8; 32]>, StorageError> {
        let path_bytes = native_path_bytes(canonical_container);
        let operations = self
            .operations
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?;
        operations
            .master_key()
            .with_raw_key(|raw| derive_sqlcipher_cache_key(raw, &self.jti, &path_bytes))
            .map_err(|_| StorageError::EncryptedCacheUnavailable)?
    }

    fn file_info(
        &self,
        path: &VaultRelativePath,
    ) -> Result<Option<oxcrypt_core::vault::operations::VaultFileInfo>, StorageError> {
        validate_logical_path(path)?;
        let operations = self
            .operations
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?;
        let (parent, name) = match operations.resolve_parent_path(path.0.as_str()) {
            Ok(value) => value,
            Err(_) => return Ok(None),
        };
        let files = operations.list_files(&parent).map_err(map_upstream_error)?;
        Ok(files.into_iter().find(|entry| entry.name == name))
    }

    fn directory_info(
        &self,
        path: &VaultRelativePath,
    ) -> Result<Option<oxcrypt_core::vault::operations::VaultDirectoryInfo>, StorageError> {
        validate_logical_path(path)?;
        let operations = self
            .operations
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?;
        let (parent, name) = match operations.resolve_parent_path(path.0.as_str()) {
            Ok(value) => value,
            Err(_) => return Ok(None),
        };
        let directories = operations
            .list_directories(&parent)
            .map_err(map_upstream_error)?;
        Ok(directories.into_iter().find(|entry| entry.name == name))
    }

    fn current_version_locked(
        operations: &VaultOperations,
        root: &Path,
        path: &VaultRelativePath,
    ) -> Result<Option<StorageVersion>, StorageError> {
        let (parent, name) = match operations.resolve_parent_path(path.0.as_str()) {
            Ok(value) => value,
            Err(_) => return Ok(None),
        };
        let Some(info) = operations
            .list_files(&parent)
            .map_err(map_upstream_error)?
            .into_iter()
            .find(|entry| entry.name == name)
        else {
            return Ok(None);
        };
        let native = info.encrypted_path;
        if !native.starts_with(root) {
            return Err(StorageError::CorruptContainer);
        }
        let metadata = fs::symlink_metadata(&native).map_err(|error| io_error(&error))?;
        let canonical = native.canonicalize().map_err(|error| io_error(&error))?;
        if metadata.file_type().is_symlink() || !metadata.is_file() || !canonical.starts_with(root)
        {
            return Err(StorageError::CorruptObject);
        }
        if metadata.len() > MAX_OBJECT_BYTES.saturating_add(CIPHERTEXT_OVERHEAD_LIMIT) {
            return Err(StorageError::ResourceLimit);
        }
        let mut file = File::open(&native).map_err(|error| io_error(&error))?;
        let mut hasher = blake3::Hasher::new();
        let mut len = 0u64;
        let mut buffer = [0u8; 64 * 1024];
        loop {
            let read = file.read(&mut buffer).map_err(|error| io_error(&error))?;
            if read == 0 {
                break;
            }
            len = len.saturating_add(read as u64);
            hasher.update(&buffer[..read]);
        }
        Ok(Some(StorageVersion::CryptomatorCiphertext {
            blake3: *hasher.finalize().as_bytes(),
            len,
        }))
    }

    fn read_locked(
        operations: &VaultOperations,
        root: &Path,
        path: &VaultRelativePath,
    ) -> Result<EngineObject, StorageError> {
        validate_logical_path(path)?;
        let (parent, name) = operations
            .resolve_parent_path(path.0.as_str())
            .map_err(map_upstream_error)?;
        let file_info = operations
            .list_files(&parent)
            .map_err(map_upstream_error)?
            .into_iter()
            .find(|entry| entry.name == name)
            .ok_or(StorageError::Missing)?;
        if !file_info.encrypted_path.starts_with(root) {
            return Err(StorageError::CorruptContainer);
        }
        let metadata =
            fs::symlink_metadata(&file_info.encrypted_path).map_err(|error| io_error(&error))?;
        let canonical = file_info
            .encrypted_path
            .canonicalize()
            .map_err(|error| io_error(&error))?;
        if metadata.file_type().is_symlink() || !metadata.is_file() || !canonical.starts_with(root)
        {
            return Err(StorageError::CorruptObject);
        }
        if metadata.len() > MAX_OBJECT_BYTES.saturating_add(CIPHERTEXT_OVERHEAD_LIMIT) {
            return Err(StorageError::ResourceLimit);
        }
        let version =
            Self::current_version_locked(operations, root, path)?.ok_or(StorageError::Missing)?;
        let decrypted = operations
            .read_file(&parent, &name)
            .map_err(map_upstream_error)?;
        if decrypted.content.len() as u64 > MAX_OBJECT_BYTES {
            return Err(StorageError::ResourceLimit);
        }
        // The ciphertext may be modified by another Cryptomator client between fingerprinting and
        // decryption. Do not return bytes with a version token that did not describe those bytes.
        if Self::current_version_locked(operations, root, path)? != Some(version) {
            return Err(StorageError::RecoveryRequired);
        }
        let kind = kind_for_path(path);
        Ok(EngineObject {
            bytes: decrypted.content.into(),
            version,
            kind,
            // The same expression the scan uses for this path (`encrypted_path_modified`), so a
            // reader and a scan of one note cannot report two different timestamps for it.
            modified: metadata.modified().ok(),
            stored_len: metadata.len(),
        })
    }

    fn write_locked(
        operations: &VaultOperations,
        root: &Path,
        path: &VaultRelativePath,
        bytes: &[u8],
        create_only: bool,
    ) -> Result<(), StorageError> {
        validate_logical_path(path)?;
        if bytes.len() as u64 > MAX_OBJECT_BYTES {
            return Err(StorageError::ResourceLimit);
        }
        let (parent, name) = operations
            .resolve_parent_path(path.0.as_str())
            .map_err(map_upstream_error)?;
        if create_only
            && operations
                .list_files(&parent)
                .map_err(map_upstream_error)?
                .iter()
                .any(|entry| entry.name == name)
        {
            return Err(StorageError::Collision);
        }
        operations
            .write_file(&parent, &name, bytes)
            .map_err(map_upstream_error)?;
        let info = operations
            .list_files(&parent)
            .map_err(map_upstream_error)?
            .into_iter()
            .find(|entry| entry.name == name)
            .ok_or(StorageError::RecoveryRequired)?;
        let canonical = info
            .encrypted_path
            .canonicalize()
            .map_err(|error| io_error(&error))?;
        if !info.encrypted_path.is_file() || !canonical.starts_with(root) {
            return Err(StorageError::CorruptContainer);
        }
        // `sync_all` flushes the handle, and Windows refuses FlushFileBuffers on a handle opened
        // read-only. The file was just written by the provider, so open it for writing to pay for
        // the flush rather than turning every encrypted create into SyncIncomplete on Windows
        // (iteration 119, the Windows CI job).
        OpenOptions::new()
            .read(true)
            .write(true)
            .open(&info.encrypted_path)
            .and_then(|file| file.sync_all())
            .map_err(|_| StorageError::SyncIncomplete)?;
        if let Some(parent) = info.encrypted_path.parent() {
            sync_parent(parent)?;
        }
        Ok(())
    }

    fn list_all_paths(&self) -> Result<Vec<ListedEntry>, StorageError> {
        let operations = self
            .operations
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?;
        let mut result = Vec::new();
        let mut stack: Vec<(DirId, String)> = vec![(DirId::root(), String::new())];
        while let Some((directory_id, prefix)) = stack.pop() {
            let directories = operations
                .list_directories(&directory_id)
                .map_err(map_upstream_error)?;
            for directory in directories {
                let path = if prefix.is_empty() {
                    directory.name.clone()
                } else {
                    format!("{prefix}/{}", directory.name)
                };
                let relative = VaultRelativePath(path.clone().into());
                result.push((
                    relative,
                    StorageEntryKind::Directory,
                    None,
                    Some(directory.directory_id.clone()),
                ));
                stack.push((directory.directory_id, path));
            }
            let files = operations
                .list_files(&directory_id)
                .map_err(map_upstream_error)?;
            for file in files {
                let path = if prefix.is_empty() {
                    file.name.clone()
                } else {
                    format!("{prefix}/{}", file.name)
                };
                result.push((
                    VaultRelativePath(path.into()),
                    kind_for_name(&file.name),
                    Some(file.encrypted_path),
                    None,
                ));
            }
            let symlinks = operations
                .list_symlinks(&directory_id)
                .map_err(map_upstream_error)?;
            for symlink in symlinks {
                let path = if prefix.is_empty() {
                    symlink.name.clone()
                } else {
                    format!("{prefix}/{}", symlink.name)
                };
                result.push((
                    VaultRelativePath(path.into()),
                    StorageEntryKind::Symlink,
                    None,
                    None,
                ));
            }
        }
        Ok(result)
    }

    fn ensure_trash_index(&self) -> Result<TrashIndex, StorageError> {
        let internal = VaultRelativePath(INTERNAL_DIR.into());
        let index_path = VaultRelativePath(TRASH_INDEX.into());
        if self.directory_info(&internal)?.is_some() {
            return match self.read(&index_path) {
                Ok(object) => serde_json::from_slice(&object.bytes)
                    .map_err(|_| StorageError::RecoveryRequired),
                Err(StorageError::Missing) => Err(StorageError::Collision),
                Err(error) => Err(error),
            };
        }
        self.create_folder_path(&internal)?;
        self.create_folder_path(&VaultRelativePath(TRASH_DIR.into()))?;
        let index = TrashIndex::default();
        self.write_path_create(
            &index_path,
            &serde_json::to_vec(&index).map_err(|_| StorageError::RecoveryRequired)?,
        )?;
        Ok(index)
    }

    fn create_folder_path(&self, path: &VaultRelativePath) -> Result<(), StorageError> {
        let operations = self
            .operations
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?;
        operations
            .create_directory_by_path(path.0.as_str())
            .map(|_| ())
            .map_err(map_upstream_error)
    }

    fn write_path_create(
        &self,
        path: &VaultRelativePath,
        bytes: &[u8],
    ) -> Result<(), StorageError> {
        let operations = self
            .operations
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?;
        Self::write_locked(&operations, &self.root, path, bytes, true)
    }

    fn write_trash_index(&self, index: &TrashIndex) -> Result<(), StorageError> {
        let path = VaultRelativePath(TRASH_INDEX.into());
        let bytes = serde_json::to_vec(index).map_err(|_| StorageError::RecoveryRequired)?;
        let operations = self
            .operations
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?;
        Self::write_locked(&operations, &self.root, &path, &bytes, false)
    }

    fn move_path(
        &self,
        from: &VaultRelativePath,
        to: &VaultRelativePath,
    ) -> Result<(), StorageError> {
        // Determine the entry kind before acquiring the operation lock: file_info/directory_info
        // take that lock themselves, and recursively acquiring it would deadlock the vault worker.
        let is_file = self.file_info(from)?.is_some();
        let is_directory = !is_file && self.directory_info(from)?.is_some();
        let operations = self
            .operations
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?;
        if is_file {
            operations
                .move_file_by_path(from.0.as_str(), to.0.as_str())
                .map_err(map_upstream_error)
        } else if is_directory {
            move_directory_locked(&operations, from.0.as_str(), to.0.as_str())
        } else {
            Err(StorageError::Missing)
        }
    }

    fn delete_path(&self, path: &VaultRelativePath) -> Result<(), StorageError> {
        if self.file_info(path)?.is_some() {
            self.operations
                .lock()
                .map_err(|_| StorageError::WorkerUnavailable)?
                .delete_by_path(path.0.as_str())
                .map_err(map_upstream_error)
        } else if self.directory_info(path)?.is_some() {
            let children = {
                let operations = self
                    .operations
                    .lock()
                    .map_err(|_| StorageError::WorkerUnavailable)?;
                let (parent, name) = operations
                    .resolve_parent_path(path.0.as_str())
                    .map_err(map_upstream_error)?;
                let dir = operations
                    .list_directories(&parent)
                    .map_err(map_upstream_error)?
                    .into_iter()
                    .find(|entry| entry.name == name)
                    .ok_or(StorageError::Missing)?;
                let files = operations
                    .list_files(&dir.directory_id)
                    .map_err(map_upstream_error)?;
                let dirs = operations
                    .list_directories(&dir.directory_id)
                    .map_err(map_upstream_error)?;
                (
                    files
                        .into_iter()
                        .map(|file| VaultRelativePath(format!("{}/{}", path.0, file.name).into()))
                        .collect::<Vec<_>>(),
                    dirs.into_iter()
                        .map(|folder| {
                            VaultRelativePath(format!("{}/{}", path.0, folder.name).into())
                        })
                        .collect::<Vec<_>>(),
                )
            };
            for child in children.0 {
                self.delete_path(&child)?;
            }
            for child in children.1 {
                self.delete_path(&child)?;
            }
            self.operations
                .lock()
                .map_err(|_| StorageError::WorkerUnavailable)?
                .delete_directory_by_path(path.0.as_str())
                .map_err(map_upstream_error)
        } else {
            Err(StorageError::Missing)
        }
    }

    fn recover_trash(&self) -> Result<(), StorageError> {
        let internal = VaultRelativePath(INTERNAL_DIR.into());
        if self.directory_info(&internal)?.is_none() {
            return Ok(());
        }
        let mut index = self.ensure_trash_index()?;
        let mut changed = false;
        let mut cursor = 0;
        while cursor < index.entries.len() {
            let record = index.entries[cursor].clone();
            let original = VaultRelativePath(record.original_path.clone().into());
            let target = VaultRelativePath(record.trash_path.clone().into());
            let original_exists = self.exists(&original)?;
            let target_exists = self.exists(&target)?;
            match record.state {
                TrashState::PendingMove if original_exists && !target_exists => {
                    index.entries.remove(cursor);
                    changed = true;
                    continue;
                }
                TrashState::PendingMove if !original_exists && target_exists => {
                    index.entries[cursor].state = TrashState::Trashed;
                    changed = true;
                }
                TrashState::PendingRestore if original_exists && !target_exists => {
                    index.entries.remove(cursor);
                    changed = true;
                    continue;
                }
                TrashState::PendingRestore if !original_exists && target_exists => {
                    self.move_path(&target, &original)?;
                    index.entries.remove(cursor);
                    changed = true;
                    continue;
                }
                TrashState::Purging => {
                    if target_exists {
                        self.delete_path(&target)?;
                    }
                    index.entries.remove(cursor);
                    changed = true;
                    continue;
                }
                TrashState::Trashed if target_exists => {}
                _ => return Err(StorageError::RecoveryRequired),
            }
            cursor += 1;
        }
        if changed {
            self.write_trash_index(&index)?;
        }
        Ok(())
    }

    fn export_tree(&self, destination: &Path) -> Result<ExportReport, StorageError> {
        if destination.exists() {
            return Err(StorageError::Collision);
        }
        let parent = destination
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let parent = parent.canonicalize().map_err(|error| io_error(&error))?;
        let name = destination
            .file_name()
            .and_then(|value| value.to_str())
            .ok_or(StorageError::InvalidPath)?;
        validate_export_component(name).map_err(|_| StorageError::InvalidPath)?;
        let final_path = parent.join(name);
        let stage = parent.join(format!(
            ".inkvault-export-{}-{}",
            std::process::id(),
            Uuid::new_v4()
        ));
        fs::create_dir(&stage).map_err(|error| io_error(&error))?;
        let mut report = ExportReport::default();
        let mut collisions = HashSet::new();
        let paths = self.list_all_paths()?;
        let result = (|| {
            for (relative, kind, encrypted_path, _) in paths {
                if relative.0.as_str() == INTERNAL_DIR
                    || relative.0.as_str().starts_with(&format!("{INTERNAL_DIR}/"))
                {
                    continue;
                }
                let mut target = stage.clone();
                for component in relative.0.components() {
                    let component = component.as_str();
                    validate_export_component(component).map_err(|reason| {
                        report.issues.push(ExportIssue {
                            location: StorageLocation::VaultRelative(relative.clone()),
                            reason,
                        });
                        StorageError::InvalidPath
                    })?;
                    target.push(component);
                }
                let key = relative
                    .0
                    .as_str()
                    .nfc()
                    .flat_map(char::to_lowercase)
                    .collect::<String>();
                if !collisions.insert(key) {
                    report.issues.push(ExportIssue {
                        location: StorageLocation::VaultRelative(relative.clone()),
                        reason: UnsupportedReason::PathCollision,
                    });
                    continue;
                }
                if kind == StorageEntryKind::Directory {
                    fs::create_dir_all(&target).map_err(|error| io_error(&error))?;
                    report.directories += 1;
                    continue;
                }
                if kind == StorageEntryKind::Symlink {
                    report.issues.push(ExportIssue {
                        location: StorageLocation::VaultRelative(relative.clone()),
                        reason: UnsupportedReason::Symlink,
                    });
                    continue;
                }
                let loaded = self.read(&relative)?;
                if loaded.bytes.len() as u64 > MAX_OBJECT_BYTES {
                    report.issues.push(ExportIssue {
                        location: StorageLocation::VaultRelative(relative.clone()),
                        reason: UnsupportedReason::Oversized,
                    });
                    continue;
                }
                let mut file = OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&target)
                    .map_err(|error| io_error(&error))?;
                file.write_all(&loaded.bytes)
                    .map_err(|error| io_error(&error))?;
                file.sync_all().map_err(|_| StorageError::SyncIncomplete)?;
                let check = fs::read(&target).map_err(|error| io_error(&error))?;
                if blake3::hash(&check) != blake3::hash(&loaded.bytes) {
                    return Err(StorageError::SyncIncomplete);
                }
                report.files += 1;
                report.bytes = report.bytes.saturating_add(loaded.bytes.len() as u64);
                let _ = encrypted_path;
            }
            Ok(())
        })();
        if let Err(error) = result {
            if fs::remove_dir_all(&stage).is_err() {
                return Err(StorageError::RecoveryRequired);
            }
            return Err(error);
        }
        if !report.issues.is_empty() {
            if fs::remove_dir_all(&stage).is_err() {
                return Err(StorageError::RecoveryRequired);
            }
            report.verified = false;
            return Ok(report);
        }
        if final_path.exists() {
            if fs::remove_dir_all(&stage).is_err() {
                return Err(StorageError::RecoveryRequired);
            }
            return Err(StorageError::Collision);
        }
        fs::rename(&stage, &final_path).map_err(|error| io_error(&error))?;
        sync_parent(&parent)?;
        report.verified = true;
        Ok(report)
    }
}

impl CryptomatorVaultFactory for OxcryptFormat8Factory {
    type Engine = OxcryptFormat8Engine;

    fn create_container(&self, staging_root: &Path, passphrase: &str) -> Result<(), StorageError> {
        if passphrase.chars().count() < 20 {
            return Err(StorageError::ResourceLimit);
        }
        // Upstream's optional fast-KDF environment override is not accepted in a production
        // process. Refuse creation rather than silently generating a weaker masterkey.
        ensure_no_weak_kdf_override()?;
        if !staging_root.is_dir() {
            return Err(StorageError::CorruptContainer);
        }
        let master_key = MasterKey::random().map_err(|_| StorageError::AuthenticationFailed)?;
        let master_key_file = create_masterkey_file(&master_key, passphrase)
            .map_err(|_| StorageError::AuthenticationFailed)?;
        let jti = Uuid::new_v4().to_string();
        let claims = json!({
            "format": 8,
            "jti": jti,
            "cipherCombo": "SIV_GCM",
            "shorteningThreshold": DEFAULT_SHORTENING_THRESHOLD
        });
        let mut header = Header::new(Algorithm::HS256);
        header.kid = Some(MASTER_KEY_KID.to_owned());
        let signing_key = master_key
            .create_jwt_encoding_key()
            .map_err(|_| StorageError::AuthenticationFailed)?;
        let config = jsonwebtoken::encode(&header, &claims, &signing_key)
            .map_err(|_| StorageError::CorruptContainer)?;
        fs::create_dir(staging_root.join(DATA_DIR)).map_err(|error| io_error(&error))?;
        write_new_durable(
            &staging_root.join(MASTER_KEY_FILE),
            master_key_file.as_bytes(),
        )?;
        write_new_durable(&staging_root.join(CONFIG_FILE), config.as_bytes())?;
        sync_parent(staging_root)?;
        // Reopen through the same provider before the caller commits the staging directory.
        let engine = self.unlock(staging_root, passphrase)?;
        let probe = VaultRelativePath(".inkvault-create-self-check".into());
        engine.create_file(&probe, b"format-8-self-check")?;
        let readback = engine.read(&probe)?;
        engine.delete_file(&probe)?;
        if readback.bytes.as_ref() != b"format-8-self-check" {
            return Err(StorageError::CorruptObject);
        }
        Ok(())
    }

    fn unlock(
        &self,
        container_root: &Path,
        passphrase: &str,
    ) -> Result<Self::Engine, StorageError> {
        ensure_no_weak_kdf_override()?;
        let root = container_root
            .canonicalize()
            .map_err(|error| io_error(&error))?;
        let config_path = root.join(CONFIG_FILE);
        let key_path = root.join(MASTER_KEY_FILE);
        let config_meta = fs::symlink_metadata(&config_path).map_err(|error| io_error(&error))?;
        let key_meta = fs::symlink_metadata(&key_path).map_err(|error| io_error(&error))?;
        let data_meta =
            fs::symlink_metadata(root.join(DATA_DIR)).map_err(|error| io_error(&error))?;
        if config_meta.file_type().is_symlink()
            || key_meta.file_type().is_symlink()
            || data_meta.file_type().is_symlink()
            || !config_meta.is_file()
            || !key_meta.is_file()
            || !data_meta.is_dir()
            || config_meta.len() > CONFIG_LIMIT
            || key_meta.len() > CONFIG_LIMIT
        {
            return Err(StorageError::CorruptContainer);
        }
        validate_masterkey_kdf(&key_path)?;
        let config = fs::read_to_string(&config_path).map_err(|error| io_error(&error))?;
        let header =
            jsonwebtoken::decode_header(&config).map_err(|_| StorageError::CorruptContainer)?;
        if header.kid.as_deref() != Some(MASTER_KEY_KID) {
            return Err(StorageError::UnsupportedFormat);
        }
        let master_key = extract_master_key(&root, passphrase)
            .map_err(|_| StorageError::AuthenticationFailed)?;
        let claims = validate_vault_claims(&config, &master_key)
            .map_err(|_| StorageError::AuthenticationFailed)?;
        if claims.format() != 8 {
            return Err(StorageError::UnsupportedFormat);
        }
        let cipher = claims
            .cipher_combo()
            .ok_or(StorageError::UnsupportedFormat)?;
        let shortening_threshold = claims.shortening_threshold();
        if !(64..=4096).contains(&shortening_threshold) {
            return Err(StorageError::UnsupportedFormat);
        }
        let payload = config
            .split('.')
            .nth(1)
            .ok_or(StorageError::CorruptContainer)?;
        let payload = URL_SAFE_NO_PAD
            .decode(payload)
            .map_err(|_| StorageError::CorruptContainer)?;
        let claims_json: Value =
            serde_json::from_slice(&payload).map_err(|_| StorageError::CorruptContainer)?;
        let jti = claims_json
            .get("jti")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty() && value.len() <= 128)
            .ok_or(StorageError::CorruptContainer)?
            .to_owned();
        let operations =
            VaultOperations::with_options(&root, master_key, shortening_threshold, cipher);
        let engine = OxcryptFormat8Engine {
            root,
            jti,
            operations: Mutex::new(operations),
            trash_available: Mutex::new(true),
        };
        // A container whose Trash cannot be reconciled still opens: the entries stay where they are
        // and the adapter reports the Trash as unavailable rather than refusing the vault.
        if engine.recover_trash().is_err()
            && let Ok(mut available) = engine.trash_available.lock()
        {
            *available = false;
        }
        Ok(engine)
    }
}

impl CryptomatorEngine for OxcryptFormat8Engine {
    fn trash_available(&self) -> bool {
        self.trash_available
            .lock()
            .map(|value| *value)
            .unwrap_or(false)
    }

    fn scan(
        &self,
        previous: Option<&VaultTreeSnapshot>,
    ) -> Result<VaultTreeSnapshot, StorageError> {
        let previous_ids = previous
            .map(|snapshot| {
                snapshot
                    .nodes
                    .iter()
                    .map(|node| (node.relative_path.clone(), node.id))
                    .collect::<HashMap<_, _>>()
            })
            .unwrap_or_default();
        let mut next_id = previous
            .map(|snapshot| {
                snapshot
                    .nodes
                    .iter()
                    .map(|node| node.id.0)
                    .max()
                    .unwrap_or(0)
                    .saturating_add(1)
            })
            .unwrap_or(1);
        let mut nodes = Vec::new();
        let mut unsupported = Vec::new();
        let mut children: HashMap<Option<FileId>, Vec<FileId>> = HashMap::new();
        let operations = self
            .operations
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?;
        let mut stack: Vec<(DirId, String, Option<FileId>)> =
            vec![(DirId::root(), String::new(), None)];
        while let Some((directory_id, prefix, parent)) = stack.pop() {
            let directories = operations
                .list_directories(&directory_id)
                .map_err(map_upstream_error)?;
            for directory in directories {
                let name = directory.name.clone();
                let path_text = if prefix.is_empty() {
                    name.clone()
                } else {
                    format!("{prefix}/{name}")
                };
                if is_internal_path(&path_text) || is_hidden_directory(&name) {
                    continue;
                }
                let path = VaultRelativePath(path_text.clone().into());
                if validate_logical_path(&path).is_err() {
                    unsupported.push(UnsupportedEntry {
                        location: StorageLocation::VaultRelative(path),
                        display_name: name,
                        reason: UnsupportedReason::InvalidPath,
                    });
                    continue;
                }
                let id = previous_ids.get(&path).copied().unwrap_or_else(|| {
                    let id = FileId(next_id);
                    next_id = next_id.saturating_add(1);
                    id
                });
                let modified = encrypted_path_modified(&directory.encrypted_path);
                nodes.push(VaultNode {
                    id,
                    parent,
                    name,
                    relative_path: path,
                    kind: VaultNodeKind::Folder,
                    flags: VaultNodeFlags::None,
                    created: None,
                    modified,
                    size: 0,
                });
                children.entry(parent).or_default().push(id);
                stack.push((directory.directory_id, path_text, Some(id)));
            }
            let files = operations
                .list_files(&directory_id)
                .map_err(map_upstream_error)?;
            for file in files {
                let path_text = if prefix.is_empty() {
                    file.name.clone()
                } else {
                    format!("{prefix}/{}", file.name)
                };
                if is_internal_path(&path_text) || is_ignored_file(&file.name) {
                    continue;
                }
                let path = VaultRelativePath(path_text.into());
                if validate_logical_path(&path).is_err() {
                    unsupported.push(UnsupportedEntry {
                        location: StorageLocation::VaultRelative(path),
                        display_name: file.name,
                        reason: UnsupportedReason::InvalidPath,
                    });
                    continue;
                }
                if file.encrypted_size > MAX_OBJECT_BYTES.saturating_add(CIPHERTEXT_OVERHEAD_LIMIT)
                {
                    unsupported.push(UnsupportedEntry {
                        location: StorageLocation::VaultRelative(path),
                        display_name: file.name,
                        reason: UnsupportedReason::Oversized,
                    });
                    continue;
                }
                let kind = match kind_for_name(&file.name) {
                    StorageEntryKind::Markdown => VaultNodeKind::Markdown,
                    StorageEntryKind::Image(kind) => VaultNodeKind::Image(kind),
                    StorageEntryKind::OpaqueRegularFile => {
                        unsupported.push(UnsupportedEntry {
                            location: StorageLocation::VaultRelative(path),
                            display_name: file.name,
                            reason: UnsupportedReason::UnsupportedFileType,
                        });
                        continue;
                    }
                    StorageEntryKind::Directory | StorageEntryKind::Symlink => {
                        unsupported.push(UnsupportedEntry {
                            location: StorageLocation::VaultRelative(path),
                            display_name: file.name,
                            reason: UnsupportedReason::UnsupportedFileType,
                        });
                        continue;
                    }
                };
                let id = previous_ids.get(&path).copied().unwrap_or_else(|| {
                    let id = FileId(next_id);
                    next_id = next_id.saturating_add(1);
                    id
                });
                let modified = encrypted_path_modified(&file.encrypted_path);
                nodes.push(VaultNode {
                    id,
                    parent,
                    name: file.name,
                    relative_path: path,
                    kind,
                    flags: VaultNodeFlags::None,
                    created: None,
                    modified,
                    size: file.encrypted_size,
                });
                children.entry(parent).or_default().push(id);
            }
        }
        nodes.sort_by(|a, b| {
            let folder_a = matches!(a.kind, VaultNodeKind::Folder);
            let folder_b = matches!(b.kind, VaultNodeKind::Folder);
            folder_b
                .cmp(&folder_a)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
                .then_with(|| a.name.cmp(&b.name))
        });
        Ok(VaultTreeSnapshot {
            version: previous.map_or(1, |snapshot| snapshot.version.wrapping_add(1)),
            nodes: nodes.into(),
            root_children: children.remove(&None).unwrap_or_default().into(),
            unsupported: unsupported.into(),
        })
    }

    fn exists(&self, path: &VaultRelativePath) -> Result<bool, StorageError> {
        Ok(self.file_info(path)?.is_some() || self.directory_info(path)?.is_some())
    }

    fn has_collision(&self, path: &VaultRelativePath) -> Result<bool, StorageError> {
        let wanted = collision_key(path)?
            .nfc()
            .flat_map(char::to_lowercase)
            .collect::<String>();
        for (existing, _, _, _) in self.list_all_paths()? {
            let key = existing
                .0
                .as_str()
                .nfc()
                .flat_map(char::to_lowercase)
                .collect::<String>();
            if key == wanted {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn current_version(
        &self,
        path: &VaultRelativePath,
    ) -> Result<Option<StorageVersion>, StorageError> {
        let operations = self
            .operations
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?;
        Self::current_version_locked(&operations, &self.root, path)
    }

    fn read(&self, path: &VaultRelativePath) -> Result<EngineObject, StorageError> {
        let operations = self
            .operations
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?;
        Self::read_locked(&operations, &self.root, path)
    }

    fn create_file(
        &self,
        path: &VaultRelativePath,
        bytes: &[u8],
    ) -> Result<StorageVersion, StorageError> {
        if self.exists(path)? {
            return Err(StorageError::Collision);
        }
        let operations = self
            .operations
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?;
        Self::write_locked(&operations, &self.root, path, bytes, true)?;
        Self::current_version_locked(&operations, &self.root, path)?
            .ok_or(StorageError::RecoveryRequired)
    }

    fn write_file(&self, path: &VaultRelativePath, bytes: &[u8]) -> Result<(), StorageError> {
        let operations = self
            .operations
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?;
        Self::write_locked(&operations, &self.root, path, bytes, false)
    }

    fn delete_file(&self, path: &VaultRelativePath) -> Result<(), StorageError> {
        self.operations
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?
            .delete_by_path(path.0.as_str())
            .map_err(map_upstream_error)
    }

    fn create_folder(&self, path: &VaultRelativePath) -> Result<(), StorageError> {
        let operations = self
            .operations
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?;
        operations
            .create_directory_by_path(path.0.as_str())
            .map(|_| ())
            .map_err(map_upstream_error)
    }

    fn rename_or_move(
        &self,
        from: &VaultRelativePath,
        to: &VaultRelativePath,
    ) -> Result<(), StorageError> {
        validate_logical_path(from)?;
        validate_logical_path(to)?;
        if self.file_info(from)?.is_some() {
            self.operations
                .lock()
                .map_err(|_| StorageError::WorkerUnavailable)?
                .move_file_by_path(from.0.as_str(), to.0.as_str())
                .map_err(map_upstream_error)
        } else if self.directory_info(from)?.is_some() {
            let operations = self
                .operations
                .lock()
                .map_err(|_| StorageError::WorkerUnavailable)?;
            move_directory_locked(&operations, from.0.as_str(), to.0.as_str())
        } else {
            Err(StorageError::Missing)
        }
    }

    fn move_to_trash(&self, path: &VaultRelativePath) -> Result<TrashId, StorageError> {
        if !*self
            .trash_available
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?
        {
            return Err(StorageError::RecoveryRequired);
        }
        if is_internal_path(path.0.as_str()) {
            return Err(StorageError::InvalidPath);
        }
        let mut index = self.ensure_trash_index()?;
        if !self.exists(path)? {
            return Err(StorageError::Missing);
        }
        let id = Uuid::new_v4();
        let id_bytes = *id.as_bytes();
        let trash_path = VaultRelativePath(format!("{TRASH_DIR}/{id}").into());
        let is_directory = self.directory_info(path)?.is_some();
        index.entries.push(TrashRecord {
            id: id.to_string(),
            original_path: path.0.to_string(),
            trash_path: trash_path.0.to_string(),
            directory: is_directory,
            state: TrashState::PendingMove,
            deleted_unix_ms: now_ms(),
        });
        self.write_trash_index(&index)?;
        self.move_path(path, &trash_path)?;
        let record = index
            .entries
            .iter_mut()
            .find(|entry| entry.id == id.to_string())
            .ok_or(StorageError::RecoveryRequired)?;
        record.state = TrashState::Trashed;
        self.write_trash_index(&index)?;
        Ok(TrashId(id_bytes))
    }

    fn restore_from_trash(&self, id: TrashId) -> Result<VaultRelativePath, StorageError> {
        if !*self
            .trash_available
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?
        {
            return Err(StorageError::RecoveryRequired);
        }
        let mut index = self.ensure_trash_index()?;
        let id_text = Uuid::from_bytes(id.0).to_string();
        let position = index
            .entries
            .iter()
            .position(|entry| entry.id == id_text && entry.state == TrashState::Trashed)
            .ok_or(StorageError::Missing)?;
        let original = VaultRelativePath(index.entries[position].original_path.clone().into());
        let target = VaultRelativePath(index.entries[position].trash_path.clone().into());
        if self.exists(&original)? {
            return Err(StorageError::Collision);
        }
        index.entries[position].state = TrashState::PendingRestore;
        self.write_trash_index(&index)?;
        self.move_path(&target, &original)?;
        index.entries.remove(position);
        self.write_trash_index(&index)?;
        Ok(original)
    }

    fn empty_trash(&self, ids: &[TrashId]) -> Result<(), StorageError> {
        if !*self
            .trash_available
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?
        {
            return Err(StorageError::RecoveryRequired);
        }
        let mut index = self.ensure_trash_index()?;
        for id in ids {
            let id_text = Uuid::from_bytes(id.0).to_string();
            let Some(position) = index.entries.iter().position(|entry| entry.id == id_text) else {
                continue;
            };
            index.entries[position].state = TrashState::Purging;
            self.write_trash_index(&index)?;
            let target = VaultRelativePath(index.entries[position].trash_path.clone().into());
            if self.exists(&target)? {
                self.delete_path(&target)?;
            }
            index.entries.remove(position);
            self.write_trash_index(&index)?;
        }
        Ok(())
    }

    fn export(&self, destination: &Path) -> Result<ExportReport, StorageError> {
        self.export_tree(destination)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct TrashIndex {
    version: u32,
    entries: Vec<TrashRecord>,
}
impl Default for TrashIndex {
    fn default() -> Self {
        Self {
            version: 1,
            entries: Vec::new(),
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct TrashRecord {
    id: String,
    original_path: String,
    trash_path: String,
    directory: bool,
    state: TrashState,
    deleted_unix_ms: u128,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum TrashState {
    PendingMove,
    Trashed,
    PendingRestore,
    Purging,
}

/// Move a directory through the upstream synchronous API.
///
/// Upstream exposes `rename_directory_by_path` (same parent) and `move_file`, but no cross-parent
/// directory move. The adapter composes one from those primitives: create the destination directory,
/// move files, recurse into child directories, recreate symlinks, then remove the empty source. A
/// failure leaves at least one complete copy because every child is moved only after the destination
/// parent exists and a move across directories creates before deleting.
///
/// This is deliberately not presented as atomic: Cryptomator has no multi-entry transaction. The
/// caller serializes mutations and a partial result is surfaced as `RecoveryRequired` rather than
/// silently reported as success.
fn move_directory_locked(
    operations: &VaultOperations,
    from: &str,
    to: &str,
) -> Result<(), StorageError> {
    let (from_parent, from_name) = operations
        .resolve_parent_path(from)
        .map_err(map_upstream_error)?;
    let (to_parent, to_name) = operations
        .resolve_parent_path(to)
        .map_err(map_upstream_error)?;
    if from_parent == to_parent {
        return operations
            .rename_directory_by_path(from, &to_name)
            .map_err(map_upstream_error);
    }
    let source = operations
        .list_directories(&from_parent)
        .map_err(map_upstream_error)?
        .into_iter()
        .find(|entry| entry.name == from_name)
        .ok_or(StorageError::Missing)?;
    if operations
        .list_directories(&to_parent)
        .map_err(map_upstream_error)?
        .iter()
        .any(|entry| entry.name == to_name)
    {
        return Err(StorageError::Collision);
    }
    let destination = operations
        .create_directory(&to_parent, &to_name)
        .map_err(map_upstream_error)?;
    let result = (|| -> Result<(), StorageError> {
        for file in operations
            .list_files(&source.directory_id)
            .map_err(map_upstream_error)?
        {
            operations
                .move_file(&source.directory_id, &file.name, &destination)
                .map_err(map_upstream_error)?;
        }
        for directory in operations
            .list_directories(&source.directory_id)
            .map_err(map_upstream_error)?
        {
            move_directory_locked(
                operations,
                &format!("{from}/{}", directory.name),
                &format!("{to}/{}", directory.name),
            )?;
        }
        for symlink in operations
            .list_symlinks(&source.directory_id)
            .map_err(map_upstream_error)?
        {
            let target = operations
                .read_symlink(&source.directory_id, &symlink.name)
                .map_err(map_upstream_error)?;
            operations
                .create_symlink(&destination, &symlink.name, &target)
                .map_err(map_upstream_error)?;
            operations
                .delete_symlink(&source.directory_id, &symlink.name)
                .map_err(map_upstream_error)?;
        }
        operations
            .delete_directory(&from_parent, &from_name)
            .map_err(map_upstream_error)
    })();
    result.map_err(|_| StorageError::RecoveryRequired)
}

fn validate_masterkey_kdf(path: &Path) -> Result<(), StorageError> {
    let metadata = fs::metadata(path).map_err(|error| io_error(&error))?;
    if metadata.len() > CONFIG_LIMIT {
        return Err(StorageError::CorruptContainer);
    }
    let value: Value = serde_json::from_slice(&fs::read(path).map_err(|error| io_error(&error))?)
        .map_err(|_| StorageError::CorruptContainer)?;
    // Cryptomator's `scryptCostParam` is N, not log2(N): official Format 8 files contain 32768.
    // Accept only a power of two in [2^10, 2^18] so an untrusted file cannot force an unbounded
    // allocation before the key is authenticated.
    let n = value
        .get("scryptCostParam")
        .and_then(Value::as_u64)
        .ok_or(StorageError::UnsupportedKdfParameters)?;
    let r = value
        .get("scryptBlockSize")
        .and_then(Value::as_u64)
        .ok_or(StorageError::UnsupportedKdfParameters)?;
    // Cryptomator always uses p = 1. Older writers omit the field entirely, and `oxcrypt-core`'s
    // `MasterKeyFile` has no `scryptParallelization` member, so a missing field means the default
    // rather than "unsupported". A present field must still say 1.
    let p = match value.get("scryptParallelization") {
        None => 1,
        Some(value) => value
            .as_u64()
            .ok_or(StorageError::UnsupportedKdfParameters)?,
    };
    if !(1024..=262_144).contains(&n) || !n.is_power_of_two() || r != 8 || p != 1 {
        return Err(StorageError::UnsupportedKdfParameters);
    }
    Ok(())
}

fn ensure_no_weak_kdf_override() -> Result<(), StorageError> {
    // Upstream builds may expose this environment override for development fixtures. Until the
    // vendored upstream patch removes it, fail closed for both create and unlock in production.
    if std::env::var_os("OXCRYPT_FAST_KDF").is_some() {
        return Err(StorageError::UnsupportedKdfParameters);
    }
    Ok(())
}

fn kind_for_path(path: &VaultRelativePath) -> StorageEntryKind {
    kind_for_name(path.file_name())
}
fn kind_for_name(name: &str) -> StorageEntryKind {
    match Path::new(name)
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "md" => StorageEntryKind::Markdown,
        "png" => StorageEntryKind::Image(ImageKind::Png),
        "jpg" | "jpeg" => StorageEntryKind::Image(ImageKind::Jpeg),
        "webp" => StorageEntryKind::Image(ImageKind::Webp),
        "gif" => StorageEntryKind::Image(ImageKind::Gif),
        "svg" => StorageEntryKind::Image(ImageKind::Svg),
        _ => StorageEntryKind::OpaqueRegularFile,
    }
}
fn is_hidden_directory(name: &str) -> bool {
    matches!(name, ".git" | ".obsidian" | ".inkvault" | INTERNAL_DIR)
}
fn is_ignored_file(name: &str) -> bool {
    matches!(name, ".DS_Store" | "Thumbs.db" | "desktop.ini")
}
fn is_internal_path(path: &str) -> bool {
    path == INTERNAL_DIR || path.starts_with(&format!("{INTERNAL_DIR}/"))
}
fn encrypted_path_modified(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).ok()?.modified().ok()
}
fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

fn write_new_durable(path: &Path, bytes: &[u8]) -> Result<(), StorageError> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| io_error(&error))?;
    file.write_all(bytes).map_err(|error| io_error(&error))?;
    file.sync_all().map_err(|_| StorageError::SyncIncomplete)?;
    if let Some(parent) = path.parent() {
        sync_parent(parent)?;
    }
    Ok(())
}
fn sync_parent(path: &Path) -> Result<(), StorageError> {
    #[cfg(unix)]
    {
        File::open(path)
            .and_then(|directory| directory.sync_all())
            .map_err(|_| StorageError::SyncIncomplete)?;
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
    Ok(())
}

fn io_error(error: &std::io::Error) -> StorageError {
    StorageError::Io {
        kind: super::types::StorageIoKind::from_io(error),
    }
}
fn map_upstream_error<E: std::fmt::Debug>(_: E) -> StorageError {
    StorageError::Io {
        kind: super::types::StorageIoKind::Other,
    }
}

#[cfg(unix)]
fn native_path_bytes(path: &Path) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    path.as_os_str().as_bytes().to_vec()
}
#[cfg(windows)]
fn native_path_bytes(path: &Path) -> Vec<u8> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str()
        .encode_wide()
        .flat_map(u16::to_le_bytes)
        .collect()
}

pub fn derive_cache_key_for_engine(
    engine: &OxcryptFormat8Engine,
    root: &Path,
) -> Result<Zeroizing<[u8; 32]>, StorageError> {
    engine.derive_cache_key(root)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn masterkey_file(cost: u64, block: u64, parallel: u64) -> String {
        serde_json::json!({
            "scryptCostParam": cost,
            "scryptBlockSize": block,
            "scryptParallelization": parallel,
        })
        .to_string()
    }

    #[test]
    fn validates_cryptomator_scrypt_cost_as_power_of_two_n_in_the_documented_range() {
        let dir = tempdir().expect("tempdir");
        let path = dir.path().join("masterkey.cryptomator");
        // Official Format 8 default: N = 2^15.
        std::fs::write(&path, masterkey_file(32_768, 8, 1)).expect("write fixture");
        assert_eq!(validate_masterkey_kdf(&path), Ok(()));
        std::fs::write(&path, masterkey_file(1024, 8, 1)).expect("write fixture");
        assert_eq!(validate_masterkey_kdf(&path), Ok(()));
        std::fs::write(&path, masterkey_file(262_144, 8, 1)).expect("write fixture");
        assert_eq!(validate_masterkey_kdf(&path), Ok(()));

        // A log2 value (15) is not N and must not be accepted.
        std::fs::write(&path, masterkey_file(15, 8, 1)).expect("write fixture");
        assert_eq!(
            validate_masterkey_kdf(&path),
            Err(StorageError::UnsupportedKdfParameters)
        );
        std::fs::write(&path, masterkey_file(512, 8, 1)).expect("write fixture");
        assert_eq!(
            validate_masterkey_kdf(&path),
            Err(StorageError::UnsupportedKdfParameters)
        );
        std::fs::write(&path, masterkey_file(524_288, 8, 1)).expect("write fixture");
        assert_eq!(
            validate_masterkey_kdf(&path),
            Err(StorageError::UnsupportedKdfParameters)
        );
        std::fs::write(&path, masterkey_file(1000, 8, 1)).expect("write fixture");
        assert_eq!(
            validate_masterkey_kdf(&path),
            Err(StorageError::UnsupportedKdfParameters)
        );
        std::fs::write(&path, masterkey_file(32_768, 7, 1)).expect("write fixture");
        assert_eq!(
            validate_masterkey_kdf(&path),
            Err(StorageError::UnsupportedKdfParameters)
        );
        std::fs::write(&path, masterkey_file(32_768, 8, 2)).expect("write fixture");
        assert_eq!(
            validate_masterkey_kdf(&path),
            Err(StorageError::UnsupportedKdfParameters)
        );
    }
}
