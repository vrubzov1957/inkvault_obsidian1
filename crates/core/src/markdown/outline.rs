//! Heading outline extraction, for the right-hand pane.
//!
//! The outline is rebuilt from the note's source whenever the pane is on screen, so it is a plain
//! line scan rather than a tree-sitter query: it must not depend on the parser worker's scheduling,
//! and it must produce the same answer for the same bytes on every render.

use crate::SourceOffset;

/// One heading in the document outline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutlineHeading {
    /// Heading level, `1..=6`.
    pub level: u8,
    /// Heading text with the leading `#` markers, the optional closing sequence and surrounding
    /// whitespace removed.
    pub text: String,
    /// Byte offset the caret should land on when this heading is activated: the first byte of the
    /// heading text, not of the `#` markers.
    pub offset: SourceOffset,
}

/// Extract the ATX headings of `source`, in document order.
///
/// Fenced code blocks are tracked, so a `#` comment inside a fence is not reported as a heading.
/// Setext headings (`===` / `---` underlines) are deliberately not recognised: an underline is
/// ambiguous with a thematic break and with front-matter delimiters, and guessing wrong would put a
/// navigation target where the document has no heading.
#[must_use]
pub fn outline_headings(source: &str) -> Vec<OutlineHeading> {
    let mut headings = Vec::new();
    // `Some(marker)` while inside a fenced block, where `marker` is the fence character and its
    // length, so the closing fence has to be at least as long and use the same character.
    let mut fence: Option<(u8, usize)> = None;
    let mut line_start = 0usize;

    for line in source.split_inclusive('\n') {
        let body = line.trim_end_matches(['\n', '\r']);
        let indent = body.len() - body.trim_start_matches([' ', '\t']).len();
        let content = &body[indent..];

        if let Some((marker, len)) = fence {
            if let Some(run) = fence_run(content, marker)
                && run >= len
            {
                fence = None;
            }
            line_start += line.len();
            continue;
        }
        if let Some((marker, len)) = fence_open(content) {
            fence = Some((marker, len));
            line_start += line.len();
            continue;
        }

        if let Some(heading) = atx_heading(content, line_start + indent) {
            headings.push(heading);
        }
        line_start += line.len();
    }

    headings
}

/// The index of the outline entry the caret is currently inside: the last heading at or before
/// `caret`. `None` when the caret sits above the first heading.
#[must_use]
pub fn active_outline_index(headings: &[OutlineHeading], caret: SourceOffset) -> Option<usize> {
    headings
        .iter()
        .rposition(|heading| heading.offset.0 <= caret.0)
}

/// The length of a run of `marker` at the start of `content`, if it opens with one.
fn fence_run(content: &str, marker: u8) -> Option<usize> {
    let run = content.bytes().take_while(|byte| *byte == marker).count();
    (run > 0).then_some(run)
}

/// `Some((marker, length))` when `content` opens a fenced code block.
fn fence_open(content: &str) -> Option<(u8, usize)> {
    let marker = *content.as_bytes().first()?;
    if marker != b'`' && marker != b'~' {
        return None;
    }
    let len = fence_run(content, marker)?;
    (len >= 3).then_some((marker, len))
}

/// Parse one line as an ATX heading, given the byte offset of the line's first non-space byte.
fn atx_heading(content: &str, content_offset: usize) -> Option<OutlineHeading> {
    let hashes = content.bytes().take_while(|byte| *byte == b'#').count();
    if !(1..=6).contains(&hashes) {
        return None;
    }
    let rest = &content[hashes..];
    // CommonMark requires whitespace (or end of line) after the marker run; `#hashtag` is not a
    // heading.
    if !rest.is_empty() && !rest.starts_with([' ', '\t']) {
        return None;
    }
    let text = strip_closing_hashes(rest.trim());
    let leading_space = rest.len() - rest.trim_start_matches([' ', '\t']).len();
    Some(OutlineHeading {
        level: hashes as u8,
        text: text.to_owned(),
        offset: SourceOffset(content_offset + hashes + leading_space),
    })
}

/// Drop an optional ATX closing sequence: a run of `#` that is preceded by whitespace (or is the
/// whole text).
fn strip_closing_hashes(text: &str) -> &str {
    let trimmed = text.trim_end();
    let hashes = trimmed.len() - trimmed.trim_end_matches('#').len();
    if hashes == 0 {
        return trimmed;
    }
    let head = &trimmed[..trimmed.len() - hashes];
    if head.is_empty() || head.ends_with([' ', '\t']) {
        head.trim_end()
    } else {
        trimmed
    }
}

/// Byte range of the line containing `offset`, for scrolling the editor to a heading. Returned as a
/// source line index instead, because that is what the editor's scroll request consumes.
#[must_use]
pub fn source_line_index_at(source: &str, offset: SourceOffset) -> usize {
    let byte = offset.0.min(source.len());
    let byte = (0..=byte)
        .rev()
        .find(|index| source.is_char_boundary(*index))
        .unwrap_or(0);
    source[..byte]
        .bytes()
        .filter(|value| *value == b'\n')
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outline(source: &str) -> Vec<(u8, String, usize)> {
        outline_headings(source)
            .into_iter()
            .map(|heading| (heading.level, heading.text, heading.offset.0))
            .collect()
    }

    #[test]
    fn levels_and_text_are_reported_in_document_order() {
        let source = "# One\ntext\n### Three ###\n## Two\n";
        // Offsets point at the heading *text*: `# One` starts at 0, its `O` is byte 2. `### Three`
        // begins at 11, so its `T` is 15 — one past the space after the marker run.
        assert_eq!(
            outline(source),
            vec![
                (1, "One".to_owned(), 2),
                (3, "Three".to_owned(), 15),
                (2, "Two".to_owned(), 28),
            ]
        );
    }

    #[test]
    fn hashes_without_a_space_are_not_headings() {
        assert!(outline("#hashtag\n####### seven\n").is_empty());
    }

    #[test]
    fn headings_inside_a_fence_are_not_reported() {
        let source = "# Real\n```sh\n# not a heading\necho hi\n```\n## After\n";
        assert_eq!(
            outline(source),
            vec![(1, "Real".to_owned(), 2), (2, "After".to_owned(), 44)]
        );
    }

    #[test]
    fn a_tilde_fence_does_not_close_on_backticks() {
        let source = "~~~\n```\n# still fenced\n~~~\n# Outside\n";
        assert_eq!(outline(source), vec![(1, "Outside".to_owned(), 29)]);
    }

    #[test]
    fn empty_headings_keep_their_level_with_an_empty_text() {
        assert_eq!(outline("##\n"), vec![(2, String::new(), 2)]);
    }

    #[test]
    fn the_active_entry_is_the_last_heading_at_or_before_the_caret() {
        let headings = outline_headings("# One\nx\n## Two\n");
        assert_eq!(active_outline_index(&headings, SourceOffset(0)), None);
        assert_eq!(active_outline_index(&headings, SourceOffset(2)), Some(0));
        assert_eq!(active_outline_index(&headings, SourceOffset(8)), Some(0));
        assert_eq!(active_outline_index(&headings, SourceOffset(11)), Some(1));
    }

    #[test]
    fn the_line_index_of_a_heading_is_its_source_line() {
        let source = "# One\nx\n## Two\n";
        let headings = outline_headings(source);
        assert_eq!(source_line_index_at(source, headings[0].offset), 0);
        assert_eq!(source_line_index_at(source, headings[1].offset), 2);
        assert_eq!(source_line_index_at(source, SourceOffset(source.len())), 3);
    }

    #[test]
    fn offsets_stay_on_a_character_boundary() {
        let source = "# Заголовок\n";
        let headings = outline_headings(source);
        assert_eq!(headings[0].text, "Заголовок");
        assert!(source.is_char_boundary(headings[0].offset.0));
    }
}
