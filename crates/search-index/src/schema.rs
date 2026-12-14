use crate::error::SearchResult;
use rusqlite::Connection;

pub const SCHEMA_VERSION: i32 = 2;

pub fn initialize(connection: &Connection) -> SearchResult<()> {
    connection.execute_batch(
        "PRAGMA journal_mode=WAL;\n\
         PRAGMA synchronous=NORMAL;\n\
         PRAGMA foreign_keys=ON;\n\
         CREATE TABLE IF NOT EXISTS files (\n\
           id INTEGER PRIMARY KEY,\n\
           rel_path TEXT NOT NULL UNIQUE,\n\
           file_name TEXT NOT NULL,\n\
           title TEXT,\n\
           mtime_ns INTEGER NOT NULL,\n\
           size_bytes INTEGER NOT NULL,\n\
           content_hash BLOB\n\
         );\n\
         CREATE VIRTUAL TABLE IF NOT EXISTS notes_fts USING fts5(\n\
           file_name, title, rel_path, body, tokenize='unicode61 remove_diacritics 2'\n\
         );\n\
         PRAGMA user_version=2;",
    )?;
    Ok(())
}

/// Per-connection pragmas for an already-initialized database.
///
/// Read connections must not run `CREATE TABLE`/`PRAGMA journal_mode` on every open: those are
/// writes, and a reader opened during background indexing would contend with the writer for the
/// database lock. `synchronous` and `foreign_keys` are connection-scoped and safe without a write
/// transaction.
pub fn prepare_connection(connection: &Connection) -> SearchResult<()> {
    connection.execute_batch(
        "PRAGMA synchronous=NORMAL;\n\
         PRAGMA foreign_keys=ON;",
    )?;
    Ok(())
}

pub fn version(connection: &Connection) -> SearchResult<i32> {
    connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(Into::into)
}

pub fn contains_index_objects(connection: &Connection) -> SearchResult<bool> {
    let exists: i64 = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE name IN ('files','notes_fts'))",
        [],
        |row| row.get(0),
    )?;
    Ok(exists != 0)
}

pub fn validate(connection: &Connection) -> SearchResult<bool> {
    if version(connection)? != SCHEMA_VERSION {
        return Ok(false);
    }
    let columns = connection
        .prepare("PRAGMA table_info(notes_fts)")?
        .query_map([], |row| row.get::<_, String>(1))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(columns
        == vec![
            "file_name".to_owned(),
            "title".to_owned(),
            "rel_path".to_owned(),
            "body".to_owned(),
        ])
}
