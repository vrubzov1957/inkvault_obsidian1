use async_channel::{Receiver, Sender};
use inkvault_core::{DocumentId, Revision, SourceOffset};
use regex::RegexBuilder;
use std::{ops::Range, sync::Arc, thread};

const MAX_EDITOR_SEARCH_MATCHES: usize = 20_000;

#[derive(Clone, Debug)]
pub struct SearchHighlightRequest {
    pub generation: u64,
    pub document_id: DocumentId,
    pub revision: Revision,
    pub query: String,
    pub source: Arc<str>,
}

#[derive(Clone, Debug)]
pub struct SearchHighlightResult {
    pub generation: u64,
    pub document_id: DocumentId,
    pub revision: Revision,
    pub query: String,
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
        let ranges = find_matches(&request.source, &request.query);
        let result = SearchHighlightResult {
            generation: request.generation,
            document_id: request.document_id,
            revision: request.revision,
            query: request.query,
            ranges: ranges.into(),
        };
        let _ = tx.send_blocking(result);
    }
}

pub fn find_matches(source: &str, query: &str) -> Vec<Range<SourceOffset>> {
    let mut ranges = Vec::new();
    for term in query.split_whitespace().filter(|term| !term.is_empty()) {
        let Ok(regex) = RegexBuilder::new(&regex::escape(term))
            .case_insensitive(true)
            .build()
        else {
            continue;
        };
        for found in regex.find_iter(source) {
            ranges.push(SourceOffset(found.start())..SourceOffset(found.end()));
            if ranges.len() >= MAX_EDITOR_SEARCH_MATCHES {
                break;
            }
        }
        if ranges.len() >= MAX_EDITOR_SEARCH_MATCHES {
            break;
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
