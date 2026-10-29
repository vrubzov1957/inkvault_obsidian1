use super::{VisualBlock, VisualRun};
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
