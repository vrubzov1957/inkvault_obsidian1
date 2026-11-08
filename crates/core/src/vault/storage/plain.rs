use super::{
    VaultStorage,
    import_export::export_plain_folder,
    path_validation::{collision_key, native_path_is_safe, validate_logical_path},
    types::{
        ExportReport, LoadedObject, MAX_OBJECT_BYTES, StorageCapabilities, StorageEntryKind,
        StorageError, StorageIoKind, StorageSaveError, StorageVersion, TrashId, VaultStorageKind,
    },
};
use crate::{
    VaultRelativePath, VaultRoot,
    save::ContentFingerprint,
    vault::{VaultTreeSnapshot, scan::scan_vault_preserving_ids},
};
use atomic_write_file::AtomicWriteFile;
use std::{
    fs::{self, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

static TRASH_SEQUENCE: AtomicU64 = AtomicU64::new(1);

/// Adapter around the current plain-folder implementation. This is intentionally a refactor
/// boundary: it preserves exact raw-byte fingerprints and does not change plain-vault behavior.
pub struct PlainFolderStorage {
    root: VaultRoot,
    mutation: Mutex<()>,
}

impl PlainFolderStorage {
    pub fn open(root: VaultRoot) -> Self {
        Self {
            root,
            mutation: Mutex::new(()),
        }
    }

    pub fn root(&self) -> &VaultRoot {
        &self.root
    }

    fn native(&self, relative: &VaultRelativePath) -> Result<PathBuf, StorageError> {
        let target = native_path_is_safe(&self.root.native, relative)?;
        let mut current = self.root.native.clone();
        let components = relative.0.as_str().split('/').collect::<Vec<_>>();
        for (index, component) in components.iter().enumerate() {
            current.push(*component);
            match fs::symlink_metadata(&current) {
                Ok(metadata) => {
                    if metadata.file_type().is_symlink() {
                        return Err(StorageError::UnsupportedEntry);
                    }
                    if index + 1 < components.len() && !metadata.is_dir() {
                        return Err(StorageError::Missing);
                    }
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    if index + 1 < components.len() {
                        return Err(StorageError::Missing);
                    }
                }
                Err(error) => return Err(io_error(&error)),
            }
        }
        Ok(target)
    }

    fn current_version(&self, path: &Path) -> Result<Option<StorageVersion>, StorageError> {
        let metadata = match fs::symlink_metadata(path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(io_error(&error)),
        };
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            return Err(StorageError::UnsupportedEntry);
        }
        if metadata.len() > MAX_OBJECT_BYTES {
            return Err(StorageError::ResourceLimit);
        }
        let bytes = read_bounded(path)?;
        Ok(Some(StorageVersion::Plain(ContentFingerprint::from_bytes(
            &bytes,
        ))))
    }

    fn check_collision(&self, candidate: &VaultRelativePath) -> Result<(), StorageError> {
        let wanted = collision_key(candidate)?;
        if self.native(candidate)?.exists() {
            return Err(StorageError::Collision);
        }
        let parent = candidate
            .parent()
            .filter(|parent| !parent.as_str().is_empty())
            .map(|parent| VaultRelativePath(parent.to_path_buf()));
        let parent_native = match parent.as_ref() {
            Some(parent) => self.native(parent)?,
            None => self.root.native.clone(),
        };
        if !parent_native.is_dir() {
            return Err(StorageError::Missing);
        }
        let candidate_name = candidate.file_name();
        for entry in fs::read_dir(parent_native).map_err(|error| io_error(&error))? {
            let entry = entry.map_err(|error| io_error(&error))?;
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            if name.eq_ignore_ascii_case(candidate_name) && name != candidate_name {
                return Err(StorageError::Collision);
            }
            let existing_path = match parent.as_ref() {
                Some(parent) => VaultRelativePath(parent.0.join(&name)),
                None => VaultRelativePath(name.clone().into()),
            };
            if collision_key(&existing_path).is_ok_and(|key| key == wanted)
                && name != candidate_name
            {
                return Err(StorageError::Collision);
            }
        }
        Ok(())
    }
}

impl VaultStorage for PlainFolderStorage {
    fn kind(&self) -> VaultStorageKind {
        VaultStorageKind::PlainFolder
    }

    fn capabilities(&self) -> StorageCapabilities {
        StorageCapabilities {
            can_open_external: true,
            can_reveal_path: true,
            supports_git: true,
            supports_external_workspace: true,
            supports_symlinks: false,
            supports_live_multiwriter: false,
            // Plain vaults keep their established OS Trash semantics. Restore/empty are handled by
            // the OS and cannot be represented as an app-owned TrashId here.
            supports_app_trash: false,
        }
    }

    fn scan(
        &self,
        previous: Option<&VaultTreeSnapshot>,
    ) -> Result<VaultTreeSnapshot, StorageError> {
        let version = previous.map_or(1, |snapshot| snapshot.version.saturating_add(1));
        scan_vault_preserving_ids(&self.root, version, previous).map_err(|_| StorageError::Io {
            kind: StorageIoKind::Other,
        })
    }

    fn read(&self, path: &VaultRelativePath) -> Result<LoadedObject, StorageError> {
        validate_logical_path(path)?;
        let native = self.native(path)?;
        let metadata = fs::symlink_metadata(&native).map_err(|error| io_error(&error))?;
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            return Err(StorageError::UnsupportedEntry);
        }
        if metadata.len() > MAX_OBJECT_BYTES {
            return Err(StorageError::ResourceLimit);
        }
        let bytes = read_bounded(&native)?;
        let version = StorageVersion::Plain(ContentFingerprint::from_bytes(&bytes));
        Ok(LoadedObject {
            bytes: bytes.into(),
            version,
            kind: StorageEntryKind::from_relative_path(path),
            // The same two fields the tree scan derives for this path (`metadata.modified()` and
            // `metadata.len()`), so a reader and a scan cannot disagree about the file they both
            // just looked at.
            modified: metadata.modified().ok(),
            stored_len: metadata.len(),
        })
    }

    fn create_file(
        &self,
        path: &VaultRelativePath,
        bytes: &[u8],
    ) -> Result<StorageVersion, StorageError> {
        validate_logical_path(path)?;
        if bytes.len() as u64 > MAX_OBJECT_BYTES {
            return Err(StorageError::ResourceLimit);
        }
        let _guard = self
            .mutation
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?;
        self.check_collision(path)?;
        let native = self.native(path)?;
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&native)
            .map_err(|error| {
                if error.kind() == std::io::ErrorKind::AlreadyExists {
                    StorageError::Collision
                } else {
                    io_error(&error)
                }
            })?;
        file.write_all(bytes).map_err(|error| io_error(&error))?;
        file.sync_all().map_err(|_error| StorageError::Io {
            kind: StorageIoKind::Other,
        })?;
        Ok(StorageVersion::Plain(ContentFingerprint::from_bytes(bytes)))
    }

    fn save_file(
        &self,
        path: &VaultRelativePath,
        bytes: &[u8],
        expected: StorageVersion,
    ) -> Result<StorageVersion, StorageSaveError> {
        validate_logical_path(path).map_err(StorageSaveError::Failed)?;
        if bytes.len() as u64 > MAX_OBJECT_BYTES {
            return Err(StorageSaveError::Failed(StorageError::ResourceLimit));
        }
        let _guard = self
            .mutation
            .lock()
            .map_err(|_| StorageSaveError::Failed(StorageError::WorkerUnavailable))?;
        let native = self.native(path).map_err(StorageSaveError::Failed)?;
        let observed = self
            .current_version(&native)
            .map_err(StorageSaveError::Failed)?;
        let Some(observed) = observed else {
            return Err(StorageSaveError::Missing);
        };
        if observed != expected {
            return Err(StorageSaveError::Conflict {
                observed: Some(observed),
            });
        }
        let mut file = AtomicWriteFile::open(&native)
            .map_err(|error| StorageSaveError::Failed(io_error(&error)))?;
        file.write_all(bytes)
            .map_err(|error| StorageSaveError::Failed(io_error(&error)))?;
        file.sync_all()
            .map_err(|_| StorageSaveError::Failed(StorageError::SyncIncomplete))?;
        file.commit()
            .map_err(|error| StorageSaveError::Failed(io_error(&error)))?;
        Ok(StorageVersion::Plain(ContentFingerprint::from_bytes(bytes)))
    }

    fn create_folder(&self, path: &VaultRelativePath) -> Result<(), StorageError> {
        validate_logical_path(path)?;
        let _guard = self
            .mutation
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?;
        self.check_collision(path)?;
        let native = self.native(path)?;
        fs::create_dir(&native).map_err(|error| io_error(&error))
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
        let source = self.native(from)?;
        let target = self.native(to)?;
        let metadata = fs::symlink_metadata(&source).map_err(|error| io_error(&error))?;
        if metadata.file_type().is_symlink() {
            return Err(StorageError::UnsupportedEntry);
        }
        self.check_collision(to)?;
        if target.exists() {
            return Err(StorageError::Collision);
        }
        fs::rename(&source, &target).map_err(|error| io_error(&error))
    }

    fn move_to_trash(&self, path: &VaultRelativePath) -> Result<TrashId, StorageError> {
        validate_logical_path(path)?;
        let _guard = self
            .mutation
            .lock()
            .map_err(|_| StorageError::WorkerUnavailable)?;
        let native = self.native(path)?;
        let metadata = fs::symlink_metadata(&native).map_err(|error| io_error(&error))?;
        if metadata.file_type().is_symlink() {
            return Err(StorageError::UnsupportedEntry);
        }
        trash::delete(&native).map_err(|error| {
            let _ = error;
            StorageError::Io {
                kind: StorageIoKind::Other,
            }
        })?;
        let sequence = TRASH_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let digest = blake3::hash(format!("{}:{sequence}", path.0).as_bytes());
        let mut id = [0u8; 16];
        id.copy_from_slice(&digest.as_bytes()[..16]);
        Ok(TrashId(id))
    }

    fn restore_from_trash(&self, _id: TrashId) -> Result<VaultRelativePath, StorageError> {
        // Plain vaults preserve the OS Trash implementation; restoration is intentionally performed
        // by the OS so this adapter does not pretend it owns a portable trash index.
        Err(StorageError::UnsupportedEntry)
    }

    fn empty_trash(&self, _ids: &[TrashId]) -> Result<(), StorageError> {
        Err(StorageError::UnsupportedEntry)
    }

    fn export(&self, destination: &Path) -> Result<ExportReport, StorageError> {
        export_plain_folder(&self.root.native, destination)
    }
}

fn read_bounded(path: &Path) -> Result<Vec<u8>, StorageError> {
    let file = OpenOptions::new()
        .read(true)
        .open(path)
        .map_err(|error| io_error(&error))?;
    let metadata = file.metadata().map_err(|error| io_error(&error))?;
    if metadata.len() > MAX_OBJECT_BYTES {
        return Err(StorageError::ResourceLimit);
    }
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.take(MAX_OBJECT_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| io_error(&error))?;
    if bytes.len() as u64 > MAX_OBJECT_BYTES {
        return Err(StorageError::ResourceLimit);
    }
    Ok(bytes)
}

fn io_error(error: &std::io::Error) -> StorageError {
    StorageError::Io {
        kind: StorageIoKind::from_io(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn p(value: &str) -> VaultRelativePath {
        VaultRelativePath(value.into())
    }

    #[test]
    fn create_read_save_and_detect_external_conflict() {
        let dir = tempdir().unwrap();
        let root = VaultRoot::open(dir.path()).unwrap();
        let storage = PlainFolderStorage::open(root);
        let initial = storage.create_file(&p("note.md"), b"one").unwrap();
        let loaded = storage.read(&p("note.md")).unwrap();
        assert_eq!(&*loaded.bytes, b"one");
        let committed = storage.save_file(&p("note.md"), b"two", initial).unwrap();
        assert_eq!(&*storage.read(&p("note.md")).unwrap().bytes, b"two");
        assert!(matches!(
            storage.save_file(&p("note.md"), b"lost", initial),
            Err(StorageSaveError::Conflict { observed: Some(_) })
        ));
        assert_ne!(initial, committed);
    }

    #[test]
    fn create_and_rename_never_overwrite() {
        let dir = tempdir().unwrap();
        let root = VaultRoot::open(dir.path()).unwrap();
        let storage = PlainFolderStorage::open(root);
        storage.create_file(&p("a.md"), b"a").unwrap();
        storage.create_file(&p("b.md"), b"b").unwrap();
        assert_eq!(
            storage.create_file(&p("a.md"), b"overwrite"),
            Err(StorageError::Collision)
        );
        assert_eq!(
            storage.rename_or_move(&p("a.md"), &p("b.md")),
            Err(StorageError::Collision)
        );
        assert_eq!(std::fs::read(dir.path().join("a.md")).unwrap(), b"a");
        assert_eq!(std::fs::read(dir.path().join("b.md")).unwrap(), b"b");
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_note_is_never_read_or_written() {
        use std::os::unix::fs::symlink;
        let dir = tempdir().unwrap();
        std::fs::write(dir.path().join("real.md"), "secret").unwrap();
        symlink(dir.path().join("real.md"), dir.path().join("link.md")).unwrap();
        let root = VaultRoot::open(dir.path()).unwrap();
        let storage = PlainFolderStorage::open(root);
        assert_eq!(
            storage.read(&p("link.md")).unwrap_err(),
            StorageError::UnsupportedEntry
        );
    }
}
