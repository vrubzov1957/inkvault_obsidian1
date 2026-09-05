use pulldown_cmark::{Event, LinkType, Options, Parser, Tag, TagEnd};
use std::ops::Range;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextEdit {
    pub range: Range<usize>,
    pub replacement: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CleanupWarning {
    pub code: String,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CleanupOutput {
    pub edits: Vec<TextEdit>,
    pub summary: String,
    pub warnings: Vec<CleanupWarning>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CleanupMode {
    Normalize,
    Simplify,
}

#[must_use]
pub fn transform(source: &str, mode: CleanupMode) -> CleanupOutput {
    match mode {
        CleanupMode::Normalize => normalize(source),
        CleanupMode::Simplify => simplify(source),
    }
}

fn parser_options() -> Options {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_MATH);
    options.insert(Options::ENABLE_GFM);
    options.insert(Options::ENABLE_DEFINITION_LIST);
    options.insert(Options::ENABLE_SUPERSCRIPT);
    options.insert(Options::ENABLE_SUBSCRIPT);
    options.insert(Options::ENABLE_WIKILINKS);
    options.insert(Options::ENABLE_YAML_STYLE_METADATA_BLOCKS);
    options
}

fn normalize(source: &str) -> CleanupOutput {
    let mut edits = Vec::new();
    let mut protected_depth = 0usize;
    let mut inline_html_depth = 0usize;
    let mut list_item_anchors = Vec::new();

    for (event, range) in Parser::new_ext(source, parser_options()).into_offset_iter() {
        match event {
            Event::Start(tag) => {
                if matches!(tag, Tag::Item) {
                    list_item_anchors.push(range.start);
                }
                if is_protected_start(&tag) {
                    protected_depth = protected_depth.saturating_add(1);
                }
            }
            Event::End(tag) => {
                if is_protected_end(tag) {
                    protected_depth = protected_depth.saturating_sub(1);
                }
            }
            Event::InlineHtml(html) => {
                inline_html_depth = update_inline_html_depth(inline_html_depth, html.as_ref());
            }
            Event::Text(_) if protected_depth == 0 && inline_html_depth == 0 => {
                collect_interior_horizontal_space_edits(source, range, &mut edits);
            }
            Event::Code(_)
            | Event::InlineMath(_)
            | Event::DisplayMath(_)
            | Event::Html(_)
            | Event::FootnoteReference(_)
            | Event::SoftBreak
            | Event::HardBreak
            | Event::Rule
            | Event::TaskListMarker(_)
            | Event::Text(_) => {}
        }
    }

    for anchor in list_item_anchors {
        if let Some(edit) = canonical_list_marker_edit(source, anchor) {
            edits.push(edit);
        }
    }
    let edits = canonicalize_edits(edits);
    CleanupOutput {
        summary: if edits.is_empty() {
            "Markdown already matches Normalize rules".into()
        } else {
            format!("Normalize Markdown: {} source edit(s)", edits.len())
        },
        edits,
        warnings: Vec::new(),
    }
}

fn simplify(source: &str) -> CleanupOutput {
    let mut edits = Vec::new();
    let mut protected_depth = 0usize;
    let mut inline_html_depth = 0usize;
    let mut image_stack: Vec<Option<(usize, bool)>> = Vec::new();
    let mut highlight_markers = Vec::new();

    for (event, range) in Parser::new_ext(source, parser_options()).into_offset_iter() {
        match event {
            Event::Start(tag) => {
                match &tag {
                    Tag::Heading { .. } if protected_depth == 0 && inline_html_depth == 0 => {
                        if let Some(edit) = atx_heading_marker_edit(source, range.start) {
                            edits.push(edit);
                        }
                    }
                    Tag::Emphasis if protected_depth == 0 && inline_html_depth == 0 => {
                        push_wrapping_delimiter_deletions(source, range, b"*", b"_", &mut edits);
                    }
                    Tag::Strong if protected_depth == 0 && inline_html_depth == 0 => {
                        push_wrapping_delimiter_deletions(source, range, b"**", b"__", &mut edits);
                    }
                    Tag::Strikethrough if protected_depth == 0 && inline_html_depth == 0 => {
                        push_wrapping_delimiter_deletions(source, range, b"~~", b"~~", &mut edits);
                    }
                    Tag::Link { link_type, .. }
                        if protected_depth == 0 && inline_html_depth == 0 =>
                    {
                        push_inline_link_edge_deletions(source, range, *link_type, &mut edits);
                    }
                    Tag::Image { dest_url, .. }
                        if protected_depth == 0 && inline_html_depth == 0 =>
                    {
                        image_stack
                            .push(Some((range.start, dest_url.as_ref().starts_with("data:"))));
                    }
                    Tag::Image { .. } => image_stack.push(None),
                    _ => {}
                }
                if is_protected_start(&tag) {
                    protected_depth = protected_depth.saturating_add(1);
                }
            }
            Event::End(tag) => {
                if is_protected_end(tag) {
                    protected_depth = protected_depth.saturating_sub(1);
                }
                match tag {
                    TagEnd::Image => {
                        if let Some(Some((start, is_data_uri))) = image_stack.pop() {
                            if is_data_uri && start <= range.end && range.end <= source.len() {
                                edits.push(TextEdit {
                                    range: start..range.end,
                                    replacement: String::new(),
                                });
                            }
                        }
                    }
                    _ => {}
                }
            }
            Event::InlineHtml(html) => {
                inline_html_depth = update_inline_html_depth(inline_html_depth, html.as_ref());
            }
            Event::Text(_) if protected_depth == 0 && inline_html_depth == 0 => {
                collect_highlight_markers(source, range, &mut highlight_markers);
            }
            Event::Code(_)
            | Event::InlineMath(_)
            | Event::DisplayMath(_)
            | Event::Html(_)
            | Event::FootnoteReference(_)
            | Event::SoftBreak
            | Event::HardBreak
            | Event::Rule
            | Event::TaskListMarker(_)
            | Event::Text(_) => {}
        }
    }

    push_paired_highlight_deletions(source, &highlight_markers, &mut edits);

    let edits = canonicalize_edits(edits);
    CleanupOutput {
        summary: if edits.is_empty() {
            "Simplify found no supported lossy cleanup".into()
        } else {
            format!("Simplify Markdown: {} preview-required edit(s)", edits.len())
        },
        edits,
        warnings: vec![CleanupWarning {
            code: "lossy-preview".into(),
            message: "Simplify removes selected Markdown presentation syntax and data-URI images; review the preview before applying.".into(),
        }],
    }
}

fn update_inline_html_depth(current: usize, fragment: &str) -> usize {
    let trimmed = fragment.trim();
    if !trimmed.starts_with('<')
        || trimmed.starts_with("<!--")
        || trimmed.starts_with("<!")
        || trimmed.starts_with("<?")
    {
        return current;
    }
    if trimmed.starts_with("</") {
        return current.saturating_sub(1);
    }
    if trimmed.ends_with("/>") {
        return current;
    }
    let tag_name = trimmed
        .trim_start_matches('<')
        .split(|ch: char| ch.is_ascii_whitespace() || matches!(ch, '>' | '/'))
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if matches!(
        tag_name.as_str(),
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    ) {
        current
    } else if tag_name.is_empty() {
        current
    } else {
        current.saturating_add(1)
    }
}

fn is_protected_start(tag: &Tag<'_>) -> bool {
    matches!(
        tag,
        Tag::CodeBlock(_) | Tag::HtmlBlock | Tag::Table(_) | Tag::MetadataBlock(_)
    )
}

fn is_protected_end(tag: TagEnd) -> bool {
    matches!(
        tag,
        TagEnd::CodeBlock | TagEnd::HtmlBlock | TagEnd::Table | TagEnd::MetadataBlock(_)
    )
}

fn collect_interior_horizontal_space_edits(
    source: &str,
    range: Range<usize>,
    edits: &mut Vec<TextEdit>,
) {
    if range.start > range.end || range.end > source.len() {
        return;
    }
    let bytes = source.as_bytes();
    let mut at = range.start;
    while at < range.end {
        if !matches!(bytes[at], b' ' | b'\t') {
            at += 1;
            continue;
        }
        let start = at;
        while at < range.end && matches!(bytes[at], b' ' | b'\t') {
            at += 1;
        }
        if at - start <= 1 && bytes[start] == b' ' {
            continue;
        }
        let previous = start
            .checked_sub(1)
            .and_then(|index| bytes.get(index))
            .copied();
        let next = bytes.get(at).copied();
        let interior = previous.is_some_and(|byte| !matches!(byte, b'\r' | b'\n'))
            && next.is_some_and(|byte| !matches!(byte, b'\r' | b'\n'));
        if interior {
            edits.push(TextEdit {
                range: start..at,
                replacement: " ".into(),
            });
        }
    }
}

fn canonical_list_marker_edit(source: &str, anchor: usize) -> Option<TextEdit> {
    let anchor = anchor.min(source.len());
    let line_start = source[..anchor].rfind('\n').map_or(0, |index| index + 1);
    let line_end = source[anchor..]
        .find('\n')
        .map_or(source.len(), |index| anchor + index);
    let line = &source[line_start..line_end];
    let marker_offset = line
        .bytes()
        .take_while(|byte| matches!(byte, b' ' | b'\t'))
        .count();
    let marker = *line.as_bytes().get(marker_offset)?;
    if !matches!(marker, b'*' | b'+')
        || !line
            .as_bytes()
            .get(marker_offset + 1)
            .is_some_and(|byte| byte.is_ascii_whitespace())
    {
        return None;
    }
    Some(TextEdit {
        range: line_start + marker_offset..line_start + marker_offset + 1,
        replacement: "-".into(),
    })
}

fn atx_heading_marker_edit(source: &str, anchor: usize) -> Option<TextEdit> {
    let anchor = anchor.min(source.len());
    let line_start = source[..anchor].rfind('\n').map_or(0, |index| index + 1);
    let bytes = source.as_bytes();
    let mut at = line_start;
    while bytes.get(at) == Some(&b' ') && at - line_start < 3 {
        at += 1;
    }
    let hashes = bytes[at..].iter().take_while(|byte| **byte == b'#').count();
    if !(1..=6).contains(&hashes) || bytes.get(at + hashes) != Some(&b' ') {
        return None;
    }
    Some(TextEdit {
        range: at..at + hashes + 1,
        replacement: String::new(),
    })
}

fn push_wrapping_delimiter_deletions(
    source: &str,
    range: Range<usize>,
    primary: &[u8],
    alternate: &[u8],
    edits: &mut Vec<TextEdit>,
) {
    if range.start >= range.end || range.end > source.len() {
        return;
    }
    let slice = &source.as_bytes()[range.clone()];
    let delimiter = if slice.starts_with(primary) && slice.ends_with(primary) {
        primary
    } else if slice.starts_with(alternate) && slice.ends_with(alternate) {
        alternate
    } else {
        return;
    };
    if slice.len() <= delimiter.len().saturating_mul(2) {
        return;
    }
    edits.push(TextEdit {
        range: range.start..range.start + delimiter.len(),
        replacement: String::new(),
    });
    edits.push(TextEdit {
        range: range.end - delimiter.len()..range.end,
        replacement: String::new(),
    });
}

fn push_inline_link_edge_deletions(
    source: &str,
    range: Range<usize>,
    link_type: LinkType,
    edits: &mut Vec<TextEdit>,
) {
    if range.start >= range.end || range.end > source.len() || range.end - range.start > 4096 {
        return;
    }
    // `OffsetIter` deliberately maps Start/End(Link) to the whole link span,
    // not to the individual delimiters. V0.1 therefore supports only inline
    // links whose two source edges can be identified without reparsing a
    // reference definition or wikilink target.
    if !matches!(link_type, LinkType::Inline) {
        return;
    }
    let slice = &source[range.clone()];
    if !slice.starts_with('[') || !slice.ends_with(')') {
        return;
    }
    let Some(close_label) = slice.rfind("](") else {
        return;
    };
    if close_label <= 1 {
        return;
    }
    edits.push(TextEdit {
        range: range.start..range.start + 1,
        replacement: String::new(),
    });
    edits.push(TextEdit {
        range: range.start + close_label..range.end,
        replacement: String::new(),
    });
}

fn collect_highlight_markers(source: &str, range: Range<usize>, markers: &mut Vec<usize>) {
    if range.start >= range.end || range.end > source.len() {
        return;
    }
    let slice = &source[range.clone()];
    let mut search_from = 0usize;
    while let Some(found) = slice[search_from..].find("==") {
        let at = search_from + found;
        markers.push(range.start + at);
        search_from = at + 2;
    }
}

fn push_paired_highlight_deletions(source: &str, markers: &[usize], edits: &mut Vec<TextEdit>) {
    let mut open = None;
    for &marker in markers {
        let Some(open_marker) = open.take() else {
            open = Some(marker);
            continue;
        };
        if marker <= open_marker + 2
            || marker + 2 > source.len()
            || source.as_bytes()[open_marker + 2..marker]
                .iter()
                .any(|byte| matches!(byte, b'\r' | b'\n'))
            || source[open_marker + 2..marker].trim().is_empty()
        {
            // Do not pair ambiguous markers across lines/empty spans. Treat the
            // current marker as a possible opener for the next same-line pair.
            open = Some(marker);
            continue;
        }
        edits.push(TextEdit {
            range: open_marker..open_marker + 2,
            replacement: String::new(),
        });
        edits.push(TextEdit {
            range: marker..marker + 2,
            replacement: String::new(),
        });
    }
}

fn canonicalize_edits(mut edits: Vec<TextEdit>) -> Vec<TextEdit> {
    edits.retain(|edit| edit.range.start <= edit.range.end);
    edits.sort_by(|left, right| {
        left.range
            .start
            .cmp(&right.range.start)
            .then_with(|| right.range.end.cmp(&left.range.end))
    });
    let mut result: Vec<TextEdit> = Vec::with_capacity(edits.len());
    for edit in edits {
        if result
            .last()
            .is_some_and(|previous| edit.range.start < previous.range.end)
        {
            continue;
        }
        if result.last().is_some_and(|previous| {
            previous.range == edit.range && previous.replacement == edit.replacement
        }) {
            continue;
        }
        result.push(edit);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apply(source: &str, edits: &[TextEdit]) -> String {
        let mut out = source.to_owned();
        for edit in edits.iter().rev() {
            out.replace_range(edit.range.clone(), &edit.replacement);
        }
        out
    }

    #[test]
    fn normalize_is_conservative_and_idempotent() {
        let source = "---\ntitle:  keep  spaces\n---\n\n* alpha   beta  \n+ gamma\n\n`x   y` and  prose\n\n| a  | b |\n| -- | -- |\n| x  | y |\n";
        let first = transform(source, CleanupMode::Normalize);
        let normalized = apply(source, &first.edits);
        assert!(normalized.contains("title:  keep  spaces"));
        assert!(normalized.contains("- alpha beta  \n- gamma"));
        assert!(normalized.contains("`x   y` and prose"));
        assert!(normalized.contains("| a  | b |"));
        let second = transform(&normalized, CleanupMode::Normalize);
        assert!(second.edits.is_empty(), "second pass: {:?}", second.edits);
    }

    #[test]
    fn normalize_preserves_code_html_math_and_hard_breaks() {
        let source = "text   here  \nnext\n\n```txt\na   b\n```\n\n<div>a   b</div>\n\n$ a   b $\n";
        let output = transform(source, CleanupMode::Normalize);
        let normalized = apply(source, &output.edits);
        assert!(normalized.starts_with("text here  \nnext"));
        assert!(normalized.contains("```txt\na   b\n```"));
        assert!(normalized.contains("<div>a   b</div>"));
        assert!(normalized.contains("$ a   b $"));
    }

    #[test]
    fn simplify_removes_supported_presentation_syntax_but_not_code() {
        let source = "# ==**Title**==\n\n[site](https://example.com) and `**code**`\n";
        let output = transform(source, CleanupMode::Simplify);
        let simplified = apply(source, &output.edits);
        assert!(!simplified.starts_with('#'));
        assert!(!simplified.contains("=="));
        assert!(!simplified.contains("**Title**"));
        assert!(simplified.contains("Title"));
        assert!(simplified.contains("site"));
        assert!(simplified.contains("`**code**`"));
        assert!(!output.warnings.is_empty());
    }

    #[test]
    fn simplify_uses_container_source_ranges_without_deleting_link_labels() {
        // pulldown-cmark maps Start/End containers to the full construct span.
        // This guards against incorrectly treating those ranges as delimiter-only.
        let source = "A *small* **strong** ~~old~~ [label](https://example.com/path_(x)).\n";
        let output = transform(source, CleanupMode::Simplify);
        let simplified = apply(source, &output.edits);
        assert_eq!(simplified, "A small strong old label.\n");
    }

    #[test]
    fn simplify_does_not_flatten_reference_or_wikilinks_in_v01() {
        let source = "[label][ref] and [[target|alias]]\n\n[ref]: https://example.com\n";
        let simplified = apply(source, &transform(source, CleanupMode::Simplify).edits);
        assert!(simplified.contains("[label][ref]"));
        assert!(simplified.contains("[[target|alias]]"));
    }

    #[test]
    fn markdown_data_uri_image_is_removed_only_in_simplify() {
        let source = "before\n\n![pixel](data:image/png;base64,AAAA)\n\n`![keep](data:image/png;base64,BBBB)`\n";
        let normalized = transform(source, CleanupMode::Normalize);
        assert_eq!(apply(source, &normalized.edits), source);
        let simplified = transform(source, CleanupMode::Simplify);
        let result = apply(source, &simplified.edits);
        assert!(!result.contains("AAAA"));
        assert!(result.contains("BBBB"));
    }
    #[test]
    fn raw_inline_html_content_is_byte_identical() {
        let source = "before <span>raw   text ==kept==</span> after\n";
        let normalized = apply(source, &transform(source, CleanupMode::Normalize).edits);
        assert_eq!(normalized, source);

        let simplified = apply(source, &transform(source, CleanupMode::Simplify).edits);
        assert!(simplified.contains("<span>raw   text ==kept==</span>"));
    }

    #[test]
    fn data_uri_inside_raw_html_is_never_cleanup_input() {
        let source = "before <img src=\"data:image/png;base64,AAAA\" alt=\"kept\"> after\n";
        let normalized = apply(source, &transform(source, CleanupMode::Normalize).edits);
        assert_eq!(normalized, source);
        let simplified = apply(source, &transform(source, CleanupMode::Simplify).edits);
        assert_eq!(simplified, source);
    }
}
