//! The vault-frequency reader (handbook §8.3, SP3; named tests from §15.3 "Частоты").

use inkvault_search_index::{IndexDocument, SearchDatabase, TermFrequencyReader};

fn document(relative_path: &str, body: &str) -> IndexDocument {
    IndexDocument {
        relative_path: relative_path.to_owned(),
        file_name: relative_path
            .rsplit('/')
            .next()
            .unwrap_or(relative_path)
            .to_owned(),
        title: None,
        body: body.to_owned(),
        mtime_ns: 1,
        size_bytes: body.len() as i64,
        content_hash: None,
    }
}

/// Build an index at `path` holding `documents`, then close it.
fn build(path: &std::path::Path, documents: &[(&str, &str)]) {
    let database = SearchDatabase::open(path).expect("open the index");
    for (relative_path, body) in documents {
        database
            .upsert(&document(relative_path, body))
            .expect("upsert");
    }
    drop(database);
}

#[test]
fn term_frequency_reader_returns_zero_for_missing_table() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("index.sqlite");
    // A database file that exists but has no `notes_fts` table at all: the reader opens, and every
    // question is answered with "no evidence" rather than an error, because that is what an index
    // being rebuilt looks like from the spelling worker's side.
    {
        let connection = rusqlite::Connection::open(&path).expect("create the file");
        connection
            .execute_batch("CREATE TABLE unrelated(value TEXT);")
            .expect("a table with nothing to do with the vocabulary");
    }
    let reader = TermFrequencyReader::open(&path).expect("the file opens");
    assert!(!reader.is_ready());
    assert_eq!(reader.document_frequency("через"), 0);

    // And a term that simply is not there is zero too.
    build(&path, &[("a.md", "совершенно другой текст")]);
    let reader = TermFrequencyReader::open(&path).expect("the file opens");
    assert!(reader.is_ready());
    assert_eq!(reader.document_frequency("отсутствует"), 0);
}

#[test]
fn document_frequency_counts_documents_not_occurrences() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("index.sqlite");
    build(
        &path,
        &[
            ("a.md", "через через через"),
            ("b.md", "через и снова через"),
            ("c.md", "ничего"),
        ],
    );
    let reader = TermFrequencyReader::open(&path).expect("open");
    assert_eq!(reader.document_frequency("через"), 2);
    assert_eq!(reader.document_frequency("ничего"), 1);
    assert_eq!(
        reader.document_frequency("и"),
        1,
        "a term of any length is answered"
    );
}

#[test]
fn term_frequency_yo_folds_to_ye_in_vocab_key() {
    // Handbook §7.2 assumed FTS5's `unicode61 remove_diacritics 2` folds `ё` to `е`, and said the
    // frequency key should follow if it turned out not to. This is that measurement: it does **not**
    // fold. `notes_fts` holds `ежик` and `ёжик` as two distinct terms, so `vocab_key` lowercases
    // only, and a word's frequency is the frequency of the spelling the reader actually used.
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("index.sqlite");
    build(
        &path,
        &[("a.md", "ёжик"), ("b.md", "ежик"), ("c.md", "ёжик")],
    );
    let reader = TermFrequencyReader::open(&path).expect("open");
    assert_eq!(reader.document_frequency("ежик"), 1);
    assert_eq!(reader.document_frequency("ёжик"), 2);
}

#[test]
fn term_frequency_reader_reopens_after_index_rebuild() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("index.sqlite");
    build(&path, &[("a.md", "через"), ("b.md", "через")]);
    let reader = TermFrequencyReader::open(&path).expect("open");
    assert_eq!(reader.document_frequency("через"), 2);
    // Windows will not unlink a database that still has an open handle. The app drops the old
    // reader when it receives `IndexChanged` and opens the replacement afterwards; the test has to
    // release it for the same reason, or the deletion below silently leaves the old file in place
    // and the "reopened" answer describes both indexes at once (3 instead of 1).
    drop(reader);

    // A rebuild replaces the database files; the worker reopens on `AppEvent::IndexChanged` so its
    // answers cannot keep describing the index that used to be there.
    for suffix in ["", "-wal", "-shm"] {
        let file = std::path::PathBuf::from(format!("{}{suffix}", path.display()));
        let _ = std::fs::remove_file(file);
    }
    build(&path, &[("c.md", "через")]);
    let reopened = TermFrequencyReader::open(&path).expect("reopen");
    assert_eq!(reopened.document_frequency("через"), 1);
}

#[test]
fn opening_a_path_that_is_not_a_database_is_an_error_not_a_wrong_answer() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("index.sqlite");
    std::fs::write(&path, b"this is not sqlite").expect("write");
    assert!(TermFrequencyReader::open(&path).is_err());
}
