use crate::vault::lock::VaultOwner;
use std::{io, path::PathBuf};
use thiserror::Error;

pub type CoreResult<T> = Result<T, CoreError>;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("filesystem error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    /// Another process holds this vault's instance lock (iteration 95, item 1).
    ///
    /// A variant rather than a `Metadata` string, because the two answers it carries are different
    /// questions: *that* the vault is busy is what protects the database, and *who* holds it is what
    /// lets the refused window offer to switch instead of opening a second one. A string would force
    /// the app to parse its own error to tell the two apart.
    #[error("this vault is already open in another InkVault window")]
    VaultBusy { owner: Option<VaultOwner> },
    #[error("vault path is not a directory: {0}")]
    NotDirectory(PathBuf),
    #[error("path is outside the current vault: {0}")]
    OutsideVault(PathBuf),
    #[error("note path is not valid UTF-8: {0:?}")]
    NonUtf8Path(PathBuf),
    #[error("symlinked notes are read-only/unsupported in MVP: {0}")]
    SymlinkNote(PathBuf),
    #[error("file is not valid UTF-8 and cannot be edited losslessly: {0}")]
    InvalidUtf8(PathBuf),
    #[error("document offset {offset} is not a UTF-8 boundary for len {len}")]
    InvalidOffset { offset: usize, len: usize },
    #[error("the file changed on disk; save was stopped to avoid overwriting external data")]
    ExternalConflict,
    #[error("the file no longer exists on disk")]
    MissingOnDisk,
    #[error("vault metadata is invalid: {0}")]
    Metadata(String),
    #[error("operation is unsupported for this entry")]
    UnsupportedEntry,
    #[error("search query is too long")]
    QueryTooLong,
    #[error("internal channel closed")]
    ChannelClosed,
}

pub fn io_error(path: impl Into<PathBuf>, source: io::Error) -> CoreError {
    CoreError::Io {
        path: path.into(),
        source,
    }
}
