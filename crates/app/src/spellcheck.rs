use async_channel::{Receiver, Sender};
use inkvault_core::{
    DocumentId, Revision, SourceOffset,
    spelling::{MAX_SUGGESTIONS, SCAN_MAX_RANGES},
};
use std::{
    collections::{BTreeSet, HashMap},
    ops::Range,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

/// The quiet period the *first* pass of a burst no longer waits for.
///
/// Iteration 81 debounced before every pass: `recv` → sleep 180 ms → scan. That put 180 ms in front
/// of the answer the reader was waiting for, on every burst, forever. The debounce is now a
/// **coalescer**: the first request of a burst is scanned at once, and requests that arrive while a
/// pass is running are folded into the next pass. This is the floor between two passes, not a delay
/// in front of the first one (iteration 82, item D).
const MIN_PASS_INTERVAL: Duration = Duration::from_millis(140);
/// A document smaller than this is not worth a window: the bookkeeping costs more than the scan.
const INCREMENTAL_MIN_BYTES: usize = 4 * 1024;
/// A changed span larger than this share of the document is scanned whole.
const INCREMENTAL_MAX_SHARE: f32 = 0.5;
/// How far the scanned window reaches beyond the changed word, in bytes. Enough to keep a language
/// run and its neighbouring words intact, small enough that the window stays a fraction of a note.
const WINDOW_MARGIN_BYTES: usize = 96;
// `MAX_MISSPELLINGS` and `MAX_SUGGESTIONS` used to be private constants here, each duplicating one
// in `inkvault_core::spelling::policy` — the file whose own first paragraph says a second copy is
// how two decisions drift apart (iteration 87, item 10). They are imported now: `SCAN_MAX_RANGES`
// and `MAX_SUGGESTIONS`.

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
    /// The exact source this answer describes.
    ///
    /// The ranges are byte offsets into *this* string, and the buffer may have moved on by the time
    /// the answer lands. Carrying the text is what lets the receiver rebase the answer onto the
    /// current buffer instead of discarding it (iteration 82, item D): a pass is allowed to be one
    /// keystroke behind, it is not allowed to be silently worthless.
    pub source: Arc<str>,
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
    run_worker(&rx, &tx);
    // The platform backend may own a long-lived helper process — Windows' Spell Checking API is
    // reached through one host, not one process per pass. The worker thread is what owns it, so it
    // is what releases it; on macOS and Linux this is a no-op.
    platform_spellcheck_shutdown();
}

fn run_worker(rx: &Receiver<SpellcheckRequest>, tx: &Sender<SpellcheckResult>) {
    let mut memory = SpellcheckMemory::default();
    // The first request is awaited before the loop starts, so the loop body is one pass plus the
    // wait for the next request — a single loop rather than a `while let` wrapping a `loop`, which
    // is the same program written in a shape that reads as if the outer loop could iterate twice.
    let Ok(mut request) = rx.recv_blocking() else {
        return;
    };
    loop {
        let started = Instant::now();
        let result = memory.scan(&request);
        let _ = tx.send_blocking(result);
        // Coalesce rather than debounce: block until the next request exists, fold everything
        // that queued behind it into the newest one, and enforce a floor between two passes so
        // a held key cannot spawn one `osascript` per character. The reader's first keystroke
        // after a pause is therefore scanned immediately, which is the whole of item D's
        // "fast at the start" half — and the floor plus the newest-wins fold is the "gets
        // slower as typing continues" half.
        let Ok(next) = rx.recv_blocking() else {
            return;
        };
        request = next;
        while let Ok(newer) = rx.try_recv() {
            request = newer;
        }
        let elapsed = started.elapsed();
        if elapsed < MIN_PASS_INTERVAL {
            thread::sleep(MIN_PASS_INTERVAL - elapsed);
        }
    }
}

/// The two halves a pass produces and a merge has to splice together: the flagged ranges, and the
/// corrections for each flagged word. One alias because they always travel as a pair, and the
/// signature they make written out is four levels of nesting at every call site.
type ScannedWords = (Vec<Range<SourceOffset>>, Vec<(String, Arc<[String]>)>);

/// What the worker remembers between passes, so a pass can scan the edit instead of the note.
///
/// The memory is one document's last answer, not a cache of many: the reader types in one note, and
/// a map of every note ever checked would grow without a bound the report never asked for. A pass
/// for another document replaces it.
#[derive(Default)]
struct SpellcheckMemory {
    document_id: Option<DocumentId>,
    source: Option<Arc<str>>,
    ranges: Vec<Range<SourceOffset>>,
    suggestions: Vec<(String, Arc<[String]>)>,
}

/// A byte span of the text a pass is about to scan.
///
/// Its own type, because a window and the ranges a previous pass remembered are coordinates in
/// **different texts**. A deletion makes the same position differ by the edit's length, so comparing
/// one against the other silently classifies a range the edit moved as a range it never touched —
/// and a range shifted by a length that does not match the characters around it lands in the middle
/// of a UTF-8 character, which is a panic inside the platform text system rather than a wrong
/// underline. `before` is the only way to reach the other space, and it is explicit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ScanWindow {
    start: usize,
    end: usize,
}

impl ScanWindow {
    fn as_range(self) -> Range<usize> {
        self.start..self.end
    }

    /// The same window in the coordinates of the text the previous pass remembered.
    ///
    /// `start` needs no conversion: it is always inside the common prefix (widening only moves it
    /// left), and that prefix is byte-identical in both texts. `end` is not — it lies in the common
    /// suffix or in the text the edit created, so it has to travel back by the edit's own length
    /// change.
    fn before(self, delta: isize) -> Range<usize> {
        self.start..(self.end as isize - delta).max(0) as usize
    }
}

impl SpellcheckMemory {
    fn scan(&mut self, request: &SpellcheckRequest) -> SpellcheckResult {
        let window = self.changed_window(&request.source);
        let (text, base) = match &window {
            Some(window) => (&request.source[window.as_range()], window.start),
            None => (&request.source[..], 0),
        };
        let outcome = platform_spellcheck(text);
        let (ranges, suggestions, error) = match outcome {
            Ok(scan) => {
                let scanned = scan
                    .ranges
                    .into_iter()
                    .take(SCAN_MAX_RANGES)
                    .filter_map(|range| utf16_range_to_source(text, range))
                    .map(|range| {
                        SourceOffset(range.start.0 + base)..SourceOffset(range.end.0 + base)
                    })
                    .filter(|range| !word_is_claimed(&request.source, range, &request.claimed))
                    .collect::<Vec<_>>();
                let scanned_suggestions = normalize_suggestions(scan.suggestions);
                let (ranges, suggestions) = match window {
                    Some(window) => {
                        self.merge(window, scanned, scanned_suggestions, &request.source)
                    }
                    None => (scanned, scanned_suggestions),
                };
                (ranges, suggestions, None)
            }
            Err(error) => (Vec::new(), Vec::new(), Some(error)),
        };
        if error.is_none() {
            self.document_id = Some(request.document_id);
            self.source = Some(request.source.clone());
            self.ranges = ranges.clone();
            self.suggestions = suggestions.clone();
        }
        SpellcheckResult {
            document_id: request.document_id,
            revision: request.revision,
            source: request.source.clone(),
            ranges: ranges.into(),
            suggestions: suggestions.into(),
            error,
        }
    }

    /// The byte span a pass has to re-scan, or `None` when the whole document should be scanned.
    ///
    /// The span is the difference between the remembered text and the new one — common prefix and
    /// common suffix — widened by [`WINDOW_MARGIN_BYTES`] and then **out to word boundaries**, in
    /// that order, because a window that cuts a word in half asks the checker about a word that does
    /// not exist.
    ///
    /// The order is the whole point and iteration 86 got it wrong the other way round: expanding to
    /// a word boundary first and subtracting the margin afterwards undoes the expansion, because the
    /// margin lands inside whatever word sits 96 bytes before the edit. The checker then judges that
    /// fragment — `Подсветка` arrives as `етка`, `Механизме` as `ханизме` — and reports it as a
    /// misspelling of a word the reader never typed. That is the reader's report of a red wave on
    /// "part of a word, ten words back, seemingly at random": the cut moves with every keystroke and
    /// only the fragments that are not themselves words are flagged.
    ///
    /// Widening is what keeps the *language-run* logic honest too: a run is a stretch of one script,
    /// and a window that starts inside a Cyrillic word would present a truncated token to a Latin
    /// dictionary.
    ///
    /// `None` is the honest answer for everything the shortcut cannot improve: no memory, another
    /// document, a small note, an unchanged text, or an edit so large that scanning it whole is
    /// cheaper than rebasing around it.
    fn changed_window(&self, new: &str) -> Option<ScanWindow> {
        let old = self.source.as_deref()?;
        if self.document_id.is_none() || old == new || new.len() < INCREMENTAL_MIN_BYTES {
            return None;
        }
        let (prefix, suffix) = common_affixes(old, new);
        let mut start = expand_left_to_word(new, prefix).saturating_sub(WINDOW_MARGIN_BYTES);
        let mut end = expand_right_to_word(new, new.len() - suffix)
            .saturating_add(WINDOW_MARGIN_BYTES)
            .min(new.len());
        // The margin is a byte count, so it can land inside a character. Step to the nearest
        // boundary *before* asking for a word boundary, because `expand_*_to_word` slices the text
        // at that index and a non-boundary index is a panic rather than a wrong answer.
        while start > 0 && !new.is_char_boundary(start) {
            start -= 1;
        }
        while end < new.len() && !new.is_char_boundary(end) {
            end += 1;
        }
        // And now the invariant the doc comment above states: the window begins and ends where a
        // word begins and ends, so every token the checker sees is a token of the note.
        start = expand_left_to_word(new, start);
        end = expand_right_to_word(new, end);
        if end <= start {
            return None;
        }
        if (end - start) as f32 > new.len() as f32 * INCREMENTAL_MAX_SHARE {
            return None;
        }
        Some(ScanWindow { start, end })
    }

    /// Fold a window's answer into the remembered one.
    ///
    /// Three regions, and each has exactly one rule: ranges entirely before the window are
    /// untouched, ranges entirely after it move by the window's length change, and ranges that
    /// touch it are dropped because the new scan is their authority. Dropping is not a guess — a
    /// range that straddles the edit has a start or an end the edit may have moved, and the new
    /// scan has just answered for that region.
    ///
    /// The three rules are stated against the **remembered** text's coordinates. The window arrives
    /// in the new text's, so it is converted once, up front. Iteration 82 compared the two spaces
    /// directly; with a deletion the window's end then sat `delta` bytes behind the position it
    /// described, ranges that the window had just re-scanned were shifted instead of dropped, and a
    /// one-byte deletion in front of Cyrillic text moved every later range into the middle of a
    /// character — the panic reported as "deleting text closes the app".
    fn merge(
        &self,
        window: ScanWindow,
        scanned: Vec<Range<SourceOffset>>,
        scanned_suggestions: Vec<(String, Arc<[String]>)>,
        new_source: &str,
    ) -> ScannedWords {
        let old_len = self
            .source
            .as_ref()
            .map_or(new_source.len(), |text| text.len());
        let delta = new_source.len() as isize - old_len as isize;
        let window = window.before(delta);
        let mut merged = Vec::with_capacity(self.ranges.len() + scanned.len());
        for range in &self.ranges {
            if range.end.0 <= window.start {
                merged.push(range.clone());
            } else if range.start.0 >= window.end {
                let start = (range.start.0 as isize + delta).max(0) as usize;
                let end = (range.end.0 as isize + delta).max(0) as usize;
                // The shift is arithmetic on byte offsets, so it is the one place where a wrong
                // `delta` can produce a range the text cannot express. A range that does not land
                // on character boundaries is not a misspelling of anything: drop it rather than
                // hand it to a renderer that will slice a string with it.
                if start < end
                    && end <= new_source.len()
                    && new_source.is_char_boundary(start)
                    && new_source.is_char_boundary(end)
                {
                    merged.push(SourceOffset(start)..SourceOffset(end));
                }
            }
        }
        merged.extend(scanned);
        merged.sort_by_key(|range| range.start.0);
        merged.dedup();

        let mut suggestions: HashMap<String, Arc<[String]>> = self
            .suggestions
            .iter()
            .map(|(word, list)| (word.clone(), list.clone()))
            .collect();
        for (word, list) in scanned_suggestions {
            suggestions.insert(word, list);
        }
        // Only the words the merged ranges still name keep a correction list: a list whose range
        // the edit consumed describes a word the menu can no longer be opened on, and leaving it
        // behind would grow the cache with entries nothing can reach.
        let mut ordered = Vec::with_capacity(merged.len());
        let mut seen = BTreeSet::new();
        for range in &merged {
            let Some(word) = new_source.get(range.start.0..range.end.0) else {
                continue;
            };
            let key = word.to_lowercase();
            if !seen.insert(key.clone()) {
                continue;
            }
            if let Some(list) = suggestions.remove(&key) {
                ordered.push((key, list));
            }
        }
        (merged, ordered)
    }
}

/// The common prefix and suffix of two strings, in bytes, on character boundaries.
///
/// Public so the receiver of a pass can rebase an answer it can no longer apply verbatim onto the
/// buffer that replaced it; the diff must be the *same* diff on both sides, or the two would
/// disagree about which ranges survived.
pub fn common_affixes_for_rebase(old: &str, new: &str) -> (usize, usize) {
    common_affixes(old, new)
}

fn common_affixes(old: &str, new: &str) -> (usize, usize) {
    let old_bytes = old.as_bytes();
    let new_bytes = new.as_bytes();
    let mut prefix = 0;
    while prefix < old_bytes.len()
        && prefix < new_bytes.len()
        && old_bytes[prefix] == new_bytes[prefix]
    {
        prefix += 1;
    }
    while prefix > 0 && (!old.is_char_boundary(prefix) || !new.is_char_boundary(prefix)) {
        prefix -= 1;
    }
    let room = old_bytes.len().min(new_bytes.len()).saturating_sub(prefix);
    let mut suffix = 0;
    while suffix < room
        && old_bytes[old_bytes.len() - 1 - suffix] == new_bytes[new_bytes.len() - 1 - suffix]
    {
        suffix += 1;
    }
    while suffix > 0
        && (!old.is_char_boundary(old.len() - suffix) || !new.is_char_boundary(new.len() - suffix))
    {
        suffix -= 1;
    }
    (prefix, suffix)
}

fn expand_left_to_word(text: &str, mut index: usize) -> usize {
    while index > 0 {
        let Some(ch) = text[..index].chars().next_back() else {
            break;
        };
        if !is_word_char(ch) {
            break;
        }
        index -= ch.len_utf8();
    }
    index
}

fn expand_right_to_word(text: &str, mut index: usize) -> usize {
    while index < text.len() {
        let Some(ch) = text[index..].chars().next() else {
            break;
        };
        if !is_word_char(ch) {
            break;
        }
        index += ch.len_utf8();
    }
    index
}

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '\'' || ch == '’' || ch == '-'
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

/// Release whatever the platform backend keeps alive between passes.
///
/// Only Windows has a resource here: its backend is one hosted PowerShell process, and the worker
/// thread is its owner. macOS checks in-process (`NSSpellChecker`) and the other platforms have no
/// backend at all, so both answer nothing.
#[cfg(target_os = "windows")]
fn platform_spellcheck_shutdown() {
    crate::platform::windows::shutdown_spellcheck_host();
}

#[cfg(not(target_os = "windows"))]
fn platform_spellcheck_shutdown() {}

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

    /// A range the re-scan window already answered for is dropped, never shifted.
    ///
    /// This is the panic: `merge` used to compare the window — coordinates of the text *after* the
    /// edit — with ranges in the text *before* it. After a one-byte deletion the window's end sat
    /// one byte behind the position it described, so a range at old offset 11 looked like it began
    /// after a window that ended at old offset 12. It was shifted to 10, and in the new text offset
    /// 10 is inside the second `н`. That run length reached GPUI's `layout_line`, which slices the
    /// line with it and aborts the process.
    #[test]
    fn a_range_the_window_rescanned_is_dropped_not_shifted() {
        let old = format!("ab{}", "н".repeat(10));
        let new = format!("b{}", "н".repeat(10));
        assert_eq!((old.len(), new.len()), (22, 21));
        assert!(
            !new.is_char_boundary(10),
            "the shifted start would split 'н'"
        );

        let memory = SpellcheckMemory {
            document_id: None,
            source: Some(Arc::from(old.as_str())),
            ranges: vec![SourceOffset(11)..SourceOffset(13)],
            suggestions: Vec::new(),
        };
        let (merged, _) = memory.merge(
            ScanWindow { start: 0, end: 10 },
            Vec::new(),
            Vec::new(),
            &new,
        );
        assert!(
            merged.is_empty(),
            "a range inside the re-scanned window must be dropped: {merged:?}"
        );
    }

    /// A range the window did not touch still moves by the edit's length, and lands exactly.
    #[test]
    fn a_range_after_the_window_moves_by_the_edit_length() {
        let old = format!("ab{}", "н".repeat(10));
        let new = format!("b{}", "н".repeat(10));

        let memory = SpellcheckMemory {
            document_id: None,
            source: Some(Arc::from(old.as_str())),
            ranges: vec![SourceOffset(20)..SourceOffset(22)],
            suggestions: Vec::new(),
        };
        let (merged, _) = memory.merge(
            ScanWindow { start: 0, end: 10 },
            Vec::new(),
            Vec::new(),
            &new,
        );
        assert_eq!(merged, vec![SourceOffset(19)..SourceOffset(21)]);
        assert_eq!(new.get(19..21), Some("н"));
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

#[cfg(test)]
mod incremental_tests {
    use super::*;

    fn memory(source: &str, ranges: Vec<Range<SourceOffset>>) -> SpellcheckMemory {
        SpellcheckMemory {
            document_id: Some(DocumentId(1)),
            source: Some(Arc::from(source)),
            ranges,
            suggestions: Vec::new(),
        }
    }

    /// The window is the edit, not the note: it has to contain the changed word and be a fraction
    /// of the document. A window that covered the whole note would make every pass a full pass,
    /// which is the defect the shortcut exists to remove.
    #[test]
    fn the_scan_window_is_the_edited_word_and_not_the_document() {
        let old = format!(
            "{}\n\nThe quick brown fox jumps over the lazy dog.\n\n{}",
            "Lorum ipsum dolor sit amet. ".repeat(200),
            "Consectetur adipiscing elit. ".repeat(200)
        );
        let new = old.replace("brown", "browne");
        let memory = memory(&old, Vec::new());
        let window = memory
            .changed_window(&new)
            .expect("a one-word edit in a long note must be scannable as a window");
        assert!(
            new[window.as_range()].contains("browne"),
            "{:?}",
            &new[window.as_range()]
        );
        assert!(
            window.as_range().len() * 4 < new.len(),
            "the window is {} of {} bytes",
            window.as_range().len(),
            new.len()
        );
    }

    /// A word the window does not touch keeps its range; a word after the edit moves by the edit's
    /// length change; and a range inside the window is answered by the new scan alone.
    #[test]
    fn a_window_pass_keeps_the_ranges_outside_it_and_shifts_the_ones_after_it() {
        let old = "smaple one two three four sentnce";
        let new = "smaple one two three fours sentnce"; // one byte longer before `sentnce`
        // `smaple` 0..6, `four` 21..25, `sentnce` 26..33 in the old text.
        let before = SourceOffset(0)..SourceOffset(6);
        let after = SourceOffset(26)..SourceOffset(33);
        let memory = memory(old, vec![before.clone(), after.clone()]);
        // The window is the edited word `fours`, in the **new** text's coordinates. It ends where
        // `sentnce` begins in the old text, so `after` is not inside it and must survive by moving.
        let window = ScanWindow { start: 21, end: 27 };
        let scanned = vec![SourceOffset(21)..SourceOffset(26)];
        let (ranges, _) = memory.merge(window, scanned.clone(), Vec::new(), new);
        assert_eq!(
            ranges,
            vec![
                before,
                scanned[0].clone(),
                SourceOffset(27)..SourceOffset(34)
            ]
        );
    }

    /// The diff is the same diff on both sides. A range the edit overlaps is dropped rather than
    /// moved, because the edit may have split the word the range named.
    #[test]
    fn a_range_the_edit_touches_is_dropped_instead_of_moved() {
        let old = "hello wrold and more";
        let new = "hello world and more";
        let ranges = vec![
            SourceOffset(0)..SourceOffset(5),
            SourceOffset(6)..SourceOffset(11),
            SourceOffset(12)..SourceOffset(15),
        ];
        let rebased = crate::ui::window::rebase_ranges_for_tests(old, new, &ranges);
        assert_eq!(
            rebased,
            vec![
                SourceOffset(0)..SourceOffset(5),
                SourceOffset(12)..SourceOffset(15)
            ]
        );
    }

    #[test]
    fn an_unchanged_text_rebases_to_itself() {
        let ranges = vec![SourceOffset(1)..SourceOffset(4)];
        assert_eq!(
            crate::ui::window::rebase_ranges_for_tests("abcd", "abcd", &ranges),
            ranges
        );
    }
}

#[cfg(test)]
mod window_boundary_tests {
    use super::*;

    /// A long note in the reader's own language and vocabulary: the fragments they reported
    /// (`етка`, `ханизме`, `прос`, `ть`) are exactly the suffixes a mid-word cut produces.
    fn note() -> String {
        "Подсветка механизме буллета кружок вопрос рандомно добавляет подсветку текста можно \
         зашить протягивает подсвечивает, и ещё немного связного текста для длины. "
            .repeat(30)
    }

    /// Not *inside* a word: an index with a word character on both sides is the middle of a token,
    /// which is the only thing the checker must never be handed.
    fn is_word_edge(text: &str, index: usize) -> bool {
        let before = text[..index].chars().next_back();
        let after = text[index..].chars().next();
        !(before.is_some_and(is_word_char) && after.is_some_and(is_word_char))
    }

    fn memory(source: &str, ranges: Vec<Range<SourceOffset>>) -> SpellcheckMemory {
        SpellcheckMemory {
            document_id: Some(DocumentId(1)),
            source: Some(Arc::from(source)),
            ranges,
            suggestions: Vec::new(),
        }
    }

    /// The window is the only thing that decides which tokens the checker ever sees, so its two
    /// edges have to be word edges. Iteration 86 measured the opposite: a space inserted at the
    /// midpoint of a 13 141-byte note produced a window starting inside `Подсветка`, and the
    /// checker was handed `ветку`.
    #[test]
    fn an_incremental_window_starts_and_ends_on_word_boundaries() {
        let old = note();
        let mut checked = 0;
        for position in (0..old.len()).step_by(11) {
            if !old.is_char_boundary(position) {
                continue;
            }
            let mut new = old.clone();
            new.insert(position, ' ');
            let memory = memory(&old, Vec::new());
            let Some(window) = memory.changed_window(&new) else {
                continue;
            };
            assert!(
                is_word_edge(&new, window.start),
                "window starts inside a word at {position}: {:?}|{:?}",
                &new[window.start.saturating_sub(8)..window.start],
                &new[window.start..new.ceil_char_boundary((window.start + 8).min(new.len()))]
            );
            assert!(
                is_word_edge(&new, window.end),
                "window ends inside a word at {position}: {:?} | {:?} ({}..{})",
                &new[window.end.saturating_sub(8)..window.end],
                &new[window.end..new.ceil_char_boundary((window.end + 8).min(new.len()))],
                window.start,
                window.end
            );
            checked += 1;
        }
        assert!(
            checked > 100,
            "the probe must actually exercise windows: {checked}"
        );
    }

    /// The same invariant one level up, through the real checker: no range the app can hold is a
    /// fragment of a word. Before the fix this fails on the first edit whose 96-byte margin lands
    /// inside a word whose suffix is not itself a word.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_window_pass_never_reports_a_fragment_of_a_word() {
        let old = note();
        let mut fragments = Vec::new();
        for position in (600..old.len() - 600).step_by(97) {
            if !old.is_char_boundary(position) {
                continue;
            }
            let mut new = old.clone();
            new.insert(position, ' ');
            let mut memory = memory(&old, Vec::new());
            let result = memory.scan(&SpellcheckRequest {
                document_id: DocumentId(1),
                revision: Revision(2),
                source: Arc::from(new.as_str()),
                claimed: Arc::new(BTreeSet::new()),
            });
            for range in result.ranges.iter() {
                let text = &new[range.start.0..range.end.0];
                if !is_word_edge(&new, range.start.0) || !is_word_edge(&new, range.end.0) {
                    fragments.push((position, text.to_owned()));
                }
            }
        }
        assert!(
            fragments.is_empty(),
            "fragments of words were judged: {fragments:?}"
        );
    }
}
