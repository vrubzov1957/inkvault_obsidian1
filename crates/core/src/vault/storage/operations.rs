//! Storage-neutral naming operations used by the UI. The editor never needs to know whether a
//! collision was found in a native directory or in Cryptomator's encrypted name tree.

use super::{StorageError, VaultStorage};
use crate::VaultRelativePath;

pub fn create_note_in_storage(
    storage: &dyn VaultStorage,
    parent: Option<&VaultRelativePath>,
    stem: &str,
) -> Result<VaultRelativePath, StorageError> {
    let base = sanitize_stem(stem);
    for suffix in 1u32..=10_000 {
        let name = if suffix == 1 {
            format!("{base}.md")
        } else {
            format!("{base} {suffix}.md")
        };
        let path = join(parent, &name);
        match storage.create_file(&path, b"") {
            Ok(_) => return Ok(path),
            Err(StorageError::Collision) => continue,
            Err(error) => return Err(error),
        }
    }
    Err(StorageError::Collision)
}

pub fn create_folder_in_storage(
    storage: &dyn VaultStorage,
    parent: Option<&VaultRelativePath>,
    stem: &str,
) -> Result<VaultRelativePath, StorageError> {
    let base = sanitize_stem(stem);
    for suffix in 1u32..=10_000 {
        let name = if suffix == 1 {
            base.clone()
        } else {
            format!("{base} {suffix}")
        };
        let path = join(parent, &name);
        match storage.create_folder(&path) {
            Ok(()) => return Ok(path),
            Err(StorageError::Collision) => continue,
            Err(error) => return Err(error),
        }
    }
    Err(StorageError::Collision)
}

fn join(parent: Option<&VaultRelativePath>, name: &str) -> VaultRelativePath {
    match parent {
        Some(parent) if !parent.0.as_str().is_empty() => {
            VaultRelativePath(format!("{}/{}", parent.0, name).into())
        }
        _ => VaultRelativePath(name.into()),
    }
}

fn sanitize_stem(stem: &str) -> String {
    let trimmed = stem.trim();
    if trimmed.is_empty() {
        "Untitled".to_owned()
    } else {
        trimmed.to_owned()
    }
}
