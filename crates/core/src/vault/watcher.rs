use async_channel::{Receiver, Sender};
use notify_debouncer_full::{
    DebounceEventResult, Debouncer, RecommendedCache, new_debouncer,
    notify::{Config, Event, PollWatcher, RecommendedWatcher, RecursiveMode, Watcher},
};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

#[derive(Clone, Debug)]
pub struct WatcherHint {
    pub paths: Vec<PathBuf>,
    pub rescan: bool,
}

enum WatchBackend {
    Native {
        _watcher: Debouncer<RecommendedWatcher, RecommendedCache>,
    },
    Poll {
        _watcher: PollWatcher,
    },
}

pub struct VaultWatcher {
    _backend: WatchBackend,
    pub hints: Receiver<WatcherHint>,
    pub full_reconcile_required: Arc<AtomicBool>,
    pub using_polling: bool,
}

impl VaultWatcher {
    pub fn start(root: &Path) -> Result<Self, notify_debouncer_full::notify::Error> {
        let (tx, rx): (Sender<WatcherHint>, Receiver<WatcherHint>) = async_channel::bounded(4096);
        let full_reconcile_required = Arc::new(AtomicBool::new(false));

        match start_native(root, tx.clone(), full_reconcile_required.clone()) {
            Ok(native) => Ok(Self {
                _backend: WatchBackend::Native { _watcher: native },
                hints: rx,
                full_reconcile_required,
                using_polling: false,
            }),
            Err(native_error) => {
                tracing::warn!(%native_error, "native vault watcher unavailable; falling back to polling");
                let poll = start_polling(root, tx, full_reconcile_required.clone())?;
                Ok(Self {
                    _backend: WatchBackend::Poll { _watcher: poll },
                    hints: rx,
                    full_reconcile_required,
                    using_polling: true,
                })
            }
        }
    }

    #[must_use]
    pub fn take_full_reconcile_required(&self) -> bool {
        self.full_reconcile_required.swap(false, Ordering::AcqRel)
    }
}

fn start_native(
    root: &Path,
    tx: Sender<WatcherHint>,
    full_reconcile_required: Arc<AtomicBool>,
) -> Result<Debouncer<RecommendedWatcher, RecommendedCache>, notify_debouncer_full::notify::Error> {
    let overflow = full_reconcile_required;
    let mut debouncer = new_debouncer(
        Duration::from_millis(100),
        None,
        move |result: DebounceEventResult| match result {
            Ok(events) => {
                let paths = events
                    .iter()
                    .flat_map(|event| event.paths.iter().cloned())
                    .collect::<Vec<_>>();
                push_hint(
                    &tx,
                    &overflow,
                    WatcherHint {
                        paths,
                        rescan: false,
                    },
                );
            }
            Err(_) => {
                overflow.store(true, Ordering::Release);
                push_hint(
                    &tx,
                    &overflow,
                    WatcherHint {
                        paths: Vec::new(),
                        rescan: true,
                    },
                );
            }
        },
    )?;
    let _ = debouncer.configure(Config::default().with_follow_symlinks(false))?;
    debouncer.watch(root, RecursiveMode::Recursive)?;
    Ok(debouncer)
}

fn start_polling(
    root: &Path,
    tx: Sender<WatcherHint>,
    full_reconcile_required: Arc<AtomicBool>,
) -> Result<PollWatcher, notify_debouncer_full::notify::Error> {
    let overflow = full_reconcile_required;
    let config = Config::default()
        .with_poll_interval(Duration::from_secs(2))
        .with_follow_symlinks(false);
    let mut watcher = PollWatcher::new(
        move |result: Result<Event, notify_debouncer_full::notify::Error>| match result {
            Ok(event) => push_hint(
                &tx,
                &overflow,
                WatcherHint {
                    paths: event.paths,
                    rescan: false,
                },
            ),
            Err(_) => {
                overflow.store(true, Ordering::Release);
                push_hint(
                    &tx,
                    &overflow,
                    WatcherHint {
                        paths: Vec::new(),
                        rescan: true,
                    },
                );
            }
        },
        config,
    )?;
    watcher.watch(root, RecursiveMode::Recursive)?;
    Ok(watcher)
}

fn push_hint(tx: &Sender<WatcherHint>, overflow: &AtomicBool, hint: WatcherHint) {
    if tx.try_send(hint).is_err() {
        overflow.store(true, Ordering::Release);
    }
}

impl std::fmt::Debug for WatchBackend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Native { .. } => f.write_str("Native"),
            Self::Poll { .. } => f.write_str("Poll"),
        }
    }
}
