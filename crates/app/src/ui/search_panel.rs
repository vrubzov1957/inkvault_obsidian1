use regex::RegexBuilder;
use std::ops::Range;

pub const SEARCH_INPUT_HEIGHT: f32 = 40.0;
pub const SEARCH_RESULT_HEIGHT: f32 = 54.0;

#[must_use]
pub fn result_file_name(relative_path: &str) -> &str {
    relative_path.rsplit('/').next().unwrap_or(relative_path)
}

#[must_use]
pub fn single_line_snippet(snippet: &str) -> String {
    snippet.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[must_use]
pub fn snippet_highlights(snippet: &str, terms: &[String]) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    for term in terms.iter().filter(|term| !term.is_empty()) {
        let Ok(regex) = RegexBuilder::new(&regex::escape(term))
            .case_insensitive(true)
            .build()
        else {
            continue;
        };
        ranges.extend(regex.find_iter(snippet).map(|found| found.range()));
    }
    ranges.sort_by_key(|range| (range.start, range.end));
    let mut merged: Vec<Range<usize>> = Vec::with_capacity(ranges.len());
    for range in ranges {
        if let Some(previous) = merged.last_mut()
            && range.start <= previous.end
        {
            previous.end = previous.end.max(range.end);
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
    fn literal_terms_are_highlighted_case_insensitively() {
        let ranges = snippet_highlights(
            "Vault contains VAULT and v.au.lt",
            &["vault".into(), "v.au.lt".into()],
        );
        assert_eq!(
            ranges,
            vec![0..5, 15..20, 25..32]
        );
    }

    #[test]
    fn overlapping_search_terms_merge_into_non_overlapping_highlights() {
        let ranges = snippet_highlights("vault", &["vault".into(), "ault".into()]);
        assert_eq!(ranges, vec![0..5]);
    }

    #[test]
    fn cyrillic_highlights_are_utf8_byte_boundaries() {
        let snippet = "Настройка хранилища и файла";
        let ranges = snippet_highlights(snippet, &["хранилища".into(), "файла".into()]);

        assert_eq!(ranges.len(), 2);
        for range in &ranges {
            assert!(snippet.is_char_boundary(range.start));
            assert!(snippet.is_char_boundary(range.end));
        }
        assert_eq!(&snippet[ranges[0].clone()], "хранилища");
        assert_eq!(&snippet[ranges[1].clone()], "файла");
    }

    #[test]
    fn snippet_is_forced_to_one_visual_line() {
        assert_eq!(single_line_snippet("one\n  two\tthree"), "one two three");
    }

    #[test]
    fn file_name_is_the_first_search_row_line() {
        assert_eq!(result_file_name("docs/note.md"), "note.md");
    }
}
