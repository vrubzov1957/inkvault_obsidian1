pub mod error;
pub mod model;
pub mod query;
pub mod reader;
pub mod rebuild;
pub mod schema;
pub mod writer;

pub use error::{SearchError, SearchResult as IndexResult};
pub use model::{
    IndexCommand, IndexDocument, SearchHit, SearchRequest, SearchScope, SearchWorkerResult,
};
pub use reader::SearchWorker;
pub use writer::IndexWriter;

use inkvault_core::QueryGeneration;
use rusqlite::{Connection, params};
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
/// The UI uses IndexWriter/SearchWorker instead, so no Connection crosses into the app crate.
pub struct SearchDatabase {
    connection: Connection,
}

impl SearchDatabase {
    pub(crate) fn interrupt_handle(&self) -> rusqlite::InterruptHandle {
        self.connection.get_interrupt_handle()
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
            tx.execute("UPDATE files SET file_name=?2,title=?3,mtime_ns=?4,size_bytes=?5,content_hash=?6 WHERE id=?1", params![id, doc.file_name, doc.title, doc.mtime_ns, doc.size_bytes, doc.content_hash])?;
            tx.execute("DELETE FROM notes_fts WHERE rowid=?1", [id])?;
            id
        } else {
            tx.execute("INSERT INTO files(rel_path,file_name,title,mtime_ns,size_bytes,content_hash) VALUES(?1,?2,?3,?4,?5,?6)", params![doc.relative_path, doc.file_name, doc.title, doc.mtime_ns, doc.size_bytes, doc.content_hash])?;
            tx.last_insert_rowid()
        };
        tx.execute(
            "INSERT INTO notes_fts(rowid,file_name,title,body) VALUES(?1,?2,?3,?4)",
            params![id, doc.file_name, doc.title, doc.body],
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
        if let Ok(id) =
            self.connection
                .query_row("SELECT id FROM files WHERE rel_path=?1", [path], |row| {
                    row.get::<_, i64>(0)
                })
        {
            self.delete(id)?;
        }
        Ok(())
    }

    pub fn rename(&self, id: i64, new_path: &str, new_name: &str, title: &str) -> IndexResult<()> {
        let tx = self.connection.unchecked_transaction()?;
        tx.execute(
            "UPDATE files SET rel_path=?2,file_name=?3,title=?4 WHERE id=?1",
            params![id, new_path, new_name, title],
        )?;
        tx.execute(
            "UPDATE notes_fts SET file_name=?2,title=?3 WHERE rowid=?1",
            params![id, new_name, title],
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
        let select = "SELECT f.id,f.rel_path,f.title,snippet(notes_fts,2,'','', ' … ', 18),bm25(notes_fts,8.0,4.0,1.0) AS score\n\
                      FROM notes_fts JOIN files f ON f.id=notes_fts.rowid\n\
                      WHERE notes_fts MATCH ?1";
        let order = " ORDER BY score LIMIT 50";

        match scope {
            None => {
                let mut statement = self.connection.prepare(&format!("{select}{order}"))?;
                let rows = statement.query_map([expression], |row| {
                    Ok(SearchHit {
                        generation,
                        index_file_id: row.get(0)?,
                        relative_path: row.get(1)?,
                        title: row.get(2)?,
                        snippet: row.get(3)?,
                        terms: terms.clone(),
                        score: row.get(4)?,
                    })
                })?;
                rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
            }
            Some(SearchScope::File(path)) => {
                let mut statement = self
                    .connection
                    .prepare(&format!("{select} AND f.rel_path = ?2{order}"))?;
                let rows = statement.query_map(params![expression, path], |row| {
                    Ok(SearchHit {
                        generation,
                        index_file_id: row.get(0)?,
                        relative_path: row.get(1)?,
                        title: row.get(2)?,
                        snippet: row.get(3)?,
                        terms: terms.clone(),
                        score: row.get(4)?,
                    })
                })?;
                rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
            }
            Some(SearchScope::Folder(path)) => {
                let prefix = format!("{}/%", escape_like(path.trim_end_matches('/')));
                let mut statement = self.connection.prepare(&format!(
                    "{select} AND f.rel_path LIKE ?2 ESCAPE '^'{order}"
                ))?;
                let rows = statement.query_map(params![expression, prefix], |row| {
                    Ok(SearchHit {
                        generation,
                        index_file_id: row.get(0)?,
                        relative_path: row.get(1)?,
                        title: row.get(2)?,
                        snippet: row.get(3)?,
                        terms: terms.clone(),
                        score: row.get(4)?,
                    })
                })?;
                rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
            }
        }
    }
}

fn escape_like(value: &str) -> String {
    value
        .replace('^', "^^")
        .replace('%', "^%")
        .replace('_', "^_")
}

#[must_use]
pub fn title_from_source(source: &str, file_name: &str) -> String {
    let prefix = &source[..source.len().min(65_536)];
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
        .and_then(|s| s.to_str())
        .unwrap_or(file_name)
        .to_owned()
}
