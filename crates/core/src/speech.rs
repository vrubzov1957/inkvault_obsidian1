use crate::{
    DocumentId, Revision, SourceOffset,
    display_map::{VisualRun, build_reading_display_map},
    document::DocumentSnapshot,
};
use std::ops::Range;

/// Read-aloud requests are deliberately medium sized. Very small sentence-per-request chunks
/// amplify provider latency and make the playback buffer fragile, while very large requests are
/// slower to retry and exceed the practical limits of several hosted TTS APIs.
/// Central provider-agnostic TTS chunking policy. Playback and file recording both consume the
/// same `SpeechPlan`, so one future tuning point cannot silently drift between the two paths.
pub const TARGET_SPEECH_SEGMENT_CHARS: usize = 1_000;
pub const MIN_SPEECH_SEGMENT_CHARS: usize = 800;
pub const MAX_SPEECH_SEGMENT_CHARS: usize = 1_200;

/// Hard provider-side text cap enforced by the WASM plugin SDK (`validate_input`). The host
/// planner must never exceed this even when the user increases the target chunk size.
pub const PROVIDER_MAX_SEGMENT_CHARS: usize = 1_200;

/// Permissible offset range for the automatic min/max derivation around the user-selected target.
pub const CHUNK_TARGET_MIN_CHARS: usize = 400;
pub const CHUNK_TARGET_MAX_CHARS: usize = 1_000;
pub const CHUNK_MIN_OFFSET: usize = 200;
pub const CHUNK_MAX_OFFSET: usize = 200;

/// Configurable chunk-size policy supplied to the speech planner. The target drives UI controls;
/// min/max are derived automatically so the planner never overshoots the SDK segment cap while
/// still delivering meaningfully sized chunks to the provider.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpeechChunkPolicy {
    pub target: usize,
    pub min: usize,
    pub max: usize,
}

impl Default for SpeechChunkPolicy {
    fn default() -> Self {
        Self::from_target(TARGET_SPEECH_SEGMENT_CHARS)
    }
}

impl SpeechChunkPolicy {
    #[must_use]
    pub fn from_target(target: usize) -> Self {
        let target = target.clamp(CHUNK_TARGET_MIN_CHARS, CHUNK_TARGET_MAX_CHARS);
        let max = (target + CHUNK_MAX_OFFSET).min(PROVIDER_MAX_SEGMENT_CHARS);
        let min = target.saturating_sub(CHUNK_MIN_OFFSET).min(max);
        Self { target, min, max }
    }
}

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
    /// Envelope used for follow/reveal compatibility. `source_ranges` is authoritative for
    /// highlighting because a provider-sized chunk may span multiple paragraphs while skipping
    /// excluded blocks such as fenced code.
    pub source: Range<SourceOffset>,
    pub source_ranges: Vec<Range<SourceOffset>>,
    /// One source byte for each character of `text`, in order.
    ///
    /// `text` is not a slice of the source: it drops the Markdown a synthesizer would read aloud as
    /// symbols, collapses whitespace and appends a terminal full stop. A caller that wants to know
    /// where in the document the voice has got to therefore cannot interpolate over `source` -- the
    /// characters it would count there are never spoken, so the estimate runs ahead of the voice.
    /// This is the projection the planner already built to produce `text`, kept so the mapping
    /// stays exact instead of being re-derived (and re-derived differently) by the caller.
    pub spoken_source: Vec<SourceOffset>,
    pub paragraph: usize,
    pub paragraph_end: usize,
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

#[derive(Clone, Debug)]
struct SpeechUnit {
    text: String,
    /// Per-character source projection for `text`; see [`SpeechSegment::spoken_source`].
    spoken_source: Vec<SourceOffset>,
    source: Range<SourceOffset>,
    paragraph: usize,
    hard_break_before: bool,
    force_chunk_start: bool,
    natural_sentence: bool,
}

/// Convenience entry point used by UI callers that haven't adopted a configurable chunk policy yet.
#[must_use]
pub fn build_speech_plan(
    snapshot: &DocumentSnapshot,
    cursor: SourceOffset,
    selection: Option<(SourceOffset, SourceOffset)>,
) -> SpeechPlan {
    build_speech_plan_with_policy(snapshot, cursor, selection, SpeechChunkPolicy::default())
}

/// Policy-aware speech planner. Playback and file recording share this path; the policy drives
/// chunk sizing so one future tuning point cannot silently drift between the two.
#[must_use]
pub fn build_speech_plan_with_policy(
    snapshot: &DocumentSnapshot,
    cursor: SourceOffset,
    selection: Option<(SourceOffset, SourceOffset)>,
    policy: SpeechChunkPolicy,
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
    let segments = project_segments(
        &snapshot.source,
        snapshot.revision,
        range,
        selected.is_none().then_some(cursor.0),
        policy,
    );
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

fn project_segments(
    source: &str,
    revision: Revision,
    range: Range<usize>,
    cursor: Option<usize>,
    policy: SpeechChunkPolicy,
) -> Vec<SpeechSegment> {
    let display = build_reading_display_map(source, revision);
    let frontmatter = yaml_frontmatter_range(source);
    let mut units = Vec::new();
    let mut paragraph = 0usize;
    let mut hard_break_pending = false;

    for block in &display.blocks {
        let block_start = block.source.start.0;
        let block_end = block.source.end.0;
        if block_end <= range.start || block_start >= range.end {
            continue;
        }
        let excluded = block.code_block.is_some()
            || frontmatter
                .as_ref()
                .is_some_and(|yaml| block_start < yaml.end && block_end > yaml.start);
        if excluded {
            // Never concatenate speech across content that the reading projection deliberately
            // omits. This keeps the old privacy/semantics boundary while normal paragraphs are
            // now free to share one provider request.
            if !units.is_empty() {
                hard_break_pending = true;
            }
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
            // A block with nothing speakable -- an image-only paragraph, a line of nothing but
            // decoration -- is still a paragraph boundary. Not advancing here would hand the next
            // block the same paragraph index as the previous one, and the packer joins equal
            // paragraphs with a single space instead of a paragraph break: the break, and with it
            // the pause, would silently disappear.
            paragraph += 1;
            continue;
        }
        let first = units.len();
        project_block_units(&mut units, &chars, paragraph, policy);
        if units.len() > first {
            units[first].hard_break_before = hard_break_pending;
            hard_break_pending = false;
            paragraph += 1;
        }
    }

    if let Some(cursor) = cursor
        && let Some(index) = units.iter().position(|unit| unit.source.end.0 > cursor)
    {
        // "Read from caret" starts at the first readable sentence at/after the caret. Force a
        // provider chunk boundary here so coalescing preceding paragraphs never makes playback
        // jump backwards merely to reach the provider-sized target.
        units[index].force_chunk_start = true;
    }

    pack_speech_units(&units, policy)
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

/// Decoration characters that form a thematic break or a setext underline when they stand alone.
fn is_spoken_decoration(ch: char) -> bool {
    matches!(ch, '-' | '=' | '*' | '_' | '~')
}

/// Drop the Markdown syntax that the reading projection does not already hide.
///
/// The projection hides what the reading view renders -- `**`, `~~`, backticks, a `# ` prefix, a
/// list bullet -- and speech inherits that. What it does *not* hide is syntax the reading view also
/// shows literally: a heading whose hashes are not followed by a space, an inline tag, underscore
/// emphasis (the projection has no `_` delimiter), and a thematic break or setext underline. A
/// synthesizer pronounces those characters as symbols, so the spoken projection drops them itself.
///
/// The rules are deliberately narrower than CommonMark. Speech only has to decide whether a
/// character would be read aloud as a symbol, so a run with text on both sides is left alone:
/// `snake_case` and `2*3` keep their punctuation, while `__strong__`, `##Heading`, `#tag`, `---`
/// and `===` lose it.
fn strip_spoken_markdown(chars: Vec<ProjectedChar>) -> Vec<ProjectedChar> {
    let mut dropped = vec![false; chars.len()];
    let mut index = 0usize;
    while index < chars.len() {
        let ch = chars[index].ch;
        let run_start = index;
        while index < chars.len() && chars[index].ch == ch {
            index += 1;
        }
        let run_end = index;
        let before = run_start
            .checked_sub(1)
            .and_then(|previous| chars.get(previous))
            .map(|item| item.ch);
        let after = chars.get(run_end).map(|item| item.ch);
        let before_space = before.is_none_or(char::is_whitespace);
        let after_space = after.is_none_or(char::is_whitespace);
        let drop_run = if is_spoken_decoration(ch)
            && run_end - run_start >= 3
            && before_space
            && after_space
        {
            // A thematic break or a setext underline stands alone as a token of symbols.
            true
        } else if ch == '#' {
            // A heading marker the projection could not hide (no space after the hashes) or an
            // inline tag. A `#` inside a word stays: `C#`, `F#`.
            before_space && after.is_some_and(|ch| !ch.is_whitespace())
        } else if matches!(ch, '*' | '_') {
            // An emphasis delimiter hugs its text and is bounded by whitespace on the outside:
            // `__strong__` opens (whitespace before, text after) and closes (text before,
            // whitespace after).
            (before_space && after.is_some_and(|ch| !ch.is_whitespace()))
                || (after_space && before.is_some_and(|ch| !ch.is_whitespace()))
        } else {
            false
        };
        if drop_run {
            dropped[run_start..run_end].fill(true);
        }
    }
    chars
        .into_iter()
        .zip(dropped)
        .filter_map(|(item, dropped)| (!dropped).then_some(item))
        .collect()
}

fn normalize_spoken_chars(chars: Vec<ProjectedChar>, source: &str) -> Vec<ProjectedChar> {
    let chars = strip_spoken_markdown(chars);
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
        if current.ch == ';' {
            normalized.ch = '.';
        } else if current.ch == ':' {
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

fn project_block_units(
    output: &mut Vec<SpeechUnit>,
    chars: &[ProjectedChar],
    paragraph: usize,
    policy: SpeechChunkPolicy,
) {
    let mut sentence_start = 0usize;
    for index in 0..chars.len() {
        let boundary = matches!(chars[index].ch, '.' | '!' | '?' | '。' | '！' | '？')
            && chars
                .get(index + 1)
                .is_none_or(|next| next.ch.is_whitespace());
        if boundary || index + 1 == chars.len() {
            push_unit_slices(output, chars, sentence_start, index + 1, paragraph, policy);
            sentence_start = index + 1;
        }
    }
}

/// Sentence-final marks. A synthesizer is only guaranteed to pause at these, which is why every
/// spoken unit has to end with one.
fn is_spoken_sentence_final(ch: char) -> bool {
    matches!(ch, '.' | '!' | '?' | '…' | '。' | '！' | '？' | '．')
}

/// Closing quotes and brackets. A synthesizer never pronounces them and the sentence-final mark
/// belongs outside them, so locating the last *significant* character has to step over them.
fn is_spoken_closer(ch: char) -> bool {
    matches!(
        ch,
        '"' | '\'' | '»' | '”' | '’' | ')' | ']' | '}' | '〉' | '》' | '」' | '』'
    )
}

/// Clause and decoration marks that would read as a stray symbol with a full stop merely appended
/// after them (`слово,.`), so the full stop replaces them instead.
fn is_spoken_droppable_tail(ch: char) -> bool {
    matches!(
        ch,
        ',' | ';'
            | ':'
            | '—'
            | '–'
            | '-'
            | '~'
            | '*'
            | '_'
            | '•'
            | '·'
            | '/'
            | '\\'
            | '|'
            | '+'
            | '='
            | '^'
            | '#'
            | '@'
    )
}

/// Length of `chars` after the trailing run of closing quotes/brackets and whitespace. Everything
/// at or beyond the result is never pronounced.
fn spoken_significant_end(chars: &[ProjectedChar]) -> usize {
    let mut end = chars.len();
    while end > 0 && (is_spoken_closer(chars[end - 1].ch) || chars[end - 1].ch.is_whitespace()) {
        end -= 1;
    }
    end
}

/// Give a spoken unit its sentence-final mark, and project every character it keeps back to the
/// source byte it came from.
///
/// The text and the projection are produced together because they are one decision: whichever
/// characters survive the tail trim are exactly the ones with an entry in the map, and the appended
/// full stop is the single character with no source of its own. Two functions would mean two copies
/// of the trim rule, and the copy that drifts is always the one nobody looks at.
///
/// Every unit gets a sentence-final mark, not only the last unit of a paragraph: a provider chunk
/// boundary can fall between any two units, and a chunk that ends mid-clause is a chunk that ends
/// without a pause. Returns an empty text and an empty map when the unit has nothing significant
/// left to say.
///
/// This used to append a full stop only when the last character was alphanumeric, which left every
/// paragraph ending in a dash, a comma, an ellipsis, a bullet or a closing quote with **no**
/// terminal mark at all -- and a paragraph with no terminal mark is a paragraph the synthesizer
/// runs straight into the next one. That lookup also had a hole: it stepped over closing quotes
/// without stepping over the whitespace in front of them, so `… quote »` stopped on the space and
/// never terminated either.
fn finalize_spoken_unit(chars: &[ProjectedChar]) -> (String, Vec<SourceOffset>) {
    let end = spoken_significant_end(chars);
    let Some(significant) = end.checked_sub(1).and_then(|index| chars.get(index)) else {
        return (String::new(), Vec::new());
    };
    let sentence_final = is_spoken_sentence_final(significant.ch);
    let keep = if sentence_final || !is_spoken_droppable_tail(significant.ch) {
        end
    } else {
        end - 1
    };
    let mut kept = &chars[..keep];
    while kept.last().is_some_and(|item| item.ch.is_whitespace()) {
        kept = &kept[..kept.len() - 1];
    }
    let mut text = kept.iter().map(|item| item.ch).collect::<String>();
    let mut spoken_source = kept
        .iter()
        .map(|item| SourceOffset(item.start))
        .collect::<Vec<_>>();
    if !sentence_final {
        // The full stop is not in the source. Anchor it to the end of the last character actually
        // spoken, so an estimate that lands on it resolves to the same row as the word before it
        // rather than to whatever follows the unit.
        let anchor = match kept.last() {
            Some(last) => SourceOffset(last.end),
            None => chars
                .first()
                .map_or(SourceOffset(0), |item| SourceOffset(item.start)),
        };
        text.push('.');
        spoken_source.push(anchor);
    }
    (text, spoken_source)
}

/// Whether finalizing this slice would make it one character longer, which the provider cap has to
/// account for before the slice is emitted.
fn spoken_slice_would_grow(chars: &[ProjectedChar]) -> bool {
    let end = spoken_significant_end(chars);
    match end.checked_sub(1).and_then(|index| chars.get(index)) {
        Some(last) => !is_spoken_sentence_final(last.ch) && !is_spoken_droppable_tail(last.ch),
        None => false,
    }
}

fn push_unit_slices(
    output: &mut Vec<SpeechUnit>,
    chars: &[ProjectedChar],
    mut start: usize,
    end: usize,
    paragraph: usize,
    policy: SpeechChunkPolicy,
) {
    start = trim_char_start(chars, start, end);
    if start >= end {
        return;
    }
    let whole_sentence = end.saturating_sub(start) <= policy.max;
    let mut chunk = start;
    while chunk < end {
        let mut stop = (chunk + policy.max).min(end);
        if stop < end
            && let Some(split) = (chunk..stop)
                .rev()
                .find(|index| chars[*index].ch.is_whitespace())
            && split > chunk
        {
            stop = split;
        }
        let slice_start = trim_char_start(chars, chunk, stop);
        let mut slice_end = stop;
        while slice_end > slice_start && chars[slice_end - 1].ch.is_whitespace() {
            slice_end -= 1;
        }
        // `finalize_spoken_unit` may append a full stop, so a slice that spent the entire
        // `policy.max` budget would leave here one character over it -- and a single unbroken run
        // of text with no whitespace to split on (CJK prose, a long URL, a repeated character) is
        // exactly the case that fills the budget. Give that character back while the slice bounds
        // are still known, which is what keeps every emitted segment within
        // `MAX_SPEECH_SEGMENT_CHARS`.
        if slice_end > slice_start
            && slice_end - slice_start >= policy.max
            && spoken_slice_would_grow(&chars[slice_start..slice_end])
        {
            slice_end -= 1;
        }
        if slice_start < slice_end {
            let (text, spoken_source) = finalize_spoken_unit(&chars[slice_start..slice_end]);
            // A slice that was nothing but Markdown decoration has nothing to say; skipping it
            // keeps the planner from emitting an empty segment.
            if !text.is_empty() {
                output.push(SpeechUnit {
                    text,
                    spoken_source,
                    source: SourceOffset(chars[slice_start].start)
                        ..SourceOffset(chars[slice_end - 1].end),
                    paragraph,
                    hard_break_before: false,
                    force_chunk_start: false,
                    natural_sentence: whole_sentence && slice_start == start && slice_end == end,
                });
            }
        }
        chunk = stop;
        while chunk < end && chars[chunk].ch.is_whitespace() {
            chunk += 1;
        }
    }
}

fn pack_speech_units(units: &[SpeechUnit], policy: SpeechChunkPolicy) -> Vec<SpeechSegment> {
    #[derive(Default)]
    struct PendingChunk {
        text: String,
        spoken_source: Vec<SourceOffset>,
        source_ranges: Vec<Range<SourceOffset>>,
        paragraph: Option<usize>,
        paragraph_end: usize,
        natural_sentence_count: usize,
        unit_count: usize,
    }

    fn flush(output: &mut Vec<SpeechSegment>, pending: &mut PendingChunk) {
        if pending.text.is_empty() {
            return;
        }
        let Some(first_source) = pending.source_ranges.first().cloned() else {
            pending.text.clear();
            pending.spoken_source.clear();
            return;
        };
        let last_source = pending
            .source_ranges
            .last()
            .cloned()
            .unwrap_or(first_source.clone());
        let paragraph = pending.paragraph.unwrap_or(0);
        output.push(SpeechSegment {
            text: std::mem::take(&mut pending.text),
            spoken_source: std::mem::take(&mut pending.spoken_source),
            source: first_source.start..last_source.end,
            source_ranges: std::mem::take(&mut pending.source_ranges),
            paragraph,
            paragraph_end: pending.paragraph_end,
            kind: if pending.unit_count == 1 && pending.natural_sentence_count == 1 {
                SpeechSegmentKind::Sentence
            } else {
                SpeechSegmentKind::ParagraphChunk
            },
        });
        pending.paragraph = None;
        pending.paragraph_end = 0;
        pending.natural_sentence_count = 0;
        pending.unit_count = 0;
    }

    fn pending_len(pending: &PendingChunk) -> usize {
        pending.text.chars().count()
    }

    fn units_len(units: &[SpeechUnit]) -> usize {
        units
            .iter()
            .enumerate()
            .map(|(index, unit)| unit.text.chars().count() + usize::from(index > 0))
            .sum()
    }

    fn append_unit(pending: &mut PendingChunk, unit: &SpeechUnit) {
        if !pending.text.is_empty() {
            // The separator is spoken -- a synthesizer pauses on it -- so it takes a place in the
            // projection as well, or the map would fall one entry short of the text for every unit
            // boundary and the estimate would drift by the number of units in the chunk. It belongs
            // to the gap between two units, and anchoring it to the start of the unit it introduces
            // keeps the map non-decreasing.
            let separator = if pending.paragraph_end == unit.paragraph {
                " "
            } else {
                "\n\n"
            };
            pending.text.push_str(separator);
            for _ in 0..separator.chars().count() {
                pending.spoken_source.push(unit.source.start);
            }
        }
        pending.text.push_str(&unit.text);
        pending.spoken_source.extend_from_slice(&unit.spoken_source);
        pending.source_ranges.push(unit.source.clone());
        pending.paragraph.get_or_insert(unit.paragraph);
        pending.paragraph_end = unit.paragraph;
        pending.natural_sentence_count += usize::from(unit.natural_sentence);
        pending.unit_count = pending.unit_count.saturating_add(1);
    }

    fn append_group(pending: &mut PendingChunk, group: &[SpeechUnit]) {
        for unit in group {
            append_unit(pending, unit);
        }
    }

    let mut output = Vec::new();
    let mut pending = PendingChunk::default();
    let mut index = 0usize;

    while index < units.len() {
        let first = &units[index];
        if (first.hard_break_before || first.force_chunk_start) && !pending.text.is_empty() {
            flush(&mut output, &mut pending);
        }

        // Treat a paragraph slice as an atomic preference. If the complete next paragraph fits
        // and brings us closer to the target, absorb it. If it is a long paragraph, flush before
        // entering it rather than taking only its short first sentence to pad the prior chunk.
        let mut group_end = index + 1;
        while group_end < units.len()
            && units[group_end].paragraph == first.paragraph
            && !units[group_end].hard_break_before
            && !units[group_end].force_chunk_start
        {
            group_end += 1;
        }
        let group = &units[index..group_end];
        let group_len = units_len(group);

        if group_len <= policy.max {
            if pending.text.is_empty() {
                append_group(&mut pending, group);
            } else {
                let current_len = pending_len(&pending);
                let candidate_len = current_len.saturating_add(2).saturating_add(group_len);
                let improves_target =
                    candidate_len.abs_diff(policy.target) < current_len.abs_diff(policy.target);
                if candidate_len <= policy.max && (current_len < policy.min || improves_target) {
                    append_group(&mut pending, group);
                } else {
                    flush(&mut output, &mut pending);
                    append_group(&mut pending, group);
                }
            }
            index = group_end;
            continue;
        }

        // Oversized paragraph: do not contaminate the preceding paragraph just to hit the target.
        // Split inside this paragraph at sentence/word units, still preferring a nearby boundary
        // that does not leave a tiny remainder.
        if !pending.text.is_empty() {
            flush(&mut output, &mut pending);
        }
        for (relative, unit) in group.iter().enumerate() {
            let current_len = pending_len(&pending);
            let separator_len = usize::from(!pending.text.is_empty());
            let candidate_len = current_len
                .saturating_add(separator_len)
                .saturating_add(unit.text.chars().count());
            let remaining_after = units_len(&group[relative + 1..]);
            let split_near_target = !pending.text.is_empty()
                && current_len >= policy.min
                && candidate_len > policy.target
                && remaining_after >= policy.min
                && current_len.abs_diff(policy.target) <= candidate_len.abs_diff(policy.target);
            if !pending.text.is_empty() && (candidate_len > policy.max || split_near_target) {
                flush(&mut output, &mut pending);
            }
            append_unit(&mut pending, unit);
        }
        index = group_end;
    }

    flush(&mut output, &mut pending);
    output
}

fn trim_char_start(chars: &[ProjectedChar], mut start: usize, end: usize) -> usize {
    while start < end && chars[start].ch.is_whitespace() {
        start += 1;
    }
    start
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
        let p =
            build_speech_plan_with_policy(&s, SourceOffset(30), None, SpeechChunkPolicy::default());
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
        let p = build_speech_plan_with_policy(
            &s,
            SourceOffset(0),
            Some((SourceOffset(8), SourceOffset(23))),
            SpeechChunkPolicy::default(),
        );
        assert_eq!(p.scope, SpeechScope::Selection);
        assert_eq!(p.segments.len(), 1);
        assert!(p.segments[0].text.contains("Selected"));
    }

    #[test]
    fn caps_long_unicode_segments() {
        let s = snap(&"ж".repeat(1400));
        let p =
            build_speech_plan_with_policy(&s, SourceOffset(0), None, SpeechChunkPolicy::default());
        assert!(
            p.segments
                .iter()
                .all(|x| x.text.chars().count() <= MAX_SPEECH_SEGMENT_CHARS)
        );
    }

    #[test]
    fn short_sentences_are_coalesced_into_provider_sized_chunks() {
        let sentence = "A compact sentence with enough words to exercise batching. ";
        let s = snap(&sentence.repeat(18));
        let p =
            build_speech_plan_with_policy(&s, SourceOffset(0), None, SpeechChunkPolicy::default());
        assert!(p.segments.len() < 8, "segments: {:?}", p.segments);
        assert!(
            p.segments
                .iter()
                .all(|segment| segment.text.chars().count() <= MAX_SPEECH_SEGMENT_CHARS)
        );
        assert!(
            p.segments
                .iter()
                .take(p.segments.len().saturating_sub(1))
                .all(|segment| segment.text.chars().count() >= MIN_SPEECH_SEGMENT_CHARS)
        );
    }

    #[test]
    fn caret_sentence_starts_a_new_chunk_even_when_paragraph_is_batched() {
        let source = "First short sentence. Second short sentence. Third short sentence. Fourth short sentence.";
        let s = snap(source);
        let cursor = SourceOffset(source.find("Third").unwrap());
        let p = build_speech_plan_with_policy(&s, cursor, None, SpeechChunkPolicy::default());
        assert!(p.segments[p.start_index].text.starts_with("Third"));
    }

    #[test]
    fn caret_after_trailing_blank_lines_falls_back_to_last_readable_segment() {
        let s = snap("First sentence. Last sentence!\n\n\n");
        let p = build_speech_plan_with_policy(
            &s,
            SourceOffset(s.source.len()),
            None,
            SpeechChunkPolicy::default(),
        );
        assert!(!p.segments.is_empty());
        assert_eq!(p.start_index, p.segments.len() - 1);
        // The trailing blank lines must not become their own (empty) trailing segment. How the
        // last readable sentence is packed depends on the shared chunk policy: short sentences are
        // coalesced into one provider-sized segment, so assert on the invariant the test exists
        // for -- the caret lands on the segment that carries the last readable text -- instead of
        // hard-coding a split boundary that the 1000/800/1200 policy is allowed to move.
        assert!(
            p.segments[p.start_index].text.ends_with("Last sentence!"),
            "segments: {:?}",
            p.segments
        );
        assert!(
            p.segments
                .iter()
                .all(|segment| !segment.text.trim().is_empty()),
            "trailing blank lines produced an empty segment: {:?}",
            p.segments
        );
    }

    #[test]
    fn speech_projection_reuses_reading_semantics_and_cleans_markdown() {
        let s = snap(
            "---\ntitle: hidden\n---\n# Heading: intro\n\nA **bold** [label](https://example.com) and \\*escaped\\* word.\n\n```rust\nlet hidden = true;\n```\n",
        );
        let p =
            build_speech_plan_with_policy(&s, SourceOffset(0), None, SpeechChunkPolicy::default());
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

    /// The projection is what lets the in-chunk estimate count speech instead of source. Three
    /// things have to hold at once for every chunk: one entry per spoken character, no entry ever
    /// moving backwards, and every entry inside the envelope of the chunk it describes. The heading
    /// case is the reason the projection exists — an estimate interpolating over the source span
    /// starts at the `#`, which the synthesizer never says.
    #[test]
    fn spoken_projection_covers_the_spoken_text_with_source_bytes() {
        let source = "---\ntitle: hidden\n---\n# Heading: intro\n\nA **bold** [label](https://example.com) word.\n";
        let s = snap(source);
        let p =
            build_speech_plan_with_policy(&s, SourceOffset(0), None, SpeechChunkPolicy::default());
        assert!(!p.segments.is_empty());
        for segment in &p.segments {
            assert_eq!(
                segment.spoken_source.len(),
                segment.text.chars().count(),
                "one entry per spoken character: {:?}",
                segment.text
            );
            assert!(
                segment
                    .spoken_source
                    .windows(2)
                    .all(|pair| pair[0] <= pair[1]),
                "the projection must not move backwards: {:?}",
                segment.spoken_source
            );
            assert!(
                segment
                    .spoken_source
                    .iter()
                    .all(|byte| segment.source.start <= *byte && *byte <= segment.source.end),
                "every entry belongs to the chunk it describes: {:?} vs {:?}",
                segment.spoken_source,
                segment.source
            );
        }
        let heading = p
            .segments
            .iter()
            .find(|segment| segment.text.starts_with("Heading"))
            .expect("the heading is spoken");
        assert_eq!(
            heading.spoken_source[0],
            SourceOffset(source.find('H').expect("the heading has an H")),
            "the first spoken character is the H, not the heading marker in front of it"
        );
        // The divergence that matters is *inside* a chunk: the estimate interpolates across the
        // whole chunk, so every stripped character in front of the current word pulls it ahead. Here
        // the two emphasis runs are two bytes each, and the spoken text starts them at index 2.
        let paragraph = p
            .segments
            .iter()
            .find(|segment| segment.text.contains("bold label"))
            .expect("the emphasis paragraph is spoken");
        let bold_in_text = paragraph.text.find("bold").expect("bold survives as text");
        let bold_in_source = source.find("bold").expect("bold is in the source");
        assert_eq!(
            paragraph.spoken_source[bold_in_text],
            SourceOffset(bold_in_source)
        );
        assert_ne!(
            paragraph.source.start.0 + bold_in_text,
            bold_in_source,
            "the source span would have named the wrong byte"
        );
    }

    #[test]
    fn speech_projection_terminates_lines_and_replaces_strong_clause_markers() {
        let s = snap("# Заголовок\n\nСтрока без знака\n\nВторая: часть; финал 42\n");
        let p =
            build_speech_plan_with_policy(&s, SourceOffset(0), None, SpeechChunkPolicy::default());
        let text = p
            .segments
            .iter()
            .map(|segment| segment.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(!text.contains('#'));
        assert!(!text.contains(':'));
        assert!(!text.contains(';'));
        assert!(text.contains("Заголовок."));
        assert!(text.contains("Строка без знака."));
        assert!(text.contains("Вторая. часть. финал 42."));
    }

    #[test]
    fn list_items_keep_structural_pauses_while_sharing_provider_chunks() {
        let s = snap(
            "Features:\n- First item\n* Second **bold** item\n1. Third item\n- [x] Done item\n",
        );
        let p =
            build_speech_plan_with_policy(&s, SourceOffset(0), None, SpeechChunkPolicy::default());
        assert_eq!(p.segments.len(), 1);
        assert_eq!(
            p.segments[0].text,
            "Features.\n\nFirst item.\n\nSecond bold item.\n\nThird item.\n\nDone item."
        );
        assert_eq!(p.segments[0].paragraph, 0);
        assert_eq!(p.segments[0].paragraph_end, 4);
        assert_eq!(p.segments[0].source_ranges.len(), 5);
        assert!(!p.segments[0].text.contains('*'));
        assert!(!p.segments[0].text.contains("[x]"));
    }

    #[test]
    fn short_paragraphs_batch_across_block_boundaries_toward_provider_target() {
        let paragraph =
            "A short paragraph with enough ordinary words to make batching behavior measurable.";
        let source = (0..12)
            .map(|index| format!("{paragraph} Number {index}."))
            .collect::<Vec<_>>()
            .join("\n\n");
        let p = build_speech_plan_with_policy(
            &snap(&source),
            SourceOffset(0),
            None,
            SpeechChunkPolicy::default(),
        );
        assert!(p.segments.len() < 12, "segments: {:?}", p.segments);
        assert!(
            p.segments
                .iter()
                .any(|segment| segment.text.contains("\n\n"))
        );
        assert!(
            p.segments
                .iter()
                .all(|segment| segment.text.chars().count() <= MAX_SPEECH_SEGMENT_CHARS)
        );
        assert!(
            p.segments
                .iter()
                .take(p.segments.len().saturating_sub(1))
                .all(|segment| segment.text.chars().count() >= MIN_SPEECH_SEGMENT_CHARS)
        );
    }

    #[test]
    fn excluded_code_is_a_hard_batch_boundary_and_never_part_of_highlight_ranges() {
        let before = "Before text with enough words for the spoken projection. ".repeat(5);
        let after = "After text with enough words for the spoken projection. ".repeat(5);
        let source = format!("{before}\n\n```rust\nlet secret = 42;\n```\n\n{after}");
        let code_start = source.find("```rust").unwrap();
        let code_end = source.rfind("```").unwrap() + 3;
        let p = build_speech_plan_with_policy(
            &snap(&source),
            SourceOffset(0),
            None,
            SpeechChunkPolicy::default(),
        );
        assert!(p.segments.len() >= 2);
        assert!(
            p.segments
                .iter()
                .all(|segment| !segment.text.contains("secret"))
        );
        assert!(p.segments.iter().all(|segment| {
            segment
                .source_ranges
                .iter()
                .all(|range| range.end.0 <= code_start || range.start.0 >= code_end)
        }));
        assert!(p.segments.iter().all(|segment| {
            !(segment.source.start.0 < code_start && segment.source.end.0 > code_end)
        }));
    }

    #[test]
    fn colon_cleanup_creates_sentence_pause_without_mangling_time_or_uri_scheme() {
        let s = snap("Topic:value at 12:30. Visit https://example.com");
        let p =
            build_speech_plan_with_policy(&s, SourceOffset(0), None, SpeechChunkPolicy::default());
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
        let p =
            build_speech_plan_with_policy(&s, SourceOffset(0), None, SpeechChunkPolicy::default());
        let text = p
            .segments
            .iter()
            .map(|segment| segment.text.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        // The tags must not reach the provider, the colon is spoken as a clause stop, and the
        // projection terminates the line, so the spoken text ends with a full stop.
        assert_eq!(text, "Hello world. next.");
    }
    #[test]
    fn configured_tts_chunk_policy_matches_iteration_target() {
        let policy = SpeechChunkPolicy::default();
        assert_eq!(policy.target, TARGET_SPEECH_SEGMENT_CHARS);
        assert_eq!(policy.min, MIN_SPEECH_SEGMENT_CHARS);
        assert_eq!(policy.max, MAX_SPEECH_SEGMENT_CHARS);
        assert!(policy.min <= policy.target && policy.target <= policy.max);
        assert!(policy.max <= MAX_SPEECH_SEGMENT_CHARS);
    }

    #[test]
    fn nearby_short_paragraph_is_preferred_over_early_sentence_cut() {
        let first = format!("{}.", "alpha ".repeat(140));
        let second = format!("{}.", "beta ".repeat(26));
        let source = format!("{first}\n\n{second}");
        let plan = build_speech_plan_with_policy(
            &snap(&source),
            SourceOffset(0),
            None,
            SpeechChunkPolicy::default(),
        );
        assert_eq!(plan.segments.len(), 1, "segments: {:?}", plan.segments);
        assert!(plan.segments[0].text.contains("\n\n"));
        assert!(plan.segments[0].text.chars().count() <= MAX_SPEECH_SEGMENT_CHARS);
    }

    #[test]
    fn long_next_paragraph_starts_in_a_fresh_chunk() {
        let first = format!("{}.", "alpha ".repeat(120));
        let long = format!("{}. {}.", "beta ".repeat(45), "gamma ".repeat(150));
        let source = format!("{first}\n\n{long}");
        let plan = build_speech_plan_with_policy(
            &snap(&source),
            SourceOffset(0),
            None,
            SpeechChunkPolicy::default(),
        );
        assert!(plan.segments.len() >= 2, "segments: {:?}", plan.segments);
        assert!(!plan.segments[0].text.contains("beta"));
        assert!(plan.segments[1].text.starts_with("beta"));
        assert!(
            plan.segments
                .iter()
                .all(|segment| segment.text.chars().count() <= MAX_SPEECH_SEGMENT_CHARS)
        );
    }

    /// The marks a synthesizer is guaranteed to pause at. Nothing else is.
    fn ends_with_pause(text: &str) -> bool {
        text.trim_end()
            .chars()
            .last()
            .is_some_and(|last| matches!(last, '.' | '!' | '?' | '…' | '。' | '！' | '？' | '．'))
    }

    fn spoken_text(source: &str) -> String {
        let plan = build_speech_plan_with_policy(
            &snap(source),
            SourceOffset(0),
            None,
            SpeechChunkPolicy::default(),
        );
        plan.segments
            .iter()
            .map(|segment| segment.text.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    }

    #[test]
    fn every_paragraph_ends_with_a_pause_even_when_it_does_not_end_in_a_word() {
        // Every one of these paragraphs used to reach the provider with no terminal mark at all,
        // because the old terminator only fired when the last character was alphanumeric -- and it
        // stepped over a closing quote without stepping over the whitespace in front of it, so
        // `Para quote »` stopped on the space. A paragraph with no terminal mark is a paragraph the
        // synthesizer runs straight into the next one: the reported missing pause.
        let source = "Para period.\n\nPara dash —\n\nPara comma,\n\nPara ellipsis…\n\nPara colon:\n\nPara semicolon;\n\nPara paren)\n\nPara quote »\n\nPara bullet *\n\nSetext title\n===\n\nTail word";
        let plan = build_speech_plan_with_policy(
            &snap(source),
            SourceOffset(0),
            None,
            SpeechChunkPolicy::default(),
        );
        let text = plan
            .segments
            .iter()
            .map(|segment| segment.text.as_str())
            .collect::<Vec<_>>()
            .join("");
        for paragraph in text.split("\n\n") {
            assert!(
                ends_with_pause(paragraph),
                "paragraph has no pause at its end: {paragraph:?}"
            );
        }
        assert!(text.contains("Para dash."));
        assert!(text.contains("Para comma."));
        assert!(text.contains("Para quote."));
        assert!(text.contains("Para bullet."));
        assert!(text.contains("Tail word."));
        // An ellipsis is a sentence-final mark in its own right, so it is kept rather than rewritten:
        // the requirement is the pause, not the character.
        assert!(text.contains("Para ellipsis…"));
    }

    #[test]
    fn every_provider_segment_ends_with_a_pause_so_a_chunk_boundary_never_cuts_a_clause() {
        // A provider chunk boundary can fall between any two units, so *every* unit has to end with
        // a mark -- not only the last one of a paragraph. A long document forces several segments.
        let sentence = "A compact sentence with enough words to exercise batching. ";
        let source = sentence.repeat(40);
        let plan = build_speech_plan_with_policy(
            &snap(&source),
            SourceOffset(0),
            None,
            SpeechChunkPolicy::default(),
        );
        assert!(plan.segments.len() >= 2, "segments: {:?}", plan.segments);
        for segment in &plan.segments {
            assert!(
                ends_with_pause(&segment.text),
                "segment ends without a pause: {:?}",
                segment.text
            );
        }
    }

    #[test]
    fn spoken_text_never_carries_markdown_syntax_a_synthesizer_would_pronounce() {
        // The reading projection hides what the reading view renders. What it shows literally --
        // `##Heading`, `#tag`, `__strong__`, a thematic break, a setext underline -- used to reach
        // the provider as symbols.
        let source = "# Heading one\n\n##Heading no space\n\nPlain **bold** and *italic* and __strong__ and _em_ and ~~strike~~ and `code`.\n\nAn #tag inline\n\n---\n\nTitle\n===\n";
        let text = spoken_text(source);
        assert!(!text.contains('#'), "hash reached the provider: {text:?}");
        assert!(
            !text.contains('*'),
            "asterisk reached the provider: {text:?}"
        );
        assert!(
            !text.contains('_'),
            "underscore reached the provider: {text:?}"
        );
        assert!(!text.contains('~'), "tilde reached the provider: {text:?}");
        assert!(
            !text.contains('`'),
            "backtick reached the provider: {text:?}"
        );
        assert!(
            !text.contains("---"),
            "thematic break reached the provider: {text:?}"
        );
        assert!(
            !text.contains("==="),
            "setext underline reached the provider: {text:?}"
        );
        assert!(text.contains("Heading one."));
        assert!(text.contains("Heading no space."));
        assert!(text.contains("bold and italic and strong and em and strike and code."));
        assert!(text.contains("An tag inline."));
        assert!(text.contains("Title."));
    }

    #[test]
    fn markdown_syntax_inside_a_word_is_left_alone() {
        // Speech only has to decide whether a character would be read aloud as a symbol, so a run
        // with text on both sides stays: an identifier is not emphasis, and `2*3` is not a bullet.
        let text = spoken_text("Use snake_case and SCREAMING_SNAKE and 2*3 in C# and F#.\n");
        assert!(
            text.contains("snake_case"),
            "identifier lost its underscore: {text:?}"
        );
        assert!(
            text.contains("SCREAMING_SNAKE"),
            "identifier lost its underscore: {text:?}"
        );
        assert!(
            text.contains("2*3"),
            "arithmetic lost its asterisk: {text:?}"
        );
        assert!(text.contains("C#"), "language name lost its hash: {text:?}");
        assert!(text.contains("F#"), "language name lost its hash: {text:?}");
    }

    #[test]
    fn a_block_with_nothing_to_say_still_separates_its_neighbours() {
        // The paragraph counter only advanced for blocks that produced characters, so a paragraph
        // that speaks nothing (an image-only line) handed the *next* paragraph the same index as the
        // previous one -- and the packer joins equal paragraphs with a single space. The paragraph
        // break, and with it the pause, disappeared.
        let source = "First paragraph.\n\n![only an image](img.png)\n\nSecond paragraph.";
        let text = spoken_text(source);
        assert!(
            text.contains("First paragraph.\n\nSecond paragraph."),
            "an image-only paragraph swallowed the paragraph break: {text:?}"
        );
    }
}
