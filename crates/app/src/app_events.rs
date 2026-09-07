use inkvault_core::{
    DocumentId, FileId, VaultRelativePath,
    document::DecodedText,
    external_workspace::{ExternalEntry, ExternalWorkspaceSession},
    save::ContentFingerprint,
    vault::{VaultDelta, VaultTreeSnapshot},
};
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub enum AppEvent {
    VaultReconciled {
        tree: VaultTreeSnapshot,
        deltas: Vec<VaultDelta>,
    },
    NoteLoaded {
        file_id: FileId,
        relative_path: VaultRelativePath,
        native_path: PathBuf,
        decoded: DecodedText,
        fingerprint: ContentFingerprint,
    },
    NoteLoadFailed {
        file_id: FileId,
        path: PathBuf,
        message: String,
    },
    ItemCreated {
        relative_path: VaultRelativePath,
        open_note: bool,
        display_name: String,
    },
    ExternalWorkspaceEntryCreated {
        entry: ExternalEntry,
    },
    ExternalWorkspaceDiscardFinished {
        relative_path: VaultRelativePath,
        result: Result<ExternalWorkspaceSession, String>,
    },
    ExternalObserved {
        document_id: DocumentId,
        decoded: DecodedText,
        fingerprint: ContentFingerprint,
    },
    DiskReloaded {
        document_id: DocumentId,
        decoded: DecodedText,
        fingerprint: ContentFingerprint,
    },
    IndexProgress {
        indexed: usize,
        total: usize,
    },
    IndexFinished {
        indexed: usize,
        total: usize,
        failed: usize,
    },
    WatcherFailed {
        message: String,
    },
    WatcherUsingPolling,
    OperationFailed {
        message: String,
    },
    OperationSucceeded {
        message: String,
    },
    ExternalExportFinished {
        relative_path: VaultRelativePath,
        original_path: PathBuf,
        result: Result<ExternalEntry, String>,
    },
    ItemsTrashed {
        file_ids: Vec<FileId>,
        message: String,
    },
}
