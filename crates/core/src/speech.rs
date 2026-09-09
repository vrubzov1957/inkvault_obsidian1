use crate::{
    DocumentId, Revision, SourceOffset,
    display_map::{VisualRun, build_reading_display_map},
    document::DocumentSnapshot,
};
use std::ops::Range;

pub const MAX_SPEECH_SEGMENT_CHARS: usize = 600;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeechScope {
    Selection,
    FromCaret,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeechSegmentKind {
    Sentence,
    ParagraphChunk,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpeechSegment {
    pub text: String,
    pub source: Range<SourceOffset>,
    pub paragraph: usize,
    pub kind: SpeechSegmentKind,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpeechPlan {
    pub document_id: DocumentId,
    pub revision: Revision,
    pub scope: SpeechScope,
    pub segments: Vec<SpeechSegment>,
    pub start_index: usize,
}

#[derive(Clone, Copy, Debug)]
struct ProjectedChar {
    ch: char,
    start: usize,
    end: usize,
}

#[must_use]
pub fn build_speech_plan(
    snapshot: &DocumentSnapshot,
    cursor: SourceOffset,
    selection: Option<(SourceOffset, SourceOffset)>,
) -> SpeechPlan {
    let source_len = snapshot.source.len();
    let cursor = SourceOffset(clamp_boundary(&snapshot.source, cursor.0.min(source_len)));
    let selected = selection.and_then(|(a, b)| {
        let start = clamp_boundary(&snapshot.source, a.0.min(b.0).min(source_len));
        let end = clamp_boundary(&snapshot.source, a.0.max(b.0).min(source_len));
        (start < end).then_some(start..end)
    });
    let scope = if selected.is_some() {
        SpeechScope::Selection
    } else {
        SpeechScope::FromCaret
    };
    let range = selected.clone().unwrap_or(0..source_len);
    let segments = project_segments(&snapshot.source, snapshot.revision, range);
    let start_index = if selected.is_some() {
        0
    } else {
        segments
            .iter()
            .position(|segment| segment.source.end.0 > cursor.0)
            .unwrap_or_else(|| segments.len().saturating_sub(1))
    };
    SpeechPlan {
        document_id: snapshot.document_id,
        revision: snapshot.revision,
        scope,
        segments,
        start_index,
    }
}

fn project_segments(source: &str, revision: Revision, range: Range<usize>) -> Vec<SpeechSegment> {
    let display = build_reading_display_map(source, revision);
    let frontmatter = yaml_frontmatter_range(source);
    let mut output = Vec::new();
    let mut paragraph = 0usize;

    for block in &display.blocks {
        let block_start = block.source.start.0;
        let block_end = block.source.end.0;
        if block.code_block.is_some()
            || block_end <= range.start
            || block_start >= range.end
            || frontmatter
                .as_ref()
                .is_some_and(|yaml| block_start < yaml.end && block_end > yaml.start)
        {
            continue;
        }

        let content_start = block.list_content_start.map(|offset| offset.0);
        let task_marker = block.task_marker.as_ref();
        let mut chars = Vec::new();
        for run in &block.runs {
            collect_run_chars(run, source, &range, content_start, task_marker, &mut chars);
        }
        let chars = normalize_spoken_chars(chars, source);
        if chars.is_empty() {
            continue;
        }
        flush_projected_block(&mut output, &chars, paragraph);
        paragraph += 1;
    }
    output
}

fn collect_run_chars(
    run: &VisualRun,
    source: &str,
    selection: &Range<usize>,
    content_start: Option<usize>,
    task_marker: Option<&Range<SourceOffset>>,
    out: &mut Vec<ProjectedChar>,
) {
    match run {
        VisualRun::Text {
            source: run_source,
            text,
            ..
        } => {
            let run_start = run_source.start.0;
            for (relative, ch) in text.char_indices() {
                let start = run_start + relative;
                let end = start + ch.len_utf8();
                if start < selection.start
                    || end > selection.end
                    || content_start.is_some_and(|content| end <= content)
                    || task_marker
                        .is_some_and(|marker| start < marker.end.0 && end > marker.start.0)
                {
                    continue;
                }
                // Text runs are source-backed. Guard the assumption rather than manufacturing an
                // invalid source range if a future projection adds another transformed text run.
                if source.get(start..end).is_none() {
                    continue;
                }
                out.push(ProjectedChar { ch, start, end });
            }
        }
        VisualRun::Replacement {
            source: run_source,
            label,
        } => {
            let start = run_source.start.0;
            let end = run_source.end.0;
            if end <= selection.start
                || start >= selection.end
                || content_start.is_some_and(|content| end <= content)
                || task_marker.is_some_and(|marker| start < marker.end.0 && end > marker.start.0)
            {
                return;
            }
            // Reading mode replaces unordered-list syntax with `• `. Speech deliberately keeps
            // the list item as its own block/segment but does not send the visual bullet glyph to
            // TTS; this preserves list structure without making providers pronounce Markdown.
            if label.trim() == "•" {
                return;
            }
            for ch in label.chars() {
                out.push(ProjectedChar { ch, start, end });
            }
        }
        VisualRun::Hidden { .. } | VisualRun::HiddenHighlight { .. } | VisualRun::Image { .. } => {}
    }
}

fn normalize_spoken_chars(chars: Vec<ProjectedChar>, source: &str) -> Vec<ProjectedChar> {
    let mut output: Vec<ProjectedChar> = Vec::with_capacity(chars.len());
    let mut index = 0usize;
    while index < chars.len() {
        let current = chars[index];

        if current.ch == '\\'
            && (chars
                .get(index + 1)
                .is_some_and(|next| markdown_escapable(next.ch))
                || source
                    .get(current.end..)
                    .and_then(|tail| tail.chars().next())
                    .is_some_and(markdown_escapable))
        {
            index += 1;
            continue;
        }

        if current.ch == '<'
            && let Some(end) = html_tag_end(&chars, index)
        {
            index = end + 1;
            continue;
        }

        let mut normalized = current;
        if current.ch == ':' {
            let previous = index
                .checked_sub(1)
                .and_then(|previous| chars.get(previous));
            let next = chars.get(index + 1);
            let next_next = chars.get(index + 2);
            let clock_separator = previous.is_some_and(|item| item.ch.is_ascii_digit())
                && next.is_some_and(|item| item.ch.is_ascii_digit());
            let uri_scheme = next.is_some_and(|item| item.ch == '/')
                && next_next.is_some_and(|item| item.ch == '/');
            if !clock_separator && !uri_scheme {
                normalized.ch = '.';
            }
        }

        if normalized.ch.is_whitespace() {
            if let Some(last) = output.last_mut() {
                if last.ch.is_whitespace() {
                    last.end = normalized.end;
                } else {
                    normalized.ch = ' ';
                    output.push(normalized);
                }
            }
        } else {
            output.push(normalized);
        }
        index += 1;
    }

    while output.first().is_some_and(|item| item.ch.is_whitespace()) {
        output.remove(0);
    }
    while output.last().is_some_and(|item| item.ch.is_whitespace()) {
        output.pop();
    }
    output
}

fn markdown_escapable(ch: char) -> bool {
    ch.is_ascii_punctuation()
}

fn html_tag_end(chars: &[ProjectedChar], start: usize) -> Option<usize> {
    let first = chars.get(start + 1)?.ch;
    if !(first.is_ascii_alphabetic() || matches!(first, '/' | '!' | '?')) {
        return None;
    }
    let mut quote = None;
    for (index, item) in chars.iter().enumerate().skip(start + 1).take(512) {
        match (quote, item.ch) {
            (None, '"' | '\'') => quote = Some(item.ch),
            (Some(expected), ch) if ch == expected => quote = None,
            (None, '>') => return Some(index),
            _ => {}
        }
    }
    None
}

fn flush_projected_block(
    output: &mut Vec<SpeechSegment>,
    chars: &[ProjectedChar],
    paragraph: usize,
) {
    let mut start = 0usize;
    for index in 0..chars.len() {
        let boundary = matches!(chars[index].ch, '.' | '!' | '?' | '。' | '！' | '？')
            && chars
                .get(index + 1)
                .is_none_or(|next| next.ch.is_whitespace());
        if boundary || index + 1 == chars.len() {
            push_segment(output, chars, start, index + 1, paragraph);
            start = index + 1;
        }
    }
}

fn push_segment(
    output: &mut Vec<SpeechSegment>,
    chars: &[ProjectedChar],
    mut start: usize,
    end: usize,
    paragraph: usize,
) {
    while start < end && chars[start].ch.is_whitespace() {
        start += 1;
    }
    if start >= end {
        return;
    }
    let mut chunk = start;
    while chunk < end {
        let mut stop = (chunk + MAX_SPEECH_SEGMENT_CHARS).min(end);
        if stop < end
            && let Some(split) = (chunk..stop)
                .rev()
                .find(|index| chars[*index].ch.is_whitespace())
            && split > chunk
        {
            stop = split;
        }
        let text = chars[chunk..stop]
            .iter()
            .map(|item| item.ch)
            .collect::<String>()
            .trim()
            .to_owned();
        if !text.is_empty() {
            output.push(SpeechSegment {
                text,
                source: SourceOffset(chars[chunk].start)..SourceOffset(chars[stop - 1].end),
                paragraph,
                kind: if start == chunk && stop == end {
                    SpeechSegmentKind::Sentence
                } else {
                    SpeechSegmentKind::ParagraphChunk
                },
            });
        }
        chunk = stop;
        while chunk < end && chars[chunk].ch.is_whitespace() {
            chunk += 1;
        }
    }
}

fn yaml_frontmatter_range(source: &str) -> Option<Range<usize>> {
    let first_end = source.find('\n').unwrap_or(source.len());
    let first = source[..first_end].trim_end_matches('\r');
    if first.trim() != "---" {
        return None;
    }
    let mut line_start = first_end.saturating_add(1).min(source.len());
    while line_start < source.len() {
        let line_end = source[line_start..]
            .find('\n')
            .map_or(source.len(), |relative| line_start + relative);
        let line = source[line_start..line_end].trim_end_matches('\r').trim();
        if matches!(line, "---" | "...") {
            return Some(0..line_end.saturating_add((line_end < source.len()) as usize));
        }
        line_start = line_end.saturating_add(1);
    }
    None
}

fn clamp_boundary(text: &str, mut offset: usize) -> usize {
    while offset > 0 && !text.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snap(s: &str) -> DocumentSnapshot {
        DocumentSnapshot {
            document_id: DocumentId(7),
            revision: Revision(3),
            source: s.into(),
        }
    }

    #[test]
    fn starts_at_sentence_containing_unicode_caret() {
        let s = snap("# Title\n\nПривет мир. Второе предложение!\n");
        let p = build_speech_plan(&s, SourceOffset(30), None);
        assert!(p.segments[p.start_index].text.starts_with("Второе"));
        assert!(
            p.segments
                .iter()
                .all(|x| x.source.start.0 <= x.source.end.0)
        );
    }

    #[test]
    fn selection_limits_scope() {
        let s = snap("Before. Selected words. After.");
        let p = build_speech_plan(
            &s,
            SourceOffset(0),
            Some((SourceOffset(8), SourceOffset(23))),
        );
        assert_eq!(p.scope, SpeechScope::Selection);
        assert_eq!(p.segments.len(), 1);
        assert!(p.segments[0].text.contains("Selected"));
    }

    #[test]
    fn caps_long_unicode_segments() {
        let s = snap(&"ж".repeat(1400));
        let p = build_speech_plan(&s, SourceOffset(0), None);
        assert!(p.segments.iter().all(|x| x.text.chars().count() <= 600));
    }

    #[test]
    fn caret_after_trailing_blank_lines_falls_back_to_last_readable_segment() {
        let s = snap("First sentence. Last sentence!\n\n\n");
        let p = build_speech_plan(&s, SourceOffset(s.source.len()), None);
        assert!(!p.segments.is_empty());
        assert_eq!(p.start_index, p.segments.len() - 1);
        assert_eq!(p.segments[p.start_index].text, "Last sentence!");
    }

    #[test]
    fn speech_projection_reuses_reading_semantics_and_cleans_markdown() {
        let s = snap(
            "---\ntitle: hidden\n---\n# Heading: intro\n\nA **bold** [label](https://example.com) and \\*escaped\\* word.\n\n```rust\nlet hidden = true;\n```\n",
        );
        let p = build_speech_plan(&s, SourceOffset(0), None);
        let text = p
            .segments
            .iter()
            .map(|segment| segment.text.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(!text.contains("title"));
        assert!(!text.contains("https://"));
        assert!(!text.contains("**"));
        assert!(!text.contains("\\"));
        assert!(!text.contains("let hidden"));
        assert!(text.contains("Heading."));
        assert!(text.contains("bold label"));
        assert!(text.contains("escaped"));
    }

    #[test]
    fn list_items_keep_item_boundaries_without_speaking_markdown_markers() {
        let s = snap(
            "Features:\n- First item\n* Second **bold** item\n1. Third item\n- [x] Done item\n",
        );
        let p = build_speech_plan(&s, SourceOffset(0), None);
        let texts = p
            .segments
            .iter()
            .map(|segment| segment.text.as_str())
            .collect::<Vec<_>>();
        assert_eq!(
            texts,
            vec![
                "Features.",
                "First item",
                "Second bold item",
                "Third item",
                "Done item",
            ]
        );
        assert!(
            p.segments
                .windows(2)
                .all(|pair| pair[0].paragraph != pair[1].paragraph)
        );
    }

    #[test]
    fn colon_cleanup_creates_sentence_pause_without_mangling_time_or_uri_scheme() {
        let s = snap("Topic:value at 12:30. Visit https://example.com");
        let p = build_speech_plan(&s, SourceOffset(0), None);
        let text = p
            .segments
            .iter()
            .map(|segment| segment.text.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(text.contains("Topic.value"));
        assert!(text.contains("12:30"));
        assert!(text.contains("https://example.com"));
    }

    #[test]
    fn inline_html_tags_are_not_sent_to_tts() {
        let s = snap("Hello <span class=\"x\">world</span>: next");
        let p = build_speech_plan(&s, SourceOffset(0), None);
        let text = p
            .segments
            .iter()
            .map(|segment| segment.text.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(text, "Hello world. next");
    }
}
