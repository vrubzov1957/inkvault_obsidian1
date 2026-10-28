use super::types::StorageError;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetectedVaultFormat {
    PlainFolder,
    CryptomatorV8Candidate,
}

/// Detect encrypted containers from their marker files, not just the `.inkvault` suffix.
/// This function deliberately does not authenticate a vault; the crypto engine must validate the
/// format, cipher combo, key URI and KDF bounds after the container lock has been acquired.
pub fn detect_vault_format(path: &Path) -> Result<DetectedVaultFormat, StorageError> {
    let metadata = std::fs::symlink_metadata(path).map_err(|error| StorageError::Io {
        kind: super::types::StorageIoKind::from_io(&error),
    })?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(StorageError::UnsupportedEntry);
    }

    let config = path.join("vault.cryptomator");
    let key = path.join("masterkey.cryptomator");
    let data = path.join("d");
    let has_config = regular_non_symlink(&config)?;
    let has_key = regular_non_symlink(&key)?;
    let has_data = directory_non_symlink(&data)?;
    let named_encrypted = path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.to_ascii_lowercase().ends_with(".inkvault"));

    if has_config {
        if !has_key || !has_data {
            return Err(StorageError::CorruptContainer);
        }
        return Ok(DetectedVaultFormat::CryptomatorV8Candidate);
    }

    // A damaged or partially synchronized encrypted container must never fall through to the
    // plain-folder bootstrap, which writes vault.json and other plaintext app metadata.
    if has_key || (has_data && named_encrypted) || named_encrypted {
        return Err(StorageError::CorruptContainer);
    }

    Ok(DetectedVaultFormat::PlainFolder)
}

fn regular_non_symlink(path: &Path) -> Result<bool, StorageError> {
    match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => Err(StorageError::CorruptContainer),
        Ok(metadata) if metadata.is_file() => Ok(true),
        Ok(_) => Err(StorageError::CorruptContainer),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(StorageError::Io {
            kind: super::types::StorageIoKind::from_io(&error),
        }),
    }
}

fn directory_non_symlink(path: &Path) -> Result<bool, StorageError> {
    match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => Err(StorageError::CorruptContainer),
        Ok(metadata) if metadata.is_dir() => Ok(true),
        Ok(_) => Err(StorageError::CorruptContainer),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(StorageError::Io {
            kind: super::types::StorageIoKind::from_io(&error),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn ordinary_folder_remains_plain() {
        let root = tempdir().unwrap();
        std::fs::write(root.path().join("note.md"), "hello").unwrap();
        assert_eq!(
            detect_vault_format(root.path()),
            Ok(DetectedVaultFormat::PlainFolder)
        );
    }

    #[test]
    fn valid_marker_files_are_detected_as_cryptomator_candidate() {
        let root = tempdir().unwrap();
        std::fs::write(
            root.path().join("vault.cryptomator"),
            "not authenticated here",
        )
        .unwrap();
        std::fs::write(root.path().join("masterkey.cryptomator"), "opaque").unwrap();
        std::fs::create_dir(root.path().join("d")).unwrap();
        assert_eq!(
            detect_vault_format(root.path()),
            Ok(DetectedVaultFormat::CryptomatorV8Candidate)
        );
    }

    #[test]
    fn incomplete_inkvault_never_falls_back_to_plain() {
        let parent = tempdir().unwrap();
        let root = parent.path().join("Personal.inkvault");
        std::fs::create_dir(&root).unwrap();
        std::fs::write(root.join("note.md"), "do not treat this as plaintext vault").unwrap();
        assert_eq!(
            detect_vault_format(&root),
            Err(StorageError::CorruptContainer)
        );
    }
}
