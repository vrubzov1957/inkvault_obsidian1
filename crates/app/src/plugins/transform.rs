use inkvault_core::{
    DocumentId, Revision, SourceOffset,
    document::{LineEnding, SourceTextEdit},
};
use inkvault_plugin_runtime::{
    GuestWarning, MAX_EDIT_COUNT, MAX_INPUT_BYTES, MAX_SINGLE_REPLACEMENT_BYTES, MAX_SUMMARY_BYTES,
    MAX_TOTAL_REPLACEMENT_BYTES, MAX_WARNING_CODE_BYTES, MAX_WARNING_MESSAGE_BYTES, MAX_WARNINGS,
    TransformOutput,
};
use std::{ops::Range, sync::Arc};
use thiserror::Error;

#[derive(Clone, Debug)]
pub struct TransformInvocation {
    pub request_id: u64,
    pub plugin_id: String,
    pub command_id: String,
    pub component_path: std::path::PathBuf,
    pub document_id: DocumentId,
    pub expected_revision: Revision,
    pub source: Arc<str>,
    pub preferred_line_ending: LineEnding,
}

#[derive(Clone, Debug)]
pub struct TransformSource {
    pub plugin_id: String,
    pub command_id: String,
}

#[derive(Clone, Debug)]
pub struct TransformWarning {
    pub code: String,
    pub message: String,
}

#[derive(Clone, Debug)]
pub struct TransformPlan {
    pub source: TransformSource,
    pub document_id: DocumentId,
    pub expected_revision: Revision,
    pub edits: Vec<SourceTextEdit>,
    pub summary: String,
    pub warnings: Vec<TransformWarning>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum TransformValidationError {
    #[error("source is larger than the 8 MiB transform limit")]
    InputTooLarge,
    #[error("plugin returned too many edits")]
    TooManyEdits,
    #[error("plugin edit range is outside the source")]
    OutOfRange,
    #[error("plugin edit range is not on UTF-8 boundaries")]
    InvalidUtf8Boundary,
    #[error("plugin edits overlap")]
    Overlap,
    #[error("plugin replacement output exceeds policy")]
    ReplacementLimit,
    #[error("plugin summary or warnings exceed policy")]
    MetadataLimit,
}

pub fn validate_output(
    invocation: &TransformInvocation,
    output: TransformOutput,
) -> Result<TransformPlan, TransformValidationError> {
    if invocation.source.len() > MAX_INPUT_BYTES {
        return Err(TransformValidationError::InputTooLarge);
    }
    if output.edits.len() > MAX_EDIT_COUNT {
        return Err(TransformValidationError::TooManyEdits);
    }
    if output.summary.len() > MAX_SUMMARY_BYTES
        || output.warnings.len() > MAX_WARNINGS
        || output.warnings.iter().any(|warning| {
            warning.code.len() > MAX_WARNING_CODE_BYTES
                || warning.message.len() > MAX_WARNING_MESSAGE_BYTES
        })
    {
        return Err(TransformValidationError::MetadataLimit);
    }
    let mut edits = output.edits;
    edits.sort_by_key(|edit| (edit.start_byte, edit.end_byte));
    let mut previous_end = 0usize;
    let mut total_replacement = 0usize;
    let mut trusted = Vec::with_capacity(edits.len());
    for edit in edits {
        let start =
            usize::try_from(edit.start_byte).map_err(|_| TransformValidationError::OutOfRange)?;
        let end =
            usize::try_from(edit.end_byte).map_err(|_| TransformValidationError::OutOfRange)?;
        if start > end || end > invocation.source.len() {
            return Err(TransformValidationError::OutOfRange);
        }
        if !invocation.source.is_char_boundary(start) || !invocation.source.is_char_boundary(end) {
            return Err(TransformValidationError::InvalidUtf8Boundary);
        }
        if start < previous_end {
            return Err(TransformValidationError::Overlap);
        }
        if edit.replacement.len() > MAX_SINGLE_REPLACEMENT_BYTES {
            return Err(TransformValidationError::ReplacementLimit);
        }
        total_replacement = total_replacement.saturating_add(edit.replacement.len());
        if total_replacement > MAX_TOTAL_REPLACEMENT_BYTES {
            return Err(TransformValidationError::ReplacementLimit);
        }
        previous_end = end;
        trusted.push(SourceTextEdit {
            range: SourceOffset(start)..SourceOffset(end),
            replacement: edit.replacement,
        });
    }
    Ok(TransformPlan {
        source: TransformSource {
            plugin_id: invocation.plugin_id.clone(),
            command_id: invocation.command_id.clone(),
        },
        document_id: invocation.document_id,
        expected_revision: invocation.expected_revision,
        edits: trusted,
        summary: output.summary,
        warnings: output.warnings.into_iter().map(convert_warning).collect(),
    })
}

#[must_use]
pub fn preview_after(source: &str, edits: &[SourceTextEdit]) -> String {
    let mut output = source.to_owned();
    for edit in edits.iter().rev() {
        output.replace_range(edit.range.start.0..edit.range.end.0, &edit.replacement);
    }
    output
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransformPreviewLine {
    pub text: String,
    pub changed: bool,
    pub highlights: Vec<Range<usize>>,
}

#[derive(Clone, Debug)]
pub struct TransformPreviewDiff {
    pub before: Arc<[TransformPreviewLine]>,
    pub after: Arc<[TransformPreviewLine]>,
}

/// Build the bounded side-by-side diff once when a trusted transform plan arrives. Rendering can
/// then remain proportional to virtualized visible rows; no frame runs LCS or replays plugin edits.
#[must_use]
pub fn build_preview_diff(
    source: &str,
    edits: &[SourceTextEdit],
    max_chars: usize,
) -> TransformPreviewDiff {
    let after = preview_after(source, edits);
    let mut before_ranges = Vec::with_capacity(edits.len());
    let mut after_ranges = Vec::with_capacity(edits.len());
    let mut delta: isize = 0;
    for edit in edits {
        let start = edit.range.start.0;
        let end = edit.range.end.0;
        before_ranges.push(start..end);
        let shifted_start = start.saturating_add_signed(delta);
        let shifted_end = shifted_start.saturating_add(edit.replacement.len());
        after_ranges.push(shifted_start..shifted_end);
        delta = delta.saturating_add(edit.replacement.len() as isize - (end - start) as isize);
    }
    TransformPreviewDiff {
        before: preview_lines_with_ranges(source, &before_ranges, max_chars).into(),
        after: preview_lines_with_ranges(&after, &after_ranges, max_chars).into(),
    }
}

fn preview_lines_with_ranges(
    source: &str,
    ranges: &[Range<usize>],
    max_chars: usize,
) -> Vec<TransformPreviewLine> {
    let cutoff = source
        .char_indices()
        .nth(max_chars)
        .map_or(source.len(), |(index, _)| index);
    let truncated = cutoff < source.len();
    let visible = &source[..cutoff];
    let mut lines = Vec::new();
    let mut line_start = 0usize;
    for raw in visible.split_inclusive('\n') {
        let text = raw.strip_suffix('\n').unwrap_or(raw);
        let line_end = line_start + text.len();
        let line_full_end = line_start + raw.len();
        let mut highlights = Vec::new();
        let mut changed = false;
        for range in ranges {
            if range.start > cutoff {
                continue;
            }
            if range.is_empty() {
                if range.start >= line_start && range.start <= line_full_end {
                    changed = true;
                }
                continue;
            }
            if range.start < line_full_end && range.end > line_start {
                changed = true;
                let start = range.start.max(line_start).min(line_end);
                let end = range.end.min(line_end);
                if start < end {
                    highlights.push(start - line_start..end - line_start);
                }
            }
        }
        lines.push(TransformPreviewLine {
            text: text.to_owned(),
            changed,
            highlights,
        });
        line_start = line_full_end;
    }
    if visible.is_empty() {
        lines.push(TransformPreviewLine {
            text: String::new(),
            changed: ranges.iter().any(|range| range.start == 0),
            highlights: Vec::new(),
        });
    } else if visible.ends_with('\n') {
        lines.push(TransformPreviewLine {
            text: String::new(),
            changed: ranges.iter().any(|range| range.start == cutoff),
            highlights: Vec::new(),
        });
    }
    if truncated {
        lines.push(TransformPreviewLine {
            text: "…".into(),
            changed: false,
            highlights: Vec::new(),
        });
    }
    lines
}

#[must_use]
pub fn compact_preview(source: &str, max_chars: usize) -> String {
    let Some((end, _)) = source.char_indices().nth(max_chars) else {
        return source.to_owned();
    };
    let mut output = String::with_capacity(end.saturating_add(4));
    output.push_str(&source[..end]);
    output.push_str("\n…");
    output
}

fn convert_warning(warning: GuestWarning) -> TransformWarning {
    TransformWarning {
        code: warning.code,
        message: warning.message,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use inkvault_plugin_runtime::{GuestTextEdit, TransformOutput};

    fn invocation() -> TransformInvocation {
        TransformInvocation {
            request_id: 1,
            plugin_id: "example.clean".into(),
            command_id: "clean".into(),
            component_path: "component.wasm".into(),
            document_id: DocumentId(7),
            expected_revision: Revision(3),
            source: Arc::from("aéz"),
            preferred_line_ending: LineEnding::Lf,
        }
    }

    #[test]
    fn compact_preview_stops_at_unicode_character_boundary_and_marks_truncation() {
        assert_eq!(compact_preview("aéz", 2), "aé\n…");
        assert_eq!(compact_preview("aéz", 3), "aéz");
        assert_eq!(compact_preview("", 0), "");
        assert_eq!(compact_preview("x", 0), "\n…");
    }

    #[test]
    fn preview_diff_marks_changed_rows_and_exact_inline_spans_once() {
        let source = "alpha  beta\nkeep\n";
        let edits = [SourceTextEdit {
            range: SourceOffset(5)..SourceOffset(7),
            replacement: " ".into(),
        }];
        let diff = build_preview_diff(source, &edits, 6000);
        assert!(diff.before[0].changed);
        assert_eq!(diff.before[0].highlights, vec![5..7]);
        assert!(diff.after[0].changed);
        assert_eq!(diff.after[0].highlights, vec![5..6]);
        assert!(!diff.before[1].changed);
        assert!(!diff.after[1].changed);
    }

    #[test]
    fn preview_diff_marks_zero_width_insertions_and_deletions_by_line() {
        let source = "a\nb\n";
        let edits = [
            SourceTextEdit {
                range: SourceOffset(1)..SourceOffset(1),
                replacement: "!".into(),
            },
            SourceTextEdit {
                range: SourceOffset(2)..SourceOffset(3),
                replacement: String::new(),
            },
        ];
        let diff = build_preview_diff(source, &edits, 6000);
        assert!(diff.before[0].changed);
        assert!(diff.after[0].changed);
        assert!(diff.before[1].changed);
    }

    #[test]
    fn guest_cannot_select_document_or_revision_and_invalid_offsets_are_rejected() {
        let output = TransformOutput {
            edits: vec![GuestTextEdit {
                start_byte: 2,
                end_byte: 3,
                replacement: "x".into(),
            }],
            summary: String::new(),
            warnings: Vec::new(),
        };
        assert_eq!(
            validate_output(&invocation(), output).unwrap_err(),
            TransformValidationError::InvalidUtf8Boundary
        );
    }
}
