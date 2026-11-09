mod command;
mod parse;
#[cfg(test)]
mod test_support;
mod trash;
mod worker;

/// The date of the vault's last commit, for the settings row that turns the timer on
/// (iteration 91, item 3).
///
/// Reached directly rather than through `GitRequest`: it is a read-only `git log -1` that takes no
/// index lock, and the Settings window is a separate entity whose row cannot wait for the
/// workspace's worker to be idle.
pub use command::head_commit;
/// The rename decision, re-exported because `GitResult` carries it: a public enum may not name a
/// type that only a private module can see.
pub use command::{
    AutoCommitScope, PlainRenameReason, RenameHistory, RenameOutcome, is_git_lfs_missing_error,
    is_repository_control_path,
};
/// Whether Git can be launched at all, and what to tell a reader who has none (iteration 92, item
/// 1). The first is asked before the window paints the sidebar notice; the second is the one
/// sentence every Git surface uses.
pub use command::{GitBinary, git_binary, git_download_url, git_missing_guidance};
/// Whether Git LFS is installed, and what to tell a reader who has Git but not LFS (iteration 104,
/// item 4). Media is only ever stored through LFS, so the setup surface has to be able to answer
/// this before it offers to initialize a repository.
pub use command::{git_lfs_available, git_lfs_download_url, git_lfs_missing_guidance};
/// The trash API the rest of the crate is allowed to see.
///
/// Deliberately short: the move, restore and purge themselves are reached only through
/// `GitRequest`, so that every one of them runs on the Git worker thread with a generation and
/// cannot race a reconcile from the UI thread. What is re-exported here is what the window needs to
/// *describe* a delete (the cap it must respect, the entry it lists) and the three calls the file
/// operation makes inside its own worker.
pub use trash::{
    RepoDiskReport, TRASH_MAX_BYTES, TrashEntry, format_bytes, now_unix_ms,
    remove_empty_directories, repo_disk_report, trash_members, trash_paths_with_commit,
    write_buffer_into_trash,
};
pub use worker::{
    FileStatus, GitChange, GitHistoryEntry, GitNotice, GitRepoState, GitRequest, GitResult,
    GitWorker, TrashAction,
};
