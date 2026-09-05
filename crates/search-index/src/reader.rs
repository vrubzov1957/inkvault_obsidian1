use crate::{SearchDatabase, SearchError, SearchRequest, SearchWorkerResult, error::SearchResult};
use async_channel::{Receiver, Sender};
use rusqlite::InterruptHandle;
use std::{path::PathBuf, thread};

pub struct SearchWorker {
    pub requests: Sender<SearchRequest>,
    pub results: Receiver<SearchWorkerResult>,
    pub interrupt: InterruptHandle,
}

impl SearchWorker {
    pub fn spawn(path: PathBuf, capacity: usize) -> SearchResult<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|source| SearchError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
        // Open once here solely to initialize schema and obtain a handle tied to the worker connection.
        let (request_tx, request_rx) = async_channel::bounded::<SearchRequest>(capacity.max(1));
        let (result_tx, result_rx) = async_channel::bounded::<SearchWorkerResult>(capacity.max(1));
        let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel(1);
        thread::Builder::new()
            .name("inkvault-search-reader".into())
            .spawn(move || {
                let database = match SearchDatabase::open(&path) {
                    Ok(database) => database,
                    Err(error) => {
                        let _ = ready_tx.send(Err(error));
                        return;
                    }
                };
                let interrupt = database.interrupt_handle();
                if ready_tx.send(Ok(interrupt)).is_err() {
                    return;
                }
                worker_loop(database, request_rx, result_tx);
            })
            .map_err(|e| SearchError::WorkerInit(e.to_string()))?;
        let interrupt = ready_rx
            .recv()
            .map_err(|e| SearchError::WorkerInit(e.to_string()))??;
        Ok(Self {
            requests: request_tx,
            results: result_rx,
            interrupt,
        })
    }

    pub fn shutdown(&self) {
        self.requests.close();
    }
}

fn worker_loop(
    database: SearchDatabase,
    rx: Receiver<SearchRequest>,
    tx: Sender<SearchWorkerResult>,
) {
    while let Ok(mut request) = rx.recv_blocking() {
        while let Ok(newer) = rx.try_recv() {
            request = newer;
        }
        let generation = request.generation;
        let result =
            match database.search_scoped(generation, &request.user_query, request.scope.as_ref()) {
                Ok(hits) => SearchWorkerResult::Results { generation, hits },
                Err(SearchError::QueryTooLong) => SearchWorkerResult::InvalidQuery {
                    generation,
                    message: "Search is limited to 512 UTF-8 bytes".into(),
                },
                Err(SearchError::Sqlite(rusqlite::Error::SqliteFailure(error, _)))
                    if error.code == rusqlite::ErrorCode::OperationInterrupted =>
                {
                    SearchWorkerResult::Cancelled { generation }
                }
                Err(error) => SearchWorkerResult::Failed {
                    generation,
                    message: error.to_string(),
                },
            };
        let _ = tx.send_blocking(result);
    }
}
