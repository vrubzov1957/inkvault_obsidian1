use async_channel::{Receiver, Sender};
use inkvault_core::{DocumentId, Revision, SourceOffset};
use inkvault_search_index::SearchOptions;
use regex::RegexBuilder;
use std::{ops::Range, sync::Arc, thread};

const MAX_EDITOR_SEARCH_MATCHES: usize = 20_000;

#[derive(Clone, Debug)]
pub struct SearchHighlightRequest {
    pub generation: u64,
    pub document_id: DocumentId,
    pub revision: Revision,
    pub query: String,
    pub options: SearchOptions,
    pub source: Arc<str>,
}

#[derive(Clone, Debug)]
pub struct SearchHighlightResult {
    pub generation: u64,
    pub document_id: DocumentId,
    pub revision: Revision,
    pub query: String,
    pub options: SearchOptions,
    pub ranges: Arc<[Range<SourceOffset>]>,
}

pub struct SearchHighlightWorker {
    pub requests: Sender<SearchHighlightRequest>,
    pub results: Receiver<SearchHighlightResult>,
}

impl SearchHighlightWorker {
    pub fn spawn(capacity: usize) -> Self {
        let (requests_tx, requests_rx) = async_channel::bounded(capacity.max(2));
        let (results_tx, results_rx) = async_channel::bounded(capacity.max(2));
        thread::Builder::new()
            .name("inkvault-editor-search-highlight".into())
            .spawn(move || worker_loop(requests_rx, results_tx))
            .expect("failed to start editor search highlighter");
        Self {
            requests: requests_tx,
            results: results_rx,
        }
    }
}

fn worker_loop(rx: Receiver<SearchHighlightRequest>, tx: Sender<SearchHighlightResult>) {
    while let Ok(mut request) = rx.recv_blocking() {
        while let Ok(newer) = rx.try_recv() {
            request = newer;
        }
        let ranges = find_matches_with_options(&request.source, &request.query, request.options);
        let result = SearchHighlightResult {
            generation: request.generation,
            document_id: request.document_id,
            revision: request.revision,
            query: request.query,
            options: request.options,
            ranges: ranges.into(),
        };
        let _ = tx.send_blocking(result);
    }
}

#[must_use]
pub fn find_matches_with_options(
    source: &str,
    query: &str,
    options: SearchOptions,
) -> Vec<Range<SourceOffset>> {
    let mut ranges = Vec::new();
    if options.regex {
        let Ok(regex) = RegexBuilder::new(query)
            .case_insensitive(!options.case_sensitive)
            .unicode(true)
            .build()
        else {
            return ranges;
        };
        for found in regex.find_iter(source) {
            if !options.whole_word
                || (!word_char_before(source, found.start())
                    && !word_char_after(source, found.end()))
            {
                ranges.push(SourceOffset(found.start())..SourceOffset(found.end()));
                if ranges.len() >= MAX_EDITOR_SEARCH_MATCHES {
                    break;
                }
            }
        }
    } else {
        for term in query.split_whitespace().filter(|term| !term.is_empty()) {
            let Ok(regex) = RegexBuilder::new(&regex::escape(term))
                .case_insensitive(!options.case_sensitive)
                .unicode(true)
                .build()
            else {
                continue;
            };
            for found in regex.find_iter(source) {
                if !options.whole_word
                    || (!word_char_before(source, found.start())
                        && !word_char_after(source, found.end()))
                {
                    ranges.push(SourceOffset(found.start())..SourceOffset(found.end()));
                    if ranges.len() >= MAX_EDITOR_SEARCH_MATCHES {
                        break;
                    }
                }
            }
            if ranges.len() >= MAX_EDITOR_SEARCH_MATCHES {
                break;
            }
        }
    }
    ranges.sort_by_key(|range| (range.start.0, range.end.0));
    let mut merged: Vec<Range<SourceOffset>> = Vec::with_capacity(ranges.len());
    for range in ranges {
        if let Some(previous) = merged.last_mut()
            && range.start.0 <= previous.end.0
        {
            previous.end.0 = previous.end.0.max(range.end.0);
        } else {
            merged.push(range);
        }
    }
    merged
}

fn word_char_before(source: &str, offset: usize) -> bool {
    source[..offset]
        .chars()
        .next_back()
        .is_some_and(is_search_word_char)
}

fn word_char_after(source: &str, offset: usize) -> bool {
    source[offset..]
        .chars()
        .next()
        .is_some_and(is_search_word_char)
}

fn is_search_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Editor highlighting without explicit options is the plain-text, case-insensitive,
    /// non-regex path, which is what every test below except the options test exercises.
    fn find_matches(source: &str, query: &str) -> Vec<Range<SourceOffset>> {
        find_matches_with_options(source, query, SearchOptions::default())
    }

    #[test]
    fn editor_search_matches_are_case_insensitive_and_utf8_safe() {
        let source = "Vault VAULT хранилище ХРАНИЛИЩЕ";
        let ranges = find_matches(source, "vault хранилище");
        assert_eq!(ranges.len(), 4);
        for range in ranges {
            assert!(source.is_char_boundary(range.start.0));
            assert!(source.is_char_boundary(range.end.0));
        }
    }

    #[test]
    fn overlapping_terms_merge() {
        let ranges = find_matches("vault", "vault ault");
        assert_eq!(ranges, vec![SourceOffset(0)..SourceOffset(5)]);
    }

    #[test]
    fn editor_highlights_honor_case_whole_word_and_regex() {
        let options = SearchOptions {
            regex: true,
            case_sensitive: true,
            whole_word: true,
            smart_match: false,
            phrase: false,
        };
        let ranges = find_matches_with_options("Варса варса Варсавия XВарса", "Варса", options);
        assert_eq!(ranges, vec![SourceOffset(0)..SourceOffset("Варса".len())]);
    }
}
