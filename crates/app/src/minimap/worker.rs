use super::model::{
    MAX_MINIMAP_ROWS, MinimapRow, MinimapSegment, MinimapSegmentKind, MinimapSnapshot,
};
use async_channel::{Receiver, Sender};
use inkvault_core::{DocumentId, Revision};
use std::{sync::Arc, thread};

#[derive(Clone, Debug)]
pub struct MinimapRequest {
    pub generation: u64,
    pub document_id: DocumentId,
    pub revision: Revision,
    pub source: Arc<str>,
    pub max_columns: usize,
}

#[derive(Clone, Debug)]
pub struct MinimapResult {
    pub generation: u64,
    pub snapshot: Arc<MinimapSnapshot>,
}

pub struct MinimapWorker {
    pub requests: Sender<MinimapRequest>,
    pub results: Receiver<MinimapResult>,
}

impl MinimapWorker {
    #[must_use]
    pub fn spawn(capacity: usize) -> Self {
        let (request_tx, request_rx) = async_channel::bounded(capacity.max(2));
        let (result_tx, result_rx) = async_channel::bounded(capacity.max(2));
        thread::Builder::new()
            .name("inkvault-minimap".into())
            .spawn(move || worker_loop(request_rx, result_tx))
            .expect("failed to start minimap worker");
        Self {
            requests: request_tx,
            results: result_rx,
        }
    }
}

fn worker_loop(rx: Receiver<MinimapRequest>, tx: Sender<MinimapResult>) {
    while let Ok(mut request) = rx.recv_blocking() {
        // Minimap freshness is deliberately lossy: only the newest pending document revision
        // matters. This keeps typing/navigation independent from source scanning.
        while let Ok(newer) = rx.try_recv() {
            request = newer;
        }
        let snapshot = Arc::new(build_snapshot(
            request.document_id,
            request.revision,
            &request.source,
            request.max_columns,
        ));
        let _ = tx.send_blocking(MinimapResult {
            generation: request.generation,
            snapshot,
        });
    }
}

#[must_use]
pub fn build_snapshot(
    document_id: DocumentId,
    revision: Revision,
    source: &str,
    max_columns: usize,
) -> MinimapSnapshot {
    let source_line_count = source
        .as_bytes()
        .iter()
        .filter(|byte| **byte == b'\n')
        .count()
        .saturating_add(1)
        .min(u32::MAX as usize);
    let max_columns = max_columns.clamp(48, u16::MAX as usize) as u16;
    let bucket_span =
        (source_line_count.saturating_add(MAX_MINIMAP_ROWS - 1) / MAX_MINIMAP_ROWS).max(1);

    let mut rows = Vec::with_capacity(source_line_count.min(MAX_MINIMAP_ROWS));
    let mut in_fence = false;
    let mut bucket_start = 0usize;
    // For bounded sampling the representative line is selected by source geometry, not by
    // semantic prominence. A heading/code line should not replace the line nearest the bucket
    // centre; doing so makes the minimap look unrelated to the document on long notes.
    let mut candidate: Option<(Arc<[MinimapSegment]>, usize)> = None;

    for (line_index, line) in source.split('\n').enumerate() {
        let bucket = line_index / bucket_span;
        let expected_bucket = bucket_start / bucket_span;
        if bucket != expected_bucket {
            push_bucket(
                &mut rows,
                bucket_start,
                line_index.saturating_sub(1),
                candidate.take(),
            );
            bucket_start = line_index;
        }

        let (segments, _) = classify_line(line, in_fence, max_columns);
        let trimmed = line.trim_start();
        let fence = trimmed.starts_with("```") || trimmed.starts_with("~~~");
        if fence {
            in_fence = !in_fence;
        }

        let bucket_end = bucket_start
            .saturating_add(bucket_span.saturating_sub(1))
            .min(source_line_count.saturating_sub(1));
        let bucket_target = bucket_start
            .saturating_add(bucket_end.saturating_sub(bucket_start).saturating_add(1) / 2);
        let distance = line_index.abs_diff(bucket_target);
        let replace = candidate
            .as_ref()
            .is_none_or(|(_, existing_distance)| distance < *existing_distance);
        if replace {
            // Empty representative rows are meaningful: preserving blank vertical regions is
            // part of making the minimap track the actual source rather than only its ink.
            candidate = Some((segments, distance));
        }
    }

    let last_line = source_line_count.saturating_sub(1);
    push_bucket(&mut rows, bucket_start, last_line, candidate.take());

    MinimapSnapshot {
        document_id,
        revision,
        source_line_count: source_line_count as u32,
        max_columns,
        sampled_rows: rows.into(),
    }
}

fn push_bucket(
    rows: &mut Vec<MinimapRow>,
    start: usize,
    end: usize,
    candidate: Option<(Arc<[MinimapSegment]>, usize)>,
) {
    if rows.len() >= MAX_MINIMAP_ROWS {
        return;
    }
    let segments = candidate
        .map(|(segments, _)| segments)
        .unwrap_or_else(|| Arc::from([]));
    rows.push(MinimapRow {
        source_line_start: start.min(u32::MAX as usize) as u32,
        source_line_end: end.max(start).min(u32::MAX as usize) as u32,
        segments,
    });
}

const TAB_COLUMNS: usize = 4;

fn classify_line(line: &str, in_fence: bool, max_columns: u16) -> (Arc<[MinimapSegment]>, u8) {
    let trimmed = line.trim_start_matches(|ch| ch == ' ' || ch == '\t');
    if trimmed.is_empty() {
        return (Arc::from([]), 0);
    }

    let fence = trimmed.starts_with("```") || trimmed.starts_with("~~~");
    let (kind, priority) = if in_fence || fence {
        (MinimapSegmentKind::Code, 5)
    } else if trimmed.starts_with('#') {
        (MinimapSegmentKind::Heading, 5)
    } else if is_list_line(trimmed) {
        (MinimapSegmentKind::List, 4)
    } else if trimmed.contains("[[")
        || trimmed.contains("](")
        || trimmed.contains("**")
        || trimmed.contains("__")
        || trimmed.contains('`')
    {
        (MinimapSegmentKind::Accent, 3)
    } else {
        (MinimapSegmentKind::Text, 2)
    };

    // Preserve every non-whitespace run up to the configured source-column budget. Raster paint
    // no longer creates a GPUI primitive per segment, so an artificial segment-count cap would
    // discard real document texture without buying any frame-time savings.
    let max_columns = usize::from(max_columns);
    let mut segments = Vec::with_capacity(8);
    let mut column = 0usize;
    let mut run_start: Option<usize> = None;

    let flush_run =
        |segments: &mut Vec<MinimapSegment>, run_start: &mut Option<usize>, end: usize| {
            let Some(start) = run_start.take() else {
                return;
            };
            if start >= max_columns {
                return;
            }
            let end = end.min(max_columns).max(start.saturating_add(1));
            segments.push(MinimapSegment {
                start_column: start as u16,
                end_column: end as u16,
                kind,
            });
        };

    for ch in line.chars() {
        if column >= max_columns {
            break;
        }
        if ch == '\t' {
            flush_run(&mut segments, &mut run_start, column);
            let width = TAB_COLUMNS - (column % TAB_COLUMNS);
            column = column.saturating_add(width);
        } else if ch.is_whitespace() {
            flush_run(&mut segments, &mut run_start, column);
            column = column.saturating_add(1);
        } else {
            run_start.get_or_insert(column);
            // The minimap is column based rather than UTF-8-byte based. Wide Unicode glyphs are
            // intentionally one logical cell here; the goal is stable texture, not terminal width.
            column = column.saturating_add(1);
        }
    }
    flush_run(&mut segments, &mut run_start, column);

    (segments.into(), priority)
}

fn is_list_line(trimmed: &str) -> bool {
    if trimmed.starts_with("- ") || trimmed.starts_with("* ") || trimmed.starts_with("+ ") {
        return true;
    }
    let digit_count = trimmed.chars().take_while(|ch| ch.is_ascii_digit()).count();
    digit_count > 0
        && trimmed
            .get(digit_count..)
            .is_some_and(|rest| rest.starts_with(". ") || rest.starts_with(") "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_is_utf8_column_based_and_classifies_structure() {
        let source = "# Заголовок\n- пункт\n```rust\nprintln!(\"привет\");\n```\n[[ссылка]]";
        let snapshot = build_snapshot(DocumentId(1), Revision(2), source, 96);
        assert_eq!(snapshot.source_line_count, 6);
        assert_eq!(snapshot.sampled_rows.len(), 6);
        assert_eq!(
            snapshot.sampled_rows[0].segments[0].kind,
            MinimapSegmentKind::Heading
        );
        assert_eq!(
            snapshot.sampled_rows[1].segments[0].kind,
            MinimapSegmentKind::List
        );
        assert_eq!(
            snapshot.sampled_rows[3].segments[0].kind,
            MinimapSegmentKind::Code
        );
        assert_eq!(
            snapshot.sampled_rows[5].segments[0].kind,
            MinimapSegmentKind::Accent
        );
        assert!(snapshot.sampled_rows[0].segments[0].end_column < source.len() as u16);
    }

    #[test]
    fn line_texture_preserves_indent_and_word_gaps() {
        let (segments, _) = classify_line("    alpha beta  gamma", false, 96);
        assert_eq!(segments.len(), 3);
        assert_eq!(segments[0].start_column, 4);
        assert!(segments[0].end_column < segments[1].start_column);
        assert!(segments[1].end_column + 1 < segments[2].start_column);
    }

    #[test]
    fn huge_documents_are_bounded_to_fixed_row_budget() {
        let mut source = String::new();
        for index in 0..20_000 {
            source.push_str(&format!("line {index} value\n"));
        }
        let snapshot = build_snapshot(DocumentId(3), Revision(4), &source, 96);
        assert!(snapshot.sampled_rows.len() <= MAX_MINIMAP_ROWS);
        assert!(snapshot.source_line_count >= 20_000);
    }

    #[test]
    fn long_document_sampling_uses_geometric_representatives_including_blank_lines() {
        let source = (0..(MAX_MINIMAP_ROWS * 2))
            .map(|index| {
                if index % 2 == 0 {
                    "# visually loud"
                } else {
                    ""
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        let snapshot = build_snapshot(DocumentId(5), Revision(6), &source, 96);
        assert_eq!(snapshot.sampled_rows.len(), MAX_MINIMAP_ROWS);
        assert!(
            snapshot
                .sampled_rows
                .iter()
                .all(|row| row.segments.is_empty())
        );
    }
}
