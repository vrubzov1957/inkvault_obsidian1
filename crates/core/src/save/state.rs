use super::ContentFingerprint;
use crate::{DocumentId, FileId, Revision};
use std::{path::PathBuf, sync::Arc, time::Instant};

#[derive(Clone, Debug)]
pub struct ConflictObservation {
    pub fingerprint: Option<ContentFingerprint>,
    pub path: PathBuf,
    pub message: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConflictToken {
    pub observed: ContentFingerprint,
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
    Existing(ContentFingerprint),
    Missing,
    ConflictConfirmed { observed: ContentFingerprint },
}

#[derive(Clone, Debug)]
pub struct SaveRequest {
    pub document_id: DocumentId,
    pub file_id: FileId,
    pub target_path: PathBuf,
    pub snapshot_revision: Revision,
    pub raw_bytes: Arc<[u8]>,
    pub expected_base: SaveBase,
    pub intent: SaveIntent,
    pub queued_at: Instant,
}
