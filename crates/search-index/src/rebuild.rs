use crate::{IndexResult, SearchDatabase};
use std::path::Path;

pub fn rebuild_empty(path: &Path) -> IndexResult<()> {
    for candidate in [
        path.to_path_buf(),
        path.with_extension("sqlite-wal"),
        path.with_extension("sqlite-shm"),
    ] {
        if candidate.exists() {
            std::fs::remove_file(&candidate).map_err(|source| crate::SearchError::Io {
                path: candidate,
                source,
            })?;
        }
    }
    let _ = SearchDatabase::open(path)?;
    Ok(())
}
