use super::command;
use async_channel::{Receiver, Sender};
use inkvault_core::{DocumentId, Revision};
use std::{path::PathBuf, thread};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GitRepoState {
    Probing,
    Unavailable(String),
    NotRepository,
    InheritedRepository { top_level: PathBuf },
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
    HasHistory {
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
    },
    Shutdown,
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
    HasHistory {
        generation: u64,
        path: String,
        has_history: Result<bool, String>,
    },
    RenameFile {
        generation: u64,
        from: String,
        to: String,
        result: Result<(), String>,
    },
    Changes {
        generation: u64,
        result: Result<Vec<GitChange>, String>,
        notice: Option<String>,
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
        GitRequest::InitRepo { generation } => GitResult::RepoState {
            generation,
            state: command::init_repo(root).unwrap_or_else(GitRepoState::Error),
        },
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
        GitRequest::HasHistory { generation, path } => GitResult::HasHistory {
            generation,
            has_history: command::has_history(root, &path),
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
        GitRequest::RefreshChanges { generation } => GitResult::Changes {
            generation,
            result: command::status_all(root),
            notice: None,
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
                notice: Some(if staged {
                    format!("Staged {path}")
                } else {
                    format!("Unstaged {path}")
                }),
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
                notice: Some(if staged {
                    format!("Staged {} file(s)", paths.len())
                } else {
                    format!("Unstaged {} file(s)", paths.len())
                }),
            }
        }
        GitRequest::RevertChange { generation, path } => {
            let result =
                command::revert_change(root, &path).and_then(|()| command::status_all(root));
            GitResult::Changes {
                generation,
                result,
                notice: Some(format!("Reverted {path}")),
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
                notice: Some("Committed staged changes".into()),
            }
        }
        GitRequest::CommitAll {
            generation,
            message,
        } => {
            let (result, notice) = match command::commit_all(root, &message) {
                Ok(committed) => (
                    command::status_all(root),
                    committed.then(|| "Committed all Git changes".into()),
                ),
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
