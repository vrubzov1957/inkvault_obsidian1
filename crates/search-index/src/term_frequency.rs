//! Vault word frequencies, as the spelling engine asks for them (handbook §8.3, rule S5).
//!
//! This is the only door between the editor's spelling engine and the search index, and it exists so
//! that `app` never writes SQL (foundation handbook §31 #7): the reader owns one connection, answers
//! one question — "in how many documents does this term appear?" — and is driven by the
//! `inkvault-spelling` worker thread.
//!
//! The answer is deliberately the same quantity `vocab::build_correction_snapshot` aggregates: the
//! `doc` column of an `fts5vocab` view over `notes_fts` in `col` mode, maximised across columns. A
//! term's *document* frequency is what decision D14 turns on ("a word the reader uses in two or more
//! notes is a word they mean"), so the two must not disagree about what "in a note" means.

use crate::error::SearchResult;
use rusqlite::{Connection, ErrorCode, OpenFlags, OptionalExtension};
use std::path::Path;

/// A read-only view of the vault's vocabulary.
pub struct TermFrequencyReader {
    connection: Connection,
    /// False when the index has no usable `notes_fts` table. Every answer is then zero, which the
    /// engine reads as "no evidence" — the documented behaviour while the index is being rebuilt,
    /// not an error the user should ever see (handbook §8.3, §7.9).
    ready: bool,
}

impl TermFrequencyReader {
    /// Open the index for reading.
    ///
    /// A file that is not a database at all is an error — that is a caller mistake, not a rebuild. A
    /// database that opens but has no vocabulary table is **not** an error: the reader simply answers
    /// zero, which is what keeps an index rebuild from becoming a failure path in the worker.
    pub fn open(db_path: &Path) -> SearchResult<Self> {
        let connection = Connection::open_with_flags(
            db_path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        connection.busy_timeout(crate::CONNECTION_BUSY_TIMEOUT)?;
        match prepare_vocabulary(&connection) {
            Ok(()) => Ok(Self {
                connection,
                ready: true,
            }),
            Err(error) if is_not_a_database(&error) => Err(error.into()),
            Err(_) => Ok(Self {
                connection,
                ready: false,
            }),
        }
    }

    /// Open a SQLCipher-protected index for spelling-frequency lookups.
    pub fn open_encrypted(db_path: &Path, key: &[u8; 32]) -> SearchResult<Self> {
        let connection = crate::encrypted::open_connection(db_path, key)?;
        match prepare_vocabulary(&connection) {
            Ok(()) => Ok(Self {
                connection,
                ready: true,
            }),
            Err(error) if is_not_a_database(&error) => Err(error.into()),
            Err(_) => Ok(Self {
                connection,
                ready: false,
            }),
        }
    }

    /// Whether the vocabulary table was usable at open time.
    #[must_use]
    pub fn is_ready(&self) -> bool {
        self.ready
    }

    /// The number of documents containing `vocab_key`, or zero when it is unknown.
    ///
    /// `vocab_key` must already be normalised by the caller
    /// ([`inkvault_core::spelling::vocab_key`]). Zero is returned for every failure — a missing
    /// table, a closed connection, a SQL error — because the engine's only sane reading of "we could
    /// not find out" is "no evidence".
    #[must_use]
    pub fn document_frequency(&self, vocab_key: &str) -> u32 {
        if !self.ready || vocab_key.is_empty() {
            return 0;
        }
        self.connection
            .query_row(
                "SELECT MAX(doc) FROM temp.notes_vocab WHERE term = ?1",
                [vocab_key],
                |row| row.get::<_, Option<i64>>(0),
            )
            .optional()
            .ok()
            .flatten()
            .flatten()
            .map_or(0, |value| value.max(0) as u32)
    }
}

/// Create the vocabulary view and prove it is usable.
///
/// Creating an `fts5vocab` table succeeds even when the table it describes is missing, so the
/// creation alone is not a readiness check: the probe query is what actually reads `notes_fts`.
fn prepare_vocabulary(connection: &Connection) -> Result<(), rusqlite::Error> {
    connection.execute_batch(
        "DROP TABLE IF EXISTS temp.notes_vocab;\n\
         CREATE VIRTUAL TABLE temp.notes_vocab USING fts5vocab(main, 'notes_fts', 'col');",
    )?;
    // A term that cannot be a token, so the probe reads the index without depending on its contents.
    connection.query_row(
        "SELECT MAX(doc) FROM temp.notes_vocab WHERE term = ?1",
        ["\u{1}inkvault-probe"],
        |row| row.get::<_, Option<i64>>(0),
    )?;
    Ok(())
}

fn is_not_a_database(error: &rusqlite::Error) -> bool {
    matches!(
        error,
        rusqlite::Error::SqliteFailure(inner, _) if inner.code == ErrorCode::NotADatabase
    )
}
