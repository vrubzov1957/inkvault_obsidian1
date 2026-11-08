use super::{
    VaultStorage,
    detection::{DetectedVaultFormat, detect_vault_format},
    path_validation::{collision_key, validate_export_component, validate_logical_path},
    types::{
        ExportReport, LoadedObject, MAX_OBJECT_BYTES, StorageCapabilities, StorageEntryKind,
        StorageError, StorageSaveError, StorageVersion, TrashId, VaultStorageKind,
    },
};
use crate::{
    CoreError, VaultRelativePath,
    vault::{VaultInstanceLock, VaultTreeSnapshot},
};
use std::{
    fs::{self, OpenOptions},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::SystemTime,
};
use zeroize::Zeroizing;

static SELF_CHECK_SEQUENCE: AtomicU64 = AtomicU64::new(1);
static CREATE_SEQUENCE: AtomicU64 = AtomicU64::new(1);

/// A decrypted object returned by the crypto engine. `version` must fingerprint the exact
/// ciphertext backing this logical path, not the decrypted bytes or modification time.
#[derive(Clone, Debug)]
pub struct EngineObject {
    pub bytes: Arc<[u8]>,
    pub version: StorageVersion,
    pub kind: StorageEntryKind,
    /// The stored (ciphertext) entry's mtime, as the engine's own scan reports it for this path.
    /// Carried through so a reader records what a scan would report; see `LoadedObject::modified`.
    pub modified: Option<SystemTime>,
    /// The stored (ciphertext) entry's length, which is what `VaultNode::size` carries for an
    /// encrypted vault.
    pub stored_len: u64,
}

/// Narrow boundary between InkVault's storage policy and a Cryptomator implementation.
///
/// The engine owns Format 8 parsing, KDF bounds, key handling, encrypted-name mapping, file
/// encryption, and ciphertext path resolution. It must not return decrypted native paths or log
/// decrypted names. A future `oxcrypt-core` bridge implements this trait; changing the crypto
/// library then changes only that bridge, not the editor-facing storage contract.
pub trait CryptomatorEngine: Send + Sync {
    fn trash_available(&self) -> bool {
        true
    }
    fn scan(&self, previous: Option<&VaultTreeSnapshot>)
    -> Result<VaultTreeSnapshot, StorageError>;
    fn exists(&self, path: &VaultRelativePath) -> Result<bool, StorageError>;
    /// Must include hidden/preserved logical entries and cross-platform case/normalization collisions.
    fn has_collision(&self, path: &VaultRelativePath) -> Result<bool, StorageError>;
    fn current_version(
        &self,
        path: &VaultRelativePath,
    ) -> Result<Option<StorageVersion>, StorageError>;
    fn read(&self, path: &VaultRelativePath) -> Result<EngineObject, StorageError>;
    fn create_file(
        &self,
        path: &VaultRelativePath,
        bytes: &[u8],
    ) -> Result<StorageVersion, StorageError>;
    fn write_file(&self, path: &VaultRelativePath, bytes: &[u8]) -> Result<(), StorageError>;
    fn delete_file(&self, path: &VaultRelativePath) -> Result<(), StorageError>;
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

/// Policy-enforcing adapter around a Cryptomator engine.
///
/// All mutations are serialized. The adapter checks logical paths and object limits and performs
/// optimistic conflict detection immediately before delegating a write. The engine must use
/// Cryptomator's own Format 8 routines and must not create plaintext work files.
pub struct CryptomatorStorage<E: CryptomatorEngine> {
    engine: E,
    mutation: Mutex<()>,
}

impl<E: CryptomatorEngine> CryptomatorStorage<E> {
    pub fn new(engine: E) -> Self {
        Self {
            engine,
            mutation: Mutex::new(()),
        }
    }

    pub fn engine(&self) -> &E {
        &self.engine
    }

    /// Verify that the unlocked engine can create, decrypt, compare and remove one object. The
    /// temporary object itself is encrypted by the engine and is removed before the vault is opened.
    pub fn self_check(&self) -> Result<(), StorageError> {
        let _guard = self
            .mutation
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?;
        const CHECK_BYTES: &[u8] = b"inkvault cryptomator storage self-check v1";
        let sequence = SELF_CHECK_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let path = VaultRelativePath(
            format!(".inkvault-self-check-{}-{sequence}.tmp", std::process::id()).into(),
        );
        validate_logical_path(&path)?;
        if self.engine.exists(&path)? {
            return Err(StorageError::Collision);
        }
        self.engine.create_file(&path, CHECK_BYTES)?;
        let read_result = self.engine.read(&path).and_then(|object| {
            if object.bytes.as_ref() == CHECK_BYTES {
                Ok(())
            } else {
                Err(StorageError::CorruptObject)
            }
        });
        let delete_result = self.engine.delete_file(&path);
        match (read_result, delete_result) {
            (Ok(()), Ok(())) => Ok(()),
            (_, Err(_)) => Err(StorageError::RecoveryRequired),
            (Err(error), Ok(())) => Err(error),
        }
    }

    fn validate_size(bytes: &[u8]) -> Result<(), StorageError> {
        if bytes.len() as u64 > MAX_OBJECT_BYTES {
            Err(StorageError::ResourceLimit)
        } else {
            Ok(())
        }
    }

    fn ensure_no_collision(&self, path: &VaultRelativePath) -> Result<(), StorageError> {
        // The engine must check its complete logical namespace, including hidden/preserved entries
        // that are intentionally absent from the visible tree snapshot.
        let _ = collision_key(path)?;
        if self.engine.has_collision(path)? {
            return Err(StorageError::Collision);
        }
        Ok(())
    }
}

impl<E: CryptomatorEngine> VaultStorage for CryptomatorStorage<E> {
    fn kind(&self) -> VaultStorageKind {
        VaultStorageKind::CryptomatorV8
    }

    fn capabilities(&self) -> StorageCapabilities {
        StorageCapabilities {
            can_open_external: false,
            can_reveal_path: false,
            supports_git: false,
            supports_external_workspace: false,
            supports_symlinks: false,
            supports_live_multiwriter: false,
            supports_app_trash: self.engine.trash_available(),
        }
    }

    fn scan(
        &self,
        previous: Option<&VaultTreeSnapshot>,
    ) -> Result<VaultTreeSnapshot, StorageError> {
        self.engine.scan(previous)
    }

    fn read(&self, path: &VaultRelativePath) -> Result<LoadedObject, StorageError> {
        validate_logical_path(path)?;
        let object = self.engine.read(path)?;
        Self::validate_size(&object.bytes)?;
        Ok(LoadedObject {
            bytes: object.bytes,
            version: object.version,
            kind: object.kind,
            modified: object.modified,
            stored_len: object.stored_len,
        })
    }

    fn create_file(
        &self,
        path: &VaultRelativePath,
        bytes: &[u8],
    ) -> Result<StorageVersion, StorageError> {
        validate_logical_path(path)?;
        Self::validate_size(bytes)?;
        let _guard = self
            .mutation
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?;
        self.ensure_no_collision(path)?;
        self.engine.create_file(path, bytes)
    }

    fn save_file(
        &self,
        path: &VaultRelativePath,
        bytes: &[u8],
        expected: StorageVersion,
    ) -> Result<StorageVersion, StorageSaveError> {
        validate_logical_path(path).map_err(StorageSaveError::Failed)?;
        Self::validate_size(bytes).map_err(StorageSaveError::Failed)?;
        let _guard = self
            .mutation
            .lock()
            .map_err(|_| StorageSaveError::Failed(StorageError::WorkerUnavailable))?;
        let observed = self
            .engine
            .current_version(path)
            .map_err(StorageSaveError::Failed)?;
        let Some(observed) = observed else {
            return Err(StorageSaveError::Missing);
        };
        if observed != expected {
            return Err(StorageSaveError::Conflict {
                observed: Some(observed),
            });
        }
        self.engine
            .write_file(path, bytes)
            .map_err(StorageSaveError::Failed)?;
        self.engine
            .current_version(path)
            .map_err(StorageSaveError::Failed)?
            .ok_or(StorageSaveError::Failed(StorageError::RecoveryRequired))
    }

    fn create_folder(&self, path: &VaultRelativePath) -> Result<(), StorageError> {
        validate_logical_path(path)?;
        let _guard = self
            .mutation
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?;
        self.ensure_no_collision(path)?;
        self.engine.create_folder(path)
    }

    fn rename_or_move(
        &self,
        from: &VaultRelativePath,
        to: &VaultRelativePath,
    ) -> Result<(), StorageError> {
        validate_logical_path(from)?;
        validate_logical_path(to)?;
        if to.0.as_str().starts_with(&format!("{}/", from.0.as_str())) {
            return Err(StorageError::InvalidPath);
        }
        let _guard = self
            .mutation
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?;
        if !self.engine.exists(from)? {
            return Err(StorageError::Missing);
        }
        self.ensure_no_collision(to)?;
        self.engine.rename_or_move(from, to)
    }

    fn move_to_trash(&self, path: &VaultRelativePath) -> Result<TrashId, StorageError> {
        validate_logical_path(path)?;
        let _guard = self
            .mutation
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?;
        self.engine.move_to_trash(path)
    }

    fn restore_from_trash(&self, id: TrashId) -> Result<VaultRelativePath, StorageError> {
        let _guard = self
            .mutation
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?;
        self.engine.restore_from_trash(id)
    }

    fn empty_trash(&self, ids: &[TrashId]) -> Result<(), StorageError> {
        let _guard = self
            .mutation
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?;
        self.engine.empty_trash(ids)
    }

    fn export(&self, destination: &Path) -> Result<ExportReport, StorageError> {
        self.engine.export(destination)
    }
}

/// Provider boundary for Format 8 creation/unlock. The concrete implementation must be a pinned,
/// reviewed adapter around a Cryptomator-compatible library; it must validate format/cipher/KDF
/// parameters, suppress path-bearing diagnostics, and never write plaintext work files.
pub trait CryptomatorVaultFactory: Send + Sync {
    type Engine: CryptomatorEngine;

    /// Create the standard Format 8 files inside an already-created private staging directory.
    fn create_container(&self, staging_root: &Path, passphrase: &str) -> Result<(), StorageError>;

    /// Unlock an existing container. Callers acquire the path-identity lock before invoking this
    /// method, so password derivation never races another InkVault writer.
    fn unlock(&self, container_root: &Path, passphrase: &str)
    -> Result<Self::Engine, StorageError>;
}

pub struct OpenedCryptomatorVault<E: CryptomatorEngine> {
    pub root: PathBuf,
    pub storage: CryptomatorStorage<E>,
    pub lock: VaultInstanceLock,
}

/// New-vault passphrase policy: 20 Unicode code points, matching confirmation, no composition rules.
pub fn validate_new_passphrase(passphrase: &str, confirmation: &str) -> Result<(), StorageError> {
    if passphrase.chars().count() < 20 {
        return Err(StorageError::PassphraseTooShort);
    }
    if passphrase != confirmation {
        return Err(StorageError::PassphraseMismatch);
    }
    Ok(())
}

/// Open a Format 8 vault. Detection happens before the lock; the lock is acquired before unlock/KDF,
/// cache initialization, or tree scans. Password material is consumed in a zeroizing wrapper.
pub fn open_encrypted_vault<F: CryptomatorVaultFactory>(
    factory: &F,
    container_root: impl AsRef<Path>,
    passphrase: Zeroizing<String>,
) -> Result<OpenedCryptomatorVault<F::Engine>, StorageError> {
    open_with_passphrase(factory, container_root.as_ref(), passphrase.as_str())
}

fn open_with_passphrase<F: CryptomatorVaultFactory>(
    factory: &F,
    container_root: &Path,
    passphrase: &str,
) -> Result<OpenedCryptomatorVault<F::Engine>, StorageError> {
    match detect_vault_format(container_root)? {
        DetectedVaultFormat::CryptomatorV8Candidate => {}
        DetectedVaultFormat::PlainFolder => return Err(StorageError::UnsupportedFormat),
    }
    let root = container_root
        .canonicalize()
        .map_err(|error| io_error(&error))?;
    let lock = VaultInstanceLock::acquire_path(&root).map_err(map_lock_error)?;
    let engine = factory.unlock(&root, passphrase)?;
    let storage = CryptomatorStorage::new(engine);
    // Run the initial logical scan only after the lock and authenticated engine are ready.
    storage.scan(None)?;
    Ok(OpenedCryptomatorVault {
        root,
        storage,
        lock,
    })
}

/// Create a new Format 8 directory vault transactionally. Only the private staging directory created
/// here is ever cleaned up. Once renamed to its final destination, the vault is never deleted on an
/// open/lock failure; it remains recoverable by a compatible Cryptomator client.
pub fn create_encrypted_vault<F: CryptomatorVaultFactory>(
    factory: &F,
    destination: impl AsRef<Path>,
    passphrase: Zeroizing<String>,
    confirmation: Zeroizing<String>,
) -> Result<OpenedCryptomatorVault<F::Engine>, StorageError> {
    validate_new_passphrase(passphrase.as_str(), confirmation.as_str())?;
    drop(confirmation);
    let requested = destination.as_ref();
    let name = requested
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or(StorageError::InvalidPath)?;
    if !name.to_ascii_lowercase().ends_with(".inkvault") {
        return Err(StorageError::InvalidPath);
    }
    validate_export_component(name).map_err(|_| StorageError::InvalidPath)?;
    let parent = requested
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let parent = parent.canonicalize().map_err(|error| io_error(&error))?;
    let destination = parent.join(name);
    if path_exists(&destination)? {
        return Err(StorageError::Collision);
    }

    // Reserve the final name against another InkVault creator. The file is a sibling, never inside
    // the vault, and is removed after the staging directory has been renamed.
    let reservation = parent.join(format!(".{name}.creation-lock"));
    let reservation_file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&reservation)
        .map_err(|error| {
            if error.kind() == std::io::ErrorKind::AlreadyExists {
                StorageError::Collision
            } else {
                io_error(&error)
            }
        })?;
    let sequence = CREATE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let staging = parent.join(format!(
        "InkVault-Create-Staging-{}-{sequence}",
        std::process::id()
    ));
    let mut owns_staging = false;

    let result = (|| {
        create_private_staging_dir(&staging)?;
        owns_staging = true;
        factory.create_container(&staging, passphrase.as_str())?;
        let engine = factory.unlock(&staging, passphrase.as_str())?;
        let storage = CryptomatorStorage::new(engine);
        storage.self_check()?;
        drop(storage);
        if path_exists(&destination)? {
            return Err(StorageError::Collision);
        }
        fs::rename(&staging, &destination).map_err(|error| io_error(&error))?;
        owns_staging = false;
        Ok(())
    })();
    drop(reservation_file);
    if let Err(error) = result {
        let staging_cleanup_failed = owns_staging && fs::remove_dir_all(&staging).is_err();
        let reservation_cleanup_failed = fs::remove_file(&reservation).is_err();
        if staging_cleanup_failed || reservation_cleanup_failed {
            return Err(StorageError::RecoveryRequired);
        }
        return Err(error);
    }
    if fs::remove_file(&reservation).is_err() {
        return Err(StorageError::RecoveryRequired);
    }
    open_with_passphrase(factory, &destination, passphrase.as_str())
}

fn create_private_staging_dir(path: &Path) -> Result<(), StorageError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        let mut builder = fs::DirBuilder::new();
        builder.mode(0o700);
        builder.create(path).map_err(|error| io_error(&error))?;
    }
    #[cfg(not(unix))]
    {
        // Windows inherits the parent directory's ACL. A dedicated ACL implementation is required
        // before claiming stricter-than-inherited permissions on Windows.
        fs::create_dir(path).map_err(|error| io_error(&error))?;
    }
    Ok(())
}

fn path_exists(path: &Path) -> Result<bool, StorageError> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(io_error(&error)),
    }
}

fn map_lock_error(error: CoreError) -> StorageError {
    match error {
        CoreError::VaultBusy { .. } => StorageError::LockBusy,
        CoreError::NotDirectory(_) => StorageError::CorruptContainer,
        _ => StorageError::Io {
            kind: super::types::StorageIoKind::Other,
        },
    }
}

fn io_error(error: &std::io::Error) -> StorageError {
    StorageError::Io {
        kind: super::types::StorageIoKind::from_io(error),
    }
}
