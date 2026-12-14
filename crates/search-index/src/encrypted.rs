use crate::{IndexResult, SearchError};
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use std::{ffi::OsString, fs};
use zeroize::Zeroize;

/// Open a SQLCipher connection without ever falling back to ordinary SQLite.
/// The key is set before the first database/schema query, and temporary textual key material is
/// wiped immediately after the pragma has been submitted.
pub(crate) fn open_connection(path: &Path, key: &[u8; 32]) -> IndexResult<Connection> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| SearchError::EncryptedCacheUnavailable)?;
    }
    reject_symlinked_database_files(path)?;
    let existed_before = path.exists();
    let connection = Connection::open(path).map_err(|_| SearchError::EncryptedCacheUnavailable)?;
    connection
        .busy_timeout(crate::CONNECTION_BUSY_TIMEOUT)
        .map_err(|_| SearchError::EncryptedCacheUnavailable)?;
    let mut key_hex = key
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    // `key_hex` is generated only from fixed-size bytes; no user-provided SQL is interpolated.
    let mut key_pragma = format!("PRAGMA key = \"x'{key_hex}'\";");
    key_hex.zeroize();
    let key_result = connection.execute_batch(&key_pragma);
    key_pragma.zeroize();
    if key_result.is_err() {
        drop(connection);
        remove_new_database(path, existed_before);
        return Err(SearchError::EncryptedCacheUnavailable);
    }

    // Ordinary SQLite silently accepts unknown PRAGMAs. An empty cipher_version result is proof
    // that this binary is not linked to SQLCipher, so do not initialize any schema.
    if connection
        .query_row("PRAGMA cipher_version", [], |row| row.get::<_, String>(0))
        .is_err()
    {
        drop(connection);
        remove_new_database(path, existed_before);
        return Err(SearchError::EncryptedCacheUnavailable);
    }
    if connection
        .query_row("SELECT count(*) FROM sqlite_master", [], |row| {
            row.get::<_, i64>(0)
        })
        .is_err()
    {
        drop(connection);
        return Err(SearchError::EncryptedCacheUnavailable);
    }
    // Journal mode is persisted in the database header and set by `schema::initialize` on first
    // creation; only connection-local storage is configured on every open so a reader does not
    // contend with the writer over the header lock.
    connection
        .execute_batch("PRAGMA temp_store = MEMORY;")
        .map_err(|_| SearchError::EncryptedCacheUnavailable)?;
    Ok(connection)
}

fn reject_symlinked_database_files(path: &Path) -> IndexResult<()> {
    for candidate in std::iter::once(path.to_path_buf())
        .chain([sidecar_path(path, "-wal"), sidecar_path(path, "-shm")])
    {
        match fs::symlink_metadata(&candidate) {
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
                return Err(SearchError::EncryptedCacheUnavailable);
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err(SearchError::EncryptedCacheUnavailable),
        }
    }
    Ok(())
}

fn sidecar_path(path: &Path, suffix: &str) -> PathBuf {
    let mut value: OsString = path.as_os_str().to_os_string();
    value.push(suffix);
    PathBuf::from(value)
}

fn remove_new_database(path: &Path, existed_before: bool) {
    if !existed_before {
        // Best effort only: if cleanup fails, the caller still gets a hard failure and never uses
        // the file. Do not remove a pre-existing cache on a failed unlock.
        let _ = super::remove_database_files(path);
    }
}
