//! The `inkvault-spelling` worker thread (handbook §9.7): one thread for the whole subsystem, on
//! every platform.
//!
//! It owns everything that is expensive and everything that is shared with the index: the token
//! cache, the lazily-opened frequency reader, and the user dictionary. The foreground never blocks
//! on any of it — it computes a ≤256-byte context and hands it over with `try_send`, and the answer
//! comes back as an event.
//!
//! The thread is created once and lives as long as the window. Nothing here is per-request: a
//! request costs a channel hop, and the dictionary parse happens exactly once, in this thread,
//! behind the `OnceLock` in `core::spelling::dictionaries`.

use super::abbreviations_path;
use super::user_dictionary_path;
use super::vocab::VocabFrequency;
use crate::models::spelling_state::SpellingState;
use inkvault_core::{
    DocumentId, Revision, SourceOffset,
    spelling::{
        ABBREVIATION_SEED, Abbreviations, DictionaryError, NoVaultFrequency, SpellingInput,
        SpellingProposal, TokenCache, UserDictionary, dictionaries, fingerprint, propose,
    },
};
use inkvault_search_index::TermFrequencyReader;
use std::{ops::Range, path::PathBuf, thread};
use zeroize::Zeroizing;

/// How many commands may be queued before the foreground starts dropping them (handbook §9.2).
pub const COMMAND_CAPACITY: usize = 8;
/// How many answers may be queued before the worker blocks (handbook §9.2).
pub const EVENT_CAPACITY: usize = 8;

/// A request from the foreground to the worker.
#[derive(Clone, Debug)]
pub enum SpellingCommand {
    /// Judge the window ending at the context's end.
    Propose {
        request_id: u64,
        document_id: DocumentId,
        revision: Revision,
        /// The line's tail up to and including the boundary that was just typed, ≤ 256 bytes.
        context: String,
        /// The absolute offset `context[0]` sits at.
        context_base: SourceOffset,
        /// Non-prose ranges that intersect the context. Absolute, already narrowed by the caller.
        excluded: Vec<Range<SourceOffset>>,
    },
    /// Re-open the frequency reader. Coalesced: one re-open per batch, however many arrive.
    ReopenVocab {
        db_path: PathBuf,
    },
    /// Replace the user dictionary. Coalesced the same way.
    ReplaceUserDictionary(UserDictionary),
    /// Replace (or clear) the active vault's own dictionary (iteration 112, item 10).
    ///
    /// `None` clears it, which is what a vault with the feature off, or a switch to a vault without
    /// one, sends: the worker never combines a dictionary from a vault it is no longer spelling.
    ReplaceVaultDictionary(Option<UserDictionary>),
    Shutdown,
}

/// An answer from the worker to the foreground.
#[derive(Debug)]
pub enum SpellingEvent {
    /// The dictionaries loaded. The fingerprint names the exact byte set.
    Ready { fingerprint: String },
    /// The dictionaries could not be loaded. Terminal: no further request will be answered.
    Failed { error: DictionaryError },
    /// A proposal, or the news that there is nothing to propose.
    Proposed {
        request_id: u64,
        document_id: DocumentId,
        revision: Revision,
        result: Option<SpellingProposal>,
    },
    /// The thread is gone. Requests are refused from here on (handbook §8.5).
    WorkerStopped { reason: String },
}

/// One `Proposed` answer, taken out of the channel.
///
/// Routing it needs the document's current text, which only the foreground has, so the answer is
/// lifted out of the channel rather than folded into the state here. Taking the whole batch first
/// also keeps the borrow checker honest: the caller reads the vault *after* the worker has been
/// released, not while it is borrowed.
#[derive(Debug)]
pub struct ProposedAnswer {
    pub request_id: u64,
    pub document_id: DocumentId,
    pub revision: Revision,
    pub result: Option<SpellingProposal>,
}

/// Everything that was waiting on the event channel, split by what the caller has to do with it.
#[derive(Debug, Default)]
pub struct Drained {
    /// `Ready`, `Failed` and `WorkerStopped`. They carry no document, so they fold straight into
    /// [`SpellingState`].
    pub status: Vec<SpellingEvent>,
    pub proposals: Vec<ProposedAnswer>,
}

/// The worker's two ends of the wire.
pub struct SpellingWorker {
    pub commands: async_channel::Sender<SpellingCommand>,
    pub events: async_channel::Receiver<SpellingEvent>,
}

impl Drop for SpellingWorker {
    /// Ask the thread to stop.
    ///
    /// Dropping the sender would end it anyway — `recv_blocking` returns `Err` once every sender is
    /// gone — but that happens only when the thread next wakes, which is after it has finished the
    /// batch it is on. The explicit command lets it leave between two batches instead, and it is the
    /// only thing that constructs [`SpellingCommand::Shutdown`], which is what keeps the variant
    /// from being a piece of protocol nobody speaks.
    fn drop(&mut self) {
        let _ = self.commands.try_send(SpellingCommand::Shutdown);
    }
}

impl SpellingWorker {
    /// Start the thread.
    ///
    /// `db_path` is the search index. It is only *remembered* here — the reader is opened lazily on
    /// the first request, so a workspace whose index has not been built yet costs nothing and
    /// answers "no evidence" rather than failing (handbook §8.3).
    #[must_use]
    pub fn spawn(db_path: PathBuf) -> Self {
        Self::spawn_inner(db_path, None)
    }

    /// Start spelling against a SQLCipher index. The worker never attempts an ordinary SQLite
    /// connection for an encrypted vault.
    pub fn spawn_encrypted(db_path: PathBuf, key: Zeroizing<[u8; 32]>) -> Self {
        Self::spawn_inner(db_path, Some(key))
    }

    fn spawn_inner(db_path: PathBuf, key: Option<Zeroizing<[u8; 32]>>) -> Self {
        let (command_tx, command_rx) = async_channel::bounded(COMMAND_CAPACITY);
        let (event_tx, event_rx) = async_channel::bounded(EVENT_CAPACITY);
        thread::Builder::new()
            .name("inkvault-spelling".into())
            .spawn(move || worker_loop(command_rx, event_tx, db_path, key))
            .expect("failed to start the spelling worker");
        Self {
            commands: command_tx,
            events: event_rx,
        }
    }

    /// Queue a command, dropping it if the worker is behind (handbook §9.5).
    ///
    /// Dropping is harmless for `Propose`: the next boundary produces another one, and the answer to
    /// a dropped request can never be awaited because no request id was recorded for it.
    pub fn try_send(&self, command: SpellingCommand) -> bool {
        self.commands.try_send(command).is_ok()
    }

    /// Take everything that is already waiting, without blocking.
    #[must_use]
    pub fn drain(&self) -> Drained {
        let mut drained = Drained::default();
        while let Ok(event) = self.events.try_recv() {
            match event {
                SpellingEvent::Proposed {
                    request_id,
                    document_id,
                    revision,
                    result,
                } => drained.proposals.push(ProposedAnswer {
                    request_id,
                    document_id,
                    revision,
                    result,
                }),
                status => drained.status.push(status),
            }
        }
        drained
    }
}

/// Fold one status answer into the foreground state.
pub fn apply_status(state: &mut SpellingState, event: SpellingEvent) -> bool {
    match event {
        SpellingEvent::Ready { fingerprint } => {
            state.status = inkvault_core::spelling::DictionaryStatus::Ready { fingerprint };
            true
        }
        SpellingEvent::Failed { error } => {
            tracing::warn!(%error, "spelling dictionaries unavailable");
            state.status = inkvault_core::spelling::DictionaryStatus::Failed(error);
            true
        }
        SpellingEvent::WorkerStopped { reason } => {
            tracing::warn!(%reason, "spelling worker stopped");
            super::popup_state::worker_stopped(state, reason);
            true
        }
        // Not a status event; `Drained` routes these to the proposal list, so reaching here would
        // mean the split above is broken.
        SpellingEvent::Proposed { .. } => false,
    }
}

/// The batch a single wake-up processes.
#[derive(Default)]
struct Batch {
    /// The last `Propose` per document, in the order the documents were last seen.
    proposals: Vec<SpellingCommand>,
    reopen: Option<PathBuf>,
    user: Option<UserDictionary>,
    vault: Option<Option<UserDictionary>>,
    shutdown: bool,
}

impl Batch {
    /// Fold one command in, coalescing by the rules in handbook §9.5.
    fn push(&mut self, command: SpellingCommand) {
        match command {
            SpellingCommand::Propose {
                document_id,
                request_id,
                revision,
                context,
                context_base,
                excluded,
            } => {
                let replacement = SpellingCommand::Propose {
                    document_id,
                    request_id,
                    revision,
                    context,
                    context_base,
                    excluded,
                };
                if let Some(slot) = self.proposals.iter_mut().find(|queued| {
                    matches!(queued, SpellingCommand::Propose { document_id: id, .. } if *id == document_id)
                }) {
                    *slot = replacement;
                } else {
                    self.proposals.push(replacement);
                }
            }
            SpellingCommand::ReopenVocab { db_path } => self.reopen = Some(db_path),
            SpellingCommand::ReplaceUserDictionary(dictionary) => self.user = Some(dictionary),
            SpellingCommand::ReplaceVaultDictionary(dictionary) => self.vault = Some(dictionary),
            SpellingCommand::Shutdown => self.shutdown = true,
        }
    }

    fn is_empty(&self) -> bool {
        self.proposals.is_empty()
            && self.reopen.is_none()
            && self.user.is_none()
            && self.vault.is_none()
            && !self.shutdown
    }
}

fn worker_loop(
    rx: async_channel::Receiver<SpellingCommand>,
    tx: async_channel::Sender<SpellingEvent>,
    db_path: PathBuf,
    key: Option<Zeroizing<[u8; 32]>>,
) {
    // The dictionary load is the one long operation here, and it happens once. A failure is
    // terminal: `core` refuses to retry an irreversible condition (handbook §20.3), so the worker
    // reports it and leaves rather than spinning.
    let dicts = match dictionaries() {
        Ok(dicts) => {
            let _ = tx.send_blocking(SpellingEvent::Ready {
                fingerprint: fingerprint(dicts),
            });
            dicts
        }
        Err(error) => {
            let _ = tx.send_blocking(SpellingEvent::Failed {
                error: error.clone(),
            });
            let _ = tx.send_blocking(SpellingEvent::WorkerStopped {
                reason: error.to_string(),
            });
            return;
        }
    };

    let mut cache = TokenCache::new();
    let mut user = load_user_dictionary();
    // The active vault's words (iteration 112, item 10). Empty until the workspace names a vault
    // with the feature on; merged with the user dictionary once per batch that changes either.
    let mut vault: Option<UserDictionary> = None;
    let mut effective = merge_dictionaries(&user, vault.as_ref());
    // The abbreviation table (iteration 87, item 11b). Loaded before the first batch and re-read
    // whenever the file's stamp changes, because it is the one table the reader edits *outside* the
    // app — there is no Settings row that would push a `Replace` command the way the user dictionary
    // gets one.
    let mut abbreviations = AbbreviationsFile::load();
    let mut vocab_path = db_path;
    let mut vocab: Option<VocabFrequency> = None;
    // Opened on the first batch, and again after every `ReopenVocab`.
    let mut reopen = true;

    while let Ok(first) = rx.recv_blocking() {
        let mut batch = Batch::default();
        batch.push(first);
        // Drain what is already queued so a burst of keystrokes costs one wake-up, not one each.
        while let Ok(next) = rx.try_recv() {
            batch.push(next);
        }
        if batch.shutdown {
            break;
        }
        if batch.is_empty() {
            continue;
        }
        if let Some(path) = batch.reopen.take() {
            vocab_path = path;
            reopen = true;
        }
        let mut dictionary_changed = false;
        if let Some(dictionary) = batch.user.take() {
            user = dictionary;
            dictionary_changed = true;
        }
        if let Some(dictionary) = batch.vault.take() {
            vault = dictionary;
            dictionary_changed = true;
        }
        if dictionary_changed {
            effective = merge_dictionaries(&user, vault.as_ref());
        }
        abbreviations.refresh_if_changed();
        if reopen {
            // A failure here is the documented rebuild state, not an error: the reader answers zero
            // for everything, which the engine reads as "no evidence" (handbook §8.3).
            vocab = match key.as_ref().map_or_else(
                || TermFrequencyReader::open(&vocab_path),
                |key| TermFrequencyReader::open_encrypted(&vocab_path, key),
            ) {
                Ok(reader) => Some(VocabFrequency(reader)),
                Err(error) => {
                    tracing::debug!(%error, "spelling frequencies unavailable; continuing without");
                    None
                }
            };
            reopen = false;
        }

        for command in batch.proposals {
            let SpellingCommand::Propose {
                request_id,
                document_id,
                revision,
                context,
                context_base,
                excluded,
            } = command
            else {
                continue;
            };
            let input = SpellingInput {
                context: &context,
                context_base,
                excluded: &excluded,
            };
            let result = match vocab.as_ref() {
                Some(frequency) => propose(
                    &input,
                    dicts,
                    &mut cache,
                    &effective,
                    frequency,
                    abbreviations.table(),
                ),
                None => propose(
                    &input,
                    dicts,
                    &mut cache,
                    &effective,
                    &NoVaultFrequency,
                    abbreviations.table(),
                ),
            };
            let _ = tx.send_blocking(SpellingEvent::Proposed {
                request_id,
                document_id,
                revision,
                result,
            });
        }
    }
    let _ = tx.send_blocking(SpellingEvent::WorkerStopped {
        reason: "shutdown".into(),
    });
}

/// The two dictionaries as the engine sees them: the user's words, plus the vault's.
///
/// Copied rather than borrowed because `propose` takes one `&UserDictionary`; a vault dictionary is
/// small (the words one project actually uses), and the merge runs only when a batch changes one of
/// the two files, not per keystroke.
fn merge_dictionaries(user: &UserDictionary, vault: Option<&UserDictionary>) -> UserDictionary {
    let Some(vault) = vault else {
        return user.clone();
    };
    let mut merged = user.clone();
    for word in vault.words() {
        if !merged.contains_lower(word) {
            merged.insert(word);
        }
    }
    merged
}

/// Read the user dictionary. A missing file is an empty dictionary; an unreadable one is a warning
/// without its contents (handbook §8.8).
fn load_user_dictionary() -> UserDictionary {
    let Some(path) = user_dictionary_path() else {
        return UserDictionary::new();
    };
    let Ok(text) = std::fs::read_to_string(&path) else {
        return UserDictionary::new();
    };
    match UserDictionary::from_json(&text) {
        Ok(dictionary) => dictionary,
        Err(error) => {
            tracing::warn!(%error, "spelling user dictionary ignored");
            UserDictionary::new()
        }
    }
}

/// Write the user dictionary atomically, the way `settings.json` is written (handbook §8.8).
pub fn save_user_dictionary(dictionary: &UserDictionary) -> Result<(), String> {
    let Some(path) = user_dictionary_path() else {
        return Err("no configuration directory".into());
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    inkvault_core::save::worker::write_copy_atomic(&path, dictionary.to_json().as_bytes())
}

/// The abbreviation table as a file on disk, watched by stamp (iteration 87, item 11b).
///
/// The worker holds one of these and calls [`Self::refresh_if_changed`] once per batch: a batch is a
/// keystroke burst, so the cost is one `stat` per burst, and the payoff is that editing the file in
/// any editor takes effect on the next keystroke without an app surface knowing the file exists.
///
/// A missing file is **seeded** with [`ABBREVIATION_SEED`] and used immediately, so the feature works
/// on a fresh install; a failed seed write is a warning and the seed is still used, in memory. An
/// unreadable file keeps the last good table rather than going empty — losing the reader's own
/// expansions because of one bad save is worse than serving a stale table for a session.
struct AbbreviationsFile {
    table: Abbreviations,
    /// What the watched file looked like at the last refresh. [`Stamp::Unseen`] is distinct from
    /// [`Stamp::Missing`] on purpose: a loader that has *never looked* must look even though a
    /// missing file also has no stamp, and the test that drives the seed proves the distinction is
    /// load-bearing — with `Option<Option<..>>` or a bare `Option`, "fresh install" and "file
    /// deleted" both compare equal to "not looked yet" and the file is never seeded at all.
    stamp: Stamp,
}

/// The state of the watched file at one refresh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stamp {
    /// This loader has not looked at the file yet.
    Unseen,
    /// Looked, and the file is not there.
    Missing,
    /// Looked, and the file is there.
    Present(std::time::SystemTime, u64),
}

impl AbbreviationsFile {
    fn load() -> Self {
        let mut file = Self {
            table: Abbreviations::new(),
            stamp: Stamp::Unseen,
        };
        file.refresh_if_changed();
        file
    }

    fn table(&self) -> &Abbreviations {
        &self.table
    }

    fn refresh_if_changed(&mut self) {
        match abbreviations_path() {
            Some(path) => self.refresh_at(&path),
            // No configuration directory: an empty table, and nothing to watch.
            None => {
                self.stamp = Stamp::Missing;
                self.table = Abbreviations::new();
            }
        }
    }

    fn refresh_at(&mut self, path: &std::path::Path) {
        let stamp = file_stamp(path);
        if stamp == self.stamp {
            return;
        }
        self.stamp = stamp;
        let seeded = stamp == Stamp::Missing;
        let text = match std::fs::read_to_string(path) {
            Ok(text) => Some(text),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                // Seed the file so the reader has something to edit. A failure here costs the
                // feature nothing this session: the seed is parsed in memory either way.
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                match std::fs::write(path, ABBREVIATION_SEED) {
                    Ok(()) => Some(ABBREVIATION_SEED.to_owned()),
                    Err(error) => {
                        tracing::warn!(
                            %error,
                            "could not seed the spelling abbreviations file; using the shipped table"
                        );
                        Some(ABBREVIATION_SEED.to_owned())
                    }
                }
            }
            Err(error) => {
                tracing::warn!(
                    %error,
                    "spelling abbreviations unreadable; keeping the previous table"
                );
                None
            }
        };
        if let Some(text) = text {
            let table = Abbreviations::from_text(&text);
            if seeded {
                tracing::debug!(
                    entries = table.len(),
                    "seeded the spelling abbreviations file"
                );
            }
            self.table = table;
        }
    }
}

/// The stamp a watched file is compared by: modification time and length together, because either
/// alone can miss an edit that preserves it.
fn file_stamp(path: &std::path::Path) -> Stamp {
    match std::fs::metadata(path) {
        Ok(metadata) => match metadata.modified() {
            Ok(modified) => Stamp::Present(modified, metadata.len()),
            Err(_) => Stamp::Missing,
        },
        Err(_) => Stamp::Missing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The loader seeds a missing file, and an edit to the file is picked up on the next refresh
    /// without the worker being restarted (iteration 87, item 11b).
    #[test]
    fn the_abbreviation_file_is_seeded_then_followed() {
        let dir = std::env::temp_dir().join(format!(
            "inkvault-abbrev-test-{}-{}",
            std::process::id(),
            line!()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("spelling-abbreviations.tsv");

        // First load: the file does not exist, so it is written and used.
        let mut file = AbbreviationsFile {
            table: Abbreviations::new(),
            stamp: Stamp::Unseen,
        };
        file.refresh_at(&path);
        assert!(path.is_file(), "the seed was written");
        assert!(
            file.table().expand("тп").is_some(),
            "the shipped table is live immediately"
        );

        // The reader edits the file. The stamp changes, and the table follows.
        std::fs::write(&path, "тп\tтому подобному\n").expect("edit");
        file.refresh_at(&path);
        assert_eq!(file.table().expand("тп"), Some("тому подобному"));
        assert!(file.table().expand("тд").is_none(), "the edit replaced it");

        // An unchanged file is not re-read, and a *removed* file is re-seeded rather than emptying
        // the table -- the reader deleting the file is not a request to lose the feature.
        let before = file.table().clone();
        file.refresh_at(&path);
        assert_eq!(*file.table(), before);
        std::fs::remove_file(&path).expect("remove");
        file.refresh_at(&path);
        assert!(path.is_file(), "re-seeded");
        assert!(file.table().expand("тп").is_some());
        assert!(file.table().expand("тд").is_some());

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// An unreadable file keeps the last good table: one bad save must not cost the reader their own
    /// expansions for a session.
    #[test]
    fn an_unreadable_abbreviation_file_keeps_the_previous_table() {
        let dir = std::env::temp_dir().join(format!(
            "inkvault-abbrev-test-{}-{}",
            std::process::id(),
            line!()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("spelling-abbreviations.tsv");
        std::fs::write(&path, "ул\tул.\n").expect("seed");

        let mut file = AbbreviationsFile {
            table: Abbreviations::new(),
            stamp: Stamp::Unseen,
        };
        file.refresh_at(&path);
        assert_eq!(file.table().expand("ул"), Some("ул."));

        // A directory where the file was: every read fails, and the table survives.
        std::fs::remove_file(&path).expect("remove");
        std::fs::create_dir(&path).expect("replace with a directory");
        file.refresh_at(&path);
        assert_eq!(
            file.table().expand("ул"),
            Some("ул."),
            "the last good table is kept"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    fn propose_command(document_id: u64, request_id: u64, context: &str) -> SpellingCommand {
        SpellingCommand::Propose {
            request_id,
            document_id: DocumentId(document_id),
            revision: Revision(1),
            context: context.to_owned(),
            context_base: SourceOffset(0),
            excluded: Vec::new(),
        }
    }

    #[test]
    fn a_batch_keeps_only_the_newest_proposal_per_document() {
        let mut batch = Batch::default();
        batch.push(propose_command(1, 1, "первый "));
        batch.push(propose_command(2, 2, "другой "));
        batch.push(propose_command(1, 3, "последний "));
        assert_eq!(batch.proposals.len(), 2);
        let SpellingCommand::Propose { request_id, .. } = batch.proposals[0] else {
            panic!("proposals only");
        };
        assert_eq!(request_id, 3, "the newer request for document 1 wins");
    }

    #[test]
    fn a_batch_keeps_one_reopen_and_one_dictionary_replacement() {
        let mut batch = Batch::default();
        batch.push(SpellingCommand::ReopenVocab {
            db_path: PathBuf::from("/first"),
        });
        batch.push(SpellingCommand::ReopenVocab {
            db_path: PathBuf::from("/second"),
        });
        batch.push(SpellingCommand::ReplaceUserDictionary(
            UserDictionary::from_lines("раз"),
        ));
        batch.push(SpellingCommand::ReplaceUserDictionary(
            UserDictionary::from_lines("раз\nдва"),
        ));
        assert_eq!(batch.reopen, Some(PathBuf::from("/second")));
        assert_eq!(batch.user.map(|dictionary| dictionary.len()), Some(2));
    }

    #[test]
    fn a_shutdown_anywhere_in_the_batch_ends_the_thread() {
        let mut batch = Batch::default();
        batch.push(propose_command(1, 1, "текст "));
        batch.push(SpellingCommand::Shutdown);
        assert!(batch.shutdown);
        assert!(!batch.is_empty());
    }

    #[test]
    fn an_empty_batch_is_recognised_as_empty() {
        assert!(Batch::default().is_empty());
    }

    #[test]
    fn a_proposal_event_does_not_touch_the_state_on_its_own() {
        // A `Proposed` event carries no source text, so it cannot decide anything by itself: it is
        // split out of the batch and routed by the caller, which is the only party holding the
        // document. This test pins that it is not silently treated as "shown".
        let mut state = SpellingState::new();
        let changed = apply_status(
            &mut state,
            SpellingEvent::Proposed {
                request_id: 1,
                document_id: DocumentId(1),
                revision: Revision(1),
                result: None,
            },
        );
        assert!(!changed);
        assert!(state.shown.is_none());
    }

    #[test]
    fn a_ready_event_moves_the_status_out_of_loading() {
        let mut state = SpellingState::new();
        assert!(!state.accepts_requests(true));
        assert!(apply_status(
            &mut state,
            SpellingEvent::Ready {
                fingerprint: "abc".into()
            }
        ));
        assert!(state.accepts_requests(true));
    }
}
