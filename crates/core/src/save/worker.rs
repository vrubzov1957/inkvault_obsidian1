use super::{ContentFingerprint, SaveBase, SaveRequest};
use crate::vault::storage::{StorageSaveError, StorageVersion};
use crate::{CoreError, CoreResult, DocumentId, Revision};
use async_channel::{Receiver, Sender};
use atomic_write_file::AtomicWriteFile;
use std::{fs, io::Write, thread};

#[derive(Clone, Debug)]
pub enum SaveResult {
    Committed {
        document_id: DocumentId,
        revision: Revision,
        fingerprint: ContentFingerprint,
        storage_version: Option<StorageVersion>,
    },
    Conflict {
        document_id: DocumentId,
        revision: Revision,
        observed: Option<ContentFingerprint>,
        observed_storage_version: Option<StorageVersion>,
    },
    Failed {
        document_id: DocumentId,
        revision: Revision,
        message: String,
    },
}

pub struct SaveWorker {
    pub requests: Sender<SaveRequest>,
    pub results: Receiver<SaveResult>,
}

impl SaveWorker {
    #[must_use]
    pub fn spawn(capacity: usize) -> Self {
        let (tx, rx) = async_channel::bounded::<SaveRequest>(capacity.max(1));
        let (result_tx, result_rx) = async_channel::bounded::<SaveResult>(capacity.max(1));
        thread::Builder::new()
            .name("inkvault-save".into())
            .spawn(move || {
                while let Ok(request) = rx.recv_blocking() {
                    let revision = request.snapshot_revision;
                    let document_id = request.document_id;
                    let result = match save_once_for_worker(&request) {
                        Ok((fingerprint, storage_version)) => SaveResult::Committed {
                            document_id,
                            revision,
                            fingerprint,
                            storage_version,
                        },
                        Err(SaveAttemptError::Conflict {
                            observed,
                            observed_storage_version,
                        }) => SaveResult::Conflict {
                            document_id,
                            revision,
                            observed,
                            observed_storage_version,
                        },
                        Err(SaveAttemptError::Failed(message)) => SaveResult::Failed {
                            document_id,
                            revision,
                            message,
                        },
                    };
                    let _ = result_tx.send_blocking(result);
                }
            })
            .expect("failed to start save worker");
        Self {
            requests: tx,
            results: result_rx,
        }
    }
}

pub fn save_once(request: &SaveRequest) -> CoreResult<ContentFingerprint> {
    let target = request
        .target_path
        .as_deref()
        .ok_or(CoreError::UnsupportedEntry)?;
    match request.expected_base {
        SaveBase::Existing(expected) | SaveBase::ConflictConfirmed { observed: expected } => {
            let meta = fs::symlink_metadata(target).map_err(|e| {
                if e.kind() == std::io::ErrorKind::NotFound {
                    CoreError::MissingOnDisk
                } else {
                    crate::errors::io_error(target, e)
                }
            })?;
            if meta.file_type().is_symlink() {
                return Err(CoreError::SymlinkNote(target.to_path_buf()));
            }
            let current = fs::read(target).map_err(|e| crate::errors::io_error(target, e))?;
            let current_fp = ContentFingerprint::from_bytes(&current);
            if current_fp != expected {
                return Err(CoreError::ExternalConflict);
            }
            let mut file =
                AtomicWriteFile::open(target).map_err(|e| crate::errors::io_error(target, e))?;
            file.write_all(&request.raw_bytes)
                .map_err(|e| crate::errors::io_error(target, e))?;
            file.sync_all()
                .map_err(|e| crate::errors::io_error(target, e))?;
            file.commit()
                .map_err(|e| crate::errors::io_error(target, e))?;
        }
        SaveBase::Missing => {
            if target.exists() {
                return Err(CoreError::ExternalConflict);
            }
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(target)
                .map_err(|e| {
                    if e.kind() == std::io::ErrorKind::AlreadyExists {
                        CoreError::ExternalConflict
                    } else {
                        crate::errors::io_error(target, e)
                    }
                })?;
            file.write_all(&request.raw_bytes)
                .map_err(|e| crate::errors::io_error(target, e))?;
            file.sync_all()
                .map_err(|e| crate::errors::io_error(target, e))?;
        }
        SaveBase::StorageExisting(_) | SaveBase::StorageConflictConfirmed { .. } => {
            return Err(CoreError::UnsupportedEntry);
        }
    }
    Ok(ContentFingerprint::from_bytes(&request.raw_bytes))
}

enum SaveAttemptError {
    Conflict {
        observed: Option<ContentFingerprint>,
        observed_storage_version: Option<StorageVersion>,
    },
    Failed(String),
}

fn save_once_for_worker(
    request: &SaveRequest,
) -> Result<(ContentFingerprint, Option<StorageVersion>), SaveAttemptError> {
    let Some(context) = request.storage_context.as_ref() else {
        return save_once(request)
            .map(|fingerprint| (fingerprint, None))
            .map_err(|error| {
                if matches!(
                    error,
                    CoreError::ExternalConflict | CoreError::MissingOnDisk
                ) {
                    let observed = request
                        .target_path
                        .as_deref()
                        .and_then(|path| fs::read(path).ok())
                        .map(|bytes| ContentFingerprint::from_bytes(&bytes));
                    SaveAttemptError::Conflict {
                        observed,
                        observed_storage_version: observed.map(StorageVersion::Plain),
                    }
                } else {
                    SaveAttemptError::Failed(error.to_string())
                }
            });
    };

    let expected = match request.expected_base {
        SaveBase::Missing => None,
        SaveBase::Existing(fingerprint)
        | SaveBase::ConflictConfirmed {
            observed: fingerprint,
        } => Some(StorageVersion::Plain(fingerprint)),
        SaveBase::StorageExisting(version)
        | SaveBase::StorageConflictConfirmed { observed: version } => Some(version),
    };
    let result = if let Some(expected) = expected {
        context
            .storage
            .save_file(&context.relative_path, &request.raw_bytes, expected)
    } else {
        context
            .storage
            .create_file(&context.relative_path, &request.raw_bytes)
            .map_err(|error| match error {
                crate::vault::storage::StorageError::Collision => StorageSaveError::Conflict {
                    observed: context
                        .storage
                        .read(&context.relative_path)
                        .ok()
                        .map(|object| object.version),
                },
                error => StorageSaveError::Failed(error),
            })
    };
    match result {
        Ok(version) => Ok((
            ContentFingerprint::from_bytes(&request.raw_bytes),
            Some(version),
        )),
        Err(StorageSaveError::Conflict { observed }) => {
            let content_fingerprint = observed.and_then(|version| {
                context
                    .storage
                    .read(&context.relative_path)
                    .ok()
                    .filter(|object| object.version == version)
                    .map(|object| ContentFingerprint::from_bytes(&object.bytes))
            });
            Err(SaveAttemptError::Conflict {
                observed: content_fingerprint,
                observed_storage_version: observed,
            })
        }
        Err(StorageSaveError::Missing) => Err(SaveAttemptError::Conflict {
            observed: None,
            observed_storage_version: None,
        }),
        Err(StorageSaveError::Failed(error)) => Err(SaveAttemptError::Failed(error.to_string())),
    }
}

pub fn write_copy_atomic(path: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let mut file =
        atomic_write_file::AtomicWriteFile::open(path).map_err(|error| error.to_string())?;
    std::io::Write::write_all(&mut file, bytes).map_err(|error| error.to_string())?;
    file.commit().map_err(|error| error.to_string())
}
