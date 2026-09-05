use super::{CodeBlockPart, DisplayMap, TextStyleId, VisualBlock, VisualRun};
use crate::{
    Revision, SourceOffset,
    markdown::{LineStyle, classify_line, projection::markdown_list_prefix},
};

#[derive(Clone, Copy, Debug)]
struct FenceMarker {
    byte: u8,
    width: usize,
}

#[derive(Clone, Debug)]
struct SourceLine<'a> {
    raw: &'a str,
    start: usize,
    end: usize,
    code_block: Option<(usize, CodeBlockPart)>,
    code_language: Option<String>,
}

#[must_use]
pub fn build_display_map(source: &str, revision: Revision, reveal_line: usize) -> DisplayMap {
    let mut lines = source_lines(source);
    classify_fenced_code(&mut lines);
    let active_code_group = lines
        .get(reveal_line)
        .and_then(|line| line.code_block.map(|(group, _)| group));

    let mut blocks = Vec::with_capacity(lines.len().max(1));
    for (line_index, line) in lines.iter().enumerate() {
        let raw_reveal = line_index == reveal_line;
        let code_block = line.code_block.map(|(_, part)| part);
        let code_language = line.code_language.clone();
        let list_prefix = code_block
            .is_none()
            .then(|| markdown_list_prefix(line.raw))
            .flatten();
        let list_content_start = list_prefix
            .as_ref()
            .map(|prefix| SourceOffset(line.start + prefix.content_start));
        let task_marker = list_prefix.as_ref().and_then(|prefix| {
            prefix.task_marker.as_ref().map(|range| {
                SourceOffset(line.start + range.start)..SourceOffset(line.start + range.end)
            })
        });
        let block_style = if code_block.is_some() {
            TextStyleId::Code
        } else {
            line_text_style(line.raw)
        };
        let runs = match line.code_block {
            Some((group, CodeBlockPart::OpeningFence | CodeBlockPart::ClosingFence)) => {
                if active_code_group == Some(group) {
                    vec![VisualRun::Text {
                        source: SourceOffset(line.start)..SourceOffset(line.end),
                        text: line.raw.to_owned(),
                        style: TextStyleId::Code,
                    }]
                } else {
                    vec![VisualRun::Hidden {
                        source: SourceOffset(line.start)..SourceOffset(line.end),
                    }]
                }
            }
            Some((_, CodeBlockPart::Body)) => vec![VisualRun::Text {
                source: SourceOffset(line.start)..SourceOffset(line.end),
                text: line.raw.to_owned(),
                style: TextStyleId::Code,
            }],
            None if raw_reveal => project_line_revealed(line.raw, line.start),
            None => project_line(line.raw, line.start),
        };
        blocks.push(VisualBlock {
            source: SourceOffset(line.start)..SourceOffset(line.end),
            line_index,
            raw_reveal,
            code_block,
            code_language,
            list_content_start,
            task_marker,
            block_style,
            runs,
        });
    }

    if source.is_empty() {
        blocks.push(VisualBlock {
            source: SourceOffset(0)..SourceOffset(0),
            line_index: 0,
            raw_reveal: true,
            code_block: None,
            code_language: None,
            list_content_start: None,
            task_marker: None,
            block_style: TextStyleId::Body,
            runs: Vec::new(),
        });
    }
    DisplayMap {
        revision,
        reveal_line,
        blocks,
    }
}

fn source_lines(source: &str) -> Vec<SourceLine<'_>> {
    let mut lines = Vec::new();
    let mut byte = 0usize;
    for raw_with_newline in source.split_inclusive('\n') {
        let raw = raw_with_newline
            .strip_suffix('\n')
            .unwrap_or(raw_with_newline);
        let start = byte;
        let end = start + raw.len();
        lines.push(SourceLine {
            raw,
            start,
            end,
            code_block: None,
            code_language: None,
        });
        byte += raw_with_newline.len();
    }
    if !source.is_empty() && source.ends_with('\n') {
        lines.push(SourceLine {
            raw: "",
            start: source.len(),
            end: source.len(),
            code_block: None,
            code_language: None,
        });
    }
    lines
}

fn classify_fenced_code(lines: &mut [SourceLine<'_>]) {
    let mut open: Option<(usize, FenceMarker, Option<String>)> = None;
    let mut next_group = 0usize;
    for line in lines {
        let marker = fence_marker(line.raw);
        match open.clone() {
            None => {
                if let Some(marker) = marker.filter(|marker| is_opening_fence(line.raw, *marker)) {
                    let group = next_group;
                    next_group += 1;
                    let language = fence_language(line.raw, marker);
                    line.code_block = Some((group, CodeBlockPart::OpeningFence));
                    line.code_language = language.clone();
                    open = Some((group, marker, language));
                }
            }
            Some((group, opening, language)) => {
                if marker.is_some_and(|candidate| is_closing_fence(line.raw, opening, candidate)) {
                    line.code_block = Some((group, CodeBlockPart::ClosingFence));
                    line.code_language = language;
                    open = None;
                } else {
                    line.code_block = Some((group, CodeBlockPart::Body));
                    line.code_language = language;
                }
            }
        }
    }
}

fn fence_language(line: &str, marker: FenceMarker) -> Option<String> {
    let trimmed = trim_fence_indent(line)?;
    let info = trimmed.get(marker.width..)?.trim();
    let language = info.split_whitespace().next()?.trim();
    (!language.is_empty()).then(|| language.to_ascii_lowercase())
}

fn trim_fence_indent(line: &str) -> Option<&str> {
    // Obsidian is permissive about fenced code indentation in nested visual contexts.
    // Treat any leading horizontal whitespace as presentation indentation and classify
    // the fence from the first non-whitespace byte. The opening marker kind/width still
    // governs which closing fence can terminate the block.
    let leading = line
        .char_indices()
        .find_map(|(index, ch)| (!matches!(ch, ' ' | '\t')).then_some(index))
        .unwrap_or(line.len());
    line.get(leading..)
}

fn fence_marker(line: &str) -> Option<FenceMarker> {
    let trimmed = trim_fence_indent(line)?;
    let byte = *trimmed.as_bytes().first()?;
    if !matches!(byte, b'`' | b'~') {
        return None;
    }
    let width = trimmed
        .bytes()
        .take_while(|candidate| *candidate == byte)
        .count();
    (width >= 3).then_some(FenceMarker { byte, width })
}

fn is_opening_fence(line: &str, marker: FenceMarker) -> bool {
    let Some(trimmed) = trim_fence_indent(line) else {
        return false;
    };
    let info = &trimmed[marker.width..];
    marker.byte != b'`' || !info.contains('`')
}

fn is_closing_fence(line: &str, opening: FenceMarker, candidate: FenceMarker) -> bool {
    if candidate.byte != opening.byte || candidate.width < opening.width {
        return false;
    }
    let Some(trimmed) = trim_fence_indent(line) else {
        return false;
    };
    trimmed[candidate.width..].trim().is_empty()
}

fn project_line(line: &str, base: usize) -> Vec<VisualRun> {
    project_line_with_reveal(line, base, false)
}

fn project_line_revealed(line: &str, base: usize) -> Vec<VisualRun> {
    project_line_with_reveal(line, base, true)
}

fn line_text_style(line: &str) -> TextStyleId {
    match classify_line(line) {
        LineStyle::Heading1 => TextStyleId::Heading1,
        LineStyle::Heading2 => TextStyleId::Heading2,
        LineStyle::Heading3 => TextStyleId::Heading3,
        LineStyle::Heading => TextStyleId::Heading,
        LineStyle::Quote => TextStyleId::Quote,
        LineStyle::CodeFence => TextStyleId::Code,
        _ => TextStyleId::Body,
    }
}

fn project_line_with_reveal(line: &str, base: usize, reveal_markers: bool) -> Vec<VisualRun> {
    let style = line_text_style(line);
    let mut prefix_hidden = 0usize;
    let trimmed = line.trim_start();
    let leading = line.len() - trimmed.len();
    if trimmed.starts_with('#') {
        let hashes = trimmed.bytes().take_while(|byte| *byte == b'#').count();
        if trimmed.as_bytes().get(hashes) == Some(&b' ') {
            prefix_hidden = leading + hashes + 1;
        }
    } else if trimmed.starts_with("> ") {
        prefix_hidden = leading + 2;
    }
    if prefix_hidden > 0 {
        let mut runs = Vec::new();
        push_marker_or_hidden(&mut runs, line, 0, prefix_hidden, base, reveal_markers);
        runs.extend(project_inline(
            &line[prefix_hidden..],
            base + prefix_hidden,
            style,
            reveal_markers,
        ));
        return runs;
    }
    if !reveal_markers && let Some((marker_start, marker_end)) = unordered_list_marker(line) {
        let mut runs = Vec::new();
        if marker_start > 0 {
            push_text(&mut runs, line, 0, marker_start, base, style);
        }
        runs.push(VisualRun::Replacement {
            source: SourceOffset(base + marker_start)..SourceOffset(base + marker_end),
            label: "• ".to_owned(),
        });
        runs.extend(project_inline(
            &line[marker_end..],
            base + marker_end,
            style,
            false,
        ));
        return runs;
    }
    project_inline(line, base, style, reveal_markers)
}

fn unordered_list_marker(line: &str) -> Option<(usize, usize)> {
    let leading = line
        .char_indices()
        .find_map(|(index, ch)| (!matches!(ch, ' ' | '\t')).then_some(index))
        .unwrap_or(line.len());
    let rest = &line[leading..];
    (rest.starts_with("- ") || rest.starts_with("* ") || rest.starts_with("+ "))
        .then_some((leading, leading + 2))
}

fn project_inline(
    text: &str,
    base: usize,
    default_style: TextStyleId,
    reveal_markers: bool,
) -> Vec<VisualRun> {
    let mut out = Vec::new();
    let mut cursor = 0usize;
    while cursor < text.len() {
        if let Some(consumed) = project_wikilink(text, base, cursor, reveal_markers, &mut out) {
            cursor = consumed;
            continue;
        }
        if let Some(consumed) =
            project_markdown_link_or_image(text, base, cursor, reveal_markers, &mut out)
        {
            cursor = consumed;
            continue;
        }
        if let Some(consumed) = project_delimited(
            text,
            base,
            cursor,
            "**",
            TextStyleId::Strong,
            reveal_markers,
            &mut out,
        )
        .or_else(|| {
            project_delimited(
                text,
                base,
                cursor,
                "~~",
                TextStyleId::Strike,
                reveal_markers,
                &mut out,
            )
        })
        .or_else(|| {
            project_delimited(
                text,
                base,
                cursor,
                "`",
                TextStyleId::Code,
                reveal_markers,
                &mut out,
            )
        })
        .or_else(|| {
            project_delimited(
                text,
                base,
                cursor,
                "*",
                TextStyleId::Emphasis,
                reveal_markers,
                &mut out,
            )
        }) {
            cursor = consumed;
            continue;
        }

        let next = next_special(text, cursor).unwrap_or(text.len());
        let end = if next == cursor {
            cursor + text[cursor..].chars().next().map_or(1, char::len_utf8)
        } else {
            next
        };
        push_text(&mut out, text, cursor, end, base, default_style);
        cursor = end;
    }
    if text.is_empty() {
        out.push(VisualRun::Text {
            source: SourceOffset(base)..SourceOffset(base),
            text: String::new(),
            style: default_style,
        });
    }
    out
}

fn project_wikilink(
    text: &str,
    base: usize,
    cursor: usize,
    reveal_markers: bool,
    out: &mut Vec<VisualRun>,
) -> Option<usize> {
    let (embed, open_len) = if text[cursor..].starts_with("![[") {
        (true, 3)
    } else if text[cursor..].starts_with("[[") {
        (false, 2)
    } else {
        return None;
    };
    let content_start = cursor + open_len;
    let close_rel = text[content_start..].find("]]")?;
    let close = content_start + close_rel;
    let end = close + 2;
    let content = &text[content_start..close];
    let (target, alias) = content
        .split_once('|')
        .map_or((content, None), |(target, alias)| (target, Some(alias)));
    if embed && !reveal_markers {
        out.push(VisualRun::Replacement {
            source: SourceOffset(base + cursor)..SourceOffset(base + end),
            label: format!("IMAGE · {}", alias.unwrap_or(target).trim()),
        });
        return Some(end);
    }

    push_marker_or_hidden(out, text, cursor, content_start, base, reveal_markers);
    if let Some(alias) = alias {
        let separator = content_start + target.len();
        if reveal_markers {
            push_text(
                out,
                text,
                content_start,
                separator + 1,
                base,
                TextStyleId::Dim,
            );
        } else {
            out.push(VisualRun::Hidden {
                source: SourceOffset(base + content_start)..SourceOffset(base + separator + 1),
            });
        }
        let alias_start = separator + 1;
        let alias_end = alias_start + alias.len();
        push_text(out, text, alias_start, alias_end, base, TextStyleId::Link);
    } else {
        push_text(out, text, content_start, close, base, TextStyleId::Link);
    }
    push_marker_or_hidden(out, text, close, end, base, reveal_markers);
    Some(end)
}

fn project_markdown_link_or_image(
    text: &str,
    base: usize,
    cursor: usize,
    reveal_markers: bool,
    out: &mut Vec<VisualRun>,
) -> Option<usize> {
    let (image, open) = if text[cursor..].starts_with("![") {
        (true, cursor + 2)
    } else if text[cursor..].starts_with('[') {
        (false, cursor + 1)
    } else {
        return None;
    };
    let label_close = open + text[open..].find("](")?;
    let target_start = label_close + 2;
    let target_close = target_start + text[target_start..].find(')')?;
    let end = target_close + 1;
    if image && !reveal_markers {
        let label = text[open..label_close].trim();
        let target = text[target_start..target_close].trim();
        out.push(VisualRun::Replacement {
            source: SourceOffset(base + cursor)..SourceOffset(base + end),
            label: format!("IMAGE · {}", if label.is_empty() { target } else { label }),
        });
        return Some(end);
    }

    push_marker_or_hidden(out, text, cursor, open, base, reveal_markers);
    push_text(out, text, open, label_close, base, TextStyleId::Link);
    if reveal_markers {
        push_text(out, text, label_close, target_start, base, TextStyleId::Dim);
        push_text(
            out,
            text,
            target_start,
            target_close,
            base,
            TextStyleId::Dim,
        );
        push_text(out, text, target_close, end, base, TextStyleId::Dim);
    } else {
        out.push(VisualRun::Hidden {
            source: SourceOffset(base + label_close)..SourceOffset(base + end),
        });
    }
    Some(end)
}

fn project_delimited(
    text: &str,
    base: usize,
    cursor: usize,
    marker: &str,
    style: TextStyleId,
    reveal_markers: bool,
    out: &mut Vec<VisualRun>,
) -> Option<usize> {
    if !text[cursor..].starts_with(marker) {
        return None;
    }
    // A single-asterisk emphasis delimiter must never consume one byte from a strong `**`
    // delimiter. Besides rendering bold text as italic for a frame, doing so changed source/
    // visible mapping under the mouse and could make a subsequent click reveal only one `*`.
    if marker == "*" && !is_isolated_asterisk(text, cursor) {
        return None;
    }
    let content_start = cursor + marker.len();
    let close = if marker == "*" {
        text[content_start..]
            .match_indices('*')
            .map(|(relative, _)| content_start + relative)
            .find(|candidate| is_isolated_asterisk(text, *candidate))?
    } else {
        content_start + text[content_start..].find(marker)?
    };
    if close == content_start {
        return None;
    }
    let end = close + marker.len();
    push_marker_or_hidden(out, text, cursor, content_start, base, reveal_markers);
    push_text(out, text, content_start, close, base, style);
    push_marker_or_hidden(out, text, close, end, base, reveal_markers);
    Some(end)
}

fn is_isolated_asterisk(text: &str, offset: usize) -> bool {
    text.as_bytes().get(offset) == Some(&b'*')
        && offset
            .checked_sub(1)
            .and_then(|previous| text.as_bytes().get(previous))
            != Some(&b'*')
        && text.as_bytes().get(offset + 1) != Some(&b'*')
}

fn next_special(text: &str, cursor: usize) -> Option<usize> {
    ["![[", "[[", "![", "[", "**", "~~", "`", "*"]
        .into_iter()
        .filter_map(|needle| {
            text[cursor..]
                .find(needle)
                .map(|relative| cursor + relative)
        })
        .min()
}

fn push_marker_or_hidden(
    out: &mut Vec<VisualRun>,
    text: &str,
    start: usize,
    end: usize,
    base: usize,
    reveal_markers: bool,
) {
    if start >= end {
        return;
    }
    if reveal_markers {
        push_text(out, text, start, end, base, TextStyleId::Dim);
    } else {
        out.push(VisualRun::Hidden {
            source: SourceOffset(base + start)..SourceOffset(base + end),
        });
    }
}

fn push_text(
    out: &mut Vec<VisualRun>,
    text: &str,
    start: usize,
    end: usize,
    base: usize,
    style: TextStyleId,
) {
    if start >= end {
        return;
    }
    out.push(VisualRun::Text {
        source: SourceOffset(base + start)..SourceOffset(base + end),
        text: text[start..end].to_owned(),
        style,
    });
}
