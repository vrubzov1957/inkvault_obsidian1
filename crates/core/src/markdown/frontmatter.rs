//! The leading YAML frontmatter block: whether a note has one, how long it is, and which part of it
//! a line is.
//!
//! One scanner, because three consumers ask three different questions about the same bytes and a
//! second scanner would be a second answer:
//!
//! * the spelling pass asks *which bytes are not prose* ([`super::non_prose`]),
//! * the display map asks *which lines are an annotation rather than the note's text*
//!   ([`crate::display_map::builder`]).
//!
//! The rule is Obsidian's, and it is narrower than "a line that starts with `---`": the opening
//! delimiter must be the document's **first** line, and a `---` anywhere else is a CommonMark
//! thematic break. That distinction is the whole point of the block — it is an annotation *because*
//! it opens the file (iteration 97, item 1).

/// Which part of a frontmatter block one line is.
///
/// The distinction is kept rather than collapsed into a boolean because the two delimiters are the
/// only lines whose content is fixed: a body line is arbitrary YAML, and a future properties editor
/// needs to know which lines it may replace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrontmatterPart {
    OpeningDelimiter,
    Body,
    ClosingDelimiter,
}

/// The number of leading lines a YAML frontmatter block occupies, delimiters included.
///
/// `None` when the document does not start with one, which includes the unterminated case: a lone
/// `---` at the top of a note is a thematic break, not a block that swallows the document.
///
/// Trailing horizontal whitespace is allowed on either delimiter (`trim_end`), and a closing `...`
/// is accepted because YAML itself ends a document that way. A `\r` from a CRLF file is part of that
/// trailing whitespace, so the two line endings need no separate rule.
#[must_use]
pub fn block_line_count(source: &str) -> Option<usize> {
    let mut lines = source.split_inclusive('\n');
    let first = lines.next()?;
    if !first.trim_end().eq_ignore_ascii_case("---") {
        return None;
    }
    for (index, line) in lines.enumerate() {
        let text = line.trim_end();
        if text == "---" || text == "..." {
            // `index` counts from the line after the opening delimiter, so the block's length is one
            // for the opening line plus one for the closing line plus the body lines between them.
            return Some(index + 2);
        }
    }
    None
}

/// The part of the block a zero-based line index is, or `None` when the line is outside it.
#[must_use]
pub fn part_at(source: &str, line_index: usize) -> Option<FrontmatterPart> {
    let count = block_line_count(source)?;
    if line_index >= count {
        return None;
    }
    Some(if line_index == 0 {
        FrontmatterPart::OpeningDelimiter
    } else if line_index + 1 == count {
        FrontmatterPart::ClosingDelimiter
    } else {
        FrontmatterPart::Body
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_that_opens_the_document_is_counted_with_its_delimiters() {
        assert_eq!(block_line_count("---\nname: x\n---\nbody\n"), Some(3));
        assert_eq!(block_line_count("---\n---\n"), Some(2));
        // The closing delimiter may be YAML's own `...`, and either delimiter may carry trailing
        // spaces or a CR from a CRLF file.
        assert_eq!(block_line_count("---\r\nname: x\r\n...\r\n"), Some(3));
        assert_eq!(block_line_count("---   \nname: x\n---  \n"), Some(3));
    }

    #[test]
    fn a_delimiter_anywhere_else_is_not_a_frontmatter_block() {
        // A thematic break in the middle of a note, and one on the second line, are both rules.
        assert_eq!(block_line_count("text\n---\nname: x\n---\n"), None);
        assert_eq!(block_line_count("\n---\nname: x\n---\n"), None);
        // An unterminated opening delimiter would swallow the document, so it is ordinary text.
        assert_eq!(block_line_count("---\nname: x\n"), None);
        assert_eq!(block_line_count("---"), None);
        assert_eq!(block_line_count(""), None);
        assert_eq!(block_line_count("----\n---\n"), None);
    }

    #[test]
    fn the_parts_name_the_two_delimiters_and_the_body() {
        let source = "---\nname: x\ndescription: y\n---\nbody\n";
        assert_eq!(part_at(source, 0), Some(FrontmatterPart::OpeningDelimiter));
        assert_eq!(part_at(source, 1), Some(FrontmatterPart::Body));
        assert_eq!(part_at(source, 2), Some(FrontmatterPart::Body));
        assert_eq!(part_at(source, 3), Some(FrontmatterPart::ClosingDelimiter));
        assert_eq!(part_at(source, 4), None);
        assert_eq!(part_at("body\n---\n", 0), None);
    }
}
