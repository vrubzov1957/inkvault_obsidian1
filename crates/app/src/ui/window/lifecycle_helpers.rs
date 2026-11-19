//! Pure helpers moved out of `window.rs` in iteration 68 (plan phase 2).
//!
//! Moved verbatim; `pub(super)` and the `use lifecycle_helpers::*;` in `mod.rs` keep every call site
//! unchanged.

use super::*;

pub(super) struct WatcherService {
    shutdown: Arc<std::sync::atomic::AtomicBool>,
    handle: Option<thread::JoinHandle<()>>,
}

impl WatcherService {
    /// Ask the encrypted-vault poll loop to stop and wait for it.
    ///
    /// Only the encrypted branch polls, and that is the branch that holds a decrypted storage handle.
    /// Native watchers block on their own event channel; they hold no key material, so they are
    /// simply detached.
    pub(super) fn stop(&mut self, encrypted: bool) {
        self.shutdown
            .store(true, std::sync::atomic::Ordering::Release);
        if encrypted && let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for WatcherService {
    fn drop(&mut self) {
        self.stop(false);
    }
}

pub(super) fn start_watcher_service(
    root: inkvault_core::VaultRoot,
    storage: Arc<dyn inkvault_core::vault::storage::VaultStorage>,
    mut tree: inkvault_core::vault::VaultTreeSnapshot,
    reconcile_immediately: bool,
    tx: Sender<AppEvent>,
) -> WatcherService {
    let shutdown = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let thread_shutdown = shutdown.clone();
    let handle = thread::Builder::new()
        .name("inkvault-reconcile".into())
        .spawn(move || {
            use inkvault_core::vault::storage::VaultStorageKind;
            let stopped =
                || thread_shutdown.load(std::sync::atomic::Ordering::Acquire) || tx.is_closed();
            if storage.kind() == VaultStorageKind::CryptomatorV8 {
                // The encrypted directory contains opaque ciphertext paths, so a native watcher
                // cannot produce logical paths. Poll the backend snapshot and revalidate open
                // documents through the same storage adapter instead.
                if reconcile_immediately {
                    match storage.scan(Some(&tree)) {
                        Ok(next) => {
                            let deltas = inkvault_core::vault::diff_vault_snapshots(&tree, &next);
                            tree = next.clone();
                            let _ =
                                tx.send_blocking(AppEvent::VaultReconciled { tree: next, deltas });
                        }
                        Err(error) => {
                            let _ = tx.try_send(AppEvent::OperationFailed {
                                message: error.to_string(),
                            });
                        }
                    }
                }
                while !stopped() {
                    // Sleep in short slices so a lock does not have to wait a full poll interval
                    // before the decrypted storage handle is released.
                    for _ in 0..20 {
                        if stopped() {
                            return;
                        }
                        thread::sleep(Duration::from_millis(100));
                    }
                    match storage.scan(Some(&tree)) {
                        Ok(next) => {
                            let deltas = inkvault_core::vault::diff_vault_snapshots(&tree, &next);
                            tree = next.clone();
                            let _ = tx.send_blocking(AppEvent::VaultWatcherReconciled {
                                tree: next,
                                deltas,
                                hinted_paths: Vec::new(),
                                revalidate_loaded: true,
                            });
                        }
                        Err(error) => {
                            let _ = tx.try_send(AppEvent::OperationFailed {
                                message: error.to_string(),
                            });
                        }
                    }
                }
                return;
            }

            let watcher = match VaultWatcher::start(&root.native) {
                Ok(watcher) => watcher,
                Err(_) => {
                    let _ = tx.send_blocking(AppEvent::WatcherFailed {
                        message: tr("Vault watcher unavailable; using storage polling").into(),
                    });
                    while !tx.is_closed() {
                        thread::sleep(Duration::from_secs(2));
                        if tx.is_closed() {
                            break;
                        }
                        match storage.scan(Some(&tree)) {
                            Ok(next) => {
                                let deltas =
                                    inkvault_core::vault::diff_vault_snapshots(&tree, &next);
                                tree = next.clone();
                                let _ = tx.send_blocking(AppEvent::VaultWatcherReconciled {
                                    tree: next,
                                    deltas,
                                    hinted_paths: Vec::new(),
                                    revalidate_loaded: true,
                                });
                            }
                            Err(error) => {
                                let _ = tx.try_send(AppEvent::OperationFailed {
                                    message: error.to_string(),
                                });
                            }
                        }
                    }
                    return;
                }
            };
            if watcher.using_polling {
                let _ = tx.try_send(AppEvent::WatcherUsingPolling);
            }
            if reconcile_immediately {
                match storage.scan(Some(&tree)) {
                    Ok(next) => {
                        let deltas = inkvault_core::vault::diff_vault_snapshots(&tree, &next);
                        tree = next.clone();
                        let _ = tx.send_blocking(AppEvent::VaultReconciled { tree: next, deltas });
                    }
                    Err(error) => {
                        let _ = tx.try_send(AppEvent::OperationFailed {
                            message: error.to_string(),
                        });
                    }
                }
            }
            while let Ok(hint) = watcher.hints.recv_blocking() {
                let revalidate_loaded = hint.rescan || watcher.take_full_reconcile_required();
                let hinted_paths = hint
                    .paths
                    .iter()
                    .filter_map(|path| root.relative_utf8(path).ok())
                    .collect::<HashSet<_>>()
                    .into_iter()
                    .collect::<Vec<_>>();
                match storage.scan(Some(&tree)) {
                    Ok(next) => {
                        let deltas = inkvault_core::vault::diff_vault_snapshots(&tree, &next);
                        tree = next.clone();
                        let _ = tx.send_blocking(AppEvent::VaultWatcherReconciled {
                            tree: next,
                            deltas,
                            hinted_paths,
                            revalidate_loaded,
                        });
                    }
                    Err(error) => {
                        let _ = tx.try_send(AppEvent::OperationFailed {
                            message: error.to_string(),
                        });
                    }
                }
            }
        })
        .expect("failed to start reconcile thread");
    WatcherService {
        shutdown,
        handle: Some(handle),
    }
}

pub(super) fn start_initial_index(
    storage: Arc<dyn inkvault_core::vault::storage::VaultStorage>,
    tree: inkvault_core::vault::VaultTreeSnapshot,
    external_display_names: Option<HashMap<VaultRelativePath, String>>,
    index_writer: IndexWriter,
    tx: Sender<AppEvent>,
    diagnostics: bool,
) {
    thread::Builder::new().name("inkvault-initial-index".into()).spawn(move || {
        let redact_sensitive = storage.kind() == inkvault_core::vault::storage::VaultStorageKind::CryptomatorV8;
        let notes = tree
            .nodes
            .iter()
            .filter(|node| matches!(&node.kind, VaultNodeKind::Markdown))
            .filter(|node| {
                external_display_names
                    .as_ref()
                    .is_none_or(|names| names.contains_key(&node.relative_path))
            })
            .cloned()
            .collect::<Vec<_>>();
        let total = notes.len();
        let mut indexed = 0usize;
        let mut failed = 0usize;
        if diagnostics {
            tracing::debug!(
                target: "inkvault::search",
                total,
                backend = ?storage.kind(),
                "initial search indexing started"
            );
            eprintln!("[search-telemetry] initial-index start total_files={}", total);
        }
        for (position, node) in notes.into_iter().enumerate() {
            let loaded = match load_note_from_storage(storage.as_ref(), &node.relative_path) {
                Ok(loaded) => loaded,
                Err(error) => {
                    failed += 1;
                    if redact_sensitive {
                        tracing::warn!(backend = "encrypted", "initial search indexing skipped unreadable note");
                    } else {
                        tracing::warn!(relative_path = %node.relative_path.0, %error, "initial search indexing skipped unreadable note");
                    }
                    let processed = position + 1;
                    if processed % 32 == 0 || processed == total {
                        let _ = tx.try_send(AppEvent::IndexProgress { indexed: processed, total });
                    }
                    continue;
                }
            };
            let file_name = match external_display_names.as_ref() {
                Some(names) => {
                    let Some(name) = names.get(&node.relative_path) else {
                        continue;
                    };
                    name.clone()
                }
                None => node.name.clone(),
            };
            let title = title_from_source(&loaded.decoded.text, &file_name);
            // The tree node is the audit's own source for this pair (`expected_search_index_files`
            // reads `VaultNode::modified` and `VaultNode::size`), so copying it here is what makes the
            // first health audit a no-op instead of a full reindex of every note (ADR-0234). The
            // storage's answer would be the same two numbers for a plain vault; taking them from the
            // node keeps a scan and an index write in step even when a file changes between the two.
            let stored = StoredFileMeta::from_node(&node);
            let document = IndexDocument {
                relative_path: node.relative_path.0.to_string(),
                file_name,
                title: Some(title),
                body: loaded.decoded.text,
                mtime_ns: stored.mtime_ns,
                size_bytes: stored.size_bytes,
                content_hash: Some(loaded.fingerprint.blake3.to_vec()),
            };
            match index_writer.upsert_latest(document) {
                Ok(()) => indexed += 1,
                Err(error) => {
                    failed += 1;
                    if redact_sensitive {
                        tracing::warn!(target: "inkvault::search", backend = "encrypted", "could not queue initial search index upsert");
                    } else {
                        tracing::warn!(
                            target: "inkvault::search",
                            path = %node.relative_path.0,
                            %error,
                            "could not queue initial search index upsert"
                        );
                    }
                }
            }
            let processed = position + 1;
            if processed % 32 == 0 || processed == total {
                let _ = tx.try_send(AppEvent::IndexProgress { indexed: processed, total });
            }
        }
        // IndexFinished must mean "visible to a reader", not merely "commands queued". Without
        // this barrier the tail of a large startup index can be absent from a query issued after
        // the UI announces completion, and no later query invalidation is guaranteed.
        match index_writer.flush() {
            Ok(()) => {
                if diagnostics {
                    tracing::debug!(
                        target: "inkvault::search",
                        indexed,
                        total,
                        failed,
                        "initial search indexing committed"
                    );
                    eprintln!(
                        "[search-telemetry] initial-index committed indexed={} total={} failed={}",
                        indexed, total, failed
                    );
                }
                let _ = tx.send_blocking(AppEvent::IndexChanged);
            }
            Err(error) => {
                if redact_sensitive {
                    tracing::error!(target: "inkvault::search", backend = "encrypted", "initial search index flush failed");
                } else {
                    tracing::error!(
                        target: "inkvault::search",
                        %error,
                        "initial search index flush failed"
                    );
                }
                let _ = tx.try_send(AppEvent::OperationFailed {
                    message: tr_args(
                        "Search index flush failed: {error}",
                        &[("error", &error.to_string())],
                    ),
                });
            }
        }
        let _ = tx.send_blocking(AppEvent::IndexFinished { indexed, total, failed });
    }).expect("failed to start initial index thread");
}

/// The pair a search-index row records about the file behind it.
///
/// Both numbers are the *storage's*, and both are what `WorkspaceWindow::expected_search_index_files`
/// derives from the vault tree. They travel together because the health audit compares them as one
/// tuple: a writer that supplies one and invents the other is a permanent mismatch (ADR-0234).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct StoredFileMeta {
    pub mtime_ns: i64,
    pub size_bytes: i64,
}

impl StoredFileMeta {
    /// The pair a vault scan reports for this node — the audit's own source of truth.
    #[must_use]
    pub(super) fn from_node(node: &inkvault_core::vault::VaultNode) -> Self {
        Self {
            mtime_ns: node
                .modified
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |duration| {
                    duration.as_nanos().min(i64::MAX as u128) as i64
                }),
            size_bytes: node.size.min(i64::MAX as u64) as i64,
        }
    }

    /// The pair a read through the storage backend reports, in the same units.
    #[must_use]
    pub(super) fn from_loaded(loaded: &LoadedTextFile) -> Self {
        Self {
            mtime_ns: loaded
                .modified
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |duration| {
                    duration.as_nanos().min(i64::MAX as u128) as i64
                }),
            size_bytes: loaded.stored_len.min(i64::MAX as u64) as i64,
        }
    }
}

/// Pure form of the editor-fullscreen panel memory, so the transition table is testable without a
/// live window. Returns `(panel_open, remembered_visibility)`.
///
/// Entering focus mode always hides the palette and remembers whether it was visible; leaving
/// restores it only when it was. Because `remembered` is returned unchanged while focus mode is
/// active, a repeated entry cannot overwrite the memory with the already-minimised state.
pub(super) fn focus_mode_panel_transition(
    panel_open: bool,
    remembered: bool,
    focus_active: bool,
) -> (bool, bool) {
    if focus_active {
        (false, remembered || panel_open)
    } else if remembered {
        (true, false)
    } else {
        (panel_open, false)
    }
}
