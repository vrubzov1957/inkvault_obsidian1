use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use std::{
    collections::HashMap,
    net::{Ipv4Addr, Ipv6Addr},
    ops::Range,
};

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

/// Stable command-facing names are retained for the experimental v0.1 plugin ABI:
/// `Normalize` is the partial cleanup and `Simplify` is the full cleanup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CleanupMode {
    Normalize,
    Simplify,
}

#[must_use]
pub fn transform(source: &str, mode: CleanupMode) -> CleanupOutput {
    cleanup(source, mode)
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

fn cleanup(source: &str, mode: CleanupMode) -> CleanupOutput {
    let full = mode == CleanupMode::Simplify;
    let mut structural_edits = Vec::new();
    let mut prose_edits = Vec::new();
    let mut protected_ranges = Vec::new();
    let mut protected_depth = 0usize;
    let mut inline_html_depth = 0usize;
    let mut list_item_anchors = Vec::new();
    let mut image_stack: Vec<Option<(usize, bool)>> = Vec::new();
    let mut highlight_markers = Vec::new();
    let mut annotations = Vec::<String>::new();
    let mut annotation_numbers = HashMap::<String, usize>::new();

    for (event, range) in Parser::new_ext(source, parser_options()).into_offset_iter() {
        match event {
            Event::Start(tag) => {
                let unprotected = protected_depth == 0 && inline_html_depth == 0;
                match &tag {
                    Tag::Item if unprotected => list_item_anchors.push(range.start),
                    Tag::Heading { .. } if full && unprotected => {
                        structural_edits.extend(heading_marker_edits(source, range.clone()));
                    }
                    Tag::Emphasis if full && unprotected => {
                        push_wrapping_delimiter_deletions(
                            source,
                            range.clone(),
                            b"*",
                            b"_",
                            &mut structural_edits,
                        );
                    }
                    Tag::Strong if full && unprotected => {
                        push_wrapping_delimiter_deletions(
                            source,
                            range.clone(),
                            b"**",
                            b"__",
                            &mut structural_edits,
                        );
                    }
                    Tag::Strikethrough if full && unprotected => {
                        push_wrapping_delimiter_deletions(
                            source,
                            range.clone(),
                            b"~~",
                            b"~~",
                            &mut structural_edits,
                        );
                    }
                    Tag::Link { dest_url, .. }
                        if unprotected && !is_generated_annotation_line(source, range.start) =>
                    {
                        let destination = dest_url.to_string();
                        if is_base64_data_uri(&destination) {
                            structural_edits.push(TextEdit {
                                range: range.clone(),
                                replacement: String::new(),
                            });
                        } else if !destination.is_empty()
                            && let Some(label) = link_label_source(source, range.clone())
                        {
                            if is_local_or_non_routable_url(&destination) {
                                structural_edits.push(TextEdit {
                                    range: range.clone(),
                                    replacement: local_link_replacement(&label, &destination, full),
                                });
                                continue;
                            }
                            let number = *annotation_numbers
                                .entry(destination.clone())
                                .or_insert_with(|| {
                                    annotations.push(destination.clone());
                                    annotations.len()
                                });
                            let label = if full {
                                plain_inline_preserving_code(&label)
                            } else {
                                label
                            };
                            let replacement =
                                if label.trim().is_empty() || label.trim() == destination {
                                    format!("[{number}]")
                                } else {
                                    format!("{} [{number}]", label.trim())
                                };
                            structural_edits.push(TextEdit {
                                range: range.clone(),
                                replacement,
                            });
                        }
                    }
                    Tag::Image { dest_url, .. } if unprotected => {
                        image_stack
                            .push(Some((range.start, is_base64_data_uri(dest_url.as_ref()))));
                    }
                    Tag::Image { .. } => image_stack.push(None),
                    _ => {}
                }
                if is_protected_start(&tag) {
                    protected_ranges.push(range.clone());
                    protected_depth = protected_depth.saturating_add(1);
                }
            }
            Event::End(tag) => {
                if is_protected_end(tag) {
                    protected_depth = protected_depth.saturating_sub(1);
                }
                if tag == TagEnd::Image
                    && let Some(Some((start, is_data_uri))) = image_stack.pop()
                    && is_data_uri
                    && start <= range.end
                    && range.end <= source.len()
                {
                    structural_edits.push(TextEdit {
                        range: start..range.end,
                        replacement: String::new(),
                    });
                }
            }
            Event::InlineHtml(html) => {
                protected_ranges.push(range.clone());
                if looks_like_base64_img_html(html.as_ref()) {
                    structural_edits.push(TextEdit {
                        range: range.clone(),
                        replacement: String::new(),
                    });
                }
                inline_html_depth = update_inline_html_depth(inline_html_depth, html.as_ref());
            }
            Event::Html(html) => {
                if looks_like_base64_img_html(html.as_ref()) {
                    structural_edits.push(TextEdit {
                        range: range.clone(),
                        replacement: String::new(),
                    });
                }
            }
            Event::Text(_) if protected_depth == 0 && inline_html_depth == 0 => {
                collect_horizontal_space_edits(source, range.clone(), &mut prose_edits);
                if full {
                    collect_highlight_markers(source, range, &mut highlight_markers);
                }
            }
            Event::HardBreak if protected_depth == 0 && inline_html_depth == 0 => {
                collect_horizontal_space_edits(source, range, &mut prose_edits);
            }
            Event::Code(_)
            | Event::InlineMath(_)
            | Event::DisplayMath(_)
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
            structural_edits.push(edit);
        }
    }
    if full {
        push_paired_highlight_deletions(source, &highlight_markers, &mut structural_edits);
    }
    collect_reference_definition_deletions(source, &mut structural_edits);

    // Leading indentation is a line-level rule. Keep it out of fenced code, HTML, tables and
    // metadata and apply it before prose whitespace edits so an identical 0..N run is deleted,
    // rather than merely collapsed to one space.
    let protected_ranges = merge_ranges(protected_ranges);
    let mut edits = Vec::new();
    collect_leading_horizontal_space_edits(source, &protected_ranges, &mut edits);
    edits.extend(structural_edits);
    edits.extend(prose_edits);

    if !annotations.is_empty() {
        let mut appendix = String::new();
        if !source.is_empty() && !source.ends_with('\n') {
            appendix.push('\n');
        }
        appendix.push('\n');
        appendix.push_str("Links:\n");
        for (index, destination) in annotations.iter().enumerate() {
            appendix.push_str(&format!("[{}] {}\n", index + 1, destination));
        }
        edits.push(TextEdit {
            range: source.len()..source.len(),
            replacement: appendix,
        });
    }

    let edits = coalesce_edit_batches(source, canonicalize_edits(edits));
    let (name, no_changes, warning) = if full {
        (
            "Full cleanup",
            "Full cleanup found no supported changes",
            CleanupWarning {
                code: "lossy-full-cleanup".into(),
                message: "Full cleanup removes Markdown presentation syntax, embedded base64 images and inline link destinations; review the host diff before applying.".into(),
            },
        )
    } else {
        (
            "Partial cleanup",
            "Markdown already matches partial cleanup rules",
            CleanupWarning {
                code: "lossy-partial-cleanup".into(),
                message: "Partial cleanup removes embedded base64 images and rewrites links as numbered annotations; review the host diff before applying.".into(),
            },
        )
    };
    CleanupOutput {
        summary: if edits.is_empty() {
            no_changes.into()
        } else {
            format!("{name}: {} source edit(s)", edits.len())
        },
        warnings: (!edits.is_empty()).then_some(warning).into_iter().collect(),
        edits,
    }
}

fn is_base64_data_uri(value: &str) -> bool {
    let lower = value.trim().to_ascii_lowercase();
    lower.starts_with("data:") && lower.contains(";base64,")
}

fn local_link_replacement(label: &str, destination: &str, full: bool) -> String {
    let label = if full {
        plain_inline_preserving_code(label)
    } else {
        label.to_owned()
    };
    let label = label.trim();
    let destination_code = markdown_inline_code(destination);
    if label.is_empty()
        || label == destination
        || label.trim_matches(|ch| matches!(ch, '<' | '>')) == destination
    {
        destination_code
    } else {
        format!("{label} ({destination_code})")
    }
}

fn markdown_inline_code(value: &str) -> String {
    if value.contains('`') {
        format!("`` {value} ``")
    } else {
        format!("`{value}`")
    }
}

/// Local/private/special-purpose HTTP(S) destinations are intentionally kept near the prose.
/// Moving these targets into a document-wide Links appendix makes local operational notes harder
/// to read and can accidentally present a non-routable endpoint as a public citation.
fn is_local_or_non_routable_url(value: &str) -> bool {
    let value = value.trim().trim_matches(|ch| matches!(ch, '<' | '>'));
    let Some(scheme_end) = value.find("://") else {
        return false;
    };
    if !matches!(
        value[..scheme_end].to_ascii_lowercase().as_str(),
        "http" | "https"
    ) {
        return false;
    }
    let rest = &value[scheme_end + 3..];
    let authority_end = rest
        .find(|ch| matches!(ch, '/' | '?' | '#'))
        .unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    let host_port = authority.rsplit('@').next().unwrap_or(authority);
    let host = if let Some(bracketed) = host_port.strip_prefix('[') {
        let Some(end) = bracketed.find(']') else {
            return false;
        };
        &bracketed[..end]
    } else {
        host_port.split(':').next().unwrap_or(host_port)
    };
    let host = host.trim_end_matches('.');
    if host.eq_ignore_ascii_case("localhost")
        || host.to_ascii_lowercase().ends_with(".localhost")
        || host.to_ascii_lowercase().ends_with(".local")
    {
        return true;
    }
    if let Ok(ip) = host.parse::<Ipv4Addr>() {
        return ipv4_is_non_routable(ip);
    }
    host.parse::<Ipv6Addr>().is_ok_and(ipv6_is_non_routable)
}

fn ipv4_is_non_routable(ip: Ipv4Addr) -> bool {
    let [a, b, c, d] = ip.octets();
    a == 0
        || a == 10
        || a == 127
        || (a == 100 && (64..=127).contains(&b))
        || (a == 169 && b == 254)
        || (a == 172 && (16..=31).contains(&b))
        || (a == 192 && b == 168)
        || (a == 192 && b == 0 && c == 0 && !matches!(d, 9 | 10))
        || (a == 192 && b == 0 && c == 2)
        || (a == 192 && b == 88 && c == 99 && d == 2)
        || (a == 198 && (b == 18 || b == 19))
        || (a == 198 && b == 51 && c == 100)
        || (a == 203 && b == 0 && c == 113)
        || a >= 224
}

fn ipv6_is_non_routable(ip: Ipv6Addr) -> bool {
    if ip.is_unspecified() || ip.is_loopback() {
        return true;
    }
    let octets = ip.octets();
    let segments = ip.segments();
    let ipv4_mapped =
        octets[..10].iter().all(|byte| *byte == 0) && octets[10] == 0xff && octets[11] == 0xff;
    ipv4_mapped // ::ffff:0:0/96 IPv4-mapped
        || (segments[0] == 0x0064 && segments[1] == 0xff9b && segments[2] == 0x0001) // 64:ff9b:1::/48 local-use translation
        || (segments[0] == 0x0100 && segments[1] == 0 && segments[2] == 0 && segments[3] == 0) // 100::/64 discard-only
        || (segments[0] == 0x0100 && segments[1] == 0 && segments[2] == 0 && segments[3] == 1) // 100:0:0:1::/64 dummy
        || (segments[0] == 0x2001 && segments[1] == 0x0002 && segments[2] == 0) // 2001:2::/48 benchmarking
        || (segments[0] == 0x2001 && segments[1] == 0x0db8) // 2001:db8::/32 documentation
        || (segments[0] == 0x3fff && (segments[1] & 0xf000) == 0) // 3fff::/20 documentation
        || segments[0] == 0x5f00 // 5f00::/16 SRv6 SIDs, not globally reachable
        || (octets[0] & 0xfe) == 0xfc // fc00::/7 unique local
        || (octets[0] == 0xfe && (octets[1] & 0xc0) == 0x80) // fe80::/10 link-local
        || octets[0] == 0xff // multicast
}

fn looks_like_base64_img_html(fragment: &str) -> bool {
    let lower = fragment.trim().to_ascii_lowercase();
    lower.starts_with("<img") && lower.contains("data:") && lower.contains(";base64,")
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
    } else if !tag_name.is_empty() {
        current.saturating_add(1)
    } else {
        current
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

fn collect_horizontal_space_edits(source: &str, range: Range<usize>, edits: &mut Vec<TextEdit>) {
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
        if at - start == 1 && bytes[start] == b' ' {
            continue;
        }
        edits.push(TextEdit {
            range: start..at,
            replacement: " ".into(),
        });
    }
}

fn merge_ranges(mut ranges: Vec<Range<usize>>) -> Vec<Range<usize>> {
    ranges.retain(|range| range.start <= range.end);
    ranges.sort_by_key(|range| (range.start, range.end));
    let mut merged: Vec<Range<usize>> = Vec::with_capacity(ranges.len());
    for range in ranges {
        if let Some(previous) = merged.last_mut()
            && range.start <= previous.end
        {
            previous.end = previous.end.max(range.end);
            continue;
        }
        merged.push(range);
    }
    merged
}

fn collect_leading_horizontal_space_edits(
    source: &str,
    protected: &[Range<usize>],
    edits: &mut Vec<TextEdit>,
) {
    let mut byte = 0usize;
    let mut protected_index = 0usize;
    for raw in source.split_inclusive('\n') {
        let line = raw.strip_suffix('\n').unwrap_or(raw);
        let line_start = byte;
        let line_end = line_start + line.len();
        byte += raw.len();

        while protected_index < protected.len() && protected[protected_index].end <= line_start {
            protected_index += 1;
        }
        if protected
            .get(protected_index)
            .is_some_and(|range| range.start < byte && range.end > line_start)
        {
            continue;
        }

        let leading = line
            .as_bytes()
            .iter()
            .take_while(|byte| matches!(**byte, b' ' | b'\t'))
            .count();
        if leading > 0 && line_start + leading <= line_end {
            edits.push(TextEdit {
                range: line_start..line_start + leading,
                replacement: String::new(),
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
        .take_while(|byte| matches!(*byte, b' ' | b'\t'))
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

fn heading_marker_edits(source: &str, range: Range<usize>) -> Vec<TextEdit> {
    if let Some(opening) = atx_heading_marker_edit(source, range.start) {
        let Some(closing) = atx_heading_closing_marker_edit(source, range.start) else {
            return vec![opening];
        };
        if closing.range.start < opening.range.end {
            return vec![TextEdit {
                range: opening.range.start..closing.range.end,
                replacement: String::new(),
            }];
        }
        return vec![opening, closing];
    }
    setext_heading_marker_edit(source, range)
        .into_iter()
        .collect()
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

fn atx_heading_closing_marker_edit(source: &str, anchor: usize) -> Option<TextEdit> {
    let anchor = anchor.min(source.len());
    let line_start = source[..anchor].rfind('\n').map_or(0, |index| index + 1);
    let line_end = source[anchor..]
        .find('\n')
        .map_or(source.len(), |index| anchor + index);
    let bytes = source.as_bytes();

    let mut opening = line_start;
    while bytes.get(opening) == Some(&b' ') && opening - line_start < 3 {
        opening += 1;
    }
    let opening_hashes = bytes[opening..]
        .iter()
        .take_while(|byte| **byte == b'#')
        .count();
    if !(1..=6).contains(&opening_hashes)
        || !bytes
            .get(opening + opening_hashes)
            .is_some_and(|byte| byte.is_ascii_whitespace())
    {
        return None;
    }

    let mut content_end = line_end;
    if content_end > line_start && bytes[content_end - 1] == b'\r' {
        content_end -= 1;
    }
    let mut trimmed_end = content_end;
    while trimmed_end > line_start && matches!(bytes[trimmed_end - 1], b' ' | b'\t') {
        trimmed_end -= 1;
    }
    let mut hash_start = trimmed_end;
    while hash_start > line_start && bytes[hash_start - 1] == b'#' {
        hash_start -= 1;
    }
    if hash_start == trimmed_end
        || hash_start == line_start
        || !matches!(bytes[hash_start - 1], b' ' | b'\t')
    {
        return None;
    }
    let mut marker_start = hash_start;
    while marker_start > line_start && matches!(bytes[marker_start - 1], b' ' | b'\t') {
        marker_start -= 1;
    }
    Some(TextEdit {
        range: marker_start..content_end,
        replacement: String::new(),
    })
}

fn setext_heading_marker_edit(source: &str, range: Range<usize>) -> Option<TextEdit> {
    if range.start >= range.end || range.end > source.len() {
        return None;
    }
    let slice = &source[range.clone()];
    let marker_start_rel = slice.rfind('\n')?.saturating_add(1);
    let marker = slice[marker_start_rel..]
        .trim_end_matches(['\r', '\n'])
        .trim();
    if marker.len() < 3
        || !marker.bytes().all(|byte| byte == b'=' || byte == b'-')
        || (marker.contains('=') && marker.contains('-'))
    {
        return None;
    }
    let leading = slice[marker_start_rel..]
        .bytes()
        .take_while(|byte| matches!(*byte, b' ' | b'\t'))
        .count();
    Some(TextEdit {
        range: range.start + marker_start_rel + leading
            ..range.start + marker_start_rel + leading + marker.len(),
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

fn link_label_source(source: &str, range: Range<usize>) -> Option<String> {
    if range.start >= range.end || range.end > source.len() || range.end - range.start > 64 * 1024 {
        return None;
    }
    let slice = &source[range];
    if let Some(inner) = slice
        .strip_prefix("[[")
        .and_then(|value| value.strip_suffix("]]"))
    {
        let label = inner.rsplit_once('|').map_or(inner, |(_, alias)| alias);
        return Some(label.to_owned());
    }
    if slice.starts_with('[') {
        let close = slice.find(']')?;
        return Some(slice[1..close].to_owned());
    }
    if let Some(inner) = slice
        .strip_prefix('<')
        .and_then(|value| value.strip_suffix('>'))
    {
        return Some(inner.to_owned());
    }
    Some(slice.to_owned())
}

fn plain_inline_preserving_code(source: &str) -> String {
    let mut out = String::new();
    for event in Parser::new_ext(source, parser_options()) {
        match event {
            Event::Text(text) => out.push_str(text.as_ref()),
            Event::Code(code) => {
                out.push('`');
                out.push_str(code.as_ref());
                out.push('`');
            }
            Event::SoftBreak | Event::HardBreak => out.push(' '),
            Event::InlineMath(math) => {
                out.push('$');
                out.push_str(math.as_ref());
                out.push('$');
            }
            Event::DisplayMath(math) => {
                out.push_str("$$");
                out.push_str(math.as_ref());
                out.push_str("$$");
            }
            _ => {}
        }
    }
    if out.is_empty() {
        source.to_owned()
    } else {
        out
    }
}

fn is_generated_annotation_line(source: &str, anchor: usize) -> bool {
    let anchor = anchor.min(source.len());
    let line_start = source[..anchor].rfind('\n').map_or(0, |index| index + 1);
    let line_end = source[anchor..]
        .find('\n')
        .map_or(source.len(), |index| anchor + index);
    let line = source[line_start..line_end].trim_start();
    let Some(rest) = line.strip_prefix('[') else {
        return false;
    };
    let digits = rest
        .bytes()
        .take_while(|byte| byte.is_ascii_digit())
        .count();
    digits > 0
        && rest
            .get(digits..)
            .is_some_and(|tail| tail.starts_with("] "))
}

fn collect_reference_definition_deletions(source: &str, edits: &mut Vec<TextEdit>) {
    let mut byte = 0usize;
    for raw in source.split_inclusive('\n') {
        let line = raw.strip_suffix('\n').unwrap_or(raw);
        let line_start = byte;
        byte += raw.len();
        let trimmed = line.trim_start_matches([' ', '\t']);
        let indent = line.len() - trimmed.len();
        if indent > 3 || !trimmed.starts_with('[') || trimmed.starts_with("[^") {
            continue;
        }
        let Some(close) = trimmed.find("]: ").or_else(|| trimmed.find("]:")) else {
            continue;
        };
        if close > 1 {
            edits.push(TextEdit {
                range: line_start..byte,
                replacement: String::new(),
            });
        }
    }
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

const CLEANUP_BATCH_MAX_REPLACEMENT_BYTES: usize = 256 * 1024;
const CLEANUP_BATCH_MAX_GAP_BYTES: usize = 128;

/// Collapse nearby micro-edits into transport-sized source batches. The guest is already invoked
/// once for the whole document; this step also keeps the WIT result compact, avoiding tens of
/// thousands of tiny strings/ranges when every prose line needs the same cleanup. Unchanged bytes
/// between nearby edits are copied verbatim into the batch replacement, so applying the batch is
/// byte-for-byte equivalent to applying the original non-overlapping edit sequence.
fn coalesce_edit_batches(source: &str, edits: Vec<TextEdit>) -> Vec<TextEdit> {
    let mut output = Vec::with_capacity(edits.len().min(256));
    let mut iter = edits.into_iter();
    let Some(first) = iter.next() else {
        return output;
    };

    let mut group_start = first.range.start;
    let mut group_end = first.range.end;
    let mut replacement = first.replacement;

    for edit in iter {
        let gap = edit.range.start.saturating_sub(group_end);
        let projected_len = replacement
            .len()
            .saturating_add(gap)
            .saturating_add(edit.replacement.len());
        let can_merge = edit.range.start >= group_end
            && edit.range.end <= source.len()
            && gap <= CLEANUP_BATCH_MAX_GAP_BYTES
            && projected_len <= CLEANUP_BATCH_MAX_REPLACEMENT_BYTES;

        if can_merge {
            replacement.push_str(&source[group_end..edit.range.start]);
            replacement.push_str(&edit.replacement);
            group_end = edit.range.end;
            continue;
        }

        output.push(TextEdit {
            range: group_start..group_end,
            replacement,
        });
        group_start = edit.range.start;
        group_end = edit.range.end;
        replacement = edit.replacement;
    }

    output.push(TextEdit {
        range: group_start..group_end,
        replacement,
    });
    output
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
    fn partial_cleanup_normalizes_whitespace_bullets_links_and_base64_but_keeps_markdown_style() {
        let source = "---\ntitle:  keep  metadata\n---\n\n   * **alpha**   [site](https://example.com)  \n+ `x   y`\n\n![pixel](data:image/png;base64,AAAA)\n";
        let output = transform(source, CleanupMode::Normalize);
        let cleaned = apply(source, &output.edits);
        assert!(cleaned.contains("title:  keep  metadata"));
        assert!(cleaned.contains("- **alpha** site [1]  "));
        assert!(cleaned.contains("- `x   y`"));
        assert!(!cleaned.contains("AAAA"));
        assert!(cleaned.contains("Links:\n[1] https://example.com\n"));
    }

    #[test]
    fn full_cleanup_removes_headings_emphasis_and_strike_but_keeps_code_quotes() {
        let source = "# ==**Title**== #\n\nA *small* __strong__ ~~old~~ [site](https://example.com) and `**code**`.\n";
        let output = transform(source, CleanupMode::Simplify);
        let cleaned = apply(source, &output.edits);
        assert!(cleaned.starts_with("Title\n"));
        assert!(cleaned.contains("A small strong old site [1] and `**code**`."));
        assert!(cleaned.contains("[1] https://example.com"));
        assert!(!output.warnings.is_empty());
    }

    #[test]
    fn both_modes_preserve_fenced_code_and_physical_line_breaks() {
        let source = "  text   here\n\n```txt\n  * keep   code\n```\nnext\n";
        for mode in [CleanupMode::Normalize, CleanupMode::Simplify] {
            let cleaned = apply(source, &transform(source, mode).edits);
            assert!(cleaned.starts_with("text here\n\n"));
            assert!(cleaned.contains("```txt\n  * keep   code\n```"));
            assert!(cleaned.ends_with("next\n"));
        }
    }

    #[test]
    fn raw_html_base64_image_is_removed_but_other_raw_html_is_preserved() {
        let source = "before <img src=\"data:image/png;base64,AAAA\" alt=\"x\"> <span>raw   text</span> after\n";
        let cleaned = apply(source, &transform(source, CleanupMode::Normalize).edits);
        assert!(!cleaned.contains("AAAA"));
        assert!(cleaned.contains("<span>raw   text</span>"));
    }

    #[test]
    fn reference_and_wikilinks_become_numbered_annotations() {
        let source = "[label][ref] and [[target|alias]]\n\n[ref]: https://example.com/path\n";
        let cleaned = apply(source, &transform(source, CleanupMode::Normalize).edits);
        assert!(cleaned.contains("label [1]"));
        assert!(cleaned.contains("alias [2]"));
        assert!(!cleaned.contains("[ref]:"));
        assert!(cleaned.contains("[1] https://example.com/path"));
    }

    #[test]
    fn localhost_and_private_links_stay_inline_as_code_instead_of_annotations() {
        let source = concat!(
            "[dev](http://localhost:3000/a)\n",
            "[router](http://192.168.1.1)\n",
            "[service](https://10.2.3.4:8443/x)\n",
            "[ula](http://[fd12::5]/status)\n",
        );
        let cleaned = apply(source, &transform(source, CleanupMode::Normalize).edits);
        assert!(cleaned.contains("dev (`http://localhost:3000/a`)"));
        assert!(cleaned.contains("router (`http://192.168.1.1`)"));
        assert!(cleaned.contains("service (`https://10.2.3.4:8443/x`)"));
        assert!(cleaned.contains("ula (`http://[fd12::5]/status`)"));
        assert!(!cleaned.contains("Links:"));
    }

    #[test]
    fn special_non_routable_ranges_are_not_moved_to_links_appendix() {
        for destination in [
            "http://127.0.0.1/x",
            "http://100.64.1.2/x",
            "http://169.254.1.2/x",
            "http://172.31.255.1/x",
            "http://198.18.0.1/x",
            "http://203.0.113.1/x",
            "http://[::1]/x",
            "http://[fe80::1]/x",
            "http://host.local/x",
        ] {
            let source = format!("[endpoint]({destination})");
            let cleaned = apply(&source, &transform(&source, CleanupMode::Normalize).edits);
            assert_eq!(cleaned, format!("endpoint (`{destination}`)"));
        }
    }

    #[test]
    fn public_links_keep_existing_numbered_annotation_behavior() {
        let source = "[docs](https://example.com/guide)";
        let cleaned = apply(source, &transform(source, CleanupMode::Normalize).edits);
        assert!(cleaned.contains("docs [1]"));
        assert!(cleaned.contains("Links:\n[1] https://example.com/guide"));
    }

    #[test]
    fn globally_reachable_iana_anycast_exception_stays_a_public_link() {
        let source = "[pcp](https://192.0.0.9/status)";
        let cleaned = apply(source, &transform(source, CleanupMode::Normalize).edits);
        assert!(cleaned.contains("pcp [1]"));
        assert!(cleaned.contains("Links:\n[1] https://192.0.0.9/status"));
    }

    #[test]
    fn thematic_breaks_are_left_byte_identical_instead_of_mdformat_style_rewrite() {
        let source = "alpha\n\n***\n\n___\n\n---\n\nomega\n";
        for mode in [CleanupMode::Normalize, CleanupMode::Simplify] {
            let cleaned = apply(source, &transform(source, mode).edits);
            assert!(cleaned.contains("\n***\n"));
            assert!(cleaned.contains("\n___\n"));
            assert!(cleaned.contains("\n---\n"));
        }
    }

    #[test]
    fn generated_link_appendix_does_not_reannotate_on_second_pass() {
        let source = "[site](https://example.com)\n";
        let first = apply(source, &transform(source, CleanupMode::Normalize).edits);
        let second = apply(&first, &transform(&first, CleanupMode::Normalize).edits);
        assert_eq!(second.matches("Links:").count(), 1);
        assert_eq!(second.matches("https://example.com").count(), 1);
    }

    #[test]
    fn large_cleanup_batches_many_tiny_edits_for_component_transport() {
        let source = (0..20_000)
            .map(|index| format!("  * item {index}   value\n"))
            .collect::<String>();
        let output = transform(&source, CleanupMode::Normalize);
        assert!(output.edits.len() < 100, "{} edits", output.edits.len());
        let cleaned = apply(&source, &output.edits);
        assert!(cleaned.starts_with("- item 0 value\n"));
        assert!(cleaned.contains("- item 19999 value\n"));
    }
}
