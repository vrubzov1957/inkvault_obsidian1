use super::model::{
    MAX_MINIMAP_ROWS, MinimapCell, MinimapInkKind, MinimapRow, MinimapRowBackground,
    MinimapSnapshot, effective_columns,
};
use async_channel::{Receiver, Sender};
use inkvault_core::{
    DocumentId, Revision, SourceOffset,
    display_map::{TextStyleId, VisualBlock, VisualRun, build_display_map},
    markdown::is_thematic_break,
};
use std::{sync::Arc, thread};

#[derive(Clone, Debug)]
pub struct MinimapRequest {
    pub generation: u64,
    pub document_id: DocumentId,
    pub revision: Revision,
    pub source: Arc<str>,
    /// Effective editor-readable width in logical text columns. The caller already clamps the
    /// user minimap preference to the editor's 83ch content width.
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
        // matters. This keeps typing/navigation independent from projection and raster work.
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

#[derive(Clone, Copy)]
struct StyledChar {
    ch: char,
    kind: MinimapInkKind,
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
    let max_columns = max_columns.clamp(16, u16::MAX as usize) as u16;

    // The editor's DisplayMap is the projection authority for hidden Markdown markers,
    // replacement bullets, inline styles and hidden code fences. Building the minimap from raw
    // source was the root cause of field-test colors/line lengths that had no visible counterpart.
    // Use a non-revealed projection so caret movement does not invalidate the minimap texture.
    let map = build_display_map(source, revision, usize::MAX);
    let row_counts = map
        .blocks
        .iter()
        .map(|block| wrap_block_rows(block, max_columns).len().max(1))
        .collect::<Vec<_>>();
    let visual_row_count = row_counts
        .iter()
        .copied()
        .sum::<usize>()
        .max(1)
        .min(u32::MAX as usize);
    let source_visual_starts = source_visual_starts(
        source_line_count,
        &map.blocks,
        &row_counts,
        visual_row_count,
    );
    let sample_count = visual_row_count.clamp(1, MAX_MINIMAP_ROWS);

    let mut sampled_rows = Vec::with_capacity(sample_count);
    let mut current_bucket: Option<usize> = None;
    let mut bucket_source_start = 0usize;
    let mut bucket_source_end = 0usize;
    let mut candidate: Option<(Arc<[MinimapCell]>, MinimapRowBackground, usize)> = None;
    let mut visual_index = 0usize;

    for block in &map.blocks {
        for cells in wrap_block_rows(block, max_columns) {
            if visual_index >= visual_row_count {
                break;
            }
            let bucket = bucket_for_visual_row(visual_index, visual_row_count, sample_count);
            if current_bucket != Some(bucket) {
                if let Some(previous_bucket) = current_bucket {
                    push_bucket(
                        &mut sampled_rows,
                        previous_bucket,
                        sample_count,
                        visual_row_count,
                        bucket_source_start,
                        bucket_source_end,
                        candidate.take(),
                    );
                }
                current_bucket = Some(bucket);
                bucket_source_start = block.line_index;
                bucket_source_end = block.line_index;
            } else {
                bucket_source_end = block.line_index;
            }

            let (bucket_start, bucket_end) =
                visual_bucket_bounds(bucket, visual_row_count, sample_count);
            let target = bucket_start
                .saturating_add(bucket_end.saturating_sub(bucket_start).saturating_add(1) / 2);
            let distance = visual_index.abs_diff(target);
            if candidate
                .as_ref()
                .is_none_or(|(_, _, existing_distance)| distance < *existing_distance)
            {
                candidate = Some((cells, minimap_row_background(block), distance));
            }
            visual_index = visual_index.saturating_add(1);
        }
    }

    if let Some(bucket) = current_bucket {
        push_bucket(
            &mut sampled_rows,
            bucket,
            sample_count,
            visual_row_count,
            bucket_source_start,
            bucket_source_end,
            candidate.take(),
        );
    }

    if sampled_rows.is_empty() {
        sampled_rows.push(MinimapRow {
            source_line_start: 0,
            source_line_end: 0,
            visual_row_start: 0,
            visual_row_end: 0,
            background: MinimapRowBackground::Plain,
            cells: Arc::from([]),
        });
    }

    MinimapSnapshot {
        document_id,
        revision,
        source_line_count: source_line_count as u32,
        visual_row_count: visual_row_count as u32,
        max_columns,
        source_visual_starts: source_visual_starts.into(),
        sampled_rows: sampled_rows.into(),
    }
}

fn source_visual_starts(
    source_line_count: usize,
    blocks: &[VisualBlock],
    row_counts: &[usize],
    visual_row_count: usize,
) -> Vec<u32> {
    let line_count = source_line_count.max(1);
    let mut starts = vec![0_u32; line_count.saturating_add(1)];
    let mut visual = 0usize;
    let mut next_line = 0usize;
    for (index, (block, row_count)) in blocks.iter().zip(row_counts.iter().copied()).enumerate() {
        let line = block.line_index.min(line_count.saturating_sub(1));
        // A block may span several source lines (reading mode collapses soft line breaks). Those
        // lines share the block's visual rows, so their starts are interpolated across that span
        // rather than all pointing at the next block. Both directions of the mapping then stay
        // exact inside the block, which is what a short-minimap click needs.
        let next = blocks
            .get(index + 1)
            .map_or(line_count, |next| next.line_index.min(line_count))
            .max(line + 1)
            .min(line_count);
        while next_line <= line && next_line < line_count {
            starts[next_line] = visual.min(u32::MAX as usize) as u32;
            next_line += 1;
        }
        let span = next - line;
        for offset in 0..span {
            let within = row_count.saturating_mul(offset) / span.max(1);
            if line + offset < line_count {
                starts[line + offset] = visual.saturating_add(within).min(u32::MAX as usize) as u32;
            }
        }
        visual = visual.saturating_add(row_count).min(visual_row_count);
        next_line = next;
    }
    while next_line < line_count {
        starts[next_line] = visual.min(u32::MAX as usize) as u32;
        next_line += 1;
    }
    starts[line_count] = visual_row_count.min(u32::MAX as usize) as u32;
    starts
}

fn bucket_for_visual_row(index: usize, visual_row_count: usize, sample_count: usize) -> usize {
    if visual_row_count <= 1 || sample_count <= 1 {
        return 0;
    }
    (((index as u128) * (sample_count as u128)) / (visual_row_count as u128))
        .min((sample_count - 1) as u128) as usize
}

fn visual_bucket_bounds(
    bucket: usize,
    visual_row_count: usize,
    sample_count: usize,
) -> (usize, usize) {
    let total = visual_row_count.max(1) as u128;
    let samples = sample_count.max(1) as u128;
    let ceil_div = |value: u128| value.saturating_add(samples - 1) / samples;
    let start = ceil_div((bucket as u128) * total).min(total.saturating_sub(1)) as usize;
    let next = ceil_div(((bucket as u128) + 1) * total).min(total) as usize;
    let end = next.saturating_sub(1).max(start);
    (start, end)
}

fn push_bucket(
    rows: &mut Vec<MinimapRow>,
    bucket: usize,
    sample_count: usize,
    visual_row_count: usize,
    source_start: usize,
    source_end: usize,
    candidate: Option<(Arc<[MinimapCell]>, MinimapRowBackground, usize)>,
) {
    if rows.len() >= MAX_MINIMAP_ROWS {
        return;
    }
    let (visual_start, visual_end) = visual_bucket_bounds(bucket, visual_row_count, sample_count);
    rows.push(MinimapRow {
        source_line_start: source_start.min(u32::MAX as usize) as u32,
        source_line_end: source_end.max(source_start).min(u32::MAX as usize) as u32,
        visual_row_start: visual_start.min(u32::MAX as usize) as u32,
        visual_row_end: visual_end.min(u32::MAX as usize) as u32,
        background: candidate
            .as_ref()
            .map_or(MinimapRowBackground::Plain, |(_, background, _)| {
                *background
            }),
        cells: candidate
            .map(|(cells, _, _)| cells)
            .unwrap_or_else(|| Arc::from([])),
    });
}

fn minimap_row_background(block: &VisualBlock) -> MinimapRowBackground {
    if block.code_block.is_some() {
        MinimapRowBackground::Code
    } else {
        MinimapRowBackground::Plain
    }
}

fn wrap_block_rows(block: &VisualBlock, max_columns: u16) -> Vec<Arc<[MinimapCell]>> {
    let max_columns = effective_columns(block.block_style, usize::from(max_columns));
    let styled = visible_styled_chars(block);
    if styled.is_empty() {
        return vec![Arc::from([])];
    }

    // The editor renders horizontal rules as a divider, not as three Markdown characters.
    let visible = styled.iter().map(|item| item.ch).collect::<String>();
    if !block.raw_reveal && is_thematic_break(visible.trim()) {
        let cells = (0..max_columns)
            .map(|column| MinimapCell {
                column: column as u16,
                kind: MinimapInkKind::Muted,
                pattern: 0b10,
            })
            .collect::<Vec<_>>();
        return vec![cells.into()];
    }

    let continuation_indent = block
        .list_content_start
        .map(|source| visible_columns_until_source(block, source))
        .unwrap_or_else(|| visible_leading_indent_columns(&styled))
        .min(max_columns.saturating_sub(1));
    wrap_styled_chars(&styled, max_columns, continuation_indent)
}

fn visible_styled_chars(block: &VisualBlock) -> Vec<StyledChar> {
    let mut output = Vec::new();
    for run in &block.runs {
        match run {
            VisualRun::Text { text, style, .. } => {
                output.extend(text.chars().map(|ch| StyledChar {
                    ch,
                    kind: kind_for_style(*style),
                }))
            }
            VisualRun::Hidden { .. } | VisualRun::HiddenHighlight { .. } => {}
            VisualRun::Replacement { label, .. } | VisualRun::Image { label, .. } => {
                output.extend(label.chars().map(|ch| StyledChar {
                    ch,
                    kind: MinimapInkKind::Muted,
                }));
            }
        }
    }
    output
}

fn visible_leading_indent_columns(chars: &[StyledChar]) -> usize {
    let mut columns = 0usize;
    for item in chars {
        match item.ch {
            ' ' => columns = columns.saturating_add(1),
            '\t' => columns = columns.saturating_add(4 - (columns % 4)),
            _ => break,
        }
    }
    columns
}

fn wrap_styled_chars(
    chars: &[StyledChar],
    max_columns: usize,
    continuation_indent: usize,
) -> Vec<Arc<[MinimapCell]>> {
    let mut rows = Vec::<Arc<[MinimapCell]>>::new();
    let mut cells = Vec::<MinimapCell>::new();
    let mut column = 0usize;
    let mut index = 0usize;

    let flush =
        |rows: &mut Vec<Arc<[MinimapCell]>>, cells: &mut Vec<MinimapCell>, column: &mut usize| {
            rows.push(std::mem::take(cells).into());
            *column = continuation_indent;
        };

    while index < chars.len() {
        let item = chars[index];
        if item.ch == '\t' || item.ch.is_whitespace() {
            let width = if item.ch == '\t' { 4 - (column % 4) } else { 1 };
            if column.saturating_add(width) > max_columns && column > continuation_indent {
                flush(&mut rows, &mut cells, &mut column);
            }
            column = column.saturating_add(width).min(max_columns);
            index += 1;
            continue;
        }

        let word_end = chars[index..]
            .iter()
            .position(|candidate| candidate.ch == '\t' || candidate.ch.is_whitespace())
            .map_or(chars.len(), |offset| index + offset);
        let word_width = word_end.saturating_sub(index);
        let continuation_capacity = max_columns.saturating_sub(continuation_indent).max(1);
        if !cells.is_empty()
            && column.saturating_add(word_width) > max_columns
            && word_width <= continuation_capacity
        {
            flush(&mut rows, &mut cells, &mut column);
        }

        while index < word_end {
            if column >= max_columns {
                flush(&mut rows, &mut cells, &mut column);
            }
            let item = chars[index];
            cells.push(MinimapCell {
                column: column.min(u16::MAX as usize) as u16,
                kind: item.kind,
                pattern: glyph_pattern(item.ch),
            });
            column = column.saturating_add(1);
            index += 1;
        }
    }

    if !cells.is_empty() || rows.is_empty() {
        rows.push(cells.into());
    }
    rows
}

fn visible_columns_until_source(block: &VisualBlock, target: SourceOffset) -> usize {
    let mut columns = 0usize;
    for run in &block.runs {
        match run {
            VisualRun::Text { source, text, .. } => {
                if target.0 <= source.start.0 {
                    return columns;
                }
                if target.0 <= source.end.0 {
                    let source_len = source.end.0.saturating_sub(source.start.0);
                    if source_len == text.len() {
                        let local = target.0.saturating_sub(source.start.0).min(text.len());
                        return columns + text.get(..local).map_or(0, text_columns);
                    }
                    return columns + text_columns(text);
                }
                columns += text_columns(text);
            }
            VisualRun::Hidden { source } | VisualRun::HiddenHighlight { source } => {
                if target.0 <= source.end.0 {
                    return columns;
                }
            }
            VisualRun::Replacement { source, label } | VisualRun::Image { source, label, .. } => {
                if target.0 <= source.start.0 {
                    return columns;
                }
                columns += text_columns(label);
                if target.0 <= source.end.0 {
                    return columns;
                }
            }
        }
    }
    columns
}

fn text_columns(text: &str) -> usize {
    let mut column = 0usize;
    for ch in text.chars() {
        column += if ch == '\t' { 4 - (column % 4) } else { 1 };
    }
    column
}

fn kind_for_style(style: TextStyleId) -> MinimapInkKind {
    match style {
        TextStyleId::Code | TextStyleId::Math => MinimapInkKind::Code,
        TextStyleId::Link | TextStyleId::Heading2 | TextStyleId::Heading3 => MinimapInkKind::Link,
        TextStyleId::Strong
        | TextStyleId::StrongEmphasis
        | TextStyleId::Emphasis
        | TextStyleId::Strike => MinimapInkKind::Accent,
        TextStyleId::Quote | TextStyleId::Dim | TextStyleId::Frontmatter => MinimapInkKind::Muted,
        TextStyleId::ListMarker => MinimapInkKind::Accent,
        TextStyleId::Heading1 | TextStyleId::Heading | TextStyleId::Body => MinimapInkKind::Text,
    }
}

fn glyph_pattern(ch: char) -> u8 {
    match ch {
        '_' | '.' | ',' | ';' => 0b10,
        '\'' | '"' | '`' | '^' => 0b01,
        '-' | '=' | '~' | ':' => 0b11,
        _ => {
            let value = ch as u32;
            let folded = value ^ value.rotate_left(7) ^ value.rotate_right(5);
            match folded & 0b11 {
                0 => 0b01,
                1 => 0b10,
                _ => 0b11,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minimap_uses_rendered_projection_not_raw_markdown_classification() {
        let source = "# Heading\nplain **bold** and [link](https://example.com)";
        let snapshot = build_snapshot(DocumentId(1), Revision(2), source, 83);
        assert_eq!(snapshot.source_line_count, 2);
        assert_eq!(snapshot.visual_row_count, 2);

        let heading = &snapshot.sampled_rows[0];
        assert_eq!(heading.cells.first().map(|cell| cell.column), Some(0));
        assert!(
            heading
                .cells
                .iter()
                .all(|cell| cell.kind == MinimapInkKind::Text)
        );
        assert_eq!(heading.cells.len(), "Heading".chars().count());

        let body = &snapshot.sampled_rows[1];
        assert!(
            body.cells
                .iter()
                .any(|cell| cell.kind == MinimapInkKind::Accent)
        );
        assert!(
            body.cells
                .iter()
                .any(|cell| cell.kind == MinimapInkKind::Link)
        );
        assert!(body.cells.iter().all(|cell| cell.column < 83));
    }

    #[test]
    fn visible_text_wraps_to_the_editor_readable_column_budget() {
        let source = format!("{} {}", "a".repeat(70), "b".repeat(30));
        let snapshot = build_snapshot(DocumentId(1), Revision(2), &source, 83);
        assert_eq!(snapshot.visual_row_count, 2);
        assert_eq!(snapshot.sampled_rows[0].source_line_start, 0);
        assert_eq!(snapshot.sampled_rows[1].source_line_start, 0);
        assert!(
            snapshot.sampled_rows[0]
                .cells
                .iter()
                .all(|cell| cell.column < 83)
        );
        assert!(
            snapshot.sampled_rows[1]
                .cells
                .iter()
                .all(|cell| cell.column < 83)
        );
    }

    #[test]
    fn list_continuations_keep_the_rendered_hanging_indent() {
        let source = format!("- {} {}", "alpha".repeat(10), "beta".repeat(10));
        let snapshot = build_snapshot(DocumentId(1), Revision(2), &source, 48);
        assert!(snapshot.visual_row_count >= 2);
        let second = &snapshot.sampled_rows[1];
        assert!(second.cells.first().is_some_and(|cell| cell.column >= 2));
    }

    #[test]
    fn plain_indented_continuations_keep_the_rendered_indent() {
        let source = format!("\t{} {}", "alpha".repeat(10), "beta".repeat(10));
        let snapshot = build_snapshot(DocumentId(1), Revision(3), &source, 48);
        assert!(snapshot.visual_row_count >= 2);
        let second = &snapshot.sampled_rows[1];
        assert!(second.cells.first().is_some_and(|cell| cell.column >= 4));
    }

    #[test]
    fn hidden_fences_do_not_create_colored_minimap_rows() {
        let source = "```rust\nlet value = 1;\n```";
        let snapshot = build_snapshot(DocumentId(1), Revision(2), source, 83);
        assert_eq!(snapshot.visual_row_count, 3);
        assert!(snapshot.sampled_rows[0].cells.is_empty());
        assert_eq!(
            snapshot.sampled_rows[0].background,
            MinimapRowBackground::Code
        );
        assert!(
            snapshot.sampled_rows[1]
                .cells
                .iter()
                .all(|cell| cell.kind == MinimapInkKind::Code)
        );
        assert_eq!(
            snapshot.sampled_rows[1].background,
            MinimapRowBackground::Code
        );
        assert!(snapshot.sampled_rows[2].cells.is_empty());
        assert_eq!(
            snapshot.sampled_rows[2].background,
            MinimapRowBackground::Code
        );
    }

    #[test]
    fn source_to_visual_mapping_remains_exact_when_raster_rows_are_sampled() {
        let source = (0..10_000)
            .map(|index| {
                if index == 4321 {
                    "x".repeat(200)
                } else {
                    format!("line {index}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        let snapshot = build_snapshot(DocumentId(2), Revision(3), &source, 83);
        assert_eq!(snapshot.source_visual_starts.len(), 10_001);
        assert!(
            snapshot.visual_end_row_for_source_line(4321)
                - snapshot.visual_start_row_for_source_line(4321)
                >= 3.0
        );
        assert_eq!(
            snapshot.source_line_for_visual_row(snapshot.visual_start_row_for_source_line(9000)),
            9000
        );
    }

    #[test]
    fn huge_documents_are_bounded_to_fixed_row_budget() {
        let mut source = String::new();
        for index in 0..20_000 {
            source.push_str(&format!("line {index} value\n"));
        }
        let snapshot = build_snapshot(DocumentId(3), Revision(4), &source, 83);
        assert!(snapshot.sampled_rows.len() <= MAX_MINIMAP_ROWS);
        assert!(snapshot.visual_row_count >= 20_000);
        assert_eq!(snapshot.sampled_rows[0].visual_row_start, 0);
        assert_eq!(
            snapshot.sampled_rows.last().map(|row| row.visual_row_end),
            Some(snapshot.visual_row_count - 1)
        );
    }

    #[test]
    fn long_document_sampling_uses_geometric_representatives_including_blank_lines() {
        let source = (0..10_000)
            .map(|index| {
                if index % 5 == 2 {
                    String::new()
                } else if index % 5 == 0 {
                    format!("# heading {index}")
                } else {
                    format!("plain line {index}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        let snapshot = build_snapshot(DocumentId(7), Revision(8), &source, 83);
        assert_eq!(snapshot.sampled_rows.len(), MAX_MINIMAP_ROWS);
        assert!(snapshot.sampled_rows.iter().any(|row| row.cells.is_empty()));
        assert!(
            snapshot
                .sampled_rows
                .windows(2)
                .all(|pair| pair[0].visual_row_start < pair[1].visual_row_start)
        );
    }
}
