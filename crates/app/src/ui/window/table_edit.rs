//! Pure source edits for the rendered table's add-row / add-column controls (iteration 102, item 4c).
//!
//! A rendered table is a projection of pipe-table source. Adding a row or a column therefore *is*
//! a source edit, and the only honest way to make it is a guarded transaction over the exact lines
//! the projection called a table: no line outside the table is touched, and a stale projection is
//! refused rather than rewriting whatever moved into its offsets.
//!
//! This module owns the text shape only. The window owns the editor, the undo record and the
//! re-projection; the tests below drive the same functions the window calls.

use super::*;
use inkvault_core::document::GuardedEdit;

/// One source line of a rendered table, as the projection named it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct TableLine {
    pub range: Range<usize>,
    pub kind: MarkdownTableRowKind,
    pub columns: usize,
}

/// The edits that append one empty column to every row of `lines`.
///
/// The new cell is left-aligned: its delimiter cell is `---`. A row that ends with `|` gains
/// `  |` (which is how `| a | b |` becomes `| a | b |  |`); a row written without the outer pipe
/// gains ` *  |` shape that still leaves an empty cell after the splitter's trailing-empty rule.
/// The separator row gains a delimiter cell rather than an empty one, or the table would stop
/// being a table the moment it was edited.
pub(super) fn add_column_edits(source: &str, lines: &[TableLine]) -> Vec<GuardedEdit> {
    let mut edits = Vec::with_capacity(lines.len());
    for line in lines {
        let Some(text) = source.get(line.range.clone()) else {
            return Vec::new();
        };
        let ends_with_pipe = text.trim_end().ends_with('|');
        let addition = if line.kind == MarkdownTableRowKind::Separator {
            if ends_with_pipe {
                "  --- |"
            } else {
                " | --- |"
            }
        } else if ends_with_pipe {
            "  |"
        } else {
            " |  |"
        };
        // Insert at the line's own end, before its newline: the newline is not part of `range`.
        edits.push(GuardedEdit {
            range: SourceOffset(line.range.end)..SourceOffset(line.range.end),
            expected: String::new(),
            replacement: addition.to_owned(),
        });
    }
    edits
}

/// The edit that appends one empty row after the table's last row.
///
/// The row has the same number of cells as the table's first line, so the projection keeps one
/// column model. It starts on its own line; a file that already ends with a newline keeps that
/// newline after the new row, and a file that does not gets the row as its last line.
pub(super) fn add_row_edits(source: &str, lines: &[TableLine]) -> Vec<GuardedEdit> {
    let Some(last) = lines.last() else {
        return Vec::new();
    };
    let columns = lines.first().map_or(0, |line| line.columns);
    if columns == 0 || source.get(last.range.clone()).is_none() {
        return Vec::new();
    }
    let mut row = String::from("\n|");
    for _ in 0..columns {
        row.push_str("  |");
    }
    vec![GuardedEdit {
        range: SourceOffset(last.range.end)..SourceOffset(last.range.end),
        expected: String::new(),
        replacement: row,
    }]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(source: &str) -> Vec<TableLine> {
        // The same line spans `source_lines` produces, for a two-column table.
        let mut out = Vec::new();
        let mut at = 0usize;
        let mut kind = 0;
        for line in source.split_inclusive('\n') {
            let text = line.strip_suffix('\n').unwrap_or(line);
            if text.contains('|') {
                out.push(TableLine {
                    range: at..at + text.len(),
                    kind: if kind == 1 {
                        MarkdownTableRowKind::Separator
                    } else if kind == 0 {
                        MarkdownTableRowKind::Header
                    } else {
                        MarkdownTableRowKind::Body
                    },
                    columns: 2,
                });
                kind += 1;
            }
            at += line.len();
        }
        out
    }

    fn apply(source: &str, edits: &[GuardedEdit]) -> String {
        let mut out = source.to_owned();
        for edit in edits.iter().rev() {
            out.replace_range(edit.range.start.0..edit.range.end.0, &edit.replacement);
        }
        out
    }

    #[test]
    fn a_column_is_appended_to_every_row_and_the_separator_stays_a_separator() {
        let source = "| a | b |\n| --- | --- |\n| c | d |\n";
        let rows = lines(source);
        let edited = apply(source, &add_column_edits(source, &rows));
        assert_eq!(edited, "| a | b |  |\n| --- | --- |  --- |\n| c | d |  |\n");
        assert_eq!(
            edited.lines().next().map(|line| line.matches('|').count()),
            Some(4)
        );
    }

    #[test]
    fn a_column_works_on_rows_without_outer_pipes() {
        let source = "a | b\n--- | ---\nc | d\n";
        let rows = lines(source);
        let edited = apply(source, &add_column_edits(source, &rows));
        assert_eq!(edited, "a | b |  |\n--- | --- | --- |\nc | d |  |\n");
    }

    #[test]
    fn a_row_is_appended_after_the_last_row() {
        let source = "| a | b |\n| --- | --- |\n| c | d |\n";
        let rows = lines(source);
        let edited = apply(source, &add_row_edits(source, &rows));
        assert_eq!(edited, "| a | b |\n| --- | --- |\n| c | d |\n|  |  |\n");
    }
}
