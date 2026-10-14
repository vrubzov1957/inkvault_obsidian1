//! Non-prose ranges: the places the spelling engine must never offer a correction in (handbook §5.3,
//! §7.9).
//!
//! The foundation handbook places this module here and describes it as reading a syntax snapshot
//! ("диапазоны, без tree-sitter наружу"). The app, however, keeps no document-level syntax snapshot:
//! `core::markdown::ParseWorker` exists but nothing in `crates/app` drives it, and the Markdown tree
//! is parsed per rendered block. Rather than put a whole-document tree-sitter parse on the keystroke
//! path — which the 0.5 ms foreground budget of handbook §17 forbids — this module scans the text.
//!
//! That is a **strengthening**, not a shortcut. The exclusion set is computed from the exact source
//! of the revision the request names, so it cannot be stale, and the "no current tree → no proposal"
//! branch of §7.9 becomes unreachable instead of merely implemented. [`non_prose_ranges_with`] still
//! merges a [`SyntaxSnapshot`] when a caller has one, so the tree path exists and is tested.

use crate::SourceOffset;
use crate::markdown::{SyntaxKind, SyntaxSnapshot};
use std::ops::Range;

/// Every non-prose range of `source`, in bytes, sorted and merged.
#[must_use]
pub fn non_prose_ranges(source: &str) -> Vec<Range<SourceOffset>> {
    let mut ranges: Vec<Range<usize>> = Vec::new();
    let fenced = scan_fenced_blocks(source, &mut ranges);
    scan_inline(source, &fenced, &mut ranges);
    merge(ranges)
}

/// [`non_prose_ranges`] plus whatever a syntax snapshot adds.
///
/// The two are unioned rather than intersected: either source of evidence is enough to keep the
/// engine away from a range.
#[must_use]
pub fn non_prose_ranges_with(source: &str, snapshot: &SyntaxSnapshot) -> Vec<Range<SourceOffset>> {
    let mut ranges = non_prose_ranges(source)
        .into_iter()
        .map(|range| range.start.0..range.end.0)
        .collect::<Vec<_>>();
    for span in &snapshot.spans {
        if matches!(
            span.kind,
            SyntaxKind::CodeBlock | SyntaxKind::InlineCode | SyntaxKind::Link | SyntaxKind::Image
        ) {
            ranges.push(span.range.start.0..span.range.end.0);
        }
    }
    merge(ranges)
}

/// Sorted, merged, non-overlapping ranges.
fn merge(mut ranges: Vec<Range<usize>>) -> Vec<Range<SourceOffset>> {
    ranges.retain(|range| range.start < range.end);
    ranges.sort_by_key(|range| (range.start, range.end));
    let mut merged: Vec<Range<usize>> = Vec::with_capacity(ranges.len());
    for range in ranges {
        match merged.last_mut() {
            Some(last) if range.start <= last.end => last.end = last.end.max(range.end),
            _ => merged.push(range),
        }
    }
    merged
        .into_iter()
        .map(|range| SourceOffset(range.start)..SourceOffset(range.end))
        .collect()
}

/// Fenced code blocks and leading frontmatter, line by line.
fn scan_fenced_blocks(source: &str, ranges: &mut Vec<Range<usize>>) -> Vec<Range<usize>> {
    let mut fenced = Vec::new();

    let frontmatter_end = frontmatter_end(source);
    if let Some(end) = frontmatter_end {
        fenced.push(0..end);
    }

    let mut open: Option<(usize, u8, usize)> = None;
    for (start, line) in line_spans(source) {
        if frontmatter_end.is_some_and(|end| start < end) {
            continue;
        }
        match open {
            None => {
                if let Some((marker, width)) = fence_marker(&source[line.clone()]) {
                    open = Some((start, marker, width));
                }
            }
            Some((open_start, marker, width)) => {
                if is_closing_fence(&source[line.clone()], marker, width) {
                    fenced.push(open_start..line.end);
                    open = None;
                }
            }
        }
    }
    if let Some((open_start, _, _)) = open {
        // An unterminated fence runs to the end of the document, which is what CommonMark says too.
        fenced.push(open_start..source.len());
    }

    ranges.extend(fenced.iter().cloned());
    fenced
}

/// The end offset of a leading `---` frontmatter block, if the document starts with one.
fn frontmatter_end(source: &str) -> Option<usize> {
    let (first, first_line) = line_spans(source).next()?;
    debug_assert_eq!(first, 0);
    if !source[first_line].trim_end().eq_ignore_ascii_case("---") {
        return None;
    }
    for (_, line) in line_spans(source).skip(1) {
        let text = source[line.clone()].trim_end();
        if text == "---" || text == "..." {
            return Some(line.end);
        }
    }
    // An unterminated frontmatter block would swallow the document; treat it as ordinary text.
    None
}

/// The byte range of each line, without its terminator.
fn line_spans(source: &str) -> impl Iterator<Item = (usize, Range<usize>)> + '_ {
    let mut offset = 0usize;
    source.split_inclusive('\n').map(move |line| {
        let start = offset;
        offset += line.len();
        let end = start + line.trim_end_matches('\n').len();
        (start, start..end)
    })
}

/// A fence opening line's marker character and run length, if the line opens a fenced block.
fn fence_marker(line: &str) -> Option<(u8, usize)> {
    let trimmed = line.trim_start_matches([' ', '\t']);
    let marker = *trimmed.as_bytes().first()?;
    if marker != b'`' && marker != b'~' {
        return None;
    }
    let width = trimmed.bytes().take_while(|byte| *byte == marker).count();
    (width >= 3).then_some((marker, width))
}

/// Whether a line closes a fence opened with `marker` and at least `width` characters.
fn is_closing_fence(line: &str, marker: u8, width: usize) -> bool {
    let trimmed = line.trim_start_matches([' ', '\t']);
    let run = trimmed.bytes().take_while(|byte| *byte == marker).count();
    run >= width && trimmed[run..].trim().is_empty()
}

/// Inline code, links, images, wikilinks, autolinks and bare URLs, outside the fenced blocks.
fn scan_inline(source: &str, fenced: &[Range<usize>], ranges: &mut Vec<Range<usize>>) {
    let bytes = source.as_bytes();
    let mut at = 0usize;
    while at < bytes.len() {
        if let Some(block) = fenced.iter().find(|block| block.contains(&at)) {
            at = block.end;
            continue;
        }
        let rest = &source[at..];
        if let Some(span) = backtick_span(rest, at) {
            ranges.push(span.clone());
            at = span.end;
            continue;
        }
        if let Some(span) = wikilink_span(rest, at) {
            ranges.push(span.clone());
            at = span.end;
            continue;
        }
        if let Some(span) = markdown_link_span(rest, at) {
            ranges.push(span.clone());
            at = span.end;
            continue;
        }
        if let Some(span) = autolink_span(rest, at) {
            ranges.push(span.clone());
            at = span.end;
            continue;
        }
        if let Some(span) = bare_url_span(rest, at) {
            ranges.push(span.clone());
            at = span.end;
            continue;
        }
        at += char_len(source, at);
    }
}

fn char_len(source: &str, at: usize) -> usize {
    source[at..].chars().next().map_or(1, char::len_utf8)
}

/// `` `code` `` and `` ``code`` ``, including their backticks.
fn backtick_span(rest: &str, at: usize) -> Option<Range<usize>> {
    if !rest.starts_with('`') {
        return None;
    }
    let open = rest.bytes().take_while(|byte| *byte == b'`').count();
    let mut scan = open;
    let bytes = rest.as_bytes();
    while scan < bytes.len() {
        if bytes[scan] == b'`' {
            let run = bytes[scan..]
                .iter()
                .take_while(|byte| **byte == b'`')
                .count();
            if run == open {
                return Some(at..at + scan + run);
            }
            scan += run;
        } else {
            scan += 1;
        }
    }
    None
}

/// `[[note]]`.
fn wikilink_span(rest: &str, at: usize) -> Option<Range<usize>> {
    let inner = rest.strip_prefix("[[")?;
    let end = inner.find("]]")?;
    Some(at..at + 2 + end + 2)
}

/// `[label](target)` and `![alt](target)`.
fn markdown_link_span(rest: &str, at: usize) -> Option<Range<usize>> {
    let body = rest.strip_prefix('!').unwrap_or(rest);
    if !body.starts_with('[') {
        return None;
    }
    let label_end = body.find("](")?;
    if body[..label_end].contains('\n') {
        return None;
    }
    let target_start = label_end + 2;
    let target_end = body[target_start..].find(')')?;
    if body[target_start..target_start + target_end].contains('\n') {
        return None;
    }
    Some(at..at + target_start + target_end + 1)
}

/// `<https://example.com>` and `<user@example.com>`.
fn autolink_span(rest: &str, at: usize) -> Option<Range<usize>> {
    let inner = rest.strip_prefix('<')?;
    let end = inner.find('>')?;
    let body = &inner[..end];
    if body.is_empty() || body.contains(char::is_whitespace) {
        return None;
    }
    let looks_like_a_target =
        body.contains("://") || body.contains('@') || body.starts_with("mailto:");
    looks_like_a_target.then_some(at..at + end + 2)
}

/// A bare `http://`, `https://` or `www.` URL.
fn bare_url_span(rest: &str, at: usize) -> Option<Range<usize>> {
    let scheme = ["https://", "http://", "www."]
        .into_iter()
        .find(|scheme| rest.starts_with(scheme))?;
    let mut end = scheme.len();
    for ch in rest[scheme.len()..].chars() {
        if ch.is_whitespace() || matches!(ch, '<' | '>' | '"' | '\'' | '`') {
            break;
        }
        end += ch.len_utf8();
    }
    (end > scheme.len()).then_some(at..at + end)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn covered(source: &str, needle: &str) -> bool {
        let at = source.find(needle).expect("the needle is in the source");
        non_prose_ranges(source)
            .iter()
            .any(|range| range.start.0 <= at && at < range.end.0)
    }

    #[test]
    fn a_fenced_code_block_is_non_prose() {
        let source = "# Title\n\n```rust\nlet throuhg = 1;\n```\n\nplain text\n";
        assert!(covered(source, "throuhg"));
        assert!(!covered(source, "plain"));
    }

    #[test]
    fn an_unterminated_fence_runs_to_the_end() {
        let source = "text\n~~~\nthrouhg here\n";
        assert!(covered(source, "throuhg"));
    }

    #[test]
    fn a_tilde_fence_of_a_different_width_does_not_close_a_backtick_fence() {
        let source = "```\ncode\n~~~\nstill code\n```\nafter\n";
        assert!(covered(source, "still"));
        assert!(!covered(source, "after"));
    }

    #[test]
    fn inline_code_is_non_prose() {
        let source = "use `spellbook::Dictionary` here\n";
        assert!(covered(source, "Dictionary"));
        assert!(!covered(source, "here"));
    }

    #[test]
    fn double_backticks_pair_with_double_backticks() {
        let source = "a ``one ` two`` b\n";
        assert!(covered(source, "two"));
        assert!(!covered(source, " b"));
    }

    #[test]
    fn links_images_and_wikilinks_are_non_prose() {
        let source =
            "[the throuhg label](https://example.com/x) and [[a note]] and ![alt text](img.png)\n";
        assert!(covered(source, "throuhg"));
        assert!(covered(source, "a note"));
        assert!(covered(source, "alt text"));
    }

    #[test]
    fn autolinks_and_bare_urls_are_non_prose() {
        let source = "see <https://example.com/throuhg> or https://example.org/x?y=1 now\n";
        assert!(covered(source, "throuhg"));
        assert!(covered(source, "example.org"));
        assert!(!covered(source, "now"));
    }

    #[test]
    fn frontmatter_is_non_prose() {
        let source = "---\ntitle: throuhg\n---\n\nbody text\n";
        assert!(covered(source, "throuhg"));
        assert!(!covered(source, "body"));
    }

    #[test]
    fn a_leading_thematic_break_is_not_frontmatter() {
        let source = "---\n\nthrouhg\n";
        assert!(!covered(source, "throuhg"));
    }

    #[test]
    fn ranges_are_sorted_and_disjoint() {
        let source = "```\ncode\n```\n`inline` [a](b) [[c]] <d@e.f>\n";
        let ranges = non_prose_ranges(source);
        for pair in ranges.windows(2) {
            assert!(
                pair[0].end.0 <= pair[1].start.0,
                "ranges must not overlap: {pair:?}"
            );
        }
    }

    #[test]
    fn a_snapshot_merges_its_own_non_prose_kinds() {
        use crate::Revision;
        use crate::markdown::{SyntaxSnapshot, SyntaxSpan};
        let source = "some ordinary text here\n";
        let snapshot = SyntaxSnapshot {
            revision: Revision(1),
            spans: vec![SyntaxSpan {
                range: SourceOffset(5)..SourceOffset(13),
                kind: SyntaxKind::CodeBlock,
                node_kind: "fenced_code_block".into(),
            }],
        };
        let ranges = non_prose_ranges_with(source, &snapshot);
        assert_eq!(ranges.len(), 1);
        assert_eq!(ranges[0], SourceOffset(5)..SourceOffset(13));
    }
}
