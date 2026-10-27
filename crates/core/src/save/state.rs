use super::ContentFingerprint;
use crate::{
    DocumentId, FileId, Revision, VaultRelativePath,
    vault::storage::{StorageVersion, VaultStorage},
};
use std::{path::PathBuf, sync::Arc, time::Instant};

#[derive(Clone, Debug)]
pub struct ConflictObservation {
    pub fingerprint: Option<ContentFingerprint>,
    pub path: Option<PathBuf>,
    pub storage_version: Option<StorageVersion>,
    pub message: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConflictToken {
    pub observed: StorageVersion,
}

#[derive(Clone, Debug)]
pub enum SaveFailure {
    PermissionDenied(String),
    DiskFull(String),
    ReadOnly(String),
    UnsupportedSymlink,
    Io(String),
}

#[derive(Clone, Debug)]
pub enum SaveState {
    Clean,
    Dirty {
        revision: Revision,
    },
    Saving {
        snapshot_revision: Revision,
        current_revision: Revision,
    },
    Conflict {
        local_revision: Revision,
        observed_disk: ConflictObservation,
    },
    Error {
        local_revision: Revision,
        error: SaveFailure,
    },
    Missing {
        local_revision: Revision,
        dirty: bool,
    },
}

#[derive(Clone, Debug)]
pub enum SaveIntent {
    Autosave,
    Explicit,
    WindowDeactivate,
    CloseFlush,
    ConflictKeepMine { confirmed_against: ConflictToken },
}

#[derive(Clone, Copy, Debug)]
pub enum SaveBase {
    /// Legacy path-based request, retained for focused plain-file tests and external-copy helpers.
    Existing(ContentFingerprint),
    Missing,
    ConflictConfirmed {
        observed: ContentFingerprint,
    },
    /// Normal app path: optimistic version token is owned by the selected storage backend.
    StorageExisting(StorageVersion),
    StorageConflictConfirmed {
        observed: StorageVersion,
    },
}

#[derive(Clone)]
pub struct StorageSaveContext {
    pub storage: std::sync::Arc<dyn VaultStorage>,
    pub relative_path: VaultRelativePath,
}

#[derive(Clone)]
pub struct SaveRequest {
    pub document_id: DocumentId,
    pub file_id: FileId,
    /// Present only for the legacy native-path save path. The editor-facing path supplies a
    /// `StorageSaveContext` and never fabricates a native path for encrypted notes.
    pub target_path: Option<PathBuf>,
    pub storage_context: Option<StorageSaveContext>,
    pub snapshot_revision: Revision,
    pub raw_bytes: Arc<[u8]>,
    pub expected_base: SaveBase,
    pub intent: SaveIntent,
    pub queued_at: Instant,
}
