use super::{ContentFingerprint, SaveBase, SaveRequest};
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
    },
    Conflict {
        document_id: DocumentId,
        revision: Revision,
        observed: Option<ContentFingerprint>,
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
                    let result = match save_once(&request) {
                        Ok(fingerprint) => SaveResult::Committed {
                            document_id,
                            revision,
                            fingerprint,
                        },
                        Err(CoreError::ExternalConflict | CoreError::MissingOnDisk) => {
                            let observed = fs::read(&request.target_path)
                                .ok()
                                .map(|b| ContentFingerprint::from_bytes(&b));
                            SaveResult::Conflict {
                                document_id,
                                revision,
                                observed,
                            }
                        }
                        Err(error) => SaveResult::Failed {
                            document_id,
                            revision,
                            message: error.to_string(),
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
    let target = &request.target_path;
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
                return Err(CoreError::SymlinkNote(target.clone()));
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
    }
    Ok(ContentFingerprint::from_bytes(&request.raw_bytes))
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
