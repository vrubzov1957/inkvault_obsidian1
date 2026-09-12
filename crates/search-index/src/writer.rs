use crate::{IndexCommand, IndexDocument, IndexResult, SearchDatabase};
use async_channel::{Receiver, Sender};
use std::{collections::HashMap, path::PathBuf, thread};

#[derive(Clone)]
pub struct IndexWriter {
    pub commands: Sender<IndexCommand>,
}

impl IndexWriter {
    pub fn spawn(path: PathBuf, capacity: usize) -> IndexResult<Self> {
        let (tx, rx) = async_channel::bounded::<IndexCommand>(capacity.max(1));
        let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel(1);
        thread::Builder::new()
            .name("inkvault-index-writer".into())
            .spawn(move || writer_loop(path, rx, ready_tx))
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

    pub fn shutdown(&self) {
        let _ = self.commands.send_blocking(IndexCommand::Shutdown);
    }
}

fn writer_loop(
    path: PathBuf,
    rx: Receiver<IndexCommand>,
    ready: std::sync::mpsc::SyncSender<IndexResult<()>>,
) {
    let database = match SearchDatabase::open(&path) {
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
        for command in commands {
            match command {
                IndexCommand::Upsert(doc) => {
                    latest_upserts.insert(doc.relative_path.clone(), doc);
                }
                IndexCommand::DeleteByPath(path) => {
                    latest_upserts.remove(&path);
                    if let Err(error) = database.delete_by_path(&path) {
                        tracing::error!(%error, %path, "search index delete failed");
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
                        tracing::error!(%error, %old_path, %new_path, "search index rename failed");
                    }
                }
                IndexCommand::Flush(ack) => flush_acks.push(ack),
                IndexCommand::Shutdown => return,
            }
        }
        for (_, doc) in latest_upserts {
            if let Err(error) = database.upsert(&doc) {
                tracing::error!(%error, path = %doc.relative_path, "search index upsert failed");
            }
        }
        for ack in flush_acks {
            let _ = ack.send(());
        }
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
}
