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
    let replacement_bytes = edits
        .iter()
        .map(|edit| edit.replacement.len())
        .sum::<usize>();
    let removed_bytes = edits
        .iter()
        .map(|edit| edit.range.end.0.saturating_sub(edit.range.start.0))
        .sum::<usize>();
    let mut output = String::with_capacity(
        source
            .len()
            .saturating_sub(removed_bytes)
            .saturating_add(replacement_bytes),
    );
    let mut cursor = 0usize;
    for edit in edits {
        let start = edit.range.start.0;
        let end = edit.range.end.0;
        if start < cursor || end < start || end > source.len() {
            continue;
        }
        output.push_str(&source[cursor..start]);
        output.push_str(&edit.replacement);
        cursor = end;
    }
    output.push_str(&source[cursor..]);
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

/// Build a complete side-by-side diff once after output validation. The trusted edit plan is
/// already sorted/non-overlapping, so both transformed text construction and line/range marking
/// are linear in source + edits + actual line/edit intersections. No frame replays edits or scans
/// every edit for every line.
#[must_use]
pub fn build_preview_diff(source: &str, edits: &[SourceTextEdit]) -> TransformPreviewDiff {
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
        before: preview_lines_with_ranges(source, &before_ranges).into(),
        after: preview_lines_with_ranges(&after, &after_ranges).into(),
    }
}

fn preview_lines_with_ranges(source: &str, ranges: &[Range<usize>]) -> Vec<TransformPreviewLine> {
    // Avoid a newline-count prepass on large notes. Vec growth is amortized and the actual line
    // scan below remains the only full traversal of this backing string.
    let mut lines = Vec::new();
    let mut line_start = 0usize;
    let mut first_candidate = 0usize;
    for raw in source.split_inclusive('\n') {
        let text = raw.strip_suffix('\n').unwrap_or(raw);
        let line_end = line_start + text.len();
        let line_full_end = line_start + raw.len();

        while first_candidate < ranges.len()
            && range_before_line(&ranges[first_candidate], line_start)
        {
            first_candidate += 1;
        }

        let mut highlights = Vec::new();
        let mut changed = false;
        let mut candidate = first_candidate;
        while let Some(range) = ranges.get(candidate) {
            if range_after_line(range, line_full_end) {
                break;
            }
            if range.is_empty() {
                if range.start >= line_start && range.start <= line_full_end {
                    changed = true;
                }
            } else if range.start < line_full_end && range.end > line_start {
                changed = true;
                let start = range.start.max(line_start).min(line_end);
                let end = range.end.min(line_end);
                if start < end {
                    highlights.push(start - line_start..end - line_start);
                }
            }
            candidate += 1;
        }

        lines.push(TransformPreviewLine {
            text: text.to_owned(),
            changed,
            highlights,
        });
        line_start = line_full_end;
    }

    if source.is_empty() {
        lines.push(TransformPreviewLine {
            text: String::new(),
            changed: ranges.iter().any(|range| range.start == 0),
            highlights: Vec::new(),
        });
    } else if source.ends_with('\n') {
        lines.push(TransformPreviewLine {
            text: String::new(),
            changed: ranges
                .iter()
                .any(|range| range.is_empty() && range.start == source.len()),
            highlights: Vec::new(),
        });
    }
    lines
}

fn range_before_line(range: &Range<usize>, line_start: usize) -> bool {
    if range.is_empty() {
        range.start < line_start
    } else {
        range.end <= line_start
    }
}

fn range_after_line(range: &Range<usize>, line_full_end: usize) -> bool {
    if range.is_empty() {
        range.start > line_full_end
    } else {
        range.start >= line_full_end
    }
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
    fn preview_diff_marks_changed_rows_and_exact_inline_spans_once() {
        let source = "alpha  beta\nkeep\n";
        let edits = [SourceTextEdit {
            range: SourceOffset(5)..SourceOffset(7),
            replacement: " ".into(),
        }];
        let diff = build_preview_diff(source, &edits);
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
        let diff = build_preview_diff(source, &edits);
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

    #[test]
    fn preview_diff_keeps_complete_large_documents_without_character_cutoff() {
        let source = (0..12_000)
            .map(|index| format!("line {index}\n"))
            .collect::<String>();
        let needle = "line 11999";
        let start = source.rfind(needle).expect("last line");
        let edits = [SourceTextEdit {
            range: SourceOffset(start)..SourceOffset(start + needle.len()),
            replacement: "last line".into(),
        }];
        let diff = build_preview_diff(&source, &edits);
        assert!(diff.before.len() > 10_000);
        assert!(diff.after.len() > 10_000);
        assert_eq!(diff.before[11_999].text, needle);
        assert_eq!(diff.after[11_999].text, "last line");
        assert!(diff.before[11_999].changed);
        assert!(diff.after[11_999].changed);
    }
}
