#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineStyle {
    Heading1,
    Heading2,
    Heading3,
    Heading,
    Quote,
    CodeFence,
    List,
    Body,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MarkdownListPrefix {
    pub indent_len: usize,
    pub content_start: usize,
    pub task_marker: Option<std::ops::Range<usize>>,
    pub continuation: String,
}

#[must_use]
pub(crate) fn markdown_list_prefix(line: &str) -> Option<MarkdownListPrefix> {
    let indent_len = line
        .char_indices()
        .find_map(|(index, ch)| (!matches!(ch, ' ' | '\t')).then_some(index))
        .unwrap_or(line.len());
    let rest = &line[indent_len..];

    let (marker, after_marker) = if let Some(stripped) = rest.strip_prefix("- ") {
        ("- ".to_owned(), stripped)
    } else if let Some(stripped) = rest.strip_prefix("* ") {
        ("* ".to_owned(), stripped)
    } else if let Some(stripped) = rest.strip_prefix("+ ") {
        ("+ ".to_owned(), stripped)
    } else {
        let digits = rest
            .bytes()
            .take_while(|byte| byte.is_ascii_digit())
            .count();
        if digits == 0 {
            return None;
        }
        let delimiter = *rest.as_bytes().get(digits)?;
        if !matches!(delimiter, b'.' | b')') || rest.as_bytes().get(digits + 1) != Some(&b' ') {
            return None;
        }
        let number = rest[..digits].parse::<u64>().ok()?;
        let marker_len = digits + 2;
        let marker = &rest[..marker_len];
        let after_marker = &rest[marker_len..];
        let task_len = task_marker_len(after_marker);
        let task_marker = (task_len > 0).then(|| {
            let start = indent_len + marker_len;
            start..start + 3
        });
        let continuation = if task_len > 0 {
            format!("{}[ ] ", marker)
        } else {
            format!("{}{} ", number.saturating_add(1), delimiter as char)
        };
        return Some(MarkdownListPrefix {
            indent_len,
            content_start: indent_len + marker_len + task_len,
            task_marker,
            continuation,
        });
    };

    let task_len = task_marker_len(after_marker);
    let task_marker = (task_len > 0).then(|| {
        let start = indent_len + marker.len();
        start..start + 3
    });
    let continuation = if task_len > 0 {
        format!("{marker}[ ] ")
    } else {
        marker.clone()
    };
    Some(MarkdownListPrefix {
        indent_len,
        content_start: indent_len + marker.len() + task_len,
        task_marker,
        continuation,
    })
}

fn task_marker_len(after_marker: &str) -> usize {
    if after_marker.starts_with("[ ] ")
        || after_marker.starts_with("[x] ")
        || after_marker.starts_with("[X] ")
    {
        4
    } else {
        0
    }
}

/// CommonMark thematic break: three or more `-`, `*` or `_`, all the same, spaces allowed between.
///
/// This is the one rule the display map, the separator command and the editor row renderer all ask,
/// so a line of four or more markers (`----`) is a rule everywhere rather than only where the
/// paragraph join happens to look. `trim` makes the leading and trailing whitespace part of the
/// question, exactly as CommonMark does.
#[must_use]
pub fn is_thematic_break(line: &str) -> bool {
    let mut marker = None::<char>;
    let mut count = 0usize;
    for ch in line.trim().chars() {
        if ch.is_whitespace() {
            continue;
        }
        if !matches!(ch, '-' | '*' | '_') {
            return false;
        }
        match marker {
            None => marker = Some(ch),
            Some(expected) if expected != ch => return false,
            Some(_) => {}
        }
        count += 1;
    }
    count >= 3
}

#[must_use]
pub fn classify_line(line: &str) -> LineStyle {
    let t = line.trim_start();
    if t.starts_with("# ") {
        LineStyle::Heading1
    } else if t.starts_with("## ") {
        LineStyle::Heading2
    } else if t.starts_with("### ") {
        LineStyle::Heading3
    } else if t.starts_with('#') {
        LineStyle::Heading
    } else if t.starts_with('>') {
        LineStyle::Quote
    } else if t.starts_with("```") || t.starts_with("~~~") {
        LineStyle::CodeFence
    } else if t.starts_with("- ")
        || t.starts_with("* ")
        || t.starts_with("+ ")
        || is_ordered_list(t)
    {
        LineStyle::List
    } else {
        LineStyle::Body
    }
}

fn is_ordered_list(text: &str) -> bool {
    markdown_list_prefix(text).is_some_and(|prefix| prefix.indent_len == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reader's report: a line of more than three dashes (`----`) is a thematic break, not a
    /// paragraph. The renderer used to test only the exact three-character spellings, even though
    /// the display map's paragraph join already recognised the longer run.
    #[test]
    fn a_thematic_break_accepts_any_run_of_three_or_more_markers() {
        for line in [
            "---",
            "----",
            "------------------------",
            "--- ",
            "  ----",
            "- - -",
            "***",
            "* * *",
            "___",
            "_ _ _ _",
        ] {
            assert!(is_thematic_break(line), "{line:?} is a thematic break");
        }
        for line in ["", "--", "**", "__", "-*-", "--x", "***a", "text"] {
            assert!(!is_thematic_break(line), "{line:?} is not a rule");
        }
    }
}
