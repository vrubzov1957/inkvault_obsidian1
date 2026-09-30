use regex::RegexBuilder;
use std::ops::Range;

pub const SEARCH_INPUT_HEIGHT: f32 = 40.0;
pub const SEARCH_RESULT_HEIGHT: f32 = 54.0;

/// Characters of context kept on each side of a hover preview's match.
pub const SEARCH_PREVIEW_CONTEXT_CHARS: usize = 200;

/// Lines of context kept on each side of a hover preview's match.
pub const SEARCH_PREVIEW_CONTEXT_LINES: usize = 5;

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

/// A wrapped excerpt of `body` centred on a search match, for the sidebar result tooltip.
///
/// Returns the excerpt and the highlight ranges *inside the excerpt*, or `None` when the match
/// cannot be located in the body at all.
///
/// Unlike [`single_line_snippet`] this keeps the document's own line structure: the tooltip wraps, so
/// the reader should see the passage as written rather than one flattened line. The allowance is
/// two-sided and counted in characters -- an explicit newline is one of them, which is what stops a
/// run of blank lines from eating the whole budget -- and it is capped by lines as well as by
/// characters, so one very long paragraph cannot fill the card.
#[must_use]
pub fn search_preview_excerpt(
    body: &str,
    terms: &[String],
    range_hint: Option<Range<usize>>,
) -> Option<(String, Vec<Range<usize>>)> {
    let matched = locate_preview_match(body, terms, range_hint)?;
    let start = context_start(body, matched.start);
    let end = context_end(body, matched.end);
    if start >= end {
        return None;
    }
    let prefix = if start > 0 { "…" } else { "" };
    let suffix = if end < body.len() { "…" } else { "" };
    let text = format!("{prefix}{}{suffix}", &body[start..end]);
    let highlights = snippet_highlights(&text, terms);
    Some((text, highlights))
}

/// Where in `body` the preview should be centred.
///
/// The indexed range is preferred because it is the occurrence the hit was actually ranked on, but
/// it is revalidated: the index can lag an edit, and a stale range would otherwise centre the
/// preview on whatever text has since moved into those bytes. Only when the hint is unusable is the
/// body re-scanned for the first occurrence of any term.
fn locate_preview_match(
    body: &str,
    terms: &[String],
    range_hint: Option<Range<usize>>,
) -> Option<Range<usize>> {
    if let Some(range) = range_hint
        && range.start < range.end
        && range.end <= body.len()
        && body.is_char_boundary(range.start)
        && body.is_char_boundary(range.end)
        && terms.iter().any(|term| {
            !term.is_empty() && body[range.clone()].to_lowercase() == term.to_lowercase()
        })
    {
        return Some(range);
    }
    let mut best: Option<Range<usize>> = None;
    for term in terms.iter().filter(|term| !term.is_empty()) {
        let Ok(regex) = RegexBuilder::new(&regex::escape(term))
            .case_insensitive(true)
            .build()
        else {
            continue;
        };
        let Some(found) = regex.find(body) else {
            continue;
        };
        let candidate = found.range();
        // Earliest occurrence wins; a tie goes to the longer term, which is the more specific one.
        best = match best {
            Some(current)
                if current.start < candidate.start
                    || (current.start == candidate.start
                        && current.end - current.start >= candidate.end - candidate.start) =>
            {
                Some(current)
            }
            _ => Some(candidate),
        };
    }
    best
}

/// Start of the preview window: at most [`SEARCH_PREVIEW_CONTEXT_CHARS`] characters and
/// [`SEARCH_PREVIEW_CONTEXT_LINES`] newlines before `match_start`.
fn context_start(body: &str, match_start: usize) -> usize {
    let mut chars = 0usize;
    let mut lines = 0usize;
    let mut start = match_start;
    let mut boundaries = body[..match_start].char_indices().rev();
    while chars < SEARCH_PREVIEW_CONTEXT_CHARS && lines < SEARCH_PREVIEW_CONTEXT_LINES {
        let Some((index, ch)) = boundaries.next() else {
            break;
        };
        chars += 1;
        if ch == '\n' {
            lines += 1;
        }
        start = index;
    }
    start
}

/// End of the preview window: the mirror of [`context_start`].
fn context_end(body: &str, match_end: usize) -> usize {
    let mut chars = 0usize;
    let mut lines = 0usize;
    let mut end = match_end;
    let mut boundaries = body[match_end..].char_indices();
    while chars < SEARCH_PREVIEW_CONTEXT_CHARS && lines < SEARCH_PREVIEW_CONTEXT_LINES {
        let Some((offset, ch)) = boundaries.next() else {
            break;
        };
        chars += 1;
        if ch == '\n' {
            lines += 1;
        }
        end = match_end + offset + ch.len_utf8();
    }
    end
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
        assert_eq!(ranges, vec![0..5, 15..20, 25..32]);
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

    #[test]
    fn preview_keeps_the_document_line_structure_instead_of_flattening_it() {
        let body = "intro\nsecond\n\nthe needle sits here\n\nfifth\nsixth\n";
        let (text, highlights) =
            search_preview_excerpt(body, &["needle".into()], None).expect("preview");

        assert!(
            text.contains('\n'),
            "the preview must not be flattened: {text:?}"
        );
        assert_eq!(&text[highlights[0].clone()], "needle");
        assert!(text.contains("the needle sits here"));
    }

    #[test]
    fn preview_centres_on_the_hint_and_reports_the_match_inside_it() {
        let body = format!("{}needle{}", "a".repeat(600), "b".repeat(600));
        let hint = 600..606;
        let (text, highlights) =
            search_preview_excerpt(&body, &["needle".into()], Some(hint)).expect("preview");

        // The window is bounded on both sides, so both ellipses appear and the match is inside.
        assert!(text.starts_with('…'), "{text:?}");
        assert!(text.ends_with('…'), "{text:?}");
        assert_eq!(highlights.len(), 1);
        assert_eq!(&text[highlights[0].clone()], "needle");
        // Two context allowances, the match itself, and one ellipsis per trimmed side.
        assert!(
            text.chars().count() <= SEARCH_PREVIEW_CONTEXT_CHARS * 2 + "needle".chars().count() + 2
        );
    }

    #[test]
    fn preview_caps_context_by_lines_as_well_as_characters() {
        // Two hundred short lines after the match: the character budget alone would keep all of
        // them, so the five-line cap is what bounds the card.
        let body = format!("needle{}", "\nx".repeat(200));
        let (text, _) = search_preview_excerpt(&body, &["needle".into()], None).expect("preview");

        assert!(
            text.matches('\n').count() <= SEARCH_PREVIEW_CONTEXT_LINES,
            "the preview kept too many lines: {text:?}"
        );
        assert!(text.starts_with("needle"));
    }

    #[test]
    fn preview_caps_context_by_characters_as_well_as_lines() {
        // One long paragraph with no newline at all: the line cap cannot help, so the character
        // budget is what bounds it.
        let body = format!("needle{}", "x".repeat(5_000));
        let (text, _) = search_preview_excerpt(&body, &["needle".into()], None).expect("preview");

        assert!(!text.contains('\n'));
        assert!(
            text.chars().count() <= "needle".len() + SEARCH_PREVIEW_CONTEXT_CHARS + 1,
            "the preview kept too many characters: {}",
            text.chars().count()
        );
    }

    #[test]
    fn preview_rejects_a_stale_hint_and_falls_back_to_scanning_the_body() {
        // The index can lag an edit, so a hint that no longer holds the term is not trusted: the
        // preview must centre on the real occurrence instead of on whatever moved into those bytes.
        let body = "alpha needle omega";
        let stale = 0..5;
        let (text, highlights) =
            search_preview_excerpt(body, &["needle".into()], Some(stale)).expect("preview");

        assert_eq!(&text[highlights[0].clone()], "needle");
        assert!(!text.starts_with('…'), "the whole body fits: {text:?}");
    }

    #[test]
    fn preview_accepts_a_hint_whose_case_differs_from_the_term() {
        let body = "alpha NEEDLE omega";
        let (text, highlights) =
            search_preview_excerpt(body, &["needle".into()], Some(6..12)).expect("preview");

        assert_eq!(&text[highlights[0].clone()], "NEEDLE");
    }

    #[test]
    fn preview_handles_multibyte_bodies_without_slicing_inside_a_character() {
        let body = format!("{}иголка{}", "ё".repeat(300), "ж".repeat(300));
        let (text, highlights) =
            search_preview_excerpt(&body, &["иголка".into()], None).expect("preview");

        assert_eq!(&text[highlights[0].clone()], "иголка");
        assert!(
            text.chars().count() <= SEARCH_PREVIEW_CONTEXT_CHARS * 2 + "иголка".chars().count() + 2
        );
    }

    #[test]
    fn preview_is_none_when_the_body_has_no_match() {
        assert_eq!(
            search_preview_excerpt("nothing to see", &["needle".into()], None),
            None
        );
        assert_eq!(search_preview_excerpt("", &["needle".into()], None), None);
        assert_eq!(search_preview_excerpt("body", &[String::new()], None), None);
    }

    #[test]
    fn preview_prefers_the_earliest_occurrence_of_any_term() {
        let body = "later omega, earlier needle";
        let (text, highlights) =
            search_preview_excerpt(body, &["omega".into(), "needle".into()], None)
                .expect("preview");

        assert_eq!(&text[highlights[0].clone()], "omega");
    }
}
