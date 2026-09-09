use crate::{DocumentId, Revision, SourceOffset, document::DocumentSnapshot};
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
    let mut segments = project_segments(&snapshot.source, range);
    let start_index = if selected.is_some() {
        0
    } else {
        segments
            .iter()
            .position(|segment| segment.source.end.0 > cursor.0)
            .unwrap_or(segments.len())
    };
    if scope == SpeechScope::FromCaret
        && start_index < segments.len()
        && cursor.0 > segments[start_index].source.start.0
    {
        // Start with the complete sentence containing the caret: speech sounds natural and the
        // highlight remains a stable source range instead of beginning mid-grapheme.
    }
    SpeechPlan {
        document_id: snapshot.document_id,
        revision: snapshot.revision,
        scope,
        segments: std::mem::take(&mut segments),
        start_index,
    }
}

fn project_segments(source: &str, range: Range<usize>) -> Vec<SpeechSegment> {
    let mut output = Vec::new();
    let mut paragraph = 0usize;
    let mut paragraph_chars: Vec<(char, usize, usize)> = Vec::new();
    let mut in_fence = false;
    let mut line_start = range.start;
    for line in source[range.clone()].split_inclusive('\n') {
        let next_line_start = line_start + line.len();
        let trimmed = line.trim();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            line_start = next_line_start;
            continue;
        }
        if trimmed.is_empty() {
            flush_paragraph(&mut output, &mut paragraph_chars, paragraph);
            paragraph += 1;
            line_start = next_line_start;
            continue;
        }
        let mut byte = line_start;
        let mut prefix = true;
        for ch in line.chars() {
            let end = byte + ch.len_utf8();
            let skip = ch == '\n'
                || (prefix && matches!(ch, '#' | '>' | '-' | '*' | '+' | ' ' | '\t'))
                || (!in_fence && matches!(ch, '`' | '[' | ']' | '_' | '*'));
            if !skip {
                paragraph_chars.push((ch, byte, end));
            }
            if !ch.is_whitespace() && !matches!(ch, '#' | '>' | '-' | '*' | '+') {
                prefix = false;
            }
            byte = end;
        }
        if !paragraph_chars
            .last()
            .is_some_and(|(ch, _, _)| ch.is_whitespace())
        {
            paragraph_chars.push((' ', byte.saturating_sub(1), byte.saturating_sub(1)));
        }
        line_start = next_line_start;
    }
    flush_paragraph(&mut output, &mut paragraph_chars, paragraph);
    output
}

fn flush_paragraph(
    output: &mut Vec<SpeechSegment>,
    chars: &mut Vec<(char, usize, usize)>,
    paragraph: usize,
) {
    while chars.last().is_some_and(|(ch, _, _)| ch.is_whitespace()) {
        chars.pop();
    }
    let mut start = 0usize;
    for index in 0..chars.len() {
        let boundary = matches!(chars[index].0, '.' | '!' | '?' | '。' | '！' | '？')
            && chars
                .get(index + 1)
                .is_none_or(|(ch, _, _)| ch.is_whitespace());
        if boundary || index + 1 == chars.len() {
            push_segment(output, chars, start, index + 1, paragraph);
            start = index + 1;
        }
    }
    chars.clear();
}

fn push_segment(
    output: &mut Vec<SpeechSegment>,
    chars: &[(char, usize, usize)],
    mut start: usize,
    end: usize,
    paragraph: usize,
) {
    while start < end && chars[start].0.is_whitespace() {
        start += 1
    }
    if start >= end {
        return;
    }
    let mut chunk = start;
    while chunk < end {
        let mut stop = (chunk + MAX_SPEECH_SEGMENT_CHARS).min(end);
        if stop < end {
            if let Some(split) = (chunk..stop).rev().find(|i| chars[*i].0.is_whitespace()) {
                if split > chunk {
                    stop = split;
                }
            }
        }
        let text = chars[chunk..stop]
            .iter()
            .map(|(ch, _, _)| *ch)
            .collect::<String>()
            .trim()
            .to_owned();
        if !text.is_empty() {
            output.push(SpeechSegment {
                text,
                source: SourceOffset(chars[chunk].1)..SourceOffset(chars[stop - 1].2),
                paragraph,
                kind: if start == chunk && stop == end {
                    SpeechSegmentKind::Sentence
                } else {
                    SpeechSegmentKind::ParagraphChunk
                },
            });
        }
        chunk = stop;
        while chunk < end && chars[chunk].0.is_whitespace() {
            chunk += 1
        }
    }
}

fn clamp_boundary(text: &str, mut offset: usize) -> usize {
    while offset > 0 && !text.is_char_boundary(offset) {
        offset -= 1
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
}
