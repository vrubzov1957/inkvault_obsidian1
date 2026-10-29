use super::{MarkdownTableCell, VisualBlock, VisualRun};
use crate::SourceOffset;

/// Maps a UTF-8 byte offset in a block's visible text back to the nearest source byte.
#[must_use]
pub fn visible_byte_to_source(block: &VisualBlock, visible_byte: usize) -> SourceOffset {
    let mut visual = 0usize;
    let mut last = block.source.start;
    for run in &block.runs {
        match run {
            VisualRun::Text { source, text, .. } => {
                if visible_byte <= visual + text.len() {
                    let local = visible_byte.saturating_sub(visual).min(text.len());
                    return SourceOffset(source.start.0 + local);
                }
                visual += text.len();
                last = source.end;
            }
            VisualRun::Hidden { source } | VisualRun::HiddenHighlight { source } => {
                last = source.end
            }
            VisualRun::Replacement { source, label } => {
                if visible_byte <= visual + label.len() {
                    let local = visible_byte.saturating_sub(visual).min(label.len());
                    return if local.saturating_mul(2) < label.len() {
                        source.start
                    } else {
                        source.end
                    };
                }
                visual += label.len();
                last = source.end;
            }
            VisualRun::Image { source, label, .. } => {
                if visible_byte <= visual + label.len() {
                    return source.start;
                }
                visual += label.len();
                last = source.end;
            }
        }
    }
    last
}

/// Maps a byte of a rendered table row's visible text to a source byte **inside one cell**.
///
/// [`visible_byte_to_source`] is the wrong answer for a table, and the reason is structural rather
/// than a bug in it: a rendered row's visible text is exactly the cells' texts concatenated, so the
/// pipes and the padding between two cells are `Hidden` runs that occupy **no** visible width. A
/// byte that falls on a cell boundary — and every byte of an **empty** cell, whose visible range has
/// zero length — therefore resolves to the end of the run before it, which is the hidden chrome
/// *ahead* of the cell. Clicking the empty cell a `+` column just added put the caret before the
/// pipe, so the next keystroke landed in the previous cell; that is the defect this function
/// answers (iteration 103, item 1a).
///
/// The cell's own source span is contiguous and its visible text is exactly `cell.text`, so the
/// honest answer is the ordinary mapping **clamped into the cell's span**: anything outside it can
/// only have come from the chrome. An empty cell collapses to its own insertion point, which is
/// where a reader who clicked it means to type.
#[must_use]
pub fn cell_visible_byte_to_source(
    block: &VisualBlock,
    cell: &MarkdownTableCell,
    visible_byte: usize,
) -> SourceOffset {
    visible_byte_to_source_in_span(
        block,
        cell.visible.clone(),
        cell.source.clone(),
        visible_byte,
    )
}

/// The same rule as [`cell_visible_byte_to_source`], for a caller that carries the two spans rather
/// than the whole cell.
///
/// The pointer path keeps one small record per painted cell and must not clone the cell's text into
/// it, so it holds `visible` and `source` and calls this. There is one implementation of the rule
/// either way, which is the point: the app and the core cannot drift into two clamps.
#[must_use]
pub fn visible_byte_to_source_in_span(
    block: &VisualBlock,
    visible_span: std::ops::Range<usize>,
    source_span: std::ops::Range<SourceOffset>,
    visible_byte: usize,
) -> SourceOffset {
    let visible = visible_byte.clamp(visible_span.start, visible_span.end);
    clamp_source_to_span(visible_byte_to_source(block, visible), source_span)
}

/// Confine a source byte to one construct's own span.
///
/// The second half of [`visible_byte_to_source_in_span`], split out because the pointer path already
/// has a mapped byte and needs no visible byte to get it: it maps through a cell's own text layout
/// and only has to reject an answer the hidden chrome produced.
#[must_use]
pub fn clamp_source_to_span(
    offset: SourceOffset,
    span: std::ops::Range<SourceOffset>,
) -> SourceOffset {
    SourceOffset(offset.0.clamp(span.start.0, span.end.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::display_map::TextStyleId;

    fn block(runs: Vec<VisualRun>) -> VisualBlock {
        VisualBlock {
            source: SourceOffset(0)..SourceOffset(20),
            line_index: 0,
            raw_reveal: false,
            code_block: None,
            code_line_number: None,
            code_language: None,
            list_content_start: None,
            task_marker: None,
            table_row: None,
            formula: None,
            block_style: TextStyleId::Body,
            runs,
        }
    }

    #[test]
    fn text_hit_maps_to_the_same_source_byte() {
        let block = block(vec![VisualRun::Text {
            source: SourceOffset(4)..SourceOffset(9),
            text: "hello".to_owned(),
            style: TextStyleId::Body,
        }]);

        assert_eq!(visible_byte_to_source(&block, 0), SourceOffset(4));
        assert_eq!(visible_byte_to_source(&block, 3), SourceOffset(7));
        assert_eq!(visible_byte_to_source(&block, 5), SourceOffset(9));
    }

    #[test]
    fn replacement_hit_maps_to_nearest_replaced_source_edge() {
        let block = block(vec![VisualRun::Replacement {
            source: SourceOffset(3)..SourceOffset(15),
            label: "link".to_owned(),
        }]);

        assert_eq!(visible_byte_to_source(&block, 0), SourceOffset(3));
        assert_eq!(visible_byte_to_source(&block, 1), SourceOffset(3));
        assert_eq!(visible_byte_to_source(&block, 2), SourceOffset(15));
        assert_eq!(visible_byte_to_source(&block, 4), SourceOffset(15));
    }

    #[test]
    fn hidden_run_does_not_consume_visible_bytes() {
        let block = block(vec![
            VisualRun::Hidden {
                source: SourceOffset(0)..SourceOffset(3),
            },
            VisualRun::Text {
                source: SourceOffset(3)..SourceOffset(6),
                text: "abc".to_owned(),
                style: TextStyleId::Body,
            },
        ]);

        assert_eq!(visible_byte_to_source(&block, 0), SourceOffset(3));
        assert_eq!(visible_byte_to_source(&block, 2), SourceOffset(5));
    }
}
