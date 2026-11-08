use crate::{
    SearchDatabase, SearchError, SearchRequest, SearchWorkerResult,
    correction::CorrectionSnapshot,
    error::SearchResult,
    model::{QueryInterpretation, QueryInterpretationKind},
    query_intelligence, vocab,
};
use async_channel::{Receiver, Sender};
use rusqlite::InterruptHandle;
use std::{path::PathBuf, sync::Arc, thread};
use zeroize::Zeroizing;

pub struct SearchWorker {
    pub requests: Sender<SearchRequest>,
    pub results: Receiver<SearchWorkerResult>,
    pub interrupt: InterruptHandle,
}

impl SearchWorker {
    pub fn spawn(path: PathBuf, capacity: usize) -> SearchResult<Self> {
        Self::spawn_inner(path, capacity, None, false)
    }

    /// Start a read worker against SQLCipher. Both the reader and its correction-index helper use
    /// the same derived key and fail closed if SQLCipher is unavailable.
    pub fn spawn_encrypted(
        path: PathBuf,
        capacity: usize,
        key: Zeroizing<[u8; 32]>,
    ) -> SearchResult<Self> {
        Self::spawn_inner(path, capacity, Some(key), true)
    }

    fn spawn_inner(
        path: PathBuf,
        capacity: usize,
        key: Option<Zeroizing<[u8; 32]>>,
        redact_sensitive: bool,
    ) -> SearchResult<Self> {
        if let Some(parent) = path.parent()
            && let Err(source) = std::fs::create_dir_all(parent)
        {
            return Err(if redact_sensitive {
                SearchError::EncryptedCacheUnavailable
            } else {
                SearchError::Io {
                    path: parent.to_path_buf(),
                    source,
                }
            });
        }
        let (request_tx, request_rx) = async_channel::bounded::<SearchRequest>(capacity.max(1));
        let (result_tx, result_rx) = async_channel::bounded::<SearchWorkerResult>(capacity.max(1));
        let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel(1);
        thread::Builder::new()
            .name("inkvault-search-reader".into())
            .spawn(move || {
                let database = match key.as_ref().map_or_else(
                    || SearchDatabase::open(&path),
                    |key| SearchDatabase::open_encrypted(&path, key),
                ) {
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
                worker_loop(database, path, request_rx, result_tx, key, redact_sensitive);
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
    key: Option<Zeroizing<[u8; 32]>>,
    redact_sensitive: bool,
) {
    let (refresh_tx, refresh_rx) = std::sync::mpsc::sync_channel::<()>(1);
    // One pending snapshot, not a queue of them. This channel used to be unbounded, and its consumer
    // only drains it when a search request arrives — so a rebuild storm (which is what an index that
    // rewrites every note produces) could queue snapshot after snapshot, each holding a full copy of
    // the vocabulary, with nobody to take them (ADR-0235). With a capacity of one, the builder blocks
    // after the second snapshot: at most one is in flight and one waits, and the next refresh signal
    // that arrived while it was blocked is picked up as soon as the consumer drains.
    let (snapshot_tx, snapshot_rx) =
        std::sync::mpsc::sync_channel::<Result<CorrectionSnapshot, String>>(1);
    let builder_path = path.clone();
    let builder_key = key.as_ref().map(|key| Zeroizing::new(**key));
    let _ = thread::Builder::new()
        .name("inkvault-search-correction".into())
        .spawn(move || {
            while refresh_rx.recv().is_ok() {
                while refresh_rx.try_recv().is_ok() {}
                let snapshot = builder_key.as_ref().map_or_else(
                    || vocab::build_correction_snapshot(&builder_path),
                    |key| vocab::build_correction_snapshot_encrypted(&builder_path, key),
                );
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
                    let stats = next.stats();
                    tracing::debug!(
                        terms = stats.terms,
                        delete_keys = stats.delete_keys,
                        postings = stats.postings,
                        typo_enabled = stats.typo_enabled,
                        deletes_built = stats.deletes_built,
                        "search correction snapshot refreshed"
                    );
                    snapshot = Some(Arc::new(next));
                }
                Err(message) => {
                    if redact_sensitive {
                        tracing::warn!(
                            backend = "encrypted",
                            "search correction snapshot unavailable; raw/layout-only search remains active"
                        );
                    } else {
                        tracing::warn!(%message, "search correction snapshot unavailable; raw/layout-only search remains active");
                    }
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
        let smart_execution =
            request.options.smart_match && !request.options.regex && !request.forced_raw;
        let effective_forced_raw = request.forced_raw || !smart_execution;
        if request.diagnostics {
            if redact_sensitive {
                tracing::debug!(
                    target: "inkvault::search",
                    backend = "encrypted",
                    generation = generation.0,
                    has_scope = request.scope.is_some(),
                    regex = request.options.regex,
                    case_sensitive = request.options.case_sensitive,
                    whole_word = request.options.whole_word,
                    smart_match = smart_execution,
                    forced_raw = effective_forced_raw,
                    indexed_documents,
                    data_version = observed_data_version,
                    "search worker dispatch"
                );
            } else {
                tracing::debug!(
                    target: "inkvault::search",
                    generation = generation.0,
                    query = %request.user_query,
                    scope = ?request.scope,
                    regex = request.options.regex,
                    case_sensitive = request.options.case_sensitive,
                    whole_word = request.options.whole_word,
                    smart_match = smart_execution,
                    forced_raw = effective_forced_raw,
                    indexed_documents,
                    data_version = observed_data_version,
                    "search worker dispatch"
                );
            }
        }

        let execution = if request.options.regex {
            if request.user_query.len() > 512 {
                let _ = tx.send_blocking(SearchWorkerResult::InvalidQuery {
                    generation,
                    message: "Search is limited to 512 UTF-8 bytes".into(),
                });
                continue;
            }
            let regex = match regex::RegexBuilder::new(&request.user_query)
                .case_insensitive(!request.options.case_sensitive)
                .unicode(true)
                .build()
            {
                Ok(regex) => regex,
                Err(error) => {
                    let _ = tx.send_blocking(SearchWorkerResult::InvalidQuery {
                        generation,
                        message: format!("Invalid regular expression: {error}"),
                    });
                    continue;
                }
            };
            database
                .search_regex_scoped(
                    generation,
                    request.scope.as_ref(),
                    &regex,
                    request.options.whole_word,
                )
                .map(|(hits, stats)| {
                    (
                        hits,
                        QueryInterpretation {
                            raw_query: request.user_query.clone(),
                            effective_query: request.user_query.clone(),
                            suggestion: None,
                            kind: QueryInterpretationKind::Raw,
                            forced_raw: true,
                        },
                        stats,
                    )
                })
        } else {
            let mut plan = query_intelligence::plan(
                &request.user_query,
                effective_forced_raw,
                snapshot.as_deref(),
            );
            database
                .search_scoped_with_options(
                    generation,
                    &plan.interpretation.effective_query,
                    request.scope.as_ref(),
                    request.options,
                )
                .map(|(mut hits, mut stats)| {
                    // The correction snapshot is rebuilt asynchronously and may legitimately lag
                    // initial/incremental indexing. A deterministic keyboard-layout remap is cheap,
                    // so when raw retrieval is empty let FTS itself provide corpus evidence.
                    if hits.is_empty()
                        && smart_execution
                        && plan.interpretation.kind == QueryInterpretationKind::Raw
                        && let Some(remapped) =
                            query_intelligence::keyboard_layout_alternative(&request.user_query)
                    {
                        match database.search_scoped_with_options(
                            generation,
                            &remapped,
                            request.scope.as_ref(),
                            request.options,
                        ) {
                            Ok((remapped_hits, remapped_stats)) if !remapped_hits.is_empty() => {
                                hits = remapped_hits;
                                stats = remapped_stats;
                                plan.interpretation.effective_query = remapped;
                                plan.interpretation.kind =
                                    QueryInterpretationKind::LayoutCorrection;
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
                        && smart_execution
                        && let Some(corrected) = plan.typo_fallback_query.take()
                    {
                        match database.search_scoped_with_options(
                            generation,
                            &corrected,
                            request.scope.as_ref(),
                            request.options,
                        ) {
                            Ok((corrected_hits, corrected_stats)) if !corrected_hits.is_empty() => {
                                hits = corrected_hits;
                                stats = corrected_stats;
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
                    (hits, plan.interpretation, stats)
                })
        };

        let result = match execution {
            Ok((hits, interpretation, stats)) => {
                if request.diagnostics {
                    if redact_sensitive {
                        tracing::debug!(
                            target: "inkvault::search",
                            backend = "encrypted",
                            generation = generation.0,
                            hits = hits.len(),
                            candidate_files = stats.candidate_files,
                            matched_files = stats.matched_files,
                            occurrences = stats.occurrences,
                            truncated = stats.truncated,
                            indexed_documents,
                            interpretation = ?interpretation.kind,
                            regex = request.options.regex,
                            case_sensitive = request.options.case_sensitive,
                            whole_word = request.options.whole_word,
                            smart_match = smart_execution,
                            "search worker result"
                        );
                    } else {
                        tracing::debug!(
                            target: "inkvault::search",
                            generation = generation.0,
                            hits = hits.len(),
                            candidate_files = stats.candidate_files,
                            matched_files = stats.matched_files,
                            occurrences = stats.occurrences,
                            truncated = stats.truncated,
                            indexed_documents,
                            effective_query = %interpretation.effective_query,
                            interpretation = ?interpretation.kind,
                            regex = request.options.regex,
                            case_sensitive = request.options.case_sensitive,
                            whole_word = request.options.whole_word,
                            smart_match = smart_execution,
                            "search worker result"
                        );
                    }
                }
                SearchWorkerResult::Results {
                    generation,
                    hits,
                    interpretation,
                    indexed_documents,
                    stats,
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
