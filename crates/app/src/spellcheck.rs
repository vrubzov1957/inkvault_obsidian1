use async_channel::{Receiver, Sender};
use inkvault_core::{DocumentId, Revision, SourceOffset};
use std::{collections::BTreeSet, ops::Range, sync::Arc, thread, time::Duration};

const SPELLCHECK_DEBOUNCE: Duration = Duration::from_millis(180);
const MAX_MISSPELLINGS: usize = 2_048;
const MAX_SUGGESTIONS: usize = 10;

#[derive(Clone, Debug)]
pub struct SpellcheckRequest {
    pub document_id: DocumentId,
    pub revision: Revision,
    pub source: Arc<str>,
    /// The words the reader has claimed — the contents of the user dictionary at the time the pass
    /// was asked for.
    ///
    /// The platform's checker knows nothing about them, so the pass subtracts them itself. It does
    /// that here rather than at each consumer because `SpellcheckResult::ranges` feeds three
    /// surfaces — the red wave, the right-click menu and the autocorrect plan — and a word that is
    /// clean for one and misspelled for another is the bug this avoids.
    pub claimed: Arc<BTreeSet<String>>,
}

/// One whole-document spell-check pass, as a platform backend answers it.
///
/// The corrections ride along with the ranges on purpose. Asking a platform for a correction costs a
/// process launch and the lookup itself is a dictionary hit, so a pass that has already paid for the
/// launch can answer "how many corrections does this word have" for every word it flagged at
/// essentially no extra cost. That is what lets the editor's right-click menu know its own height
/// before it is built, instead of opening a placeholder row and removing it again a moment later.
///
/// The shape is platform-neutral but the unit is not: both backends report ranges in UTF-16 code
/// units, and the worker is the single place that converts them to source offsets.
#[derive(Debug, Default)]
pub struct SpellcheckScan {
    /// Misspelled ranges, in UTF-16 code units.
    pub ranges: Vec<Range<usize>>,
    /// Distinct flagged words with their corrections. An empty list for a word is an answer, not a
    /// miss: it means the word has no corrections, which is what keeps the menu from asking twice.
    pub suggestions: Vec<(String, Vec<String>)>,
}

#[derive(Clone, Debug)]
pub struct SpellcheckResult {
    pub document_id: DocumentId,
    pub revision: Revision,
    pub ranges: Arc<[Range<SourceOffset>]>,
    /// The corrections for the words behind `ranges`, keyed by the word lowercased.
    ///
    /// This is the cache the editor's right-click menu reads *before* it decides how tall to be. A
    /// word with an empty list is present rather than absent, because "no corrections" and "never
    /// asked" have to stay distinguishable: only the first one may size the menu.
    pub suggestions: Arc<[(String, Arc<[String]>)]>,
    pub error: Option<String>,
}

/// Which word the editor's right-click menu is asking about, and which revision it saw it in.
///
/// A plain value, not a command: since iteration 73 the only consumer is
/// [`crate::ui::window::WorkspaceWindow::request_context_menu_spelling`], which resolves the word out
/// of the pass's own cache rather than round-tripping the question through a worker. It is the key
/// the menu and [`Self::word`] are validated against when a correction is chosen, so it stays a type
/// rather than being flattened into four arguments.
#[derive(Clone, Debug)]
pub struct SpellSuggestionRequest {
    pub document_id: DocumentId,
    pub revision: Revision,
    pub range: Range<SourceOffset>,
    pub word: String,
}

pub struct SpellcheckWorker {
    pub requests: Sender<SpellcheckRequest>,
    pub results: Receiver<SpellcheckResult>,
}

impl SpellcheckWorker {
    #[must_use]
    pub fn spawn() -> Self {
        let (request_tx, request_rx) = async_channel::bounded(2);
        let (result_tx, result_rx) = async_channel::bounded(4);
        thread::Builder::new()
            .name("inkvault-spellcheck".into())
            .spawn(move || worker_loop(request_rx, result_tx))
            .expect("failed to start spellcheck worker");
        Self {
            requests: request_tx,
            results: result_rx,
        }
    }
}

fn worker_loop(rx: Receiver<SpellcheckRequest>, tx: Sender<SpellcheckResult>) {
    while let Ok(mut request) = rx.recv_blocking() {
        // Debounce keyboard bursts without ever blocking the GPUI thread. After the quiet period,
        // drain to the newest revision so stale native spell-check work is intentionally lossy.
        thread::sleep(SPELLCHECK_DEBOUNCE);
        while let Ok(newer) = rx.try_recv() {
            request = newer;
        }
        let outcome = platform_spellcheck(&request.source);
        let (ranges, suggestions, error) = match outcome {
            Ok(scan) => (
                scan.ranges
                    .into_iter()
                    .take(MAX_MISSPELLINGS)
                    .filter_map(|range| utf16_range_to_source(&request.source, range))
                    .filter(|range| !word_is_claimed(&request.source, range, &request.claimed))
                    .collect::<Vec<_>>()
                    .into(),
                normalize_suggestions(scan.suggestions).into(),
                None,
            ),
            Err(error) => (
                Arc::<[Range<SourceOffset>]>::from([]),
                Arc::<[(String, Arc<[String]>)]>::from([]),
                Some(error),
            ),
        };
        let _ = tx.send_blocking(SpellcheckResult {
            document_id: request.document_id,
            revision: request.revision,
            ranges,
            suggestions,
            error,
        });
    }
}

/// The corrections worth offering for `word`, from whatever list the platform handed back.
///
/// The word is never offered as its own correction, blank entries are dropped, duplicates collapse,
/// and the list stops at [`MAX_SUGGESTIONS`]. Every correction list the app shows goes through here,
/// so a word's list cannot depend on which surface asked for it.
fn dedupe_suggestions(word: &str, values: Vec<String>) -> Arc<[String]> {
    let mut unique = Vec::<String>::new();
    for value in values {
        let value = value.trim().to_owned();
        if value.is_empty() || value == word || unique.iter().any(|existing| existing == &value) {
            continue;
        }
        unique.push(value);
        if unique.len() >= MAX_SUGGESTIONS {
            break;
        }
    }
    unique.into()
}

/// Fold a backend's per-word corrections into the entries the editor's menu cache holds.
///
/// Keyed by the word lowercased: the cache answers "does this word have corrections", and a document
/// that spells one typo `Smaple` in one place and `smaple` in another has one answer rather than two.
/// The first occurrence wins, so the entries keep the document's own order.
fn normalize_suggestions(entries: Vec<(String, Vec<String>)>) -> Vec<(String, Arc<[String]>)> {
    let mut out = Vec::<(String, Arc<[String]>)>::with_capacity(entries.len());
    for (word, values) in entries {
        let key = word.to_lowercase();
        if key.is_empty() || out.iter().any(|(existing, _)| existing == &key) {
            continue;
        }
        out.push((key, dedupe_suggestions(&word, values)));
    }
    out
}

#[cfg(target_os = "macos")]
fn platform_spellcheck(source: &str) -> Result<SpellcheckScan, String> {
    crate::platform::macos::spellcheck_scan(source)
}

#[cfg(target_os = "windows")]
fn platform_spellcheck(source: &str) -> Result<SpellcheckScan, String> {
    crate::platform::windows::spellcheck_scan(source)
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn platform_spellcheck(_source: &str) -> Result<SpellcheckScan, String> {
    Err("system spell checking is available on macOS and Windows".into())
}

/// Whether the word inside `range` is one the reader has claimed.
///
/// A range the source no longer covers is not claimed: it cannot be read, so it cannot be matched,
/// and the honest answer is the one that leaves the pass's own judgement alone.
fn word_is_claimed(source: &str, range: &Range<SourceOffset>, claimed: &BTreeSet<String>) -> bool {
    if claimed.is_empty() {
        return false;
    }
    source
        .get(range.start.0..range.end.0)
        .is_some_and(|word| claimed.contains(&word.to_lowercase()))
}

fn utf16_range_to_source(source: &str, range: Range<usize>) -> Option<Range<SourceOffset>> {
    let start = utf16_offset_to_byte(source, range.start)?;
    let end = utf16_offset_to_byte(source, range.end)?;
    (start < end).then_some(SourceOffset(start)..SourceOffset(end))
}

fn utf16_offset_to_byte(source: &str, target: usize) -> Option<usize> {
    if target == 0 {
        return Some(0);
    }
    let mut utf16 = 0usize;
    for (byte, ch) in source.char_indices() {
        if utf16 == target {
            return Some(byte);
        }
        utf16 = utf16.saturating_add(ch.len_utf16());
        if utf16 == target {
            return Some(byte + ch.len_utf8());
        }
        if utf16 > target {
            return None;
        }
    }
    (utf16 == target).then_some(source.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf16_ranges_map_to_utf8_after_surrogate_pairs() {
        let source = "😀 typo";
        assert_eq!(
            utf16_range_to_source(source, 3..7),
            Some(SourceOffset(5)..SourceOffset(9))
        );
    }

    #[test]
    fn split_surrogate_offsets_are_rejected() {
        assert_eq!(utf16_offset_to_byte("😀", 1), None);
    }

    #[test]
    fn a_correction_list_never_contains_the_word_or_a_blank() {
        let values = vec![
            " sample ".to_owned(),
            "smaple".to_owned(),
            String::new(),
            "sample".to_owned(),
            "sample".to_owned(),
            "  ".to_owned(),
        ];
        let cleaned = dedupe_suggestions("smaple", values);
        assert_eq!(&*cleaned, ["sample".to_owned()]);
    }

    #[test]
    fn a_correction_list_stops_at_the_suggestion_cap() {
        let values = (0..MAX_SUGGESTIONS * 2)
            .map(|index| format!("guess-{index}"))
            .collect::<Vec<_>>();
        let capped = dedupe_suggestions("typo", values);
        assert_eq!(capped.len(), MAX_SUGGESTIONS);
    }

    fn claimed(words: &[&str]) -> BTreeSet<String> {
        words.iter().map(|word| word.to_lowercase()).collect()
    }

    /// A word the reader has claimed is not misspelled any more, whatever the platform says.
    #[test]
    fn a_claimed_word_is_not_reported_as_a_misspelling() {
        let source = "smaple sentnce";
        let claimed = claimed(&["smaple"]);
        assert!(word_is_claimed(
            source,
            &(SourceOffset(0)..SourceOffset(6)),
            &claimed
        ));
        assert!(!word_is_claimed(
            source,
            &(SourceOffset(7)..SourceOffset(14)),
            &claimed
        ));
    }

    /// The lookup is case-insensitive, because the dictionary lowercases on the way in and the
    /// document spells a word the way the reader typed it.
    #[test]
    fn claiming_is_matched_case_insensitively() {
        let claimed = claimed(&["крейт"]);
        assert!(word_is_claimed(
            "Крейт",
            &(SourceOffset(0)..SourceOffset(10)),
            &claimed
        ));
    }

    /// A range the source no longer covers is left alone rather than guessed at.
    #[test]
    fn a_range_outside_the_source_is_not_claimed() {
        let claimed = claimed(&["smaple"]);
        assert!(!word_is_claimed(
            "ab",
            &(SourceOffset(0)..SourceOffset(40)),
            &claimed
        ));
    }

    #[test]
    fn an_empty_dictionary_claims_nothing() {
        assert!(!word_is_claimed(
            "smaple",
            &(SourceOffset(0)..SourceOffset(6)),
            &BTreeSet::new()
        ));
    }

    #[test]
    fn the_menu_cache_keys_a_word_by_its_spelling_not_its_case() {
        let entries = vec![
            ("Smaple".to_owned(), vec!["sample".to_owned()]),
            ("smaple".to_owned(), vec!["sampled".to_owned()]),
            ("sentnce".to_owned(), Vec::new()),
        ];
        let normalized = normalize_suggestions(entries);
        assert_eq!(normalized.len(), 2);
        assert_eq!(normalized[0].0, "smaple");
        assert_eq!(&*normalized[0].1, ["sample".to_owned()]);
        // A word with no corrections is an entry, not an omission: the menu has to be able to tell
        // "there is nothing to offer" from "nobody has asked yet".
        assert_eq!(normalized[1].0, "sentnce");
        assert!(normalized[1].1.is_empty());
    }
}
