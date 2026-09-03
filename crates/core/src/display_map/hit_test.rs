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
            VisualRun::Hidden { source } | VisualRun::Replacement { source, .. } => {
                last = source.end
            }
        }
    }
    last
}
