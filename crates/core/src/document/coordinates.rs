use super::EditorAdapter;
use crate::{CoreResult, SourceOffset, TextPoint, Utf16Offset};

pub struct CoordinateMapper<'a> {
    editor: &'a EditorAdapter,
}

impl<'a> CoordinateMapper<'a> {
    #[must_use]
    pub fn new(editor: &'a EditorAdapter) -> Self {
        Self { editor }
    }

    pub fn source_to_utf16(&self, offset: SourceOffset) -> CoreResult<Utf16Offset> {
        self.editor.utf16_units_to(offset.0).map(Utf16Offset)
    }

    pub fn utf16_to_source(&self, offset: Utf16Offset) -> CoreResult<SourceOffset> {
        self.editor
            .byte_offset_for_utf16(offset.0)
            .map(SourceOffset)
    }

    pub fn source_to_point(&self, offset: SourceOffset) -> CoreResult<TextPoint> {
        self.editor
            .point_for_offset(offset.0)
            .map(|(row, byte_column)| TextPoint { row, byte_column })
    }
}
