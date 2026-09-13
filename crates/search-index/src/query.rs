use crate::error::{SearchError, SearchResult};
use regex::RegexBuilder;

const QUERY_LIMIT_BYTES: usize = 512;
const PREFIX_MIN_CHARS: usize = 3;

fn quoted_literal(term: &str) -> String {
    format!("\"{}\"", term.replace('"', "\"\""))
}

/// Builds a literal-safe FTS5 query. User text never becomes FTS syntax. The only generated
/// operator beyond AND/OR is a final-token prefix branch. Iteration 41 deliberately permits that
/// branch in `body` as well as navigation fields so incremental Cyrillic/Latin typing can find
/// longer body tokens without falling back to a foreground vault scan.
pub fn literal_fts_query(input: &str) -> SearchResult<Option<String>> {
    literal_fts_query_with_options(input, false)
}

pub fn literal_fts_query_with_options(
    input: &str,
    whole_word: bool,
) -> SearchResult<Option<String>> {
    if input.len() > QUERY_LIMIT_BYTES {
        return Err(SearchError::QueryTooLong);
    }
    let terms = terms(input);
    if terms.is_empty() {
        return Ok(None);
    }

    let last = terms.len() - 1;
    let mut clauses = Vec::with_capacity(terms.len());
    for (index, term) in terms.into_iter().enumerate() {
        let exact = quoted_literal(&term);
        if !whole_word && index == last && term.chars().count() >= PREFIX_MIN_CHARS {
            // The star is host-generated outside the quoted token. Any user-provided star remains
            // inside the escaped literal and therefore cannot turn into an operator. No FTS prefix
            // schema is required for correctness; benchmarks decide whether one is ever justified.
            let prefix = format!("{}*", quoted_literal(&term));
            clauses.push(format!("({exact} OR {prefix})"));
        } else {
            clauses.push(exact);
        }
    }
    Ok(Some(clauses.join(" AND ")))
}

#[must_use]
pub fn terms(input: &str) -> Vec<String> {
    input
        .split_whitespace()
        .filter(|part| !part.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

#[must_use]
pub fn locate_current_match(
    source: &str,
    search_terms: &[String],
) -> Option<std::ops::Range<usize>> {
    if let Some(range) = search_terms
        .iter()
        .filter_map(|term| source.find(term).map(|start| start..start + term.len()))
        .min_by_key(|range| range.start)
    {
        return Some(range);
    }

    search_terms
        .iter()
        .filter_map(|term| {
            let regex = RegexBuilder::new(&regex::escape(term))
                .case_insensitive(true)
                .build()
                .ok()?;
            regex.find(source).map(|found| found.start()..found.end())
        })
        .min_by_key(|range| range.start)
}
