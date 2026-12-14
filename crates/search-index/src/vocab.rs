use crate::SearchDatabase;
use crate::correction::{CorrectionSnapshot, CorrectionTerm};
use rusqlite::Connection;
use std::{collections::HashMap, path::Path};

pub fn build_correction_snapshot(path: &Path) -> Result<CorrectionSnapshot, String> {
    let connection = Connection::open(path).map_err(|error| error.to_string())?;
    connection
        .busy_timeout(crate::CONNECTION_BUSY_TIMEOUT)
        .map_err(|error| error.to_string())?;
    build_correction_snapshot_from_connection(&connection)
}

pub fn build_correction_snapshot_encrypted(
    path: &Path,
    key: &[u8; 32],
) -> Result<CorrectionSnapshot, String> {
    let database = SearchDatabase::open_encrypted(path, key)
        .map_err(|_| "encrypted search cache unavailable".to_owned())?;
    build_correction_snapshot_from_connection(database.connection_ref())
}

fn build_correction_snapshot_from_connection(
    connection: &Connection,
) -> Result<CorrectionSnapshot, String> {
    connection
        .execute_batch(
            "DROP TABLE IF EXISTS temp.notes_vocab;\n\
             CREATE VIRTUAL TABLE temp.notes_vocab USING fts5vocab(main, 'notes_fts', 'col');",
        )
        .map_err(|error| error.to_string())?;
    let mut statement = connection
        .prepare("SELECT term, col, doc FROM temp.notes_vocab")
        .map_err(|error| error.to_string())?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?.max(0) as u32,
            ))
        })
        .map_err(|error| error.to_string())?;

    let mut aggregate: HashMap<String, (u32, bool)> = HashMap::new();
    for row in rows {
        let (term, column, document_frequency) = row.map_err(|error| error.to_string())?;
        let length = term.chars().count();
        if !(3..=32).contains(&length) || !usable_vocab_term(&term) {
            continue;
        }
        let privileged = matches!(column.as_str(), "file_name" | "title" | "rel_path");
        // Keep the in-memory correction vocabulary bounded. Rare body-only terms are recovered
        // for keyboard-layout mistakes by the retrieval-aware FTS fallback in the reader, while
        // privileged filename/title/path terms remain useful even at frequency one.
        if !privileged && document_frequency < 2 {
            continue;
        }
        let entry = aggregate.entry(term.to_lowercase()).or_default();
        entry.0 = entry.0.max(document_frequency);
        entry.1 |= privileged;
    }
    CorrectionSnapshot::build(
        aggregate
            .into_iter()
            .map(|(text, (document_frequency, privileged))| CorrectionTerm {
                text,
                document_frequency,
                privileged,
                typo_candidate: privileged || document_frequency >= 2,
            })
            .collect(),
    )
}

fn usable_vocab_term(term: &str) -> bool {
    let mut letters = 0usize;
    let mut control = false;
    for ch in term.chars() {
        letters += usize::from(ch.is_alphabetic());
        control |= ch.is_control();
    }
    !control && letters >= 2
}
