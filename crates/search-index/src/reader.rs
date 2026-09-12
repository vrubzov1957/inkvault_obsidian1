use crate::{
    SearchDatabase, SearchError, SearchRequest, SearchWorkerResult, correction::CorrectionSnapshot,
    error::SearchResult, model::QueryInterpretationKind, query_intelligence, vocab,
};
use async_channel::{Receiver, Sender};
use rusqlite::InterruptHandle;
use std::{path::PathBuf, sync::Arc, thread};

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
                worker_loop(database, path, request_rx, result_tx);
            })
            .map_err(|error| SearchError::WorkerInit(error.to_string()))?;
        let interrupt = ready_rx
            .recv()
            .map_err(|error| SearchError::WorkerInit(error.to_string()))??;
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
    path: PathBuf,
    rx: Receiver<SearchRequest>,
    tx: Sender<SearchWorkerResult>,
) {
    let (refresh_tx, refresh_rx) = std::sync::mpsc::sync_channel::<()>(1);
    let (snapshot_tx, snapshot_rx) =
        std::sync::mpsc::channel::<Result<CorrectionSnapshot, String>>();
    let builder_path = path.clone();
    let _ = thread::Builder::new()
        .name("inkvault-search-correction".into())
        .spawn(move || {
            while refresh_rx.recv().is_ok() {
                while refresh_rx.try_recv().is_ok() {}
                let snapshot = vocab::build_correction_snapshot(&builder_path);
                if snapshot_tx.send(snapshot).is_err() {
                    break;
                }
            }
        });
    let _ = refresh_tx.try_send(());

    let mut snapshot: Option<Arc<CorrectionSnapshot>> = None;
    let mut observed_data_version = database.data_version().unwrap_or(0);
    while let Ok(mut request) = rx.recv_blocking() {
        while let Ok(newer) = rx.try_recv() {
            request = newer;
        }
        while let Ok(next) = snapshot_rx.try_recv() {
            match next {
                Ok(next) => {
                    tracing::debug!(
                        terms = next.stats().terms,
                        delete_keys = next.stats().delete_keys,
                        postings = next.stats().postings,
                        typo_enabled = next.stats().typo_enabled,
                        "search correction snapshot refreshed"
                    );
                    snapshot = Some(Arc::new(next));
                }
                Err(message) => {
                    tracing::warn!(
                        %message,
                        "search correction snapshot unavailable; raw/layout-only search remains active"
                    );
                }
            }
        }

        if let Ok(version) = database.data_version()
            && version != observed_data_version
        {
            observed_data_version = version;
            let _ = refresh_tx.try_send(());
        }

        let generation = request.generation;
        let indexed_documents = database.document_count().unwrap_or(0);
        if request.diagnostics {
            tracing::debug!(
                target: "inkvault::search",
                generation = generation.0,
                query = %request.user_query,
                scope = ?request.scope,
                forced_raw = request.forced_raw,
                indexed_documents,
                data_version = observed_data_version,
                "search worker dispatch"
            );
        }
        let mut plan =
            query_intelligence::plan(&request.user_query, request.forced_raw, snapshot.as_deref());
        let result = match database.search_scoped(
            generation,
            &plan.interpretation.effective_query,
            request.scope.as_ref(),
        ) {
            Ok(mut hits) => {
                // The correction snapshot is rebuilt asynchronously and may legitimately lag
                // initial/incremental indexing. A deterministic keyboard-layout remap is cheap,
                // so when raw retrieval is empty let FTS itself provide corpus evidence. This
                // preserves literal search as the default and fixes the first-query window where
                // `gjhn` should already be able to recover a current-vault `порт`.
                if hits.is_empty()
                    && !request.forced_raw
                    && plan.interpretation.kind == QueryInterpretationKind::Raw
                    && let Some(remapped) =
                        query_intelligence::keyboard_layout_alternative(&request.user_query)
                {
                    match database.search_scoped(generation, &remapped, request.scope.as_ref()) {
                        Ok(remapped_hits) if !remapped_hits.is_empty() => {
                            hits = remapped_hits;
                            plan.interpretation.effective_query = remapped;
                            plan.interpretation.kind = QueryInterpretationKind::LayoutCorrection;
                            plan.typo_fallback_query = None;
                        }
                        Ok(_) => {}
                        Err(error) => {
                            tracing::debug!(
                                %error,
                                "layout fallback search failed; preserving raw result"
                            );
                        }
                    }
                }
                if hits.is_empty()
                    && let Some(corrected) = plan.typo_fallback_query.take()
                {
                    match database.search_scoped(generation, &corrected, request.scope.as_ref()) {
                        Ok(corrected_hits) if !corrected_hits.is_empty() => {
                            hits = corrected_hits;
                            plan.interpretation.effective_query = corrected;
                            plan.interpretation.kind = QueryInterpretationKind::TypoFallback;
                        }
                        Ok(_) => {}
                        Err(error) => {
                            tracing::debug!(
                                %error,
                                "corrected fallback search failed; preserving raw result"
                            );
                        }
                    }
                }
                if request.diagnostics {
                    tracing::debug!(
                        target: "inkvault::search",
                        generation = generation.0,
                        hits = hits.len(),
                        indexed_documents,
                        effective_query = %plan.interpretation.effective_query,
                        interpretation = ?plan.interpretation.kind,
                        "search worker result"
                    );
                }
                SearchWorkerResult::Results {
                    generation,
                    hits,
                    interpretation: plan.interpretation,
                    indexed_documents,
                }
            }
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

        if let Ok(version) = database.data_version()
            && version != observed_data_version
        {
            observed_data_version = version;
            let _ = refresh_tx.try_send(());
        }
    }
    drop(refresh_tx);
}
