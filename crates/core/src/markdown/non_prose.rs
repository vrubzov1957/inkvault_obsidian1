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
    let mut fenced = scan_fenced_blocks(source, &mut ranges);
    // The scan below walks the text once and asks "am I inside a fenced block" at every position, so
    // the blocks have to be answerable by a cursor rather than by a search. They are produced in
    // order already; sorting is what makes that an invariant of this function instead of a property
    // of the producer (iteration 105).
    fenced.sort_by_key(|block| block.start);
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
///
/// The *rule* lives in [`super::frontmatter`], because the display map needs the same rule to decide
/// which lines are an annotation; this is only the byte offset of its last line, which is what a
/// range-merging consumer needs.
fn frontmatter_end(source: &str) -> Option<usize> {
    let count = super::frontmatter::block_line_count(source)?;
    line_spans(source).nth(count - 1).map(|(_, line)| line.end)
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
///
/// ## Why this is a cursor and not a search
///
/// The reader's report was a note that made the CPU busy on every keystroke, and this scan was the
/// largest single cost in it: **54 ms per keystroke on a 748 KB note** (iteration 105). Two shapes
/// made a linear scan quadratic, and both are gone:
///
/// * *"Am I inside a fenced block"* was asked with `fenced.iter().find(..)` at every byte. A note
///   with a hundred code blocks therefore did a hundred comparisons per character. The blocks are
///   sorted and disjoint, so one cursor that only ever moves forward answers the same question in
///   constant amortized time.
/// * Every failed probe scanned to the end of the *document*: a stray `[` looked for `](` across the
///   whole note, a stray `` ` `` looked for its closing run across the whole note. Each construct
///   below is single-line, so each probe is bounded by the end of the line it starts on, and the
///   backtick pairs are matched through an index of runs built in one pass.
///
/// The two rules are equivalent to the unbounded form for every construct that cannot cross a line
/// break — which is all of them: a link label, an autolink and a bare URL that contained a newline
/// were rejected by this very code, and a wikilink is single-line by the notation's own grammar.
fn scan_inline(source: &str, fenced: &[Range<usize>], ranges: &mut Vec<Range<usize>>) {
    let bytes = source.as_bytes();
    let backticks = BacktickRuns::new(source);
    let mut at = 0usize;
    let mut fence = 0usize;
    let mut line_end = line_end_from(source, 0);
    while at < bytes.len() {
        // Advance the fence cursor past every block that ends at or before this byte. Sorted and
        // disjoint, so the cursor never has to move back.
        while fence < fenced.len() && fenced[fence].end <= at {
            fence += 1;
        }
        if let Some(block) = fenced.get(fence)
            && block.contains(&at)
        {
            at = block.end;
            line_end = line_end_from(source, at);
            continue;
        }
        if at >= line_end {
            line_end = line_end_from(source, at);
            // `at` sits on a line terminator, which no construct can start at.
            if at >= line_end {
                at += 1;
                continue;
            }
        }
        // Skip every byte that cannot begin any construct below. Five `starts_with` probes per byte
        // was the shape that made this scan cost 3.4 ms on a 748 KB note; the probes accept only six
        // opening bytes, so one table lookup per byte is enough to reject the rest at about a byte
        // per cycle. A skipped byte is never a UTF-8 continuation byte, so `at` stays a character
        // boundary for the slices below.
        while at < line_end && !may_start_inline(bytes[at]) {
            at += 1;
        }
        if at >= line_end {
            continue;
        }
        let rest = &source[at..line_end];
        if let Some(span) = backticks.span(rest, at) {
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
        if let Some(span) = html_tag_span(rest, at) {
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

/// Whether `byte` can begin any construct [`scan_inline`] looks for.
///
/// One entry per first byte of the five probes: `` ` `` for inline code, `[` for a wikilink or a
/// link label, `!` for an image, `<` for an autolink, and `h`/`w` for the `http://`, `https://` and
/// `www.` bare-URL schemes. A byte outside this set has no probe that could match it, so the scan
/// steps over it without asking.
fn may_start_inline(byte: u8) -> bool {
    matches!(byte, b'`' | b'[' | b'!' | b'<' | b'h' | b'w')
}

/// The byte offset of the line break at or after `from`, or the end of the text.
fn line_end_from(source: &str, from: usize) -> usize {
    source[from..]
        .find('\n')
        .map_or(source.len(), |offset| from + offset)
}

/// Every run of backticks in the text, indexed by width.
///
/// Inline code closes with the *next* run of exactly the opening width, which is a question about
/// runs rather than about bytes. Building the runs once turns "scan forward for a matching run" —
/// which cost a full document scan for every stray backtick — into a binary search.
struct BacktickRuns {
    /// `starts[width]` is every run start of that width, ascending.
    starts: Vec<Vec<usize>>,
}

impl BacktickRuns {
    fn new(source: &str) -> Self {
        let bytes = source.as_bytes();
        let mut starts: Vec<Vec<usize>> = Vec::new();
        let mut at = 0usize;
        while at < bytes.len() {
            if bytes[at] != b'`' {
                at += 1;
                continue;
            }
            let start = at;
            while at < bytes.len() && bytes[at] == b'`' {
                at += 1;
            }
            let width = at - start;
            if starts.len() <= width {
                starts.resize(width + 1, Vec::new());
            }
            starts[width].push(start);
        }
        Self { starts }
    }

    /// `` `code` `` and `` ``code`` ``, including their backticks.
    ///
    /// `rest` is the line the run starts on, so a run that has no partner on its own line has no
    /// partner at all — the same answer the unbounded scan gave for a construct that cannot wrap.
    fn span(&self, rest: &str, at: usize) -> Option<Range<usize>> {
        if !rest.starts_with('`') {
            return None;
        }
        let open = rest.bytes().take_while(|byte| *byte == b'`').count();
        let runs = self.starts.get(open)?;
        // The opening run starts at `at`; the closer is the first run of the same width after it.
        let after = at + open;
        let index = runs.partition_point(|start| *start < after);
        let close = *runs.get(index)?;
        // A closer on another line would have been unreachable before as well: the search was
        // unbounded, but a run this scan never reaches (because the line ended) is a different
        // construct. Keep the pairing inside the line that opened it.
        (close + open <= at + rest.len()).then_some(at..close + open)
    }
}

fn char_len(source: &str, at: usize) -> usize {
    source[at..].chars().next().map_or(1, char::len_utf8)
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

/// An inline HTML tag, `<br>` or `</div>` or `<span class="x">` (iteration 105, item 2d).
///
/// The reader's report is why this exists: `Shift+Enter` in a table cell writes `<br>`, the spelling
/// engine read `br` as a word in prose, offered `be` as the correction, and the corrected tag stopped
/// being a tag — so the line break vanished and a literal `<be>` appeared in the cell. A tag is
/// markup, not prose: nothing inside it, and nothing about it, is a word the reader wants corrected.
///
/// The shape is GFM's inline HTML, deliberately loose: a name that starts with an ASCII letter, then
/// any attribute text up to a `>` that is on the same line. Three things are *not* a tag and are
/// rejected rather than swallowed, because drawing a correction surface over a URL or an e-mail is
/// worse than leaving it alone:
///
/// * an autolink — `<https://example.com>` is answered by [`autolink_span`] first, and the `:` after
///   the name fails the name test here anyway;
/// * an e-mail autolink — the `@` fails the same test;
/// * a comparison — `a < b` has no name after the `<`, so there is nothing to claim.
fn html_tag_span(rest: &str, at: usize) -> Option<Range<usize>> {
    let inner = rest.strip_prefix('<')?;
    let mut chars = inner.chars();
    let closing = chars.next() == Some('/');
    let name_start = if closing { 1 } else { 0 };
    let name = inner.get(name_start..)?;
    if !name.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return None;
    }
    let name_len = name
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .unwrap_or(name.len());
    if name_len == 0 {
        return None;
    }
    let after_name = &name[name_len..];
    // The name has to end the tag or be followed by something a tag may continue with. `:` and `@`
    // are exactly the two bytes an autolink puts there.
    if !matches!(
        after_name.chars().next(),
        None | Some('>') | Some('/') | Some(' ') | Some('\t')
    ) {
        return None;
    }
    let close = after_name.find('>')?;
    if after_name[..close].contains('\n') {
        return None;
    }
    Some(at..at + 1 + name_start + name_len + close + 1)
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

    /// Iteration 105, item 2d: a tag is markup, so the spelling engine must not offer a correction
    /// for anything inside it.
    ///
    /// The field report is exactly this: `Shift+Enter` in a table cell wrote `<br>`, the engine read
    /// `br` as a word and offered `be`, and the corrected tag stopped being a tag — the line break
    /// vanished and a literal `<be>` appeared in the cell.
    #[test]
    fn an_html_tag_is_non_prose() {
        let source = "| A | B |\n| --- | --- |\n| one<br>two | x |\n";
        assert!(covered(source, "br>"), "the tag's own bytes are not prose");
        let source = "a </div> b <span class=\"throuhg\">c</span>\n";
        assert!(covered(source, "</div>"), "a closing tag is a tag");
        assert!(
            covered(source, "span class"),
            "a tag with attributes is one"
        );
        // What looks like a tag but is not: an autolink keeps its own rule, and a comparison has no
        // name after the `<` at all.
        let source = "see <https://example.com/throuhg> and a < b and <user@example.com>\n";
        assert!(covered(source, "example.com"));
        assert!(covered(source, "user@"));
        assert!(!covered(source, " b and"), "`a < b` is not a tag");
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
