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

    /// Select the lexical run under a UTF-8 byte offset. Unicode letters/digits and `_` form
    /// words; whitespace and punctuation form their own contiguous runs so double-click remains
    /// predictable even outside ASCII text.
    pub fn select_word_at(&mut self, offset: SourceOffset) -> CoreResult<()> {
        self.validate_offset(offset.0)?;
        let source = self.source();
        if source.is_empty() {
            return self.select(SourceOffset(0), SourceOffset(0));
        }

        let mut probe = offset.0.min(source.len());
        if probe == source.len() {
            probe = source[..probe]
                .char_indices()
                .next_back()
                .map(|(index, _)| index)
                .unwrap_or(0);
        }
        let target = source[probe..]
            .chars()
            .next()
            .ok_or(CoreError::InvalidOffset {
                offset: probe,
                len: source.len(),
            })?;
        let class = selection_char_class(target);

        let mut start = probe;
        for (index, ch) in source[..probe].char_indices().rev() {
            if selection_char_class(ch) != class {
                break;
            }
            start = index;
        }

        let mut end = probe;
        for ch in source[probe..].chars() {
            if selection_char_class(ch) != class {
                break;
            }
            end += ch.len_utf8();
        }
        self.select(SourceOffset(start), SourceOffset(end))
    }

    /// Select the full logical line containing `offset`, excluding the line ending.
    pub fn select_line_at(&mut self, offset: SourceOffset) -> CoreResult<()> {
        self.validate_offset(offset.0)?;
        let source = self.source();
        let at = offset.0.min(source.len());
        let line_start = source[..at].rfind('\n').map_or(0, |index| index + 1);
        let line_end = source[at..]
            .find('\n')
            .map_or(source.len(), |index| at + index);
        self.select(SourceOffset(line_start), SourceOffset(line_end))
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

    /// Insert a Markdown-aware newline.
    ///
    /// Non-empty list items continue their marker. Pressing Enter on an empty item removes the
    /// marker instead, matching the editing contract used by Live Preview list rows.
    pub fn insert_markdown_newline(&mut self) -> CoreResult<EditOutcome> {
        if self.selection().is_some_and(|(a, b)| a != b) {
            return self.insert("\n");
        }

        let source = self.source();
        let cursor = self.cursor.offset();
        let line_start = source[..cursor].rfind('\n').map_or(0, |index| index + 1);
        let line_end = source[cursor..]
            .find('\n')
            .map_or(source.len(), |index| cursor + index);
        let line = &source[line_start..line_end];
        let Some(prefix) = parse_markdown_list_prefix(line) else {
            return self.insert("\n");
        };
        let relative_cursor = cursor - line_start;
        if relative_cursor < prefix.content_start {
            return self.insert("\n");
        }

        if line[prefix.content_start..].trim().is_empty() {
            let marker_start = line_start + prefix.indent_len;
            let marker_end = line_start + prefix.content_start;
            let outcome = self.replace(marker_start..marker_end, "")?;
            self.set_cursor(SourceOffset(marker_start), false)?;
            return Ok(outcome);
        }

        self.insert(&format!(
            "\n{}{}",
            &line[..prefix.indent_len],
            prefix.continuation
        ))
    }

    /// Indent every logical line touched by a non-empty selection, or insert four spaces at the
    /// caret when no range is selected. Existing tab bytes are never normalized.
    pub fn indent_selection_or_insert(&mut self) -> CoreResult<Option<EditOutcome>> {
        let Some((a, b)) = self.selection().filter(|(a, b)| a != b) else {
            return self.insert("    ").map(Some);
        };
        let source = self.source();
        let start = a.0.min(b.0);
        let end = a.0.max(b.0);
        let line_start = source[..start].rfind('\n').map_or(0, |index| index + 1);
        let last_touched =
            if end > start && source.as_bytes().get(end.saturating_sub(1)) == Some(&b'\n') {
                end.saturating_sub(1)
            } else {
                end
            };
        let line_end = source[last_touched..]
            .find('\n')
            .map_or(source.len(), |index| last_touched + index);
        let region = &source[line_start..line_end];
        let mut replacement = String::with_capacity(region.len() + 16);
        replacement.push_str("    ");
        replacement.push_str(&region.replace('\n', "\n    "));
        let outcome = self.replace(line_start..line_end, &replacement)?;
        self.select(
            SourceOffset(line_start),
            SourceOffset(line_start + replacement.len()),
        )?;
        Ok(Some(outcome))
    }

    /// Remove one indentation level (one tab or up to four leading spaces) from the selected
    /// logical lines, or from the current line when there is no selection.
    pub fn unindent_selection_or_line(&mut self) -> CoreResult<Option<EditOutcome>> {
        let source = self.source();
        let selection = self.selection().filter(|(a, b)| a != b);
        let (start, end, preserve_selection) = selection
            .map(|(a, b)| (a.0.min(b.0), a.0.max(b.0), true))
            .unwrap_or_else(|| {
                let cursor = self.cursor.offset();
                (cursor, cursor, false)
            });
        let line_start = source[..start].rfind('\n').map_or(0, |index| index + 1);
        let last_touched = if preserve_selection
            && end > start
            && source.as_bytes().get(end.saturating_sub(1)) == Some(&b'\n')
        {
            end.saturating_sub(1)
        } else {
            end
        };
        let line_end = source[last_touched..]
            .find('\n')
            .map_or(source.len(), |index| last_touched + index);
        let region = &source[line_start..line_end];
        let mut replacement = String::with_capacity(region.len());
        let mut changed = false;
        let mut first_removed = 0usize;
        for (index, line) in region.split('\n').enumerate() {
            if index > 0 {
                replacement.push('\n');
            }
            let remove = if line.starts_with('\t') {
                1
            } else {
                line.as_bytes()
                    .iter()
                    .take(4)
                    .take_while(|byte| **byte == b' ')
                    .count()
            };
            if index == 0 {
                first_removed = remove;
            }
            changed |= remove > 0;
            replacement.push_str(&line[remove..]);
        }
        if !changed {
            return Ok(None);
        }
        let old_cursor = self.cursor.offset();
        let outcome = self.replace(line_start..line_end, &replacement)?;
        if preserve_selection {
            self.select(
                SourceOffset(line_start),
                SourceOffset(line_start + replacement.len()),
            )?;
        } else {
            let relative = old_cursor.saturating_sub(line_start);
            let adjusted = relative.saturating_sub(first_removed.min(relative));
            self.set_cursor(
                SourceOffset(line_start + adjusted.min(replacement.len())),
                false,
            )?;
        }
        Ok(Some(outcome))
    }

    /// Toggle an inline Markdown wrapper around the selection, or insert a paired wrapper at the
    /// caret when there is no selection. This keeps all source edits in the editor adapter so the
    /// UI never mutates UTF-8 byte ranges directly.
    pub fn toggle_markdown_wrap(&mut self, marker: &str) -> CoreResult<EditOutcome> {
        if marker.is_empty() {
            return Err(CoreError::InvalidOffset {
                offset: self.cursor.offset(),
                len: self.rope.len(),
            });
        }
        let source = self.source();
        if let Some((a, b)) = self.selection().filter(|(a, b)| a != b) {
            let start = a.0.min(b.0);
            let end = a.0.max(b.0);
            let selected = &source[start..end];

            if selected.len() >= marker.len() * 2
                && selected.starts_with(marker)
                && selected.ends_with(marker)
            {
                let inner = &selected[marker.len()..selected.len() - marker.len()];
                let inner_len = inner.len();
                let outcome = self.replace(start..end, inner)?;
                self.select(SourceOffset(start), SourceOffset(start + inner_len))?;
                return Ok(outcome);
            }

            if start >= marker.len()
                && source[..start].ends_with(marker)
                && source[end..].starts_with(marker)
            {
                let expanded_start = start - marker.len();
                let expanded_end = end + marker.len();
                let selected = selected.to_owned();
                let selected_len = selected.len();
                let outcome = self.replace(expanded_start..expanded_end, &selected)?;
                self.select(
                    SourceOffset(expanded_start),
                    SourceOffset(expanded_start + selected_len),
                )?;
                return Ok(outcome);
            }

            let replacement = format!("{marker}{selected}{marker}");
            let outcome = self.replace(start..end, &replacement)?;
            self.select(
                SourceOffset(start + marker.len()),
                SourceOffset(start + marker.len() + selected.len()),
            )?;
            return Ok(outcome);
        }

        let cursor = self.cursor.offset();
        if cursor >= marker.len()
            && source[..cursor].ends_with(marker)
            && source[cursor..].starts_with(marker)
        {
            let start = cursor - marker.len();
            let outcome = self.replace(start..cursor + marker.len(), "")?;
            self.set_cursor(SourceOffset(start), false)?;
            return Ok(outcome);
        }

        let pair = format!("{marker}{marker}");
        let outcome = self.replace(cursor..cursor, &pair)?;
        self.set_cursor(SourceOffset(cursor + marker.len()), false)?;
        Ok(outcome)
    }

    /// Toggle a Markdown ATX heading on the current line or every line touched by the selection.
    pub fn toggle_markdown_heading(&mut self, level: usize) -> CoreResult<EditOutcome> {
        let level = level.clamp(1, 6);
        let source = self.source();
        let (selection_start, selection_end, had_selection) =
            self.selection().filter(|(a, b)| a != b).map_or_else(
                || {
                    let cursor = self.cursor.offset();
                    (cursor, cursor, false)
                },
                |(a, b)| (a.0.min(b.0), a.0.max(b.0), true),
            );
        let line_start = source[..selection_start]
            .rfind('\n')
            .map_or(0, |index| index + 1);
        let end_anchor = if selection_end > selection_start
            && source.as_bytes().get(selection_end.saturating_sub(1)) == Some(&b'\n')
        {
            selection_end - 1
        } else {
            selection_end
        };
        let line_end = source[end_anchor..]
            .find('\n')
            .map_or(source.len(), |index| end_anchor + index);
        let original = &source[line_start..line_end];
        let desired = "#".repeat(level) + " ";
        let mut replacement = String::with_capacity(original.len() + desired.len());
        for (index, line) in original.split('\n').enumerate() {
            if index > 0 {
                replacement.push('\n');
            }
            let existing = markdown_heading_prefix_len(line);
            if existing == Some(desired.len()) {
                replacement.push_str(&line[desired.len()..]);
            } else {
                replacement.push_str(&desired);
                replacement.push_str(existing.map_or(line, |prefix| &line[prefix..]));
            }
        }

        let old_cursor = self.cursor.offset();
        let outcome = self.replace(line_start..line_end, &replacement)?;
        if had_selection {
            self.select(
                SourceOffset(line_start),
                SourceOffset(line_start + replacement.len()),
            )?;
        } else {
            let relative = old_cursor.saturating_sub(line_start);
            let old_prefix = markdown_heading_prefix_len(original).unwrap_or(0);
            let new_prefix = markdown_heading_prefix_len(&replacement).unwrap_or(0);
            let adjusted = if relative >= old_prefix {
                relative.saturating_sub(old_prefix) + new_prefix
            } else {
                new_prefix
            };
            self.set_cursor(
                SourceOffset(line_start + adjusted.min(replacement.len())),
                false,
            )?;
        }
        Ok(outcome)
    }

    /// Replace the complete document as one undoable editor transaction.
    pub fn replace_all_as_transaction(&mut self, text: &str) -> CoreResult<EditOutcome> {
        let len = self.rope.len();
        self.replace(0..len, text)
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SelectionCharClass {
    Word,
    Whitespace,
    Punctuation,
}

fn selection_char_class(ch: char) -> SelectionCharClass {
    if ch.is_alphanumeric() || ch == '_' {
        SelectionCharClass::Word
    } else if ch.is_whitespace() {
        SelectionCharClass::Whitespace
    } else {
        SelectionCharClass::Punctuation
    }
}

#[derive(Clone, Debug)]
struct MarkdownListPrefix {
    indent_len: usize,
    content_start: usize,
    continuation: String,
}

fn parse_markdown_list_prefix(line: &str) -> Option<MarkdownListPrefix> {
    let indent_len = line
        .char_indices()
        .find_map(|(index, ch)| (!matches!(ch, ' ' | '\t')).then_some(index))
        .unwrap_or(line.len());
    let rest = &line[indent_len..];

    let (marker, after_marker) = if rest.starts_with("- ") {
        ("- ", &rest[2..])
    } else if rest.starts_with("* ") {
        ("* ", &rest[2..])
    } else if rest.starts_with("+ ") {
        ("+ ", &rest[2..])
    } else {
        let digits = rest
            .bytes()
            .take_while(|byte| byte.is_ascii_digit())
            .count();
        if digits == 0
            || rest.as_bytes().get(digits) != Some(&b'.')
            || rest.as_bytes().get(digits + 1) != Some(&b' ')
        {
            return None;
        }
        let number = rest[..digits].parse::<u64>().ok()?;
        let marker_len = digits + 2;
        return Some(MarkdownListPrefix {
            indent_len,
            content_start: indent_len + marker_len,
            continuation: format!("{}. ", number.saturating_add(1)),
        });
    };

    let task_len = if after_marker.starts_with("[ ] ")
        || after_marker.starts_with("[x] ")
        || after_marker.starts_with("[X] ")
    {
        4
    } else {
        0
    };
    let continuation = if task_len > 0 {
        format!("{marker}[ ] ")
    } else {
        marker.to_owned()
    };
    Some(MarkdownListPrefix {
        indent_len,
        content_start: indent_len + marker.len() + task_len,
        continuation,
    })
}

fn markdown_heading_prefix_len(line: &str) -> Option<usize> {
    let hashes = line.bytes().take_while(|byte| *byte == b'#').count();
    (1..=6)
        .contains(&hashes)
        .then_some(())
        .filter(|_| line.as_bytes().get(hashes) == Some(&b' '))
        .map(|_| hashes + 1)
}
