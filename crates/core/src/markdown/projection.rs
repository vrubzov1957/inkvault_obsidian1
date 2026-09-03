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
    let mut digits = 0usize;
    for ch in text.chars() {
        if ch.is_ascii_digit() {
            digits += 1;
            continue;
        }
        return digits > 0
            && ch == '.'
            && text
                .get(digits + 1..)
                .is_some_and(|rest| rest.starts_with(' '));
    }
    false
}
