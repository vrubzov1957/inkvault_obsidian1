use crate::{
    IndexAudit, IndexCommand, IndexDocument, IndexExpectedDocument, IndexResult, SearchDatabase,
};
use async_channel::{Receiver, Sender};
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    thread,
};
use zeroize::Zeroizing;

#[derive(Clone)]
pub struct IndexWriter {
    pub commands: Sender<IndexCommand>,
}

impl IndexWriter {
    pub fn spawn(path: PathBuf, capacity: usize) -> IndexResult<Self> {
        Self::spawn_inner(path, capacity, None, false)
    }

    /// Start a writer against a SQLCipher database. The key is moved into the worker and zeroized
    /// when its connection is dropped; this path never falls back to plain SQLite.
    pub fn spawn_encrypted(
        path: PathBuf,
        capacity: usize,
        key: Zeroizing<[u8; 32]>,
    ) -> IndexResult<Self> {
        Self::spawn_inner(path, capacity, Some(key), true)
    }

    fn spawn_inner(
        path: PathBuf,
        capacity: usize,
        key: Option<Zeroizing<[u8; 32]>>,
        redact_sensitive: bool,
    ) -> IndexResult<Self> {
        let (tx, rx) = async_channel::bounded::<IndexCommand>(capacity.max(1));
        let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel(1);
        thread::Builder::new()
            .name("inkvault-index-writer".into())
            .spawn(move || writer_loop(path, rx, ready_tx, key, redact_sensitive))
            .map_err(|e| crate::SearchError::WorkerInit(e.to_string()))?;
        ready_rx
            .recv()
            .map_err(|e| crate::SearchError::WorkerInit(e.to_string()))??;
        Ok(Self { commands: tx })
    }

    pub fn upsert_latest(&self, document: IndexDocument) -> IndexResult<()> {
        self.commands
            .send_blocking(IndexCommand::Upsert(document))
            .map_err(|_| crate::SearchError::ChannelClosed)
    }

    pub fn flush(&self) -> IndexResult<()> {
        let (ack_tx, ack_rx) = std::sync::mpsc::sync_channel(1);
        self.commands
            .send_blocking(IndexCommand::Flush(ack_tx))
            .map_err(|_| crate::SearchError::ChannelClosed)?;
        ack_rx.recv().map_err(|_| crate::SearchError::ChannelClosed)
    }

    /// Compare writer-visible file + FTS metadata with the current vault snapshot. The command is
    /// serialized behind queued mutations, so the returned audit observes queued index work without
    /// opening another writer connection or reading document bodies on the healthy path.
    pub fn audit_documents(
        &self,
        expected_documents: Vec<IndexExpectedDocument>,
    ) -> IndexResult<IndexAudit> {
        let (reply_tx, reply_rx) = std::sync::mpsc::sync_channel(1);
        self.commands
            .send_blocking(IndexCommand::AuditDocuments {
                expected_documents,
                reply: reply_tx,
            })
            .map_err(|_| crate::SearchError::ChannelClosed)?;
        match reply_rx
            .recv()
            .map_err(|_| crate::SearchError::ChannelClosed)?
        {
            Ok(audit) => Ok(audit),
            Err(message) => Err(crate::SearchError::WorkerInit(message)),
        }
    }

    pub fn shutdown(&self) {
        let _ = self.commands.send_blocking(IndexCommand::Shutdown);
    }
}

fn writer_loop(
    path: PathBuf,
    rx: Receiver<IndexCommand>,
    ready: std::sync::mpsc::SyncSender<IndexResult<()>>,
    key: Option<Zeroizing<[u8; 32]>>,
    redact_sensitive: bool,
) {
    let database = match key.as_ref().map_or_else(
        || SearchDatabase::open(&path),
        |key| SearchDatabase::open_encrypted(&path, key),
    ) {
        Ok(db) => {
            let _ = ready.send(Ok(()));
            db
        }
        Err(error) => {
            let _ = ready.send(Err(error));
            return;
        }
    };
    while let Ok(first) = rx.recv_blocking() {
        if matches!(first, IndexCommand::Shutdown) {
            break;
        }
        let mut commands = vec![first];
        while commands.len() < 128 {
            match rx.try_recv() {
                Ok(cmd) => commands.push(cmd),
                Err(_) => break,
            }
        }
        let mut latest_upserts: HashMap<String, IndexDocument> = HashMap::new();
        let mut flush_acks = Vec::new();
        let mut audit_requests = Vec::new();
        for command in commands {
            match command {
                IndexCommand::Upsert(doc) => {
                    latest_upserts.insert(doc.relative_path.clone(), doc);
                }
                IndexCommand::DeleteByPath(path) => {
                    latest_upserts.remove(&path);
                    if let Err(error) = database.delete_by_path(&path) {
                        if redact_sensitive {
                            tracing::error!(backend = "encrypted", "search index delete failed");
                        } else {
                            tracing::error!(%error, %path, "search index delete failed");
                        }
                    }
                }
                IndexCommand::Rename {
                    old_path,
                    new_path,
                    new_name,
                    title,
                } => {
                    if let Ok(id) = database.connection_id_for_path(&old_path)
                        && let Err(error) = database.rename(
                            id,
                            &new_path,
                            &new_name,
                            title.as_deref().unwrap_or(&new_name),
                        )
                    {
                        if redact_sensitive {
                            tracing::error!(backend = "encrypted", "search index rename failed");
                        } else {
                            tracing::error!(%error, %old_path, %new_path, "search index rename failed");
                        }
                    }
                }
                IndexCommand::Flush(ack) => flush_acks.push(ack),
                IndexCommand::AuditDocuments {
                    expected_documents,
                    reply,
                } => audit_requests.push((expected_documents, reply)),
                IndexCommand::Shutdown => return,
            }
        }
        let documents = latest_upserts.into_values().collect::<Vec<_>>();
        if !documents.is_empty()
            && let Err(batch_error) = database.upsert_many(&documents)
        {
            if redact_sensitive {
                tracing::warn!(
                    backend = "encrypted",
                    "batched search index upsert failed; retrying per document"
                );
            } else {
                tracing::warn!(%batch_error, count = documents.len(), "batched search index upsert failed; retrying per document");
            }
            for doc in documents {
                if let Err(error) = database.upsert(&doc) {
                    if redact_sensitive {
                        tracing::error!(backend = "encrypted", "search index upsert failed");
                    } else {
                        tracing::error!(%error, path = %doc.relative_path, "search index upsert failed");
                    }
                }
            }
        }
        for (expected_documents, reply) in audit_requests {
            let audit = database
                .document_audit_rows()
                .and_then(|file_rows| {
                    database
                        .fts_document_paths()
                        .map(|fts_paths| build_audit(expected_documents, file_rows, fts_paths))
                })
                .map_err(|error| error.to_string());
            let _ = reply.send(audit);
        }
        for ack in flush_acks {
            let _ = ack.send(());
        }
    }
}

fn build_audit(
    expected_documents: Vec<IndexExpectedDocument>,
    file_rows: Vec<(String, i64, i64)>,
    fts_paths: Vec<String>,
) -> IndexAudit {
    let expected = expected_documents
        .into_iter()
        .map(|doc| (doc.relative_path, (doc.mtime_ns, doc.size_bytes)))
        .collect::<HashMap<_, _>>();
    let files = file_rows
        .into_iter()
        .map(|(path, mtime_ns, size_bytes)| (path, (mtime_ns, size_bytes)))
        .collect::<HashMap<_, _>>();
    let fts = fts_paths.into_iter().collect::<HashSet<_>>();
    let expected_paths = expected.keys().cloned().collect::<HashSet<_>>();
    let file_paths = files.keys().cloned().collect::<HashSet<_>>();
    let indexed_paths = file_paths.union(&fts).cloned().collect::<HashSet<_>>();

    let mut missing_paths = expected_paths
        .iter()
        .filter(|path| !files.contains_key(*path) || !fts.contains(*path))
        .cloned()
        .collect::<Vec<_>>();
    let mut outdated_paths = expected
        .iter()
        .filter_map(|(path, expected_meta)| {
            files
                .get(path)
                .filter(|indexed_meta| *indexed_meta != expected_meta)
                .map(|_| path.clone())
        })
        .collect::<Vec<_>>();
    let mut stale_paths = indexed_paths
        .difference(&expected_paths)
        .cloned()
        .collect::<Vec<_>>();
    missing_paths.sort();
    missing_paths.dedup();
    outdated_paths.sort();
    outdated_paths.dedup();
    stale_paths.sort();
    stale_paths.dedup();
    IndexAudit {
        indexed_documents: files.len(),
        indexed_fts_documents: fts.len(),
        missing_paths,
        outdated_paths,
        stale_paths,
    }
}

trait DatabaseLookup {
    fn connection_id_for_path(&self, path: &str) -> IndexResult<i64>;
}
impl DatabaseLookup for SearchDatabase {
    fn connection_id_for_path(&self, path: &str) -> IndexResult<i64> {
        self.id_for_path(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use inkvault_core::QueryGeneration;
    use tempfile::tempdir;

    fn document(path: &str, body: &str) -> IndexDocument {
        IndexDocument {
            relative_path: path.into(),
            file_name: path.rsplit('/').next().unwrap_or(path).into(),
            title: None,
            body: body.into(),
            mtime_ns: 1,
            size_bytes: body.len() as i64,
            content_hash: None,
        }
    }

    #[test]
    fn flush_makes_new_body_visible_to_a_fresh_reader() {
        let temp = tempdir().expect("temporary index directory");
        let path = temp.path().join("search.sqlite3");
        let writer = IndexWriter::spawn(path.clone(), 8).expect("index writer");

        writer
            .upsert_latest(document("new-note.md", "fresh-index-needle"))
            .expect("queue upsert");
        writer.flush().expect("flush index writer");

        let reader = SearchDatabase::open(&path).expect("fresh reader");
        let hits = reader
            .search(QueryGeneration(1), "fresh-index-needle")
            .expect("search after flush");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].relative_path, "new-note.md");

        writer.shutdown();
    }

    #[test]
    fn flush_exposes_committed_document_cardinality_for_diagnostics() {
        let temp = tempdir().expect("temporary index directory");
        let path = temp.path().join("search.sqlite3");
        let writer = IndexWriter::spawn(path.clone(), 8).expect("index writer");

        writer
            .upsert_latest(document("one.md", "first body"))
            .expect("queue first upsert");
        writer
            .upsert_latest(document("two.md", "second body"))
            .expect("queue second upsert");
        writer.flush().expect("flush index writer");

        let reader = SearchDatabase::open(&path).expect("fresh reader");
        assert_eq!(reader.document_count().expect("document count"), 2);

        writer.shutdown();
    }
    #[test]
    fn audit_reports_missing_and_stale_paths_after_flush() {
        let temp = tempdir().expect("temporary index directory");
        let path = temp.path().join("search.sqlite3");
        let writer = IndexWriter::spawn(path, 8).expect("index writer");
        writer
            .upsert_latest(document("one.md", "first body"))
            .expect("queue first upsert");
        writer
            .upsert_latest(document("stale.md", "old body"))
            .expect("queue stale upsert");
        writer.flush().expect("flush index writer");

        let audit = writer
            .audit_documents(vec![
                IndexExpectedDocument {
                    relative_path: "one.md".into(),
                    mtime_ns: 1,
                    size_bytes: "first body".len() as i64,
                },
                IndexExpectedDocument {
                    relative_path: "missing.md".into(),
                    mtime_ns: 1,
                    size_bytes: 7,
                },
            ])
            .expect("audit index");
        assert_eq!(audit.indexed_documents, 2);
        assert_eq!(audit.indexed_fts_documents, 2);
        assert_eq!(audit.missing_paths, vec!["missing.md"]);
        assert!(audit.outdated_paths.is_empty());
        assert_eq!(audit.stale_paths, vec!["stale.md"]);
        writer.shutdown();
    }

    #[test]
    fn audit_marks_metadata_mismatch_for_targeted_reindex() {
        let temp = tempdir().expect("temporary index directory");
        let path = temp.path().join("search.sqlite3");
        let writer = IndexWriter::spawn(path, 8).expect("index writer");
        writer
            .upsert_latest(document("changed.md", "old body"))
            .expect("queue upsert");
        writer.flush().expect("flush index writer");

        let audit = writer
            .audit_documents(vec![IndexExpectedDocument {
                relative_path: "changed.md".into(),
                mtime_ns: 2,
                size_bytes: 99,
            }])
            .expect("audit index");
        assert_eq!(audit.missing_paths, Vec::<String>::new());
        assert_eq!(audit.outdated_paths, vec!["changed.md"]);
        writer.shutdown();
    }

    /// A repair that writes back **the pair the audit compared** leaves a clean second audit.
    ///
    /// This is the convergence property, not a shape of code: the audit compares
    /// `(mtime_ns, size_bytes)` and the repair rewrites the row, so the only value that can end the
    /// loop is the one the audit asked for. Before iteration 108 the repair path wrote `mtime_ns = 0`
    /// (the storage returned no mtime) while the audit expected the file's, which made every note
    /// permanently outdated and rewrote all 550 of them up to 395 times an hour
    /// (`docs/working/inkvault-iteration-108-worklog-leak-audit.md` §3, ADR-0234).
    #[test]
    fn a_repair_that_writes_the_audited_pair_leaves_a_clean_second_audit() {
        let temp = tempdir().expect("temporary index directory");
        let path = temp.path().join("search.sqlite3");
        let writer = IndexWriter::spawn(path, 8).expect("index writer");
        let expected = IndexExpectedDocument {
            relative_path: "note.md".into(),
            mtime_ns: 1_792_391_424_000_000_000,
            size_bytes: 11,
        };

        // What the pre-fix repair wrote: a zero timestamp the audit can never accept.
        writer
            .upsert_latest(IndexDocument {
                mtime_ns: 0,
                ..document("note.md", "hello world")
            })
            .expect("queue the pre-fix repair row");
        writer.flush().expect("flush index writer");
        let first = writer
            .audit_documents(vec![expected.clone()])
            .expect("audit index");
        assert_eq!(first.outdated_paths, vec!["note.md"]);

        // What the repair writes now: exactly the pair the audit reported.
        writer
            .upsert_latest(IndexDocument {
                mtime_ns: expected.mtime_ns,
                size_bytes: expected.size_bytes,
                ..document("note.md", "hello world")
            })
            .expect("queue the repaired row");
        writer.flush().expect("flush index writer");
        let second = writer
            .audit_documents(vec![expected])
            .expect("audit index again");
        assert_eq!(second.outdated_paths, Vec::<String>::new());
        assert_eq!(second.missing_paths, Vec::<String>::new());
        assert_eq!(second.stale_paths, Vec::<String>::new());
        writer.shutdown();
    }

    #[test]
    fn a_large_queue_is_drained_through_batched_upserts() {
        let temp = tempdir().expect("temporary index directory");
        let path = temp.path().join("search.sqlite3");
        let writer = IndexWriter::spawn(path.clone(), 512).expect("index writer");
        for index in 0..320 {
            writer
                .upsert_latest(document(
                    &format!("note-{index}.md"),
                    &format!("queuedbody{index}token"),
                ))
                .expect("queue upsert");
        }
        writer.flush().expect("flush index writer");
        let reader = SearchDatabase::open(&path).expect("fresh reader");
        assert_eq!(reader.document_count().expect("document count"), 320);
        assert_eq!(
            reader
                .search(QueryGeneration(1), "queuedbody319token")
                .expect("search")
                .len(),
            1
        );
        writer.shutdown();
    }
}
