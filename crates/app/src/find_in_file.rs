use crate::models::FindOptions;
use async_channel::{Receiver, Sender};
use inkvault_core::{DocumentId, Revision, SourceOffset};
use regex::RegexBuilder;
use std::{ops::Range, sync::Arc, thread};

const MAX_FIND_MATCHES: usize = 20_000;

#[derive(Clone, Debug)]
pub struct FindRequest {
    pub generation: u64,
    pub document_id: DocumentId,
    pub revision: Revision,
    pub query: String,
    pub options: FindOptions,
    pub source: Arc<str>,
}

#[derive(Clone, Debug)]
pub struct FindResult {
    pub generation: u64,
    pub document_id: DocumentId,
    pub revision: Revision,
    pub query: String,
    pub options: FindOptions,
    pub ranges: Arc<[Range<SourceOffset>]>,
    pub error: Option<String>,
}

pub struct FindWorker {
    pub requests: Sender<FindRequest>,
    pub results: Receiver<FindResult>,
}

impl FindWorker {
    #[must_use]
    pub fn spawn(capacity: usize) -> Self {
        let (requests_tx, requests_rx) = async_channel::bounded(capacity.max(2));
        let (results_tx, results_rx) = async_channel::bounded(capacity.max(2));
        thread::Builder::new()
            .name("inkvault-find-in-file".into())
            .spawn(move || worker_loop(requests_rx, results_tx))
            .expect("failed to start find-in-file worker");
        Self {
            requests: requests_tx,
            results: results_rx,
        }
    }
}

fn worker_loop(rx: Receiver<FindRequest>, tx: Sender<FindResult>) {
    while let Ok(mut request) = rx.recv_blocking() {
        while let Ok(newer) = rx.try_recv() {
            request = newer;
        }
        let (ranges, error) = match find_matches(&request.source, &request.query, request.options) {
            Ok(ranges) => (ranges.into(), None),
            Err(error) => (Arc::from([]), Some(error)),
        };
        let result = FindResult {
            generation: request.generation,
            document_id: request.document_id,
            revision: request.revision,
            query: request.query,
            options: request.options,
            ranges,
            error,
        };
        let _ = tx.send_blocking(result);
    }
}

pub fn find_matches(
    source: &str,
    query: &str,
    options: FindOptions,
) -> Result<Vec<Range<SourceOffset>>, String> {
    if query.is_empty() {
        return Ok(Vec::new());
    }
    let pattern = if options.regex {
        query.to_owned()
    } else {
        regex::escape(query)
    };
    let regex = RegexBuilder::new(&pattern)
        .case_insensitive(!options.case_sensitive)
        .build()
        .map_err(|error| error.to_string())?;

    let mut ranges = Vec::new();
    for found in regex.find_iter(source) {
        // Zero-length regex matches cannot be highlighted or navigated meaningfully.
        if found.start() == found.end() {
            continue;
        }
        if options.whole_word && !has_word_boundaries(source, found.start(), found.end()) {
            continue;
        }
        ranges.push(SourceOffset(found.start())..SourceOffset(found.end()));
        if ranges.len() >= MAX_FIND_MATCHES {
            break;
        }
    }
    Ok(ranges)
}

fn has_word_boundaries(source: &str, start: usize, end: usize) -> bool {
    let before = source[..start].chars().next_back();
    let after = source[end..].chars().next();
    !before.is_some_and(is_word_char) && !after.is_some_and(is_word_char)
}

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literal_find_honors_case_and_whole_word() {
        let source = "Vault vault vaults хранилище_1 хранилище";
        let options = FindOptions {
            case_sensitive: true,
            whole_word: true,
            regex: false,
        };
        assert_eq!(find_matches(source, "vault", options).unwrap().len(), 1);
        assert_eq!(find_matches(source, "хранилище", options).unwrap().len(), 1);
    }

    #[test]
    fn regex_find_reports_invalid_patterns_and_skips_zero_length_matches() {
        assert!(
            find_matches(
                "abc",
                "(",
                FindOptions {
                    regex: true,
                    ..Default::default()
                }
            )
            .is_err()
        );
        let ranges = find_matches(
            "abc",
            "^|$",
            FindOptions {
                regex: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(ranges.is_empty());
    }
}
