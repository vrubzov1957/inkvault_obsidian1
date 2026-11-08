use inkvault_core::{
    VaultRelativePath, VaultRoot,
    vault::VaultTreeSnapshot,
    vault::storage::{
        CryptomatorEngine, CryptomatorStorage, CryptomatorVaultFactory, EngineObject, ExportReport,
        LoadedObject, MAX_OBJECT_BYTES, PlainFolderStorage, StorageCapabilities, StorageEntryKind,
        StorageError, StorageSaveError, StorageVersion, TrashId, VaultStorage, VaultStorageKind,
        create_encrypted_vault, validate_new_passphrase,
    },
};
use std::{
    collections::{HashMap, HashSet},
    path::Path,
    sync::Mutex,
};
use tempfile::tempdir;

fn path(value: &str) -> VaultRelativePath {
    VaultRelativePath(value.into())
}

#[test]
fn plain_storage_preserves_raw_bytes_and_conflict_semantics() {
    let dir = tempdir().unwrap();
    let root = VaultRoot::open(dir.path()).unwrap();
    let storage = PlainFolderStorage::open(root);
    let source = b"\xef\xbb\xbfhello\r\n";
    let version = storage.create_file(&path("note.md"), source).unwrap();
    let loaded = storage.read(&path("note.md")).unwrap();
    assert_eq!(&*loaded.bytes, source);
    assert_eq!(loaded.version, version);

    std::fs::write(dir.path().join("note.md"), b"external edit").unwrap();
    assert!(matches!(
        storage.save_file(&path("note.md"), b"my edit", version),
        Err(StorageSaveError::Conflict { .. })
    ));
    assert_eq!(
        std::fs::read(dir.path().join("note.md")).unwrap(),
        b"external edit"
    );
}

#[test]
fn plain_storage_rejects_traversal_and_case_collisions() {
    let dir = tempdir().unwrap();
    let root = VaultRoot::open(dir.path()).unwrap();
    let storage = PlainFolderStorage::open(root);
    assert_eq!(
        storage.create_file(&path("../outside.md"), b"bad"),
        Err(StorageError::InvalidPath)
    );
    storage.create_file(&path("Note.md"), b"one").unwrap();
    assert_eq!(
        storage.create_file(&path("note.md"), b"two"),
        Err(StorageError::Collision)
    );
}

#[derive(Default)]
struct FakeCryptomatorEngine {
    files: Mutex<HashMap<String, Vec<u8>>>,
    folders: Mutex<HashSet<String>>,
}

impl FakeCryptomatorEngine {
    fn version(bytes: &[u8]) -> StorageVersion {
        StorageVersion::CryptomatorCiphertext {
            blake3: *blake3::hash(bytes).as_bytes(),
            len: bytes.len() as u64,
        }
    }

    fn external_write(&self, path: &str, bytes: &[u8]) {
        self.files
            .lock()
            .unwrap()
            .insert(path.to_owned(), bytes.to_vec());
    }
}

impl CryptomatorEngine for FakeCryptomatorEngine {
    fn scan(
        &self,
        _previous: Option<&VaultTreeSnapshot>,
    ) -> Result<VaultTreeSnapshot, StorageError> {
        Ok(VaultTreeSnapshot::empty())
    }
    fn exists(&self, path: &VaultRelativePath) -> Result<bool, StorageError> {
        Ok(self.files.lock().unwrap().contains_key(path.0.as_str())
            || self.folders.lock().unwrap().contains(path.0.as_str()))
    }
    fn has_collision(&self, path: &VaultRelativePath) -> Result<bool, StorageError> {
        let wanted = path.0.as_str().to_lowercase();
        let files = self.files.lock().unwrap();
        let folders = self.folders.lock().unwrap();
        Ok(files
            .keys()
            .any(|existing| existing.to_lowercase() == wanted)
            || folders
                .iter()
                .any(|existing| existing.to_lowercase() == wanted))
    }
    fn current_version(
        &self,
        path: &VaultRelativePath,
    ) -> Result<Option<StorageVersion>, StorageError> {
        Ok(self
            .files
            .lock()
            .unwrap()
            .get(path.0.as_str())
            .map(|bytes| Self::version(bytes)))
    }
    fn read(&self, path: &VaultRelativePath) -> Result<EngineObject, StorageError> {
        let files = self.files.lock().unwrap();
        let bytes = files
            .get(path.0.as_str())
            .ok_or(StorageError::Missing)?
            .clone();
        let stored_len = bytes.len() as u64;
        Ok(EngineObject {
            version: Self::version(&bytes),
            bytes: bytes.into(),
            kind: StorageEntryKind::Markdown,
            // This fake keeps its notes in a map, so there is no stored object to stat. A scan of it
            // is empty too, so `None`/the plaintext length is the consistent answer, not a shortcut.
            modified: None,
            stored_len,
        })
    }
    fn create_file(
        &self,
        path: &VaultRelativePath,
        bytes: &[u8],
    ) -> Result<StorageVersion, StorageError> {
        let mut files = self.files.lock().unwrap();
        if files.contains_key(path.0.as_str()) {
            return Err(StorageError::Collision);
        }
        files.insert(path.0.as_str().to_owned(), bytes.to_vec());
        Ok(Self::version(bytes))
    }
    fn write_file(&self, path: &VaultRelativePath, bytes: &[u8]) -> Result<(), StorageError> {
        let mut files = self.files.lock().unwrap();
        let existing = files
            .get_mut(path.0.as_str())
            .ok_or(StorageError::Missing)?;
        *existing = bytes.to_vec();
        Ok(())
    }
    fn delete_file(&self, path: &VaultRelativePath) -> Result<(), StorageError> {
        self.files
            .lock()
            .unwrap()
            .remove(path.0.as_str())
            .map(|_| ())
            .ok_or(StorageError::Missing)
    }
    fn create_folder(&self, path: &VaultRelativePath) -> Result<(), StorageError> {
        if !self
            .folders
            .lock()
            .unwrap()
            .insert(path.0.as_str().to_owned())
        {
            return Err(StorageError::Collision);
        }
        Ok(())
    }
    fn rename_or_move(
        &self,
        from: &VaultRelativePath,
        to: &VaultRelativePath,
    ) -> Result<(), StorageError> {
        let mut files = self.files.lock().unwrap();
        if files.contains_key(to.0.as_str()) {
            return Err(StorageError::Collision);
        }
        let bytes = files.remove(from.0.as_str()).ok_or(StorageError::Missing)?;
        files.insert(to.0.as_str().to_owned(), bytes);
        Ok(())
    }
    fn move_to_trash(&self, path: &VaultRelativePath) -> Result<TrashId, StorageError> {
        self.files
            .lock()
            .unwrap()
            .remove(path.0.as_str())
            .ok_or(StorageError::Missing)?;
        Ok(TrashId([7; 16]))
    }
    fn restore_from_trash(&self, _id: TrashId) -> Result<VaultRelativePath, StorageError> {
        Err(StorageError::UnsupportedEntry)
    }
    fn empty_trash(&self, _ids: &[TrashId]) -> Result<(), StorageError> {
        Ok(())
    }
    fn export(&self, _destination: &Path) -> Result<ExportReport, StorageError> {
        Ok(ExportReport {
            verified: true,
            ..Default::default()
        })
    }
}

struct FakeFactory;

impl CryptomatorVaultFactory for FakeFactory {
    type Engine = FakeCryptomatorEngine;

    fn create_container(&self, staging_root: &Path, _passphrase: &str) -> Result<(), StorageError> {
        std::fs::write(staging_root.join("vault.cryptomator"), "test fixture only")
            .map_err(|_| StorageError::CorruptContainer)?;
        std::fs::write(
            staging_root.join("masterkey.cryptomator"),
            "test fixture only",
        )
        .map_err(|_| StorageError::CorruptContainer)?;
        std::fs::create_dir(staging_root.join("d")).map_err(|_| StorageError::CorruptContainer)?;
        Ok(())
    }

    fn unlock(
        &self,
        container_root: &Path,
        _passphrase: &str,
    ) -> Result<Self::Engine, StorageError> {
        if !container_root.join("vault.cryptomator").is_file()
            || !container_root.join("masterkey.cryptomator").is_file()
            || !container_root.join("d").is_dir()
        {
            return Err(StorageError::CorruptContainer);
        }
        Ok(FakeCryptomatorEngine::default())
    }
}

#[test]
fn cryptomator_adapter_checks_version_before_write() {
    let engine = FakeCryptomatorEngine::default();
    let storage = CryptomatorStorage::new(engine);
    assert_eq!(storage.kind(), VaultStorageKind::CryptomatorV8);
    let version = storage.create_file(&path("private.md"), b"secret").unwrap();
    let loaded: LoadedObject = storage.read(&path("private.md")).unwrap();
    assert_eq!(&*loaded.bytes, b"secret");
    storage
        .engine()
        .external_write("private.md", b"changed elsewhere");
    assert!(matches!(
        storage.save_file(&path("private.md"), b"overwrite", version),
        Err(StorageSaveError::Conflict { .. })
    ));
    assert_eq!(
        &*storage.read(&path("private.md")).unwrap().bytes,
        b"changed elsewhere"
    );
}

#[test]
fn cryptomator_adapter_enforces_object_limit_before_engine_write() {
    let storage = CryptomatorStorage::new(FakeCryptomatorEngine::default());
    let oversized = vec![0u8; MAX_OBJECT_BYTES as usize + 1];
    assert_eq!(
        storage.create_file(&path("large.bin"), &oversized),
        Err(StorageError::ResourceLimit)
    );
    assert_eq!(
        storage
            .engine()
            .current_version(&path("large.bin"))
            .unwrap(),
        None
    );
}

#[test]
fn plain_capabilities_do_not_claim_app_owned_trash_restore() {
    let dir = tempdir().unwrap();
    let storage = PlainFolderStorage::open(VaultRoot::open(dir.path()).unwrap());
    let capabilities: StorageCapabilities = storage.capabilities();
    assert!(!capabilities.supports_app_trash);
    assert!(!capabilities.supports_live_multiwriter);
}

#[test]
fn cryptomator_self_check_removes_its_temporary_encrypted_object() {
    let engine = FakeCryptomatorEngine::default();
    let storage = CryptomatorStorage::new(engine);
    storage.self_check().unwrap();
    assert!(storage.engine().files.lock().unwrap().is_empty());
}

#[test]
fn new_vault_password_uses_unicode_code_points_and_confirmation() {
    let password = "猫猫猫猫猫猫猫猫猫猫猫猫猫猫猫猫猫猫猫猫";
    assert!(validate_new_passphrase(password, password).is_ok());
    assert_eq!(
        validate_new_passphrase("short", "short"),
        Err(StorageError::PassphraseTooShort)
    );
    assert_eq!(
        validate_new_passphrase(password, "different long passphrase"),
        Err(StorageError::PassphraseMismatch)
    );
}

#[test]
fn encrypted_creation_uses_staging_self_check_and_final_directory_name() {
    let parent = tempdir().unwrap();
    let destination = parent.path().join("Personal.inkvault");
    let opened = create_encrypted_vault(
        &FakeFactory,
        &destination,
        zeroize::Zeroizing::new("correct horse battery staple".to_owned()),
        zeroize::Zeroizing::new("correct horse battery staple".to_owned()),
    )
    .unwrap();
    assert_eq!(opened.root, destination.canonicalize().unwrap());
    assert!(destination.join("vault.cryptomator").is_file());
    assert!(destination.join("masterkey.cryptomator").is_file());
    assert!(destination.join("d").is_dir());
    assert!(
        !parent
            .path()
            .join(".Personal.inkvault.creation-lock")
            .exists()
    );
    drop(opened);
}
