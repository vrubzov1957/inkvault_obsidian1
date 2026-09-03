use crate::{CoreError, CoreResult, Revision, SourceOffset};
use floem_editor_core::{
    cursor::Cursor,
    selection::Selection,
    xi_rope::{Rope, RopeDelta, rope::Utf16CodeUnitsMetric},
};
use std::ops::Range;

#[derive(Clone, Debug)]
pub struct EditOutcome {
    pub revision: Revision,
    pub old_range: Range<SourceOffset>,
    pub new_range: Range<SourceOffset>,
    pub delta: RopeDelta,
}

/// The only InkVault module allowed to import concrete Floem editor-core/xi-rope types.
///
/// Bootstrap v1 deliberately keeps a tiny snapshot history around the upstream cursor+rope
/// semantics. It is bounded and replaceable by Buffer's full undo grouping after the GPUI input
/// bridge is compiled on the pinned toolchain; the public contract remains revision/delta based.
pub struct EditorAdapter {
    rope: Rope,
    cursor: Cursor,
    revision: Revision,
    undo: Vec<(Rope, Cursor)>,
    redo: Vec<(Rope, Cursor)>,
}

impl Clone for EditorAdapter {
    fn clone(&self) -> Self {
        Self {
            rope: self.rope.clone(),
            cursor: self.cursor.clone(),
            revision: self.revision,
            undo: self.undo.clone(),
            redo: self.redo.clone(),
        }
    }
}

impl EditorAdapter {
    #[must_use]
    pub fn new(text: &str) -> Self {
        Self {
            rope: Rope::from(text),
            cursor: Cursor::origin(false),
            revision: Revision(0),
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    #[must_use]
    pub fn revision(&self) -> Revision {
        self.revision
    }
    #[must_use]
    pub fn len(&self) -> usize {
        self.rope.len()
    }
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rope.len() == 0
    }
    #[must_use]
    pub fn cursor_offset(&self) -> SourceOffset {
        SourceOffset(self.cursor.offset())
    }
    #[must_use]
    pub fn selection(&self) -> Option<(SourceOffset, SourceOffset)> {
        self.cursor
            .get_selection()
            .map(|(a, b)| (SourceOffset(a), SourceOffset(b)))
    }
    #[must_use]
    pub fn source(&self) -> String {
        String::from(&self.rope)
    }

    pub fn set_cursor(&mut self, offset: SourceOffset, modify: bool) -> CoreResult<()> {
        self.validate_offset(offset.0)?;
        self.cursor.set_offset(offset.0, modify, false);
        Ok(())
    }

    pub fn select(&mut self, start: SourceOffset, end: SourceOffset) -> CoreResult<()> {
        self.validate_offset(start.0)?;
        self.validate_offset(end.0)?;
        self.cursor.set_insert(Selection::region(start.0, end.0));
        Ok(())
    }

    pub fn insert(&mut self, text: &str) -> CoreResult<EditOutcome> {
        let (start, end) = self.selection().unwrap_or_else(|| {
            let at = self.cursor_offset();
            (at, at)
        });
        self.replace(start.0..end.0, text)
    }

    pub fn backspace(&mut self) -> CoreResult<Option<EditOutcome>> {
        if let Some((a, b)) = self.selection().filter(|(a, b)| a != b) {
            return self.replace(a.0.min(b.0)..a.0.max(b.0), "").map(Some);
        }
        let cursor = self.cursor.offset();
        if cursor == 0 {
            return Ok(None);
        }
        let previous = self.rope.prev_grapheme_offset(cursor).unwrap_or(0);
        self.replace(previous..cursor, "").map(Some)
    }

    pub fn delete_forward(&mut self) -> CoreResult<Option<EditOutcome>> {
        if let Some((a, b)) = self.selection().filter(|(a, b)| a != b) {
            return self.replace(a.0.min(b.0)..a.0.max(b.0), "").map(Some);
        }
        let cursor = self.cursor.offset();
        if cursor >= self.rope.len() {
            return Ok(None);
        }
        let next = self
            .rope
            .next_grapheme_offset(cursor)
            .unwrap_or(self.rope.len());
        self.replace(cursor..next, "").map(Some)
    }

    pub fn move_grapheme(&mut self, right: bool, modify: bool) -> CoreResult<()> {
        let current = self.cursor.offset();
        let next = if right {
            self.rope
                .next_grapheme_offset(current)
                .unwrap_or(self.rope.len())
        } else {
            self.rope.prev_grapheme_offset(current).unwrap_or(0)
        };
        self.cursor.set_offset(next, modify, false);
        Ok(())
    }

    pub fn replace(&mut self, range: Range<usize>, text: &str) -> CoreResult<EditOutcome> {
        self.validate_offset(range.start)?;
        self.validate_offset(range.end)?;
        if range.start > range.end {
            return Err(CoreError::InvalidOffset {
                offset: range.start,
                len: self.rope.len(),
            });
        }
        let base_len = self.rope.len();
        let delta = RopeDelta::simple_edit(range.clone(), Rope::from(text), base_len);
        self.undo.push((self.rope.clone(), self.cursor.clone()));
        if self.undo.len() > 256 {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.rope = delta.apply(&self.rope);
        let new_cursor = range.start + text.len();
        self.cursor.apply_delta(&delta);
        self.cursor.set_offset(new_cursor, false, false);
        self.revision.0 = self.revision.0.wrapping_add(1);
        Ok(EditOutcome {
            revision: self.revision,
            old_range: SourceOffset(range.start)..SourceOffset(range.end),
            new_range: SourceOffset(range.start)..SourceOffset(new_cursor),
            delta,
        })
    }

    pub fn undo(&mut self) -> bool {
        let Some(previous) = self.undo.pop() else {
            return false;
        };
        self.redo.push((self.rope.clone(), self.cursor.clone()));
        self.rope = previous.0;
        self.cursor = previous.1;
        self.revision.0 = self.revision.0.wrapping_add(1);
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo.pop() else {
            return false;
        };
        self.undo.push((self.rope.clone(), self.cursor.clone()));
        self.rope = next.0;
        self.cursor = next.1;
        self.revision.0 = self.revision.0.wrapping_add(1);
        true
    }

    pub(crate) fn utf16_units_to(&self, offset: usize) -> CoreResult<usize> {
        self.validate_offset(offset)?;
        Ok(self.rope.count::<Utf16CodeUnitsMetric>(offset))
    }

    pub(crate) fn byte_offset_for_utf16(&self, offset: usize) -> CoreResult<usize> {
        let total = self.rope.count::<Utf16CodeUnitsMetric>(self.rope.len());
        if offset > total {
            return Err(CoreError::InvalidOffset { offset, len: total });
        }
        let byte_offset = self.rope.count_base_units::<Utf16CodeUnitsMetric>(offset);
        if self.rope.count::<Utf16CodeUnitsMetric>(byte_offset) != offset {
            return Err(CoreError::InvalidOffset { offset, len: total });
        }
        Ok(byte_offset)
    }

    pub(crate) fn point_for_offset(&self, offset: usize) -> CoreResult<(usize, usize)> {
        self.validate_offset(offset)?;
        let row = self.rope.line_of_offset(offset);
        let line_start = self.rope.offset_of_line(row);
        Ok((row, offset - line_start))
    }

    fn validate_offset(&self, offset: usize) -> CoreResult<()> {
        if offset > self.rope.len() || !self.rope.is_codepoint_boundary(offset) {
            return Err(CoreError::InvalidOffset {
                offset,
                len: self.rope.len(),
            });
        }
        Ok(())
    }
}
