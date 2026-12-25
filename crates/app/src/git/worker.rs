use super::command;
use super::trash::{
    TrashEntry, enforce_trash_limit, list_trash, now_unix_ms, purge_from_trash, restore_from_trash,
};
use super::{RenameHistory, RenameOutcome};
use async_channel::{Receiver, Sender};
use inkvault_core::{DocumentId, Revision};
use std::{path::PathBuf, thread};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GitRepoState {
    Probing,
    /// No Git executable is installed (or none of the places this app looks has one). Version
    /// history is the only thing missing: every note, save, search and export works without it.
    ///
    /// Distinct from [`Self::Unavailable`] because the reader's action is different — install Git
    /// and press Retry, rather than read a failure — and because the window has to be able to say
    /// so once at startup rather than only inside the Git panel.
    Missing,
    Unavailable(String),
    NotRepository,
    InheritedRepository {
        top_level: PathBuf,
    },
    Ready,
    Error(String),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FileStatus {
    pub changed: bool,
    pub untracked: bool,
    pub ignored: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitChange {
    pub path: String,
    pub staged: bool,
    pub unstaged: bool,
    pub untracked: bool,
    pub renamed_from: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitHistoryEntry {
    pub oid: String,
    pub committed_at: String,
    pub subject: String,
    pub added: u64,
    pub deleted: u64,
    pub binary: bool,
    /// Path that exists in this commit. It may differ from the current path when `--follow`
    /// crosses a rename/copy boundary.
    pub historical_path: String,
}

#[derive(Clone, Debug)]
pub enum GitRequest {
    ProbeRepo {
        generation: u64,
    },
    InitRepo {
        generation: u64,
    },
    StatusFile {
        generation: u64,
        document_id: DocumentId,
        path: String,
        document_revision: Revision,
    },
    CommitFile {
        generation: u64,
        document_id: DocumentId,
        path: String,
        expected_revision: Revision,
        message: String,
    },
    HistoryFile {
        generation: u64,
        document_id: DocumentId,
        path: String,
        limit: usize,
    },
    ReadHistoricalFile {
        generation: u64,
        document_id: DocumentId,
        path: String,
        historical_path: String,
        commit_oid: String,
    },
    /// Decide how a rename of `path` can be performed, before anything moves.
    RenamePreflight {
        generation: u64,
        path: String,
    },
    RenameFile {
        generation: u64,
        from: String,
        to: String,
    },
    RefreshChanges {
        generation: u64,
    },
    /// Add or remove the exact `.gitignore` rule for one path (iteration 109, item 5).
    SetIgnored {
        generation: u64,
        path: String,
        ignored: bool,
    },
    /// Reload the explicit path rules in `.gitignore`, so the sidebar knows which action the
    /// context menu should offer without running Git from the menu itself.
    IgnoredPaths {
        generation: u64,
    },
    /// Ask Git's ignore machinery which tree paths (folders and files) are ignored, so both file
    /// lists can dim ignored folders and everything inside them (iteration 129).
    IgnoredTreePaths {
        generation: u64,
        paths: Vec<String>,
    },
    SetStaged {
        generation: u64,
        path: String,
        staged: bool,
    },
    /// Stage or unstage every path at once, for the two section headers (iteration 73, item 9).
    SetAllStaged {
        generation: u64,
        paths: Vec<String>,
        staged: bool,
    },
    /// Discard one file's changes, back to the last committed snapshot (iteration 73, item 9).
    RevertChange {
        generation: u64,
        path: String,
    },
    CommitStaged {
        generation: u64,
        message: String,
    },
    CommitAll {
        generation: u64,
        message: String,
        /// Whether this tick may also record media (iteration 85). Read from
        /// `AppSettings::git_auto_commit_media` at dispatch time, so the reader's choice and the
        /// running timer cannot disagree.
        scope: command::AutoCommitScope,
    },
    /// The InkVault trash (iteration 82, item 81.12).
    TrashList {
        generation: u64,
    },
    TrashRestore {
        generation: u64,
        name: String,
        original: String,
    },
    TrashPurge {
        generation: u64,
        name: String,
        original: String,
    },
    Shutdown,
}

/// Which gesture a `TrashChanged` answer belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrashAction {
    Restore,
    Purge,
}

/// What a finished Git request wants to tell the reader.
///
/// Two kinds, and the difference is *who owns the sentence* (iteration 97, item 2). Most notices are
/// composed by the caller that asked for the work — they already name a path or a count, and the UI
/// thread is the only place a translated sentence can be built. The timed auto-commit is the other
/// kind: the worker knows what happened (`committed`, and whether the media went through LFS) and
/// cannot know what to call it, because the Git module holds no interface text. So it answers with
/// the fact and the window spells it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GitNotice {
    /// A sentence the caller composed. Shown as it is.
    Text(String),
    /// One timed auto-commit, described by what it did rather than by what it says.
    ///
    /// `media_skipped` is the third answer (iteration 104, item 4): media was in scope, Git LFS is
    /// not installed, so the media stayed in the working tree instead of being stored as a blob while
    /// the notes were still committed. The window builds its own sentence for each combination.
    AutoCommit {
        media_via_lfs: bool,
        media_skipped: bool,
    },
    /// One path staged or unstaged from the Git panel.
    StagedPath { path: String, staged: bool },
    /// Every path of one panel tick staged or unstaged.
    StagedCount { files: usize, staged: bool },
    /// A revert of one change, which the worker can only name by path.
    Reverted { path: String },
    /// A commit the reader asked for from the Git panel.
    Committed,
}

impl From<String> for GitNotice {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<&str> for GitNotice {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

#[derive(Clone, Debug)]
pub enum GitResult {
    RepoState {
        generation: u64,
        state: GitRepoState,
    },
    Status {
        generation: u64,
        document_id: DocumentId,
        path: String,
        document_revision: Revision,
        status: Result<FileStatus, String>,
    },
    Commit {
        generation: u64,
        document_id: DocumentId,
        path: String,
        expected_revision: Revision,
        status: Result<FileStatus, String>,
    },
    History {
        generation: u64,
        document_id: DocumentId,
        path: String,
        entries: Result<Vec<GitHistoryEntry>, String>,
    },
    HistoricalFile {
        generation: u64,
        document_id: DocumentId,
        path: String,
        commit_oid: String,
        source: Result<String, String>,
    },
    RenamePreflight {
        generation: u64,
        path: String,
        history: Result<RenameHistory, String>,
    },
    RenameFile {
        generation: u64,
        from: String,
        to: String,
        result: Result<RenameOutcome, String>,
    },
    Changes {
        generation: u64,
        result: Result<Vec<GitChange>, String>,
        notice: Option<GitNotice>,
    },
    Ignored {
        generation: u64,
        path: String,
        ignored: bool,
        changed: Result<bool, String>,
    },
    IgnoredPaths {
        generation: u64,
        paths: Result<Vec<String>, String>,
    },
    IgnoredTreePaths {
        generation: u64,
        paths: Result<Vec<String>, String>,
    },
    TrashList {
        generation: u64,
        entries: Result<Vec<TrashEntry>, String>,
    },
    /// One restore or purge, followed by the list it leaves behind: the two travel together so the
    /// panel can never show a row it has just deleted, or keep showing one it has just restored.
    TrashChanged {
        generation: u64,
        action: TrashAction,
        result: Result<(), String>,
        entries: Result<Vec<TrashEntry>, String>,
    },
}

pub struct GitWorker {
    pub requests: Sender<GitRequest>,
    pub results: Receiver<GitResult>,
}

impl GitWorker {
    pub fn spawn(root: PathBuf, capacity: usize) -> Self {
        let (request_tx, request_rx) = async_channel::bounded(capacity.max(4));
        let (result_tx, result_rx) = async_channel::bounded(capacity.max(4));
        thread::Builder::new()
            .name("inkvault-git".into())
            .spawn(move || worker_loop(root, request_rx, result_tx))
            .expect("failed to start Git worker");
        Self {
            requests: request_tx,
            results: result_rx,
        }
    }
}

impl Drop for GitWorker {
    fn drop(&mut self) {
        let _ = self.requests.try_send(GitRequest::Shutdown);
    }
}

fn worker_loop(root: PathBuf, rx: Receiver<GitRequest>, tx: Sender<GitResult>) {
    while let Ok(mut request) = rx.recv_blocking() {
        if matches!(request, GitRequest::Shutdown) {
            break;
        }

        // Read-only status requests are safe to coalesce aggressively during rapid navigation.
        if matches!(request, GitRequest::StatusFile { .. }) {
            while let Ok(next) = rx.try_recv() {
                if matches!(next, GitRequest::Shutdown) {
                    return;
                }
                if matches!(next, GitRequest::StatusFile { .. }) {
                    request = next;
                } else {
                    process_request(&root, request, &tx);
                    request = next;
                    break;
                }
            }
        }
        process_request(&root, request, &tx);
    }
}

fn process_request(root: &std::path::Path, request: GitRequest, tx: &Sender<GitResult>) {
    let result = match request {
        GitRequest::ProbeRepo { generation } => GitResult::RepoState {
            generation,
            state: command::probe_repo(root),
        },
        GitRequest::InitRepo { generation } => {
            let state = command::init_repo(root).unwrap_or_else(GitRepoState::Error);
            // A fresh repository starts with the OS-junk rule already in `.gitignore`, so Finder's
            // bookkeeping never enters history even before the reader ignores anything (ADR-0248).
            // Best-effort on purpose: the panel filters junk by itself, and a `.gitignore` that could
            // not be written is not a reason to report a working repository as broken — but it is
            // worth a line on stderr rather than silence.
            if matches!(state, GitRepoState::Ready)
                && let Err(error) = command::ensure_os_junk_ignored(root)
            {
                eprintln!("[git] could not write the OS-junk rule into .gitignore: {error}");
            }
            GitResult::RepoState { generation, state }
        }
        GitRequest::StatusFile {
            generation,
            document_id,
            path,
            document_revision,
        } => GitResult::Status {
            generation,
            document_id,
            status: command::status_file(root, &path),
            path,
            document_revision,
        },
        GitRequest::CommitFile {
            generation,
            document_id,
            path,
            expected_revision,
            message,
        } => GitResult::Commit {
            generation,
            document_id,
            status: command::commit_file(root, &path, &message),
            path,
            expected_revision,
        },
        GitRequest::HistoryFile {
            generation,
            document_id,
            path,
            limit,
        } => GitResult::History {
            generation,
            document_id,
            entries: command::history_file(root, &path, limit),
            path,
        },
        GitRequest::ReadHistoricalFile {
            generation,
            document_id,
            path,
            historical_path,
            commit_oid,
        } => GitResult::HistoricalFile {
            generation,
            document_id,
            source: command::read_historical_file(root, &historical_path, &commit_oid),
            path,
            commit_oid,
        },
        GitRequest::RenamePreflight { generation, path } => GitResult::RenamePreflight {
            generation,
            history: command::rename_history(root, &path),
            path,
        },
        GitRequest::RenameFile {
            generation,
            from,
            to,
        } => GitResult::RenameFile {
            generation,
            result: command::rename_file_with_commit(root, &from, &to),
            from,
            to,
        },
        GitRequest::TrashList { generation } => GitResult::TrashList {
            generation,
            entries: list_trash(root),
        },
        GitRequest::TrashRestore {
            generation,
            name,
            original,
        } => {
            let entry = TrashEntry {
                name,
                original,
                trashed_at_ms: 0,
                bytes: 0,
            };
            let result = restore_from_trash(root, &entry, now_unix_ms());
            GitResult::TrashChanged {
                generation,
                action: TrashAction::Restore,
                result,
                entries: list_trash(root),
            }
        }
        GitRequest::TrashPurge {
            generation,
            name,
            original,
        } => {
            let entry = TrashEntry {
                name,
                original,
                trashed_at_ms: 0,
                bytes: 0,
            };
            // The cap is enforced on the same pass as a purge: the only moment the trash can exceed
            // it is right after a delete, and a purge is the next chance to put it back under.
            let result = purge_from_trash(root, &entry, now_unix_ms())
                .and_then(|()| enforce_trash_limit(root, now_unix_ms()).map(|_| ()));
            GitResult::TrashChanged {
                generation,
                action: TrashAction::Purge,
                result,
                entries: list_trash(root),
            }
        }
        GitRequest::RefreshChanges { generation } => GitResult::Changes {
            generation,
            result: command::status_all(root),
            notice: None,
        },
        GitRequest::SetIgnored {
            generation,
            path,
            ignored,
        } => GitResult::Ignored {
            generation,
            changed: command::set_path_ignored(root, &path, ignored),
            path,
            ignored,
        },
        GitRequest::IgnoredPaths { generation } => GitResult::IgnoredPaths {
            generation,
            paths: command::read_gitignore_paths(root),
        },
        GitRequest::IgnoredTreePaths { generation, paths } => GitResult::IgnoredTreePaths {
            generation,
            paths: command::ignored_paths_for(root, &paths).map(|set| set.into_iter().collect()),
        },
        GitRequest::SetStaged {
            generation,
            path,
            staged,
        } => {
            let result =
                command::set_staged(root, &path, staged).and_then(|()| command::status_all(root));
            GitResult::Changes {
                generation,
                result,
                notice: Some(GitNotice::StagedPath { path, staged }),
            }
        }
        GitRequest::SetAllStaged {
            generation,
            paths,
            staged,
        } => {
            let result = command::set_all_staged(root, &paths, staged)
                .and_then(|()| command::status_all(root));
            GitResult::Changes {
                generation,
                result,
                notice: Some(GitNotice::StagedCount {
                    files: paths.len(),
                    staged,
                }),
            }
        }
        GitRequest::RevertChange { generation, path } => {
            let result =
                command::revert_change(root, &path).and_then(|()| command::status_all(root));
            GitResult::Changes {
                generation,
                result,
                notice: Some(GitNotice::Reverted { path }),
            }
        }
        GitRequest::CommitStaged {
            generation,
            message,
        } => {
            let result =
                command::commit_staged(root, &message).and_then(|()| command::status_all(root));
            GitResult::Changes {
                generation,
                result,
                notice: Some(GitNotice::Committed),
            }
        }
        GitRequest::CommitAll {
            generation,
            message,
            scope,
        } => {
            let (result, notice) = match command::commit_all(root, &message, scope) {
                Ok(outcome) => (command::status_all(root), outcome.notice()),
                Err(message) => (Err(message), None),
            };
            GitResult::Changes {
                generation,
                result,
                notice,
            }
        }
        GitRequest::Shutdown => return,
    };
    let _ = tx.send_blocking(result);
}
