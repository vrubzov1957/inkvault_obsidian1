use async_channel::{Receiver, Sender};
use inkvault_core::{DocumentId, Revision, SourceOffset};
use std::{ops::Range, sync::Arc, thread, time::Duration};

const SPELLCHECK_DEBOUNCE: Duration = Duration::from_millis(180);
const MAX_MISSPELLINGS: usize = 2_048;
const MAX_SUGGESTIONS: usize = 10;

#[derive(Clone, Debug)]
pub struct SpellcheckRequest {
    pub document_id: DocumentId,
    pub revision: Revision,
    pub source: Arc<str>,
}

#[derive(Clone, Debug)]
pub struct SpellcheckResult {
    pub document_id: DocumentId,
    pub revision: Revision,
    pub ranges: Arc<[Range<SourceOffset>]>,
    pub error: Option<String>,
}

#[derive(Clone, Debug)]
pub struct SpellSuggestionRequest {
    pub document_id: DocumentId,
    pub revision: Revision,
    pub range: Range<SourceOffset>,
    pub word: String,
}

#[derive(Clone, Debug)]
pub struct SpellSuggestionResult {
    pub document_id: DocumentId,
    pub revision: Revision,
    pub range: Range<SourceOffset>,
    pub word: String,
    pub suggestions: Arc<[String]>,
    pub error: Option<String>,
}

pub struct SpellcheckWorker {
    pub requests: Sender<SpellcheckRequest>,
    pub results: Receiver<SpellcheckResult>,
    pub suggestion_requests: Sender<SpellSuggestionRequest>,
    pub suggestion_results: Receiver<SpellSuggestionResult>,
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
        let (suggestion_request_tx, suggestion_request_rx) = async_channel::bounded(2);
        let (suggestion_result_tx, suggestion_result_rx) = async_channel::bounded(4);
        thread::Builder::new()
            .name("inkvault-spell-suggestions".into())
            .spawn(move || suggestion_worker_loop(suggestion_request_rx, suggestion_result_tx))
            .expect("failed to start spell suggestion worker");
        Self {
            requests: request_tx,
            results: result_rx,
            suggestion_requests: suggestion_request_tx,
            suggestion_results: suggestion_result_rx,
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
        let (ranges, error) = match outcome {
            Ok(utf16_ranges) => (
                utf16_ranges
                    .into_iter()
                    .take(MAX_MISSPELLINGS)
                    .filter_map(|range| utf16_range_to_source(&request.source, range))
                    .collect::<Vec<_>>()
                    .into(),
                None,
            ),
            Err(error) => (Arc::<[Range<SourceOffset>]>::from([]), Some(error)),
        };
        let _ = tx.send_blocking(SpellcheckResult {
            document_id: request.document_id,
            revision: request.revision,
            ranges,
            error,
        });
    }
}

fn suggestion_worker_loop(rx: Receiver<SpellSuggestionRequest>, tx: Sender<SpellSuggestionResult>) {
    while let Ok(mut request) = rx.recv_blocking() {
        // Suggestions are explicit/on-demand. Collapse repeated Alt+Enter presses to the newest
        // request, but do not impose the normal typing debounce.
        while let Ok(newer) = rx.try_recv() {
            request = newer;
        }
        let (suggestions, error) = match platform_spell_suggestions(&request.word) {
            Ok(values) => {
                let mut unique = Vec::<String>::new();
                for value in values {
                    let value = value.trim().to_owned();
                    if value.is_empty()
                        || value == request.word
                        || unique.iter().any(|existing| existing == &value)
                    {
                        continue;
                    }
                    unique.push(value);
                    if unique.len() >= MAX_SUGGESTIONS {
                        break;
                    }
                }
                (unique.into(), None)
            }
            Err(error) => (Arc::<[String]>::from([]), Some(error)),
        };
        let _ = tx.send_blocking(SpellSuggestionResult {
            document_id: request.document_id,
            revision: request.revision,
            range: request.range,
            word: request.word,
            suggestions,
            error,
        });
    }
}

#[cfg(target_os = "macos")]
fn platform_spell_suggestions(word: &str) -> Result<Vec<String>, String> {
    crate::platform::macos::spell_suggestions(word)
}

#[cfg(target_os = "windows")]
fn platform_spell_suggestions(word: &str) -> Result<Vec<String>, String> {
    crate::platform::windows::spell_suggestions(word)
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn platform_spell_suggestions(_word: &str) -> Result<Vec<String>, String> {
    Err("system spelling suggestions are available on macOS and Windows".into())
}

#[cfg(target_os = "macos")]
fn platform_spellcheck(source: &str) -> Result<Vec<Range<usize>>, String> {
    crate::platform::macos::spellcheck_utf16_ranges(source)
}

#[cfg(target_os = "windows")]
fn platform_spellcheck(source: &str) -> Result<Vec<Range<usize>>, String> {
    crate::platform::windows::spellcheck_utf16_ranges(source)
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn platform_spellcheck(_source: &str) -> Result<Vec<Range<usize>>, String> {
    Err("system spell checking is available on macOS and Windows".into())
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
}
