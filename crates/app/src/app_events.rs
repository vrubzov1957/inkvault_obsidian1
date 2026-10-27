use inkvault_core::{
    DocumentId, FileId, VaultRelativePath,
    document::DecodedText,
    external_workspace::{ExternalEntry, ExternalWorkspaceSession},
    save::ContentFingerprint,
    vault::{VaultDelta, VaultTreeSnapshot, storage::StorageVersion},
};
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub enum AppEvent {
    VaultReconciled {
        tree: VaultTreeSnapshot,
        deltas: Vec<VaultDelta>,
    },
    /// Reconcile result driven by an actual watcher hint. `hinted_paths` survives metadata
    /// reconciliation so loaded documents (and the search index) can verify content even when a
    /// same-size/coarse-mtime edit produced no `VaultDelta::Changed`. `revalidate_loaded` is set
    /// for watcher overflow/rescan and intentionally asks the app to fingerprint loaded docs only.
    VaultWatcherReconciled {
        tree: VaultTreeSnapshot,
        deltas: Vec<VaultDelta>,
        hinted_paths: Vec<VaultRelativePath>,
        revalidate_loaded: bool,
    },
    NoteLoaded {
        file_id: FileId,
        relative_path: VaultRelativePath,
        native_path: Option<PathBuf>,
        decoded: DecodedText,
        fingerprint: ContentFingerprint,
        storage_version: StorageVersion,
    },
    NoteLoadFailed {
        file_id: FileId,
        relative_path: VaultRelativePath,
        message: String,
    },
    ItemCreated {
        relative_path: VaultRelativePath,
        open_note: bool,
        display_name: String,
        /// True when the item was created from the sidebar's context menu (a nested create), which
        /// then starts a rename on it with the whole name selected. A global create (Cmd+N or a
        /// toolbar button) leaves this false and keeps the caret in the note body.
        begin_rename: bool,
    },
    ExternalWorkspaceEntryCreated {
        entry: ExternalEntry,
    },
    /// A whole managed-external session was re-imported while that workspace was already the live
    /// one (an operating-system file-open request routed into the running window). Replacing the
    /// session wholesale is deliberate: an import also refreshes existing entries' fingerprints and
    /// repairs mirrors that moved, and merging entry-by-entry into the live clone would write those
    /// refreshes back out.
    ExternalWorkspaceReplaced {
        session: Box<ExternalWorkspaceSession>,
    },
    ExternalObserved {
        document_id: DocumentId,
        decoded: DecodedText,
        fingerprint: ContentFingerprint,
        storage_version: StorageVersion,
    },
    DiskReloaded {
        document_id: DocumentId,
        decoded: DecodedText,
        fingerprint: ContentFingerprint,
        storage_version: StorageVersion,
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
    /// Result of a lightweight metadata/cardinality audit against the current vault snapshot.
    /// Healthy audits read only committed index metadata; note bodies are read only for targeted
    /// missing/outdated repairs.
    IndexHealthFinished {
        expected: usize,
        indexed_before: usize,
        fts_indexed_before: usize,
        missing_before: usize,
        outdated_before: usize,
        stale_before: usize,
        repaired: usize,
        removed: usize,
        failed: usize,
        remaining_missing: usize,
        remaining_outdated: usize,
        remaining_stale: usize,
        error: Option<String>,
    },
    /// The index writer committed a filesystem/save delta. Active FTS queries must be
    /// dispatched again because the previous generation may have raced the commit.
    IndexChanged,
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
