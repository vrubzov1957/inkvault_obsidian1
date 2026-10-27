use super::{DecodedText, decode_utf8};
use crate::{
    CoreError, CoreResult, VaultRelativePath,
    save::ContentFingerprint,
    vault::storage::{StorageEntryKind, StorageError, StorageVersion, VaultStorage},
};
use std::{fs, path::Path, time::SystemTime};

#[derive(Clone, Debug)]
pub struct LoadedTextFile {
    pub decoded: DecodedText,
    pub fingerprint: ContentFingerprint,
    pub raw_len: u64,
    pub modified: Option<SystemTime>,
    /// Optimistic version token supplied by the storage backend. It is independent of the content
    /// fingerprint: encrypted backends fingerprint ciphertext, while the editor still indexes the
    /// exact decrypted source bytes.
    pub storage_version: StorageVersion,
}

/// Read an editable Markdown note without crossing the app/core filesystem boundary.
/// Symlinked notes are refused because atomic replacement would replace the link entry.
pub fn load_note_file(path: &Path) -> CoreResult<LoadedTextFile> {
    let metadata =
        fs::symlink_metadata(path).map_err(|error| crate::errors::io_error(path, error))?;
    if metadata.file_type().is_symlink() {
        return Err(CoreError::SymlinkNote(path.to_path_buf()));
    }
    if !metadata.is_file() {
        return Err(CoreError::UnsupportedEntry);
    }

    let bytes = fs::read(path).map_err(|error| crate::errors::io_error(path, error))?;
    let fingerprint = ContentFingerprint::from_bytes(&bytes);
    let decoded = decode_utf8(path, &bytes)?;
    let modified = metadata.modified().ok();

    Ok(LoadedTextFile {
        decoded,
        fingerprint,
        raw_len: bytes.len() as u64,
        modified,
        storage_version: StorageVersion::Plain(fingerprint),
    })
}

/// Load a Markdown note through the selected storage backend. This is the editor's data-plane entry
/// point: encrypted logical paths are never converted to native paths and decrypted bytes are only
/// returned in memory.
pub fn load_note_from_storage(
    storage: &dyn VaultStorage,
    relative_path: &VaultRelativePath,
) -> Result<LoadedTextFile, StorageError> {
    let object = storage.read(relative_path)?;
    if object.kind != StorageEntryKind::Markdown {
        return Err(StorageError::UnsupportedEntry);
    }
    let logical_path = Path::new(relative_path.0.as_str());
    let fingerprint = ContentFingerprint::from_bytes(&object.bytes);
    let decoded =
        super::decode_utf8(logical_path, &object.bytes).map_err(|_| StorageError::CorruptObject)?;
    Ok(LoadedTextFile {
        decoded,
        fingerprint,
        raw_len: object.bytes.len() as u64,
        modified: None,
        storage_version: object.version,
    })
}
