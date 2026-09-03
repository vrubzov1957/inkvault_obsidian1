use super::{DisplayMap, TextStyleId, VisualBlock, VisualRun};
use crate::{
    Revision, SourceOffset,
    markdown::{LineStyle, classify_line},
};

#[must_use]
pub fn build_display_map(source: &str, revision: Revision, reveal_line: usize) -> DisplayMap {
    let mut blocks = Vec::new();
    let mut byte = 0usize;
    let mut in_fenced_code = false;
    for (line_index, raw_with_newline) in source.split_inclusive('\n').enumerate() {
        let raw = raw_with_newline
            .strip_suffix('\n')
            .unwrap_or(raw_with_newline);
        let line_start = byte;
        let line_end = line_start + raw.len();
        let raw_reveal = line_index == reveal_line;
        let trimmed = raw.trim_start();
        let is_fence = trimmed.starts_with("```") || trimmed.starts_with("~~~");
        let runs = if raw_reveal {
            vec![VisualRun::Text {
                source: SourceOffset(line_start)..SourceOffset(line_end),
                text: raw.to_owned(),
                style: if in_fenced_code && !is_fence {
                    TextStyleId::Code
                } else {
                    TextStyleId::Body
                },
            }]
        } else if is_fence {
            vec![VisualRun::Hidden {
                source: SourceOffset(line_start)..SourceOffset(line_end),
            }]
        } else if in_fenced_code {
            project_inline(raw, line_start, TextStyleId::Code)
        } else {
            project_line(raw, line_start)
        };
        blocks.push(VisualBlock {
            source: SourceOffset(line_start)..SourceOffset(line_end),
            line_index,
            raw_reveal,
            runs,
        });
        if is_fence {
            in_fenced_code = !in_fenced_code;
        }
        byte += raw_with_newline.len();
    }
    if source.is_empty() {
        blocks.push(VisualBlock {
            source: SourceOffset(0)..SourceOffset(0),
            line_index: 0,
            raw_reveal: true,
            runs: Vec::new(),
        });
    }
    DisplayMap {
        revision,
        reveal_line,
        blocks,
    }
}

fn project_line(line: &str, base: usize) -> Vec<VisualRun> {
    let style = match classify_line(line) {
        LineStyle::Heading1 => TextStyleId::Heading1,
        LineStyle::Heading2 => TextStyleId::Heading2,
        LineStyle::Heading3 => TextStyleId::Heading3,
        LineStyle::Heading => TextStyleId::Heading,
        LineStyle::Quote => TextStyleId::Quote,
        LineStyle::CodeFence => TextStyleId::Code,
        _ => TextStyleId::Body,
    };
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
        let mut runs = vec![VisualRun::Hidden {
            source: SourceOffset(base)..SourceOffset(base + prefix_hidden),
        }];
        runs.extend(project_inline(
            &line[prefix_hidden..],
            base + prefix_hidden,
            style,
        ));
        return runs;
    }
    project_inline(line, base, style)
}

fn project_inline(text: &str, base: usize, default_style: TextStyleId) -> Vec<VisualRun> {
    let mut out = Vec::new();
    let mut cursor = 0usize;
    while cursor < text.len() {
        if let Some(consumed) = project_wikilink(text, base, cursor, &mut out) {
            cursor = consumed;
            continue;
        }
        if let Some(consumed) = project_markdown_link_or_image(text, base, cursor, &mut out) {
            cursor = consumed;
            continue;
        }
        if let Some(consumed) =
            project_delimited(text, base, cursor, "**", TextStyleId::Strong, &mut out)
                .or_else(|| {
                    project_delimited(text, base, cursor, "~~", TextStyleId::Strike, &mut out)
                })
                .or_else(|| project_delimited(text, base, cursor, "`", TextStyleId::Code, &mut out))
                .or_else(|| {
                    project_delimited(text, base, cursor, "*", TextStyleId::Emphasis, &mut out)
                })
        {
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
    if embed {
        out.push(VisualRun::Replacement {
            source: SourceOffset(base + cursor)..SourceOffset(base + end),
            label: format!("IMAGE · {}", alias.unwrap_or(target).trim()),
        });
        return Some(end);
    }

    out.push(VisualRun::Hidden {
        source: SourceOffset(base + cursor)..SourceOffset(base + content_start),
    });
    if alias.is_some() {
        let separator = content_start + target.len();
        out.push(VisualRun::Hidden {
            source: SourceOffset(base + content_start)..SourceOffset(base + separator + 1),
        });
        push_text(out, text, separator + 1, close, base, TextStyleId::Link);
    } else {
        push_text(out, text, content_start, close, base, TextStyleId::Link);
    }
    out.push(VisualRun::Hidden {
        source: SourceOffset(base + close)..SourceOffset(base + end),
    });
    Some(end)
}

fn project_markdown_link_or_image(
    text: &str,
    base: usize,
    cursor: usize,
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
    if image {
        let label = text[open..label_close].trim();
        let target = text[target_start..target_close].trim();
        out.push(VisualRun::Replacement {
            source: SourceOffset(base + cursor)..SourceOffset(base + end),
            label: format!("IMAGE · {}", if label.is_empty() { target } else { label }),
        });
        return Some(end);
    }
    out.push(VisualRun::Hidden {
        source: SourceOffset(base + cursor)..SourceOffset(base + open),
    });
    push_text(out, text, open, label_close, base, TextStyleId::Link);
    out.push(VisualRun::Hidden {
        source: SourceOffset(base + label_close)..SourceOffset(base + end),
    });
    Some(end)
}

fn project_delimited(
    text: &str,
    base: usize,
    cursor: usize,
    marker: &str,
    style: TextStyleId,
    out: &mut Vec<VisualRun>,
) -> Option<usize> {
    if !text[cursor..].starts_with(marker) {
        return None;
    }
    let content_start = cursor + marker.len();
    let close = content_start + text[content_start..].find(marker)?;
    if close == content_start {
        return None;
    }
    let end = close + marker.len();
    out.push(VisualRun::Hidden {
        source: SourceOffset(base + cursor)..SourceOffset(base + content_start),
    });
    push_text(out, text, content_start, close, base, style);
    out.push(VisualRun::Hidden {
        source: SourceOffset(base + close)..SourceOffset(base + end),
    });
    Some(end)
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
