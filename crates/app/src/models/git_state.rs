use crate::git::{FileStatus, GitChange, GitHistoryEntry, GitRepoState, TrashEntry};
use inkvault_core::{DocumentId, Revision};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    time::Instant,
};

#[derive(Clone, Debug)]
pub struct ActiveGitFileStatus {
    pub document_id: DocumentId,
    pub path: String,
    pub document_revision: Revision,
    pub status: FileStatus,
}

#[derive(Clone, Debug)]
pub struct HistoricalPreview {
    pub document_id: DocumentId,
    pub path: String,
    pub commit_oid: String,
    pub committed_at: Option<String>,
    pub source: Arc<str>,
}

#[derive(Clone, Debug)]
pub struct PendingGitCommit {
    pub document_id: DocumentId,
    pub path: String,
    pub expected_revision: Revision,
}

#[derive(Clone, Debug)]
pub struct GitUiState {
    pub repo_state: GitRepoState,
    pub generation: u64,
    pub repo_generation: u64,
    pub status_generation: u64,
    pub history_generation: u64,
    pub preview_generation: u64,
    pub operation_generation: u64,
    pub changes_generation: u64,
    pub changes_loading: bool,
    pub changes: Arc<[GitChange]>,
    pub changes_refresh_due: Option<Instant>,
    /// The paths `.gitignore` names explicitly. The sidebar's context menu uses this as an
    /// invisible per-file state to decide between Add and Remove; it is never painted.
    pub ignored_paths: Arc<HashSet<String>>,
    pub ignored_generation: u64,
    /// Every tree path Git's ignore rules match, including folders and descendants inside ignored
    /// folders. This is what both file lists dim; empty until the worker answers.
    pub ignored_tree_paths: Arc<HashSet<String>>,
    pub ignored_tree_generation: u64,
    pub next_auto_commit_due: Option<Instant>,
    pub last_status_signature: Option<(DocumentId, Revision, String)>,
    pub active_status: Option<ActiveGitFileStatus>,
    pub status_refresh_due: Option<Instant>,
    pub history_open: bool,
    pub history_loading: bool,
    pub history_for_document: Option<DocumentId>,
    pub history_for_path: Option<String>,
    pub history_entries: Arc<[GitHistoryEntry]>,
    pub history_cache: HashMap<String, Arc<[GitHistoryEntry]>>,
    pub preview_loading_oid: Option<String>,
    pub restore_after_preview: Option<String>,
    pub preview_source_line_anchor: Option<usize>,
    pub preview: Option<HistoricalPreview>,
    pub pending_commit: Option<PendingGitCommit>,
    pub operation_in_flight: bool,
    /// Whether the `RepoState` answer the worker is about to deliver belongs to an
    /// `InitRepo` request this window made (iteration 93, item 3).
    ///
    /// `operation_in_flight` cannot answer this: it is also true while a commit or a rename runs,
    /// and a startup `ProbeRepo` leaves it false. A repository that *gains* its first commit has to
    /// be told apart from one that already had history, because only the first turns the timed
    /// auto-commit on.
    pub init_in_flight: bool,
    pub error: Option<String>,
    /// The InkVault trash (iteration 82, item 81.12), newest first. Loaded when the trash mode is
    /// entered and after every restore or purge, so the list is always the folder's own answer.
    pub trash_entries: Arc<[TrashEntry]>,
    pub trash_loading: bool,
    pub trash_generation: u64,
}

impl Default for GitUiState {
    fn default() -> Self {
        Self {
            repo_state: GitRepoState::Probing,
            generation: 0,
            repo_generation: 0,
            status_generation: 0,
            history_generation: 0,
            preview_generation: 0,
            operation_generation: 0,
            changes_generation: 0,
            changes_loading: false,
            changes: Arc::from([]),
            changes_refresh_due: None,
            ignored_paths: Arc::new(HashSet::new()),
            ignored_generation: 0,
            ignored_tree_paths: Arc::new(HashSet::new()),
            ignored_tree_generation: 0,
            next_auto_commit_due: None,
            last_status_signature: None,
            active_status: None,
            status_refresh_due: Some(Instant::now()),
            history_open: false,
            history_loading: false,
            history_for_document: None,
            history_for_path: None,
            history_entries: Arc::from([]),
            history_cache: HashMap::new(),
            preview_loading_oid: None,
            restore_after_preview: None,
            preview_source_line_anchor: None,
            preview: None,
            pending_commit: None,
            operation_in_flight: false,
            init_in_flight: false,
            error: None,
            trash_entries: Arc::from([]),
            trash_loading: false,
            trash_generation: 0,
        }
    }
}

impl GitUiState {
    pub fn next_generation(&mut self) -> u64 {
        self.generation = self.generation.wrapping_add(1).max(1);
        self.generation
    }

    pub fn clear_file_state(&mut self) {
        self.last_status_signature = None;
        self.active_status = None;
        self.status_refresh_due = None;
        self.history_open = false;
        self.history_loading = false;
        self.history_for_document = None;
        self.history_for_path = None;
        self.history_entries = Arc::from([]);
        self.history_cache.clear();
        self.preview_loading_oid = None;
        self.restore_after_preview = None;
        self.preview_source_line_anchor = None;
        self.preview = None;
        self.pending_commit = None;
        self.init_in_flight = false;
        self.status_generation = 0;
        self.history_generation = 0;
        self.preview_generation = 0;
        self.operation_generation = 0;
        self.changes_generation = 0;
        self.changes_loading = false;
        self.changes = Arc::from([]);
        self.changes_refresh_due = None;
        self.ignored_paths = Arc::new(HashSet::new());
        self.ignored_generation = 0;
        self.ignored_tree_paths = Arc::new(HashSet::new());
        self.ignored_tree_generation = 0;
        self.next_auto_commit_due = None;
        self.trash_entries = Arc::from([]);
        self.trash_loading = false;
        self.trash_generation = 0;
    }
}
