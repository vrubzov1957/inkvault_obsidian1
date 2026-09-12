pub mod correction;
pub mod error;
pub mod model;
pub mod query;
pub mod query_intelligence;
pub mod ranking;
pub mod reader;
pub mod rebuild;
pub mod schema;
pub mod vocab;
pub mod writer;

pub use error::{SearchError, SearchResult as IndexResult};
pub use model::{
    IndexAudit, IndexCommand, IndexDocument, IndexExpectedDocument, QueryInterpretation,
    QueryInterpretationKind, SearchHit, SearchRequest, SearchScope, SearchWorkerResult,
};
pub use query_intelligence::{QueryTokenClass, keyboard_layout_alternative};
pub use ranking::RankComponents;
pub use reader::SearchWorker;
pub use writer::IndexWriter;

use inkvault_core::QueryGeneration;
use regex::RegexBuilder;
use rusqlite::{Connection, Row, params};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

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

    pub fn open(path: impl AsRef<Path>) -> IndexResult<Self> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|source| SearchError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }

        let mut connection = Connection::open(path)?;
        let version = schema::version(&connection)?;
        let incompatible = version != 0 && version != schema::SCHEMA_VERSION;
        let unversioned_existing = version == 0 && schema::contains_index_objects(&connection)?;
        if incompatible || unversioned_existing {
            tracing::warn!(path = %path.display(), version, "rebuilding disposable search index with incompatible schema");
            drop(connection);
            remove_database_files(path)?;
            connection = Connection::open(path)?;
        }

        if let Err(error) = schema::initialize(&connection) {
            tracing::warn!(path = %path.display(), %error, "search index initialization failed; rebuilding disposable cache once");
            drop(connection);
            remove_database_files(path)?;
            connection = Connection::open(path)?;
            schema::initialize(&connection)?;
        }
        if !schema::validate(&connection)? {
            return Err(SearchError::WorkerInit(format!(
                "search schema failed validation at {}",
                path.display()
            )));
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
        let Some(expression) = query::literal_fts_query(user_query)? else {
            return Ok(Vec::new());
        };
        let terms: Arc<[String]> = Arc::from(query::terms(user_query));
        let select = "SELECT f.id,f.rel_path,f.file_name,f.title,\
                      snippet(notes_fts,3,'','', ' … ', 18),\
                      bm25(notes_fts,8.0,4.0,2.0,1.0) AS bm25_score,\
                      notes_fts.body\n\
                      FROM notes_fts JOIN files f ON f.id=notes_fts.rowid\n\
                      WHERE notes_fts MATCH ?1";
        let order = " ORDER BY bm25_score LIMIT 50";

        match scope {
            None => {
                let mut statement = self.connection.prepare(&format!("{select}{order}"))?;
                let rows = statement.query_map([expression], |row| {
                    let mut hit = hit_from_row(row, generation, terms.clone())?;
                    let body = row.get::<_, String>(6)?;
                    summarize_body_occurrences(&mut hit, &body);
                    Ok(hit)
                })?;
                rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
            }
            Some(SearchScope::File(path)) => {
                // FTS ranks one row per indexed note. Spotlight's file scope is an occurrence
                // picker, however, so expand that confirmed file match into stable source-order
                // literal occurrences. Keeping the FTS gate preserves query semantics/ranking;
                // the host-side expansion gives every candidate an exact jump range.
                let mut statement = self.connection.prepare(&format!(
                    "{select} AND f.rel_path = ?2 ORDER BY bm25_score LIMIT 1"
                ))?;
                let rows = statement.query_map(params![expression, path], |row| {
                    Ok((
                        hit_from_row(row, generation, terms.clone())?,
                        row.get::<_, String>(6)?,
                    ))
                })?;
                let mut output = Vec::new();
                for row in rows {
                    let (base, body) = row?;
                    let ranges = literal_match_ranges(&body, &terms);
                    let match_count = ranges.len();
                    if match_count == 0 {
                        output.push(base);
                        continue;
                    }
                    for (match_index, match_range) in ranges.into_iter().enumerate() {
                        let mut hit = base.clone();
                        hit.snippet = snippet_around_match(&body, &match_range);
                        hit.match_range = Some(match_range);
                        hit.match_index = Some(match_index + 1);
                        hit.match_count = Some(match_count);
                        output.push(hit);
                    }
                }
                Ok(output)
            }
            Some(SearchScope::Folder(path)) => {
                let prefix = format!("{}/%", escape_like(path.trim_end_matches('/')));
                let mut statement = self.connection.prepare(&format!(
                    "{select} AND f.rel_path LIKE ?2 ESCAPE '^'{order}"
                ))?;
                let rows = statement.query_map(params![expression, prefix], |row| {
                    let mut hit = hit_from_row(row, generation, terms.clone())?;
                    let body = row.get::<_, String>(6)?;
                    summarize_body_occurrences(&mut hit, &body);
                    Ok(hit)
                })?;
                rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
            }
        }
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

fn summarize_body_occurrences(hit: &mut SearchHit, body: &str) {
    let ranges = literal_match_ranges(body, &hit.terms);
    if let Some(first) = ranges.first().cloned() {
        hit.snippet = snippet_around_match(body, &first);
        hit.match_range = Some(first);
        hit.match_count = Some(ranges.len());
    }
}

fn literal_match_ranges(body: &str, terms: &[String]) -> Vec<std::ops::Range<usize>> {
    let mut ranges = Vec::new();
    for term in terms.iter().filter(|term| !term.is_empty()) {
        let Ok(regex) = RegexBuilder::new(&regex::escape(term))
            .case_insensitive(true)
            .build()
        else {
            continue;
        };
        ranges.extend(regex.find_iter(body).map(|found| found.range()));
    }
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
    use super::title_from_source;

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
}
