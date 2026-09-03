use async_channel::{Receiver, Sender};
use notify_debouncer_full::{DebounceEventResult, Debouncer, RecommendedCache, new_debouncer, notify::{RecommendedWatcher, RecursiveMode, Watcher}};
use std::{path::{Path, PathBuf}, sync::{Arc, atomic::{AtomicBool, Ordering}}, time::Duration};

#[derive(Clone, Debug)]
pub struct WatcherHint { pub paths: Vec<PathBuf>, pub rescan: bool }

pub struct VaultWatcher {
    _debouncer: Debouncer<RecommendedWatcher, RecommendedCache>,
    pub hints: Receiver<WatcherHint>,
    pub full_reconcile_required: Arc<AtomicBool>,
}

impl VaultWatcher {
    pub fn start(root: &Path) -> Result<Self, notify_debouncer_full::notify::Error> {
        let (tx, rx): (Sender<WatcherHint>, Receiver<WatcherHint>) = async_channel::bounded(4096);
        let full_reconcile_required = Arc::new(AtomicBool::new(false));
        let overflow = full_reconcile_required.clone();
        let mut debouncer = new_debouncer(Duration::from_millis(100), None, move |result: DebounceEventResult| {
            match result {
                Ok(events) => {
                    let paths = events.into_iter().flat_map(|event| event.paths).collect::<Vec<_>>();
                    if tx.try_send(WatcherHint { paths, rescan: false }).is_err() { overflow.store(true, Ordering::Release); }
                }
                Err(_) => {
                    overflow.store(true, Ordering::Release);
                    let _ = tx.try_send(WatcherHint { paths: Vec::new(), rescan: true });
                }
            }
        })?;
        debouncer.watch(root, RecursiveMode::Recursive)?;
        Ok(Self { _debouncer: debouncer, hints: rx, full_reconcile_required })
    }

    #[must_use]
    pub fn take_full_reconcile_required(&self) -> bool { self.full_reconcile_required.swap(false, Ordering::AcqRel) }
}
