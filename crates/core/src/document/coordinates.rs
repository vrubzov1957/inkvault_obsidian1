use crate::{CoreError, CoreResult, SourceOffset, TextPoint, Utf16Offset};
use floem_editor_core::xi_rope::rope::Utf16CodeUnitsMetric;
use super::EditorAdapter;

pub struct CoordinateMapper<'a> {
    editor: &'a EditorAdapter,
}

impl<'a> CoordinateMapper<'a> {
    #[must_use]
    pub fn new(editor: &'a EditorAdapter) -> Self { Self { editor } }

    pub fn source_to_utf16(&self, offset: SourceOffset) -> CoreResult<Utf16Offset> {
        let rope = self.editor.rope();
        if offset.0 > rope.len() || !rope.is_codepoint_boundary(offset.0) {
            return Err(CoreError::InvalidOffset { offset: offset.0, len: rope.len() });
        }
        Ok(Utf16Offset(rope.count::<Utf16CodeUnitsMetric>(offset.0)))
    }

    pub fn utf16_to_source(&self, offset: Utf16Offset) -> CoreResult<SourceOffset> {
        let rope = self.editor.rope();
        let total = rope.count::<Utf16CodeUnitsMetric>(rope.len());
        if offset.0 > total {
            return Err(CoreError::InvalidOffset { offset: offset.0, len: total });
        }
        Ok(SourceOffset(rope.count_base_units::<Utf16CodeUnitsMetric>(offset.0)))
    }

    pub fn source_to_point(&self, offset: SourceOffset) -> CoreResult<TextPoint> {
        let rope = self.editor.rope();
        if offset.0 > rope.len() || !rope.is_codepoint_boundary(offset.0) {
            return Err(CoreError::InvalidOffset { offset: offset.0, len: rope.len() });
        }
        let row = rope.line_of_offset(offset.0);
        let line_start = rope.offset_of_line(row);
        Ok(TextPoint { row, byte_column: offset.0 - line_start })
    }
}
