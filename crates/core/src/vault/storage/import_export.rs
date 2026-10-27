use super::{
    path_validation::{collision_key, validate_export_component},
    types::{
        ExportIssue, ExportReport, MAX_OBJECT_BYTES, StorageError, StorageIoKind, StorageLocation,
        UnsupportedReason,
    },
};
use crate::VaultRelativePath;
use std::{
    collections::HashSet,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

static EXPORT_SEQUENCE: AtomicU64 = AtomicU64::new(1);

/// Explicit plaintext export for a plain-folder backend. Uses a new sibling staging directory,
/// rejects links and cross-platform unsafe names, verifies exact bytes, and never merges into an
/// existing destination. The caller must show the user that the resulting folder is plaintext.
pub(super) fn export_plain_folder(
    source: &Path,
    destination: &Path,
) -> Result<ExportReport, StorageError> {
    if path_exists(destination)? {
        return Err(StorageError::Collision);
    }
    let parent = destination
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let parent = parent.canonicalize().map_err(|error| io_error(&error))?;
    let name = destination
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or(StorageError::InvalidPath)?;
    validate_export_component(name).map_err(|_| StorageError::InvalidPath)?;
    let destination = parent.join(name);
    if destination.starts_with(source) || source.starts_with(&destination) {
        return Err(StorageError::InvalidPath);
    }

    let sequence = EXPORT_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let stage = parent.join(format!(
        "InkVault-Export-Staging-{}-{sequence}",
        std::process::id()
    ));
    fs::create_dir(&stage).map_err(|error| io_error(&error))?;
    let mut report = ExportReport::default();
    let mut collision_keys = HashSet::new();
    let result = copy_directory(
        source,
        &stage,
        &mut Vec::new(),
        &mut report,
        &mut collision_keys,
    );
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
    match path_exists(&destination) {
        Ok(false) => {}
        Ok(true) => {
            if fs::remove_dir_all(&stage).is_err() {
                return Err(StorageError::RecoveryRequired);
            }
            return Err(StorageError::Collision);
        }
        Err(error) => {
            if fs::remove_dir_all(&stage).is_err() {
                return Err(StorageError::RecoveryRequired);
            }
            return Err(error);
        }
    }
    if let Err(error) = fs::rename(&stage, &destination) {
        if fs::remove_dir_all(&stage).is_err() {
            return Err(StorageError::RecoveryRequired);
        }
        return Err(io_error(&error));
    }
    report.verified = true;
    Ok(report)
}

fn copy_directory(
    source: &Path,
    destination: &Path,
    prefix: &mut Vec<String>,
    report: &mut ExportReport,
    collision_keys: &mut HashSet<String>,
) -> Result<(), StorageError> {
    let mut entries = fs::read_dir(source)
        .map_err(|error| io_error(&error))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| io_error(&error))?;
    entries.sort_by_key(|entry| entry.file_name());

    for entry in entries {
        let name_os = entry.file_name();
        let Some(name) = name_os.to_str() else {
            report.issues.push(ExportIssue {
                location: StorageLocation::PlainNative(entry.path()),
                reason: UnsupportedReason::NonUtf8Path,
            });
            continue;
        };
        if let Err(reason) = validate_export_component(name) {
            report.issues.push(ExportIssue {
                location: StorageLocation::PlainNative(entry.path()),
                reason,
            });
            continue;
        }
        prefix.push(name.to_owned());
        let relative = VaultRelativePath(prefix.join("/").into());
        let key = collision_key(&relative)?;
        if !collision_keys.insert(key) {
            report.issues.push(ExportIssue {
                location: StorageLocation::PlainNative(entry.path()),
                reason: UnsupportedReason::PathCollision,
            });
            prefix.pop();
            continue;
        }

        let metadata = fs::symlink_metadata(entry.path()).map_err(|error| io_error(&error))?;
        if metadata.file_type().is_symlink() {
            report.issues.push(ExportIssue {
                location: StorageLocation::PlainNative(entry.path()),
                reason: UnsupportedReason::Symlink,
            });
            prefix.pop();
            continue;
        }
        let target = destination.join(name);
        if metadata.is_dir() {
            fs::create_dir(&target).map_err(|error| io_error(&error))?;
            report.directories = report.directories.saturating_add(1);
            copy_directory(&entry.path(), &target, prefix, report, collision_keys)?;
        } else if metadata.is_file() {
            if metadata.len() > MAX_OBJECT_BYTES {
                report.issues.push(ExportIssue {
                    location: StorageLocation::PlainNative(entry.path()),
                    reason: UnsupportedReason::Oversized,
                });
                prefix.pop();
                continue;
            }
            let bytes = read_bounded_file(&entry.path())?;
            let mut output = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&target)
                .map_err(|error| io_error(&error))?;
            output.write_all(&bytes).map_err(|error| io_error(&error))?;
            output
                .sync_all()
                .map_err(|_| StorageError::SyncIncomplete)?;
            let check = fs::read(&target).map_err(|error| io_error(&error))?;
            if blake3::hash(&bytes) != blake3::hash(&check) {
                return Err(StorageError::SyncIncomplete);
            }
            report.files = report.files.saturating_add(1);
            report.bytes = report.bytes.saturating_add(bytes.len() as u64);
        } else {
            report.issues.push(ExportIssue {
                location: StorageLocation::PlainNative(entry.path()),
                reason: UnsupportedReason::UnsupportedFileType,
            });
        }
        prefix.pop();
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

fn read_bounded_file(path: &Path) -> Result<Vec<u8>, StorageError> {
    let file = fs::File::open(path).map_err(|error| io_error(&error))?;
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

    #[test]
    fn exports_exact_bytes_to_new_directory() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        fs::create_dir(&source).unwrap();
        fs::create_dir(source.join("empty")).unwrap();
        let bytes = b"\xef\xbb\xbfnote\r\n";
        fs::write(source.join("note.md"), bytes).unwrap();
        let destination = temp.path().join("exported");
        let report = export_plain_folder(&source, &destination).unwrap();
        assert!(report.verified);
        assert_eq!(report.files, 1);
        assert_eq!(report.directories, 1);
        assert_eq!(fs::read(destination.join("note.md")).unwrap(), bytes);
        assert!(destination.join("empty").is_dir());
    }

    #[test]
    fn export_never_merges_into_existing_destination() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        fs::create_dir(&source).unwrap();
        let destination = temp.path().join("existing");
        fs::create_dir(&destination).unwrap();
        assert_eq!(
            export_plain_folder(&source, &destination).unwrap_err(),
            StorageError::Collision
        );
    }
}
