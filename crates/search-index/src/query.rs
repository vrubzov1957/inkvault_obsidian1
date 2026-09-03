use crate::error::{SearchError, SearchResult};
use regex::RegexBuilder;

pub fn literal_fts_query(input: &str) -> SearchResult<Option<String>> {
    if input.as_bytes().len() > 512 {
        return Err(SearchError::QueryTooLong);
    }
    let terms = terms(input);
    if terms.is_empty() {
        return Ok(None);
    }
    Ok(Some(
        terms
            .into_iter()
            .map(|term| format!("\"{}\"", term.replace('"', "\"\"")))
            .collect::<Vec<_>>()
            .join(" AND "),
    ))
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
        .filter_map(|term| {
            source
                .find(term)
                .map(|start| start..start + term.len())
        })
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
