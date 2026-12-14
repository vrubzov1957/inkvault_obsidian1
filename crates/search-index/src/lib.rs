pub mod correction;
pub(crate) mod encrypted;
pub mod error;
pub mod model;
pub mod query;
pub mod query_intelligence;
pub mod ranking;
pub mod reader;
pub mod rebuild;
pub mod schema;
pub mod term_frequency;
pub mod vocab;
pub mod writer;

pub use error::{SearchError, SearchResult as IndexResult};
pub use model::{
    IndexAudit, IndexCommand, IndexDocument, IndexExpectedDocument, QueryInterpretation,
    QueryInterpretationKind, SearchHit, SearchOptions, SearchRequest, SearchScope, SearchStats,
    SearchWorkerResult,
};
pub use query_intelligence::{QueryTokenClass, keyboard_layout_alternative};
pub use ranking::RankComponents;
pub use reader::SearchWorker;
pub use term_frequency::TermFrequencyReader;
pub use writer::IndexWriter;

use inkvault_core::QueryGeneration;
use regex::RegexBuilder;
use rusqlite::{Connection, Row, params};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

/// How long a connection waits for the other SQLite connection (writer, reader, spelling vocab or
/// the temporary correction snapshot) before reporting `database is locked`.
pub(crate) const CONNECTION_BUSY_TIMEOUT: Duration = Duration::from_secs(5);

fn remove_database_files(path: &Path) -> IndexResult<()> {
    let wal = PathBuf::from(format!("{}-wal", path.display()));
    let shm = PathBuf::from(format!("{}-shm", path.display()));
    for candidate in [path.to_path_buf(), wal, shm] {
        match std::fs::remove_file(&candidate) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(source) => {
                return Err(SearchError::Io {
                    path: candidate,
                    source,
                });
            }
        }
    }
    Ok(())
}

/// Synchronous database facade used by deterministic tests and command-line benchmarks.
/// UI code uses IndexWriter/SearchWorker; no SQLite connection crosses into `app`.
pub struct SearchDatabase {
    connection: Connection,
}

/// Encrypted-only wrapper for private per-vault session state. It can only be constructed after
/// SQLCipher has been positively identified and the database key has been verified.
pub struct EncryptedSearchDatabase {
    database: SearchDatabase,
}

impl EncryptedSearchDatabase {
    pub fn open(path: impl AsRef<Path>, key: &[u8; 32]) -> IndexResult<Self> {
        let database = SearchDatabase::open_encrypted(path, key)?;
        database
            .connection
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS app_private_state (\
                namespace TEXT NOT NULL,\
                state_key TEXT NOT NULL,\
                value BLOB NOT NULL,\
                PRIMARY KEY(namespace, state_key)\
            );",
            )
            .map_err(|_| SearchError::EncryptedCacheUnavailable)?;
        Ok(Self { database })
    }

    /// Read opaque serialized bytes. The returned buffer is zeroized when dropped.
    pub fn get_private_state(
        &self,
        namespace: &str,
        state_key: &str,
    ) -> IndexResult<Option<zeroize::Zeroizing<Vec<u8>>>> {
        use rusqlite::OptionalExtension;
        validate_private_state_key(namespace, state_key)?;
        let value = self
            .database
            .connection
            .query_row(
                "SELECT value FROM app_private_state WHERE namespace = ?1 AND state_key = ?2",
                rusqlite::params![namespace, state_key],
                |row| row.get::<_, Vec<u8>>(0),
            )
            .optional()
            .map_err(|_| SearchError::EncryptedCacheUnavailable)?;
        Ok(value.map(zeroize::Zeroizing::new))
    }

    pub fn put_private_state(
        &self,
        namespace: &str,
        state_key: &str,
        value: &[u8],
    ) -> IndexResult<()> {
        validate_private_state_key(namespace, state_key)?;
        if value.len() > 4 * 1024 * 1024 {
            return Err(SearchError::EncryptedCacheUnavailable);
        }
        self.database
            .connection
            .execute(
                "INSERT INTO app_private_state(namespace, state_key, value) VALUES (?1, ?2, ?3) \
             ON CONFLICT(namespace, state_key) DO UPDATE SET value = excluded.value",
                rusqlite::params![namespace, state_key, value],
            )
            .map_err(|_| SearchError::EncryptedCacheUnavailable)?;
        Ok(())
    }

    pub fn delete_private_state(&self, namespace: &str, state_key: &str) -> IndexResult<()> {
        validate_private_state_key(namespace, state_key)?;
        self.database
            .connection
            .execute(
                "DELETE FROM app_private_state WHERE namespace = ?1 AND state_key = ?2",
                rusqlite::params![namespace, state_key],
            )
            .map_err(|_| SearchError::EncryptedCacheUnavailable)?;
        Ok(())
    }
}

fn validate_private_state_key(namespace: &str, state_key: &str) -> IndexResult<()> {
    if namespace.is_empty()
        || state_key.is_empty()
        || namespace.len() > 256
        || state_key.len() > 256
        || namespace.contains('\0')
        || state_key.contains('\0')
    {
        return Err(SearchError::EncryptedCacheUnavailable);
    }
    Ok(())
}

impl SearchDatabase {
    pub(crate) fn interrupt_handle(&self) -> rusqlite::InterruptHandle {
        self.connection.get_interrupt_handle()
    }

    pub(crate) fn data_version(&self) -> IndexResult<i64> {
        self.connection
            .query_row("PRAGMA data_version", [], |row| row.get(0))
            .map_err(Into::into)
    }

    /// Number of committed file rows visible to this connection. Used for diagnostics and
    /// consistency checks; FTS remains the retrieval authority.
    pub fn document_count(&self) -> IndexResult<usize> {
        self.connection
            .query_row("SELECT COUNT(*) FROM files", [], |row| row.get::<_, i64>(0))
            .map(|count| count.max(0) as usize)
            .map_err(Into::into)
    }

    /// Committed file metadata visible to this connection. The health audit compares only path,
    /// mtime and byte size on the healthy path, so it does not read note bodies merely to prove
    /// that the disposable index is complete.
    pub(crate) fn document_audit_rows(&self) -> IndexResult<Vec<(String, i64, i64)>> {
        let mut statement = self
            .connection
            .prepare("SELECT rel_path,mtime_ns,size_bytes FROM files ORDER BY rel_path")?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
            ))
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// FTS is the retrieval authority, so a file-table row alone is not sufficient health. This
    /// compact projection catches a partially missing/orphaned FTS row without reading `body`.
    pub(crate) fn fts_document_paths(&self) -> IndexResult<Vec<String>> {
        let mut statement = self
            .connection
            .prepare("SELECT rel_path FROM notes_fts ORDER BY rel_path")?;
        let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Open a SQLCipher-backed cache. The key is set before any schema/page access and the
    /// connection is rejected if SQLCipher is not actually present in the linked SQLite build.
    /// A corrupt derived cache is disposable; source vault content is never modified here.
    pub fn open_encrypted(path: impl AsRef<Path>, key: &[u8; 32]) -> IndexResult<Self> {
        let path = path.as_ref();
        let mut connection = encrypted::open_connection(path, key)?;
        connection
            .busy_timeout(CONNECTION_BUSY_TIMEOUT)
            .map_err(|_| SearchError::EncryptedCacheUnavailable)?;
        let already_valid = schema::validate(&connection).unwrap_or(false)
            && schema::prepare_connection(&connection).is_ok();
        if !already_valid {
            let initialized = schema::initialize(&connection).is_ok()
                && schema::validate(&connection).unwrap_or(false);
            if !initialized {
                drop(connection);
                remove_database_files(path).map_err(|_| SearchError::EncryptedCacheUnavailable)?;
                connection = encrypted::open_connection(path, key)?;
                connection
                    .busy_timeout(CONNECTION_BUSY_TIMEOUT)
                    .map_err(|_| SearchError::EncryptedCacheUnavailable)?;
                schema::initialize(&connection)
                    .map_err(|_| SearchError::EncryptedCacheUnavailable)?;
                if !schema::validate(&connection)
                    .map_err(|_| SearchError::EncryptedCacheUnavailable)?
                {
                    return Err(SearchError::EncryptedCacheUnavailable);
                }
            }
        }
        Ok(Self { connection })
    }

    pub(crate) fn connection_ref(&self) -> &Connection {
        &self.connection
    }

    pub fn open(path: impl AsRef<Path>) -> IndexResult<Self> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|source| SearchError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }

        let mut connection = Connection::open(path)?;
        connection.busy_timeout(CONNECTION_BUSY_TIMEOUT)?;
        let version = schema::version(&connection)?;
        let incompatible = version != 0 && version != schema::SCHEMA_VERSION;
        let unversioned_existing = version == 0 && schema::contains_index_objects(&connection)?;
        let rebuild = incompatible || unversioned_existing;
        if rebuild {
            tracing::warn!(path = %path.display(), version, "rebuilding disposable search index with incompatible schema");
            drop(connection);
            remove_database_files(path)?;
            connection = Connection::open(path)?;
            connection.busy_timeout(CONNECTION_BUSY_TIMEOUT)?;
        }

        if rebuild || version == 0 {
            if let Err(error) = schema::initialize(&connection) {
                tracing::warn!(path = %path.display(), %error, "search index initialization failed; rebuilding disposable cache once");
                drop(connection);
                remove_database_files(path)?;
                connection = Connection::open(path)?;
                connection.busy_timeout(CONNECTION_BUSY_TIMEOUT)?;
                schema::initialize(&connection)?;
            }
        } else {
            // A healthy database already carries its schema and WAL mode. Only the connection-local
            // pragmas are applied here; a write lock is never taken just to open a reader.
            schema::prepare_connection(&connection)?;
        }
        if !schema::validate(&connection)? {
            tracing::warn!(path = %path.display(), "search schema failed validation; rebuilding disposable cache once");
            drop(connection);
            remove_database_files(path)?;
            connection = Connection::open(path)?;
            connection.busy_timeout(CONNECTION_BUSY_TIMEOUT)?;
            schema::initialize(&connection)?;
            if !schema::validate(&connection)? {
                return Err(SearchError::WorkerInit(format!(
                    "search schema failed validation at {}",
                    path.display()
                )));
            }
        }
        Ok(Self { connection })
    }

    pub fn upsert(&self, doc: &IndexDocument) -> IndexResult<i64> {
        let tx = self.connection.unchecked_transaction()?;
        let existing = tx
            .query_row(
                "SELECT id FROM files WHERE rel_path=?1",
                [&doc.relative_path],
                |row| row.get::<_, i64>(0),
            )
            .ok();
        let id = if let Some(id) = existing {
            tx.execute(
                "UPDATE files SET file_name=?2,title=?3,mtime_ns=?4,size_bytes=?5,content_hash=?6 WHERE id=?1",
                params![
                    id,
                    doc.file_name,
                    doc.title,
                    doc.mtime_ns,
                    doc.size_bytes,
                    doc.content_hash
                ],
            )?;
            tx.execute("DELETE FROM notes_fts WHERE rowid=?1", [id])?;
            id
        } else {
            tx.execute(
                "INSERT INTO files(rel_path,file_name,title,mtime_ns,size_bytes,content_hash) VALUES(?1,?2,?3,?4,?5,?6)",
                params![
                    doc.relative_path,
                    doc.file_name,
                    doc.title,
                    doc.mtime_ns,
                    doc.size_bytes,
                    doc.content_hash
                ],
            )?;
            tx.last_insert_rowid()
        };
        tx.execute(
            "INSERT INTO notes_fts(rowid,file_name,title,rel_path,body) VALUES(?1,?2,?3,?4,?5)",
            params![id, doc.file_name, doc.title, doc.relative_path, doc.body],
        )?;
        tx.commit()?;
        Ok(id)
    }

    /// Apply a batch of note upserts inside one transaction with cached statements.
    ///
    /// Initial indexing used to commit one transaction per note (54k commits for the measurement
    /// vault). Batching the writer's drained queue amortises the commit and lets SQLite consume the
    /// FTS inserts in pages. Any error rolls the whole batch back; the writer falls back to
    /// per-document upserts so one bad row still names itself in the log.
    pub fn upsert_many(&self, documents: &[IndexDocument]) -> IndexResult<()> {
        if documents.is_empty() {
            return Ok(());
        }
        let tx = self.connection.unchecked_transaction()?;
        {
            let mut find = tx.prepare_cached("SELECT id FROM files WHERE rel_path=?1")?;
            let mut update = tx.prepare_cached(
                "UPDATE files SET file_name=?2,title=?3,mtime_ns=?4,size_bytes=?5,content_hash=?6 WHERE id=?1",
            )?;
            let mut delete_fts = tx.prepare_cached("DELETE FROM notes_fts WHERE rowid=?1")?;
            let mut insert_file = tx.prepare_cached(
                "INSERT INTO files(rel_path,file_name,title,mtime_ns,size_bytes,content_hash) VALUES(?1,?2,?3,?4,?5,?6)",
            )?;
            let mut insert_fts = tx.prepare_cached(
                "INSERT INTO notes_fts(rowid,file_name,title,rel_path,body) VALUES(?1,?2,?3,?4,?5)",
            )?;
            for doc in documents {
                let existing = find
                    .query_row([&doc.relative_path], |row| row.get::<_, i64>(0))
                    .ok();
                let id = if let Some(id) = existing {
                    update.execute(params![
                        id,
                        doc.file_name,
                        doc.title,
                        doc.mtime_ns,
                        doc.size_bytes,
                        doc.content_hash
                    ])?;
                    delete_fts.execute([id])?;
                    id
                } else {
                    insert_file.execute(params![
                        doc.relative_path,
                        doc.file_name,
                        doc.title,
                        doc.mtime_ns,
                        doc.size_bytes,
                        doc.content_hash
                    ])?;
                    tx.last_insert_rowid()
                };
                insert_fts.execute(params![
                    id,
                    doc.file_name,
                    doc.title,
                    doc.relative_path,
                    doc.body
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub(crate) fn id_for_path(&self, path: &str) -> IndexResult<i64> {
        self.connection
            .query_row("SELECT id FROM files WHERE rel_path=?1", [path], |row| {
                row.get(0)
            })
            .map_err(Into::into)
    }

    pub fn delete(&self, id: i64) -> IndexResult<()> {
        let tx = self.connection.unchecked_transaction()?;
        tx.execute("DELETE FROM notes_fts WHERE rowid=?1", [id])?;
        tx.execute("DELETE FROM files WHERE id=?1", [id])?;
        tx.commit()?;
        Ok(())
    }

    pub fn delete_by_path(&self, path: &str) -> IndexResult<()> {
        // Delete by logical path on both sides rather than requiring a `files` row first. That also
        // repairs the rare partial state where an orphan FTS row survived a previous interrupted
        // disposable-index update.
        let tx = self.connection.unchecked_transaction()?;
        tx.execute("DELETE FROM notes_fts WHERE rel_path=?1", [path])?;
        tx.execute("DELETE FROM files WHERE rel_path=?1", [path])?;
        tx.commit()?;
        Ok(())
    }

    pub fn rename(&self, id: i64, new_path: &str, new_name: &str, title: &str) -> IndexResult<()> {
        let tx = self.connection.unchecked_transaction()?;
        tx.execute(
            "UPDATE files SET rel_path=?2,file_name=?3,title=?4 WHERE id=?1",
            params![id, new_path, new_name, title],
        )?;
        tx.execute(
            "UPDATE notes_fts SET file_name=?2,title=?3,rel_path=?4 WHERE rowid=?1",
            params![id, new_name, title, new_path],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn search(
        &self,
        generation: QueryGeneration,
        user_query: &str,
    ) -> IndexResult<Vec<SearchHit>> {
        self.search_scoped(generation, user_query, None)
    }

    pub fn search_scoped(
        &self,
        generation: QueryGeneration,
        user_query: &str,
        scope: Option<&SearchScope>,
    ) -> IndexResult<Vec<SearchHit>> {
        self.search_scoped_with_options(generation, user_query, scope, SearchOptions::default())
            .map(|(hits, _)| hits)
    }

    pub fn search_scoped_with_options(
        &self,
        generation: QueryGeneration,
        user_query: &str,
        scope: Option<&SearchScope>,
        options: SearchOptions,
    ) -> IndexResult<(Vec<SearchHit>, SearchStats)> {
        let Some(expression) = query::literal_fts_query_with_options(user_query, &options)? else {
            return Ok((Vec::new(), SearchStats::default()));
        };
        let terms: Arc<[String]> = Arc::from(query::terms_with_options(user_query, &options));
        let select = "SELECT f.id,f.rel_path,f.file_name,f.title,\
                      snippet(notes_fts,3,'','', ' … ', 18),\
                      bm25(notes_fts,8.0,4.0,2.0,1.0) AS bm25_score,\
                      notes_fts.body\n\
                      FROM notes_fts JOIN files f ON f.id=notes_fts.rowid\n\
                      WHERE notes_fts MATCH ?1";
        let order = format!(" ORDER BY bm25_score LIMIT {SEARCH_CANDIDATE_FILE_LIMIT}");

        let mut candidates = Vec::new();
        match scope {
            None => {
                let mut statement = self.connection.prepare(&format!("{select}{order}"))?;
                let rows = statement.query_map([expression], |row| {
                    Ok((
                        hit_from_row(row, generation, terms.clone())?,
                        row.get::<_, String>(6)?,
                    ))
                })?;
                candidates.extend(rows.collect::<Result<Vec<_>, _>>()?);
            }
            Some(SearchScope::File(path)) => {
                let mut statement = self.connection.prepare(&format!(
                    "{select} AND f.rel_path = ?2 ORDER BY bm25_score LIMIT 1"
                ))?;
                let rows = statement.query_map(params![expression, path], |row| {
                    Ok((
                        hit_from_row(row, generation, terms.clone())?,
                        row.get::<_, String>(6)?,
                    ))
                })?;
                candidates.extend(rows.collect::<Result<Vec<_>, _>>()?);
            }
            Some(SearchScope::Folder(path)) => {
                let prefix = format!("{}/%", escape_like(path.trim_end_matches('/')));
                let mut statement = self.connection.prepare(&format!(
                    "{select} AND f.rel_path LIKE ?2 ESCAPE '^'{order}"
                ))?;
                let rows = statement.query_map(params![expression, prefix], |row| {
                    Ok((
                        hit_from_row(row, generation, terms.clone())?,
                        row.get::<_, String>(6)?,
                    ))
                })?;
                candidates.extend(rows.collect::<Result<Vec<_>, _>>()?);
            }
        }

        Ok(expand_literal_candidates(candidates, &terms, options))
    }

    pub fn search_regex_scoped(
        &self,
        generation: QueryGeneration,
        scope: Option<&SearchScope>,
        regex: &regex::Regex,
        whole_word: bool,
    ) -> IndexResult<(Vec<SearchHit>, SearchStats)> {
        // Regex without an extractable literal cannot use FTS safely as a mandatory candidate
        // filter. Keep the scan on the background reader and cap both files and emitted
        // occurrences. The UI receives an explicit `truncated` bit rather than silently assuming
        // it has exhaustive results.
        let terms: Arc<[String]> = Arc::from(Vec::<String>::new());
        let select = "SELECT f.id,f.rel_path,f.file_name,f.title,'' AS snippet,0.0 AS bm25_score,\
                      notes_fts.body FROM notes_fts JOIN files f ON f.id=notes_fts.rowid";
        let limit = format!(" LIMIT {REGEX_SCAN_FILE_LIMIT}");
        let mut candidates = Vec::new();
        match scope {
            None => {
                let mut statement = self
                    .connection
                    .prepare(&format!("{select} ORDER BY f.rel_path{limit}"))?;
                let rows = statement.query_map([], |row| {
                    Ok((
                        hit_from_row(row, generation, terms.clone())?,
                        row.get::<_, String>(6)?,
                    ))
                })?;
                candidates.extend(rows.collect::<Result<Vec<_>, _>>()?);
            }
            Some(SearchScope::File(path)) => {
                let mut statement = self
                    .connection
                    .prepare(&format!("{select} WHERE f.rel_path=?1 LIMIT 1"))?;
                let rows = statement.query_map([path], |row| {
                    Ok((
                        hit_from_row(row, generation, terms.clone())?,
                        row.get::<_, String>(6)?,
                    ))
                })?;
                candidates.extend(rows.collect::<Result<Vec<_>, _>>()?);
            }
            Some(SearchScope::Folder(path)) => {
                let prefix = format!("{}/%", escape_like(path.trim_end_matches('/')));
                let mut statement = self.connection.prepare(&format!(
                    "{select} WHERE f.rel_path LIKE ?1 ESCAPE '^' ORDER BY f.rel_path{limit}"
                ))?;
                let rows = statement.query_map([prefix], |row| {
                    Ok((
                        hit_from_row(row, generation, terms.clone())?,
                        row.get::<_, String>(6)?,
                    ))
                })?;
                candidates.extend(rows.collect::<Result<Vec<_>, _>>()?);
            }
        }
        Ok(expand_regex_candidates(candidates, regex, whole_word))
    }
}

fn hit_from_row(
    row: &Row<'_>,
    generation: QueryGeneration,
    terms: Arc<[String]>,
) -> rusqlite::Result<SearchHit> {
    let relative_path: String = row.get(1)?;
    let file_name: String = row.get(2)?;
    let title: Option<String> = row.get(3)?;
    let bm25: f64 = row.get(5)?;
    let rank = ranking::RankComponents::from_fields(
        bm25,
        &file_name,
        title.as_deref(),
        &relative_path,
        &terms,
    );
    Ok(SearchHit {
        generation,
        index_file_id: row.get(0)?,
        relative_path,
        title,
        snippet: row.get(4)?,
        terms,
        match_range: None,
        match_index: None,
        match_count: None,
        score: -bm25,
        rank,
    })
}

const SEARCH_CANDIDATE_FILE_LIMIT: usize = 256;
const REGEX_SCAN_FILE_LIMIT: usize = 4_096;
const SEARCH_OCCURRENCE_LIMIT: usize = 500;

fn expand_literal_candidates(
    candidates: Vec<(SearchHit, String)>,
    terms: &[String],
    options: SearchOptions,
) -> (Vec<SearchHit>, SearchStats) {
    let candidate_files = candidates.len();
    let mut output = Vec::new();
    let mut matched_files = 0usize;
    let mut occurrences = 0usize;
    let mut truncated = candidate_files >= SEARCH_CANDIDATE_FILE_LIMIT;

    for (base, body) in candidates {
        if !literal_candidate_matches(&base, &body, terms, options) {
            continue;
        }
        matched_files += 1;
        let ranges = literal_match_ranges(&body, terms, options);
        let file_occurrences = ranges.len();
        if file_occurrences == 0 {
            occurrences = occurrences.saturating_add(1);
            if output.len() < SEARCH_OCCURRENCE_LIMIT {
                output.push(base);
            } else {
                truncated = true;
            }
            continue;
        }
        occurrences = occurrences.saturating_add(file_occurrences);
        for (match_index, match_range) in ranges.into_iter().enumerate() {
            if output.len() >= SEARCH_OCCURRENCE_LIMIT {
                truncated = true;
                continue;
            }
            let mut hit = base.clone();
            hit.snippet = snippet_around_match(&body, &match_range);
            hit.match_range = Some(match_range);
            hit.match_index = Some(match_index + 1);
            hit.match_count = Some(file_occurrences);
            output.push(hit);
        }
    }

    (
        output,
        SearchStats {
            candidate_files,
            matched_files,
            occurrences,
            truncated,
        },
    )
}

fn literal_candidate_matches(
    hit: &SearchHit,
    body: &str,
    terms: &[String],
    options: SearchOptions,
) -> bool {
    let title = hit.title.as_deref().unwrap_or_default();
    terms.iter().enumerate().all(|(index, term)| {
        let allow_prefix = !options.whole_word
            && !options.phrase
            && index + 1 == terms.len()
            && term.chars().count() >= 3;
        [&hit.relative_path, title, body]
            .into_iter()
            .any(|field| !literal_term_ranges(field, term, options, allow_prefix).is_empty())
    })
}

fn literal_match_ranges(
    body: &str,
    terms: &[String],
    options: SearchOptions,
) -> Vec<std::ops::Range<usize>> {
    let mut ranges = Vec::new();
    for (index, term) in terms
        .iter()
        .enumerate()
        .filter(|(_, term)| !term.is_empty())
    {
        let allow_prefix = !options.whole_word
            && !options.phrase
            && index + 1 == terms.len()
            && term.chars().count() >= 3;
        ranges.extend(literal_term_ranges(body, term, options, allow_prefix));
    }
    merge_match_ranges(ranges)
}

fn literal_term_ranges(
    text: &str,
    term: &str,
    options: SearchOptions,
    allow_prefix: bool,
) -> Vec<std::ops::Range<usize>> {
    let Ok(regex) = RegexBuilder::new(&regex::escape(term))
        .case_insensitive(!options.case_sensitive)
        .build()
    else {
        return Vec::new();
    };
    regex
        .find_iter(text)
        .filter_map(|found| {
            let range = found.range();
            let left_ok = !word_char_before(text, range.start);
            let right_ok = allow_prefix || !word_char_after(text, range.end);
            (left_ok && right_ok).then_some(range)
        })
        .collect()
}

fn expand_regex_candidates(
    candidates: Vec<(SearchHit, String)>,
    regex: &regex::Regex,
    whole_word: bool,
) -> (Vec<SearchHit>, SearchStats) {
    let candidate_files = candidates.len();
    let mut output = Vec::new();
    let mut matched_files = 0usize;
    let mut occurrences = 0usize;
    let mut truncated = candidate_files >= REGEX_SCAN_FILE_LIMIT;
    for (base, body) in candidates {
        let ranges = regex_match_ranges(&body, regex, whole_word);
        let metadata_match = [
            &base.relative_path,
            base.title.as_deref().unwrap_or_default(),
        ]
        .into_iter()
        .any(|field| regex_find_valid(field, regex, whole_word));
        if ranges.is_empty() && !metadata_match {
            continue;
        }
        matched_files += 1;
        if ranges.is_empty() {
            occurrences = occurrences.saturating_add(1);
            if output.len() < SEARCH_OCCURRENCE_LIMIT {
                output.push(base);
            } else {
                truncated = true;
            }
            continue;
        }
        occurrences = occurrences.saturating_add(ranges.len());
        let count = ranges.len();
        for (index, range) in ranges.into_iter().enumerate() {
            if output.len() >= SEARCH_OCCURRENCE_LIMIT {
                truncated = true;
                continue;
            }
            let mut hit = base.clone();
            hit.snippet = snippet_around_match(&body, &range);
            hit.match_range = Some(range);
            hit.match_index = Some(index + 1);
            hit.match_count = Some(count);
            output.push(hit);
        }
    }
    (
        output,
        SearchStats {
            candidate_files,
            matched_files,
            occurrences,
            truncated,
        },
    )
}

fn regex_match_ranges(
    text: &str,
    regex: &regex::Regex,
    whole_word: bool,
) -> Vec<std::ops::Range<usize>> {
    regex
        .find_iter(text)
        .filter_map(|found| {
            let range = found.range();
            (!whole_word
                || (!word_char_before(text, range.start) && !word_char_after(text, range.end)))
            .then_some(range)
        })
        .take(SEARCH_OCCURRENCE_LIMIT.saturating_add(1))
        .collect()
}

fn regex_find_valid(text: &str, regex: &regex::Regex, whole_word: bool) -> bool {
    regex.find_iter(text).any(|found| {
        !whole_word
            || (!word_char_before(text, found.start()) && !word_char_after(text, found.end()))
    })
}

fn word_char_before(text: &str, byte: usize) -> bool {
    text.get(..byte)
        .and_then(|prefix| prefix.chars().next_back())
        .is_some_and(is_search_word_char)
}

fn word_char_after(text: &str, byte: usize) -> bool {
    text.get(byte..)
        .and_then(|suffix| suffix.chars().next())
        .is_some_and(is_search_word_char)
}

fn is_search_word_char(value: char) -> bool {
    value.is_alphanumeric() || value == '_'
}

fn merge_match_ranges(mut ranges: Vec<std::ops::Range<usize>>) -> Vec<std::ops::Range<usize>> {
    ranges.sort_by_key(|range| (range.start, range.end));
    let mut merged: Vec<std::ops::Range<usize>> = Vec::with_capacity(ranges.len());
    for range in ranges {
        if let Some(previous) = merged.last_mut()
            && range.start < previous.end
        {
            previous.end = previous.end.max(range.end);
        } else {
            merged.push(range);
        }
    }
    merged
}

fn snippet_around_match(body: &str, range: &std::ops::Range<usize>) -> String {
    const CONTEXT_BYTES: usize = 96;
    let mut start = range.start.saturating_sub(CONTEXT_BYTES);
    while start > 0 && !body.is_char_boundary(start) {
        start -= 1;
    }
    let mut end = range.end.saturating_add(CONTEXT_BYTES).min(body.len());
    while end < body.len() && !body.is_char_boundary(end) {
        end += 1;
    }
    let prefix = if start > 0 { "… " } else { "" };
    let suffix = if end < body.len() { " …" } else { "" };
    format!(
        "{prefix}{}{suffix}",
        body[start..end]
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    )
}

fn escape_like(value: &str) -> String {
    value
        .replace('^', "^^")
        .replace('%', "^%")
        .replace('_', "^_")
}

#[must_use]
pub fn title_from_source(source: &str, file_name: &str) -> String {
    // The scan budget is expressed in bytes, but Markdown is UTF-8.  Clamp the budget to the
    // preceding scalar boundary instead of slicing directly; large Cyrillic/emoji-heavy notes
    // used to panic the background indexer exactly at the 64 KiB boundary.
    let mut prefix_end = source.len().min(65_536);
    while prefix_end > 0 && !source.is_char_boundary(prefix_end) {
        prefix_end -= 1;
    }
    let prefix = &source[..prefix_end];
    let mut fence: Option<char> = None;
    for line in prefix.lines() {
        let trimmed = line.trim_start();
        let indent = line.len() - trimmed.len();
        if indent <= 3 && (trimmed.starts_with("```") || trimmed.starts_with("~~~")) {
            let marker = trimmed.chars().next().unwrap_or('`');
            if fence == Some(marker) {
                fence = None;
            } else if fence.is_none() {
                fence = Some(marker);
            }
            continue;
        }
        if fence.is_some() {
            continue;
        }
        if indent <= 3 && trimmed.starts_with("# ") {
            let title = trimmed[2..].trim().trim_end_matches('#').trim();
            if !title.is_empty() {
                return title.to_owned();
            }
        }
    }
    PathBuf::from(file_name)
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or(file_name)
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_scan_budget_never_slices_inside_utf8_character() {
        let source = format!("{}\n# Заголовок", "я".repeat(32_769));
        assert_eq!(title_from_source(&source, "fallback.md"), "fallback");
    }

    #[test]
    fn title_before_utf8_budget_is_still_found() {
        let source = format!("# Заголовок\n{}", "я".repeat(32_769));
        assert_eq!(title_from_source(&source, "fallback.md"), "Заголовок");
    }

    fn search_database_with_docs(
        docs: impl IntoIterator<Item = IndexDocument>,
    ) -> (tempfile::TempDir, SearchDatabase) {
        let dir = tempfile::tempdir().expect("tempdir");
        let database =
            SearchDatabase::open(dir.path().join("search.sqlite3")).expect("open search db");
        for doc in docs {
            database.upsert(&doc).expect("index document");
        }
        (dir, database)
    }

    fn test_doc(path: &str, body: impl Into<String>) -> IndexDocument {
        let body = body.into();
        IndexDocument {
            relative_path: path.into(),
            file_name: path.rsplit('/').next().unwrap_or(path).into(),
            title: None,
            mtime_ns: 1,
            size_bytes: body.len() as i64,
            body,
            content_hash: None,
        }
    }

    #[test]
    fn body_prefix_search_finds_cyrillic_varsa_exact_and_longer_tokens() {
        let (_dir, database) = search_database_with_docs([
            test_doc("a.md", "Варса Варсавия варса"),
            test_doc("b.md", "ничего"),
        ]);
        let (hits, stats) = database
            .search_scoped_with_options(QueryGeneration(1), "Варса", None, SearchOptions::default())
            .expect("prefix search");
        assert_eq!(stats.matched_files, 1);
        assert_eq!(stats.occurrences, 3);
        assert_eq!(hits.len(), 3);
        assert!(hits.iter().all(|hit| hit.match_range.is_some()));

        let (hits, stats) = database
            .search_scoped_with_options(QueryGeneration(2), "Варша", None, SearchOptions::default())
            .expect("different scalar search");
        assert!(
            hits.is_empty(),
            "different Cyrillic scalar must not be conflated"
        );
        assert_eq!(stats.matched_files, 0);
    }

    #[test]
    fn case_and_whole_word_options_are_verified_after_fts_candidates() {
        let (_dir, database) =
            search_database_with_docs([test_doc("case.md", "Варса варса Варсавия XВарса")]);
        let (case_hits, _) = database
            .search_scoped_with_options(
                QueryGeneration(1),
                "Варса",
                None,
                SearchOptions {
                    case_sensitive: true,
                    whole_word: true,
                    ..SearchOptions::default()
                },
            )
            .expect("case search");
        assert_eq!(case_hits.len(), 1);

        let (folded_hits, _) = database
            .search_scoped_with_options(
                QueryGeneration(2),
                "варса",
                None,
                SearchOptions {
                    whole_word: true,
                    ..SearchOptions::default()
                },
            )
            .expect("folded search");
        assert_eq!(folded_hits.len(), 2);
    }

    /// Iteration 95, item 2: `/alpha beta` is one phrase, not two words that may sit anywhere.
    ///
    /// The three documents are the three ways the loose query differs from a phrase: the words apart,
    /// the words adjacent in the other order, and the words adjacent in the asked order. Only the last
    /// one is an answer, and it is one occurrence carrying one range — the range is what the palette
    /// jumps to and highlights, so a phrase that arrived as two terms would also be a wrong jump.
    #[test]
    fn a_phrase_matches_adjacent_words_in_order_only() {
        let (_dir, database) = search_database_with_docs([
            test_doc("apart.md", "alpha and then beta"),
            test_doc("reversed.md", "beta alpha"),
            test_doc("phrase.md", "before alpha beta after"),
        ]);
        let phrase = SearchOptions {
            phrase: true,
            ..SearchOptions::default()
        };
        let (hits, stats) = database
            .search_scoped_with_options(QueryGeneration(1), "alpha beta", None, phrase)
            .expect("phrase search");
        assert_eq!(stats.matched_files, 1, "{hits:?}");
        assert_eq!(stats.occurrences, 1);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].relative_path, "phrase.md");
        let range = hits[0]
            .match_range
            .clone()
            .expect("phrase carries its range");
        assert_eq!(&"before alpha beta after"[range], "alpha beta");
        assert_eq!(hits[0].terms.as_ref(), ["alpha beta".to_owned()]);

        // The same text under the loose query is the two-word search the reader switched away from:
        // every document matches, and each one matches twice — once per word, because a loose term
        // is an occurrence and a phrase is one. That difference in *count* is the whole point of the
        // mode, so it is asserted rather than glossed over with a document count.
        let (loose, loose_stats) = database
            .search_scoped_with_options(
                QueryGeneration(2),
                "alpha beta",
                None,
                SearchOptions::default(),
            )
            .expect("loose search");
        assert_eq!(
            loose_stats.matched_files, 3,
            "loose search matches every document"
        );
        assert_eq!(loose.len(), 6, "and twice per document: one hit per word");
    }

    /// A phrase must not end mid-word: `/alpha bet` is a phrase, not a prefix search.
    #[test]
    fn a_phrase_does_not_match_a_longer_final_word() {
        let (_dir, database) = search_database_with_docs([test_doc("a.md", "alpha beta gamma")]);
        let phrase = SearchOptions {
            phrase: true,
            ..SearchOptions::default()
        };
        let (hits, _) = database
            .search_scoped_with_options(QueryGeneration(1), "alpha bet", None, phrase)
            .expect("phrase search");
        assert!(hits.is_empty(), "{hits:?}");
    }

    #[test]
    fn global_search_is_occurrence_granular_beyond_old_fifty_row_limit() {
        let docs = (0..60).map(|index| {
            test_doc(
                &format!("folder/note-{index:02}.md"),
                "Варса Варса".to_owned(),
            )
        });
        let (_dir, database) = search_database_with_docs(docs);
        let (hits, stats) = database
            .search_scoped_with_options(QueryGeneration(1), "Варса", None, SearchOptions::default())
            .expect("search");
        assert_eq!(stats.matched_files, 60);
        assert_eq!(stats.occurrences, 120);
        assert_eq!(hits.len(), 120);
        assert!(!stats.truncated);
    }

    #[test]
    fn regex_search_is_bounded_and_whole_word_aware() {
        let (_dir, database) =
            search_database_with_docs([test_doc("regex.md", "Варса Варсавия XВарса варса")]);
        let regex = regex::RegexBuilder::new("[Вв]арса\\w*")
            .build()
            .expect("regex");
        let (hits, stats) = database
            .search_regex_scoped(QueryGeneration(1), None, &regex, true)
            .expect("regex search");
        assert_eq!(stats.matched_files, 1);
        assert_eq!(hits.len(), 3);
        assert!(hits.iter().all(|hit| hit.match_range.is_some()));
    }

    fn batch_document(path: &str, body: &str) -> IndexDocument {
        IndexDocument {
            relative_path: path.into(),
            file_name: path.into(),
            title: None,
            body: body.into(),
            mtime_ns: 10,
            size_bytes: body.len() as i64,
            content_hash: None,
        }
    }

    #[test]
    fn upsert_many_commits_every_document_and_updates_existing_rows() {
        let dir = tempfile::tempdir().expect("tempdir");
        let database = SearchDatabase::open(dir.path().join("index.sqlite")).expect("open");
        let documents = (0..40)
            .map(|index| {
                batch_document(&format!("note-{index}.md"), &format!("batch-word-{index}"))
            })
            .collect::<Vec<_>>();
        database.upsert_many(&documents).expect("batch insert");
        assert_eq!(database.document_count().expect("count"), 40);
        let hits = database
            .search(QueryGeneration(1), "batch-word-17")
            .expect("search inserted batch");
        assert_eq!(hits.len(), 1);

        let updated = vec![batch_document("note-17.md", "replaced-body-marker")];
        database.upsert_many(&updated).expect("batch update");
        assert_eq!(database.document_count().expect("count"), 40);
        assert!(
            database
                .search(QueryGeneration(2), "batch-word-17")
                .expect("search old body")
                .is_empty()
        );
        assert_eq!(
            database
                .search(QueryGeneration(3), "replaced-body-marker")
                .expect("search new body")
                .len(),
            1
        );
    }

    #[test]
    fn opening_a_reader_takes_no_schema_write_lock_during_a_writer_transaction() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("index.sqlite");
        let database = SearchDatabase::open(&path).expect("create schema");
        database
            .upsert_many(&[batch_document("one.md", "one body")])
            .expect("seed");
        // Hold a write transaction on another connection: a reader open that executes schema
        // DDL/PRAGMA journal_mode would now fail or block with `database is locked`.
        let writer = Connection::open(&path).expect("blocker connection");
        writer
            .execute_batch("BEGIN IMMEDIATE;")
            .expect("reserve write lock");
        let reader = SearchDatabase::open(&path).expect("reader open must not write schema");
        assert_eq!(reader.document_count().expect("reader count"), 1);
        writer.execute_batch("ROLLBACK;").expect("release lock");
    }
}
