use crate::{IndexCommand, IndexDocument, IndexResult, SearchDatabase};
use async_channel::{Receiver, Sender};
use std::{collections::HashMap, path::PathBuf, thread};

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
                    if let Ok(id) = database.connection_id_for_path(&old_path) {
                        if let Err(error) = database.rename(
                            id,
                            &new_path,
                            &new_name,
                            title.as_deref().unwrap_or(&new_name),
                        ) {
                            tracing::error!(%error, %old_path, %new_path, "search index rename failed");
                        }
                    }
                }
                IndexCommand::Flush => {}
                IndexCommand::Shutdown => return,
            }
        }
        for (_, doc) in latest_upserts {
            if let Err(error) = database.upsert(&doc) {
                tracing::error!(%error, path = %doc.relative_path, "search index upsert failed");
            }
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
