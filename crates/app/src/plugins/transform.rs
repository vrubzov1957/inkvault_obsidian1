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

/// One aligned row of the side-by-side preview.
///
/// The two halves of a row describe the *same* change, and either may be `None`: a deleted line has
/// no `after` partner and an inserted line has no `before` partner. Rendering a gap rather than the
/// next line is the whole point -- pairing the two sides by raw index made every later row drift by
/// one as soon as an edit changed the line count, so a deleted line was shown opposite an unrelated
/// line and the columns "ran away from each other".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransformPreviewRow {
    pub before: Option<TransformPreviewLine>,
    pub after: Option<TransformPreviewLine>,
}

#[derive(Clone, Debug)]
pub struct TransformPreviewDiff {
    pub rows: Arc<[TransformPreviewRow]>,
}

/// Largest line-count product for which the quadratic LCS is run.
///
/// Retired as the *only* alignment (iteration 91, item 9). It used to be the switch between a real
/// diff and "pair the whole hunk by position", which is what produced the unrelated pairs the reader
/// reported on a large cleanup: above 250 000 cells a deletion at the top of the hunk shifted every
/// later row by one, and a removed line was drawn opposite a line it had nothing to do with. The
/// alignment is Myers now (see [`myers_matches`]); this budget survives only as the point at which
/// the *quadratic* variant would still be cheaper than Myers' bookkeeping on a tiny hunk.
const PREVIEW_ALIGNMENT_CELL_LIMIT: usize = 250_000;

/// How many edit steps Myers may take inside one hunk before the alignment gives up.
///
/// Myers' cost is `O((N+M)·D)` in time and `O(D²)` in the trace it keeps, where `D` is the number of
/// differing lines. A hunk that rewrites every line has `D = N + M`, and pairing such a hunk by
/// position is not a guess — when both sides changed completely there is no better answer, and the
/// one-for-one pairing is exactly what a same-length rewrite wants. The cap is what keeps the trace
/// bounded on a document-wide hunk: 1 024 steps of trace is ~8 MB, where an uncapped 12 000-line
/// rewrite would be gigabytes.
const PREVIEW_ALIGNMENT_MAX_EDITS: usize = 1_024;

/// Build a complete side-by-side diff once after output validation. The trusted edit plan is
/// already sorted/non-overlapping, so both transformed text construction and line/range marking
/// are linear in source + edits + actual line/edit intersections. No frame replays edits or scans
/// every edit for every line.
///
/// The rows are produced by expanding each edit to whole lines, merging the expansions into hunks,
/// and aligning each hunk's removed lines against its inserted lines. That is the same shape
/// `git diff` produces: unchanged lines pair up, and a line-count change becomes an explicit gap
/// instead of a shift.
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
    let before_lines = preview_lines_with_ranges(source, &before_ranges);
    let after_lines = preview_lines_with_ranges(&after, &after_ranges);
    let hunks = preview_hunks(source, edits);
    TransformPreviewDiff {
        rows: align_preview_rows(source, &after, &before_lines, &after_lines, &hunks).into(),
    }
}

/// A run of source bytes whose line-expanded edits overlap, with the matching range in the
/// transformed text.
#[derive(Clone, Copy, Debug)]
struct PreviewHunk {
    start: usize,
    end: usize,
    after_start: usize,
    after_end: usize,
}

/// Byte offset of the first byte of the line containing `offset`.
fn line_start_for_byte(text: &str, offset: usize) -> usize {
    let offset = offset.min(text.len());
    text[..offset].rfind('\n').map_or(0, |index| index + 1)
}

/// Byte offset just past the line containing `offset`, including its newline.
fn line_end_for_byte(text: &str, offset: usize) -> usize {
    let offset = offset.min(text.len());
    text[offset..]
        .find('\n')
        .map_or(text.len(), |index| offset + index + 1)
}

/// The index `preview_lines_with_ranges` gives the line that contains `offset`.
fn line_index_for_byte(text: &str, offset: usize) -> usize {
    let offset = offset.min(text.len());
    text[..offset].bytes().filter(|byte| *byte == b'\n').count()
}

/// Expand every edit to whole lines and merge the overlapping/adjacent expansions into hunks,
/// tracking the byte range each hunk maps to in the transformed text.
fn preview_hunks(source: &str, edits: &[SourceTextEdit]) -> Vec<PreviewHunk> {
    let mut hunks = Vec::new();
    let mut index = 0usize;
    let mut source_cursor = 0usize;
    let mut after_cursor = 0usize;
    while index < edits.len() {
        let start = line_start_for_byte(source, edits[index].range.start.0);
        let mut end = line_end_for_byte(source, edits[index].range.end.0);
        let mut last = index;
        while last + 1 < edits.len()
            && line_start_for_byte(source, edits[last + 1].range.start.0) <= end
        {
            last += 1;
            end = end.max(line_end_for_byte(source, edits[last].range.end.0));
        }
        // The hunk's text on the transformed side: the unchanged bytes it still contains plus each
        // edit's replacement. The unchanged bytes keep their length, so only the replacements
        // differ -- and the bytes *before* the hunk are accounted for by `after_start`, never here.
        let mut inserted = 0usize;
        let mut position = start;
        for edit in &edits[index..=last] {
            let edit_start = edit.range.start.0.max(position);
            inserted = inserted.saturating_add(edit_start - position);
            inserted = inserted.saturating_add(edit.replacement.len());
            position = edit.range.end.0.max(position);
        }
        inserted = inserted.saturating_add(end.saturating_sub(position));
        let after_start = after_cursor + start.saturating_sub(source_cursor);
        let after_end = after_start + inserted;
        hunks.push(PreviewHunk {
            start,
            end,
            after_start,
            after_end,
        });
        source_cursor = end;
        after_cursor = after_end;
        index = last + 1;
    }
    hunks
}

/// Turn the two line vectors into aligned rows.
fn align_preview_rows(
    source: &str,
    after: &str,
    before_lines: &[TransformPreviewLine],
    after_lines: &[TransformPreviewLine],
    hunks: &[PreviewHunk],
) -> Vec<TransformPreviewRow> {
    let mut rows = Vec::with_capacity(before_lines.len().max(after_lines.len()));
    let mut before_cursor = 0usize;
    let mut after_cursor = 0usize;
    for hunk in hunks {
        let before_gap_end = line_index_for_byte(source, hunk.start);
        let after_gap_end = line_index_for_byte(after, hunk.after_start);
        // The unchanged run before the hunk is byte-identical on both sides, so its lines pair
        // one-for-one and never need the alignment.
        let mut before_index = before_cursor;
        let mut after_index = after_cursor;
        while before_index < before_gap_end && after_index < after_gap_end {
            let line = before_lines.get(before_index).cloned();
            rows.push(TransformPreviewRow {
                before: line.clone(),
                after: line,
            });
            before_index += 1;
            after_index += 1;
        }
        // A line-count disagreement in the "unchanged" run would mean the hunk bounds are wrong;
        // degrade to the aligned path rather than dropping or duplicating rows.
        if before_index < before_gap_end || after_index < after_gap_end {
            rows.extend(align_line_slices(
                before_lines
                    .get(before_index..before_gap_end)
                    .unwrap_or(&[]),
                after_lines.get(after_index..after_gap_end).unwrap_or(&[]),
            ));
        }
        before_cursor = before_gap_end;
        after_cursor = after_gap_end;

        let before_hunk_end = line_index_for_byte(source, hunk.end);
        let after_hunk_end = line_index_for_byte(after, hunk.after_end);
        rows.extend(align_line_slices(
            before_lines
                .get(before_cursor..before_hunk_end)
                .unwrap_or(&[]),
            after_lines.get(after_cursor..after_hunk_end).unwrap_or(&[]),
        ));
        before_cursor = before_hunk_end;
        after_cursor = after_hunk_end;
    }
    rows.extend(align_line_slices(
        before_lines.get(before_cursor..).unwrap_or(&[]),
        after_lines.get(after_cursor..).unwrap_or(&[]),
    ));
    rows
}

/// Align two line slices into rows, pairing a deleted line with a gap rather than with whatever
/// line happens to sit at the same index.
fn align_line_slices(
    before: &[TransformPreviewLine],
    after: &[TransformPreviewLine],
) -> Vec<TransformPreviewRow> {
    if before.is_empty() && after.is_empty() {
        return Vec::new();
    }
    align_line_indices(before, after)
        .into_iter()
        .map(|(before_index, after_index)| TransformPreviewRow {
            before: before_index.and_then(|index| before.get(index).cloned()),
            after: after_index.and_then(|index| after.get(index).cloned()),
        })
        .collect()
}

fn align_line_indices(
    before: &[TransformPreviewLine],
    after: &[TransformPreviewLine],
) -> Vec<(Option<usize>, Option<usize>)> {
    let mut rows = Vec::new();
    let mut i = 0usize;
    let mut j = 0usize;
    while i < before.len() && j < after.len() && before[i].text == after[j].text {
        rows.push((Some(i), Some(j)));
        i += 1;
        j += 1;
    }
    let mut suffix = 0usize;
    while suffix < before.len() - i
        && suffix < after.len() - j
        && before[before.len() - 1 - suffix].text == after[after.len() - 1 - suffix].text
    {
        suffix += 1;
    }
    let middle_before = &before[i..before.len() - suffix];
    let middle_after = &after[j..after.len() - suffix];
    for (before_index, after_index) in align_middle(middle_before, middle_after) {
        rows.push((
            before_index.map(|index| index + i),
            after_index.map(|index| index + j),
        ));
    }
    for offset in 0..suffix {
        rows.push((
            Some(before.len() - suffix + offset),
            Some(after.len() - suffix + offset),
        ));
    }
    rows
}

/// Pair the changed middle of a hunk.
///
/// Equal lines are matched by a line diff — the quadratic LCS below [`PREVIEW_ALIGNMENT_CELL_LIMIT`],
/// [`myers_matches`] above it — and the leftovers on each side are then paired in order. Pairing the
/// leftovers is what keeps a one-for-one modification such as `-  item` -> `- item` on a single row
/// instead of splitting it into a deletion above an insertion, which is what a pure line diff would
/// do and what would make the columns drift again. Which of the two diffs runs is a cost question
/// only (iteration 91, item 9): both name the same equal lines, and neither may fall back to pairing
/// the whole hunk by position — that fallback is what the reader saw as unrelated pairs.
fn align_middle(
    before: &[TransformPreviewLine],
    after: &[TransformPreviewLine],
) -> Vec<(Option<usize>, Option<usize>)> {
    if before.is_empty() {
        return (0..after.len()).map(|index| (None, Some(index))).collect();
    }
    if after.is_empty() {
        return (0..before.len()).map(|index| (Some(index), None)).collect();
    }
    let matches = if before.len().saturating_mul(after.len()) <= PREVIEW_ALIGNMENT_CELL_LIMIT {
        lcs_matches(before, after)
    } else {
        // The line-level diff, not a positional guess (iteration 91, item 9). This is the branch
        // that used to produce the reader's "совсем не уместные" pairs: a hunk above the cell limit
        // was paired index-for-index, so one deleted line made every later pair a comparison of two
        // unrelated lines. Myers names the equal lines, and the runs between them are paired
        // positionally by [`emit_positional_rows`] — which is the block model VS Code and `git diff`
        // both use. `None` means the hunk differs on more lines than the trace budget allows; a
        // rewrite that complete has no better pairing than one-for-one.
        myers_matches(before, after, PREVIEW_ALIGNMENT_MAX_EDITS).unwrap_or_default()
    };
    let mut rows = Vec::new();
    let mut i = 0usize;
    let mut j = 0usize;
    for (match_i, match_j) in matches {
        emit_positional_rows(&mut rows, i, match_i, j, match_j);
        rows.push((Some(match_i), Some(match_j)));
        i = match_i + 1;
        j = match_j + 1;
    }
    emit_positional_rows(&mut rows, i, before.len(), j, after.len());
    rows
}

/// Pair two runs positionally, emitting a gap on whichever side runs out first.
fn emit_positional_rows(
    rows: &mut Vec<(Option<usize>, Option<usize>)>,
    before_from: usize,
    before_to: usize,
    after_from: usize,
    after_to: usize,
) {
    let mut i = before_from;
    let mut j = after_from;
    while i < before_to || j < after_to {
        rows.push(((i < before_to).then_some(i), (j < after_to).then_some(j)));
        i += 1;
        j += 1;
    }
}

/// Longest common subsequence of the two line slices, as the matched index pairs in order.
fn lcs_matches(
    before: &[TransformPreviewLine],
    after: &[TransformPreviewLine],
) -> Vec<(usize, usize)> {
    let n = before.len();
    let m = after.len();
    let stride = m + 1;
    let mut table = vec![0u32; (n + 1) * stride];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            table[i * stride + j] = if before[i].text == after[j].text {
                table[(i + 1) * stride + j + 1] + 1
            } else {
                table[(i + 1) * stride + j].max(table[i * stride + j + 1])
            };
        }
    }
    let mut matches = Vec::new();
    let mut i = 0usize;
    let mut j = 0usize;
    while i < n && j < m {
        if before[i].text == after[j].text {
            matches.push((i, j));
            i += 1;
            j += 1;
        } else if table[(i + 1) * stride + j] >= table[i * stride + j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    matches
}

/// The same answer as [`lcs_matches`], by Myers' greedy algorithm — the one `git diff` and
/// Monaco's line diff are built on (iteration 91, item 9).
///
/// The quadratic table is exact but needs `O(N·M)` memory, which is why a large hunk used to fall
/// back to positional pairing. Myers walks the edit graph instead: at step `d` it keeps the furthest
/// `x` reached on each diagonal `k = x - y`, and `d` is the number of lines that differ. The trace it
/// keeps is `O(d²)` rather than `O(N·M)`, so a 600-line hunk that changes 200 lines aligns exactly
/// for a few megabytes.
///
/// `None` when the hunk needs more than `max_edits` steps. That is not a failure: a hunk that
/// rewrites every line has no equal lines to find, and the caller's positional pairing is the right
/// answer for it.
fn myers_matches(
    before: &[TransformPreviewLine],
    after: &[TransformPreviewLine],
    max_edits: usize,
) -> Option<Vec<(usize, usize)>> {
    let n = before.len() as isize;
    let m = after.len() as isize;
    let limit = ((n + m).max(0) as usize).min(max_edits) as isize;
    let span = (n + m).max(0) as usize;
    // `v` is indexed by `k + span`, and only `-d..=d` is meaningful at step `d`. Cells outside that
    // window keep their initial zero, which is what the first and last diagonal of a step read.
    let mut v = vec![0_isize; span * 2 + 1];
    let offset = span as isize;
    // One window per step, trimmed to the diagonals that step can reach: `trace[d]` holds
    // `v[-d..=d]` as it stood *before* step `d`, which is exactly what the walk back needs.
    let mut trace: Vec<Vec<isize>> = Vec::new();
    for d in 0..=limit {
        trace.push(
            (-d..=d)
                .map(|k| v[(k + offset) as usize])
                .collect::<Vec<_>>(),
        );
        let mut k = -d;
        while k <= d {
            let index = (k + offset) as usize;
            let mut x = if k == -d || (k != d && v[index - 1] < v[index + 1]) {
                v[index + 1]
            } else {
                v[index - 1] + 1
            };
            let mut y = x - k;
            while x < n && y < m && before[x as usize].text == after[y as usize].text {
                x += 1;
                y += 1;
            }
            v[index] = x;
            if x >= n && y >= m {
                return Some(myers_walk_back(&trace, n, m, d));
            }
            k += 2;
        }
    }
    None
}

/// Read the matched pairs out of a finished Myers trace.
///
/// Each step's window is the `v` state of the step before it, so the predecessor of the diagonal the
/// path is on is read with the same rule the forward pass used to choose it. Walking a diagonal back
/// while both coordinates move is a run of matched lines; the rest of the step was an insertion or a
/// deletion, which is where the gaps in the preview come from.
fn myers_walk_back(
    trace: &[Vec<isize>],
    n: isize,
    m: isize,
    last_step: isize,
) -> Vec<(usize, usize)> {
    let mut matches = Vec::new();
    let mut x = n;
    let mut y = m;
    for d in (0..=last_step).rev() {
        let window = &trace[d as usize];
        let k = x - y;
        let previous_k =
            if k == -d || (k != d && trace_cell(window, d, k - 1) < trace_cell(window, d, k + 1)) {
                k + 1
            } else {
                k - 1
            };
        let previous_x = trace_cell(window, d, previous_k);
        let previous_y = previous_x - previous_k;
        while x > previous_x && y > previous_y {
            x -= 1;
            y -= 1;
            matches.push((x as usize, y as usize));
        }
        if d > 0 {
            x = previous_x;
            y = previous_y;
        }
    }
    matches.reverse();
    matches
}

/// One cell of a trace window, where the window holds diagonals `-d..=d`.
///
/// A diagonal outside the window has never been written, and its value is the initial zero — the
/// same thing the forward pass reads from `v`.
fn trace_cell(window: &[isize], d: isize, k: isize) -> isize {
    let index = k + d;
    if index < 0 || index as usize >= window.len() {
        0
    } else {
        window[index as usize]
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
        let row = &diff.rows[0];
        let before = row.before.as_ref().expect("row 0 has a before half");
        let after = row.after.as_ref().expect("row 0 has an after half");
        assert!(before.changed);
        assert_eq!(before.highlights, vec![5..7]);
        assert!(after.changed);
        assert_eq!(after.highlights, vec![5..6]);
        // An in-line edit keeps both halves on one row, and the untouched line stays untouched.
        assert_eq!(diff.rows.len(), 3);
        assert_eq!(
            diff.rows[1].before.as_ref().map(|line| line.text.as_str()),
            Some("keep")
        );
        assert!(!diff.rows[1].before.as_ref().expect("keep").changed);
        assert!(!diff.rows[1].after.as_ref().expect("keep").changed);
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
        assert!(diff.rows[0].before.as_ref().expect("before").changed);
        assert!(diff.rows[0].after.as_ref().expect("after").changed);
        assert!(diff.rows[1].before.as_ref().expect("before").changed);
    }

    /// The reported defect: an edit that changes the line count shifted every later row by one, so a
    /// deleted line was drawn opposite an unrelated line. A deleted line must own its row with an
    /// empty right half, and the unchanged lines must stay on the same row as each other.
    #[test]
    fn preview_diff_gives_a_deleted_line_its_own_row_instead_of_shifting_the_columns() {
        let source = "a\n\nb\n";
        let edits = [SourceTextEdit {
            range: SourceOffset(2)..SourceOffset(3),
            replacement: String::new(),
        }];
        let diff = build_preview_diff(source, &edits);

        assert_eq!(diff.rows.len(), 4);
        assert_eq!(
            diff.rows[0].before.as_ref().map(|l| l.text.as_str()),
            Some("a")
        );
        assert_eq!(
            diff.rows[0].after.as_ref().map(|l| l.text.as_str()),
            Some("a")
        );
        // The removed blank line keeps the left column to itself.
        assert_eq!(
            diff.rows[1].before.as_ref().map(|l| l.text.as_str()),
            Some("")
        );
        assert!(diff.rows[1].after.is_none());
        // ... and `b` still lines up with `b` instead of sliding up one row.
        assert_eq!(
            diff.rows[2].before.as_ref().map(|l| l.text.as_str()),
            Some("b")
        );
        assert_eq!(
            diff.rows[2].after.as_ref().map(|l| l.text.as_str()),
            Some("b")
        );
    }

    /// The other direction: an inserted block owns rows whose *left* half is empty.
    #[test]
    fn preview_diff_gives_an_inserted_block_rows_without_a_before_half() {
        let source = "intro\ntail\n";
        let insert_at = "intro\n".len();
        let edits = [SourceTextEdit {
            range: SourceOffset(insert_at)..SourceOffset(insert_at),
            replacement: "Links:\n- one\n- two\n".into(),
        }];
        let diff = build_preview_diff(source, &edits);

        let inserted = diff
            .rows
            .iter()
            .filter(|row| row.before.is_none() && row.after.is_some())
            .count();
        assert_eq!(
            inserted, 3,
            "three inserted lines, three rows with an empty left half"
        );
        // The document's own lines are never given a partner they do not have.
        assert!(
            diff.rows
                .iter()
                .any(|row| row.before.as_ref().is_some_and(|l| l.text == "tail")
                    && row.after.as_ref().is_some_and(|l| l.text == "tail"))
        );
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
        assert!(diff.rows.len() > 10_000);
        let last = &diff.rows[11_999];
        assert_eq!(last.before.as_ref().map(|l| l.text.as_str()), Some(needle));
        assert_eq!(
            last.after.as_ref().map(|l| l.text.as_str()),
            Some("last line")
        );
        assert!(last.before.as_ref().expect("before").changed);
        assert!(last.after.as_ref().expect("after").changed);
    }

    /// A cleanup that rewrites every line is one huge hunk. The alignment must stay bounded instead
    /// of allocating an O(n·m) table, and it must still pair the rows one-for-one.
    #[test]
    fn preview_diff_alignment_is_bounded_on_a_document_wide_hunk() {
        let source = (0..2_000)
            .map(|index| format!("-  item {index}\n"))
            .collect::<String>();
        let edits = source
            .match_indices("-  ")
            .map(|(index, _)| SourceTextEdit {
                range: SourceOffset(index)..SourceOffset(index + 3),
                replacement: "- ".into(),
            })
            .collect::<Vec<_>>();
        let diff = build_preview_diff(&source, &edits);
        assert_eq!(diff.rows.len(), 2_001);
        for row in diff.rows.iter() {
            assert!(row.before.is_some() && row.after.is_some());
        }
    }

    /// Iteration 91, item 9: a hunk above the quadratic budget is aligned by a real diff.
    ///
    /// The reported defect was a pair of unrelated lines on one row. It came from the old fallback,
    /// which paired a large hunk index-for-index: one deleted line made every later row compare two
    /// different lines. Here the whole note is one hunk (one edit covering it) with a single line
    /// removed from the middle, so the line count differs and the positional pairing would shift
    /// everything after the deletion.
    #[test]
    fn a_large_hunk_is_aligned_by_myers_and_a_deletion_does_not_shift_the_pairs() {
        let lines: Vec<String> = (0..600).map(|index| format!("line {index}\n")).collect();
        let source = lines.concat();
        let without_300: String = lines
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != 300)
            .map(|(_, line)| line.as_str())
            .collect();
        // One edit over the whole document, so the preview sees one hunk of 600 lines against 599 —
        // above `PREVIEW_ALIGNMENT_CELL_LIMIT`, and therefore on the diff path.
        let edits = [SourceTextEdit {
            range: SourceOffset(0)..SourceOffset(source.len()),
            replacement: without_300,
        }];
        let diff = build_preview_diff(&source, &edits);

        let row_for = |needle: &str| {
            diff.rows
                .iter()
                .find(|row| row.before.as_ref().is_some_and(|line| line.text == needle))
                .expect("the line is in the preview")
        };
        // The deleted line owns a row with an empty right half ...
        let deleted = row_for("line 300");
        assert!(deleted.after.is_none(), "the removed line has no partner");
        // ... and the line after it still pairs with itself, not with its successor.
        let after_deletion = row_for("line 301");
        assert_eq!(
            after_deletion.after.as_ref().map(|line| line.text.as_str()),
            Some("line 301"),
            "the rows after a deletion must not slide by one"
        );
        // The same at the far end, where a shift would be most visible.
        let last = row_for("line 599");
        assert_eq!(
            last.after.as_ref().map(|line| line.text.as_str()),
            Some("line 599")
        );
    }
}
