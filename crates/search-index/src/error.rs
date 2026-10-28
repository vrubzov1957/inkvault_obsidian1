use std::{io, path::PathBuf};
use thiserror::Error;

pub type SearchResult<T> = Result<T, SearchError>;

#[derive(Debug, Error)]
pub enum SearchError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("search database I/O error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("search query exceeds 512 UTF-8 bytes")]
    QueryTooLong,
    #[error("search worker channel closed")]
    ChannelClosed,
    #[error("search worker failed to initialize: {0}")]
    WorkerInit(String),
    #[error("encrypted search cache is unavailable; no plaintext index was opened")]
    EncryptedCacheUnavailable,
}
