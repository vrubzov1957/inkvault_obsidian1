use inkvault_core::{DocumentId, Revision};
use std::sync::Arc;

pub const MAX_MINIMAP_ROWS: usize = 4096;

/// Compact color classes that mirror the rendered editor palette rather than Markdown source
/// syntax. This is deliberate: the minimap is a miniature of the visible projection, not a
/// second source-code classifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MinimapInkKind {
    Text,
    Link,
    Code,
    Accent,
    Muted,
}

/// One visible character cell in a minimap visual row.
///
/// `pattern` uses bit 0 for the upper minimap pixel and bit 1 for the lower pixel. VS Code uses
/// downsampled character bitmaps; InkVault keeps the same cheap raster principle without putting
/// font shaping in the background minimap path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MinimapCell {
    pub column: u16,
    pub kind: MinimapInkKind,
    pub pattern: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MinimapRow {
    pub source_line_start: u32,
    pub source_line_end: u32,
    pub visual_row_start: u32,
    pub visual_row_end: u32,
    pub cells: Arc<[MinimapCell]>,
}

#[derive(Clone, Debug)]
pub struct MinimapSnapshot {
    pub document_id: DocumentId,
    pub revision: Revision,
    pub source_line_count: u32,
    /// Number of rendered-projection rows after applying the editor's readable-column wrap.
    /// This, not raw source-line count, is the vertical geometry used by minimap content.
    pub visual_row_count: u32,
    pub max_columns: u16,
    pub sampled_rows: Arc<[MinimapRow]>,
}

impl MinimapSnapshot {
    #[must_use]
    pub fn visual_start_ratio_for_source_line(&self, source_line: usize) -> f32 {
        let total = self.visual_row_count.max(1) as f32;
        let line = source_line.min(self.source_line_count.saturating_sub(1) as usize) as u32;
        self.sampled_rows
            .iter()
            .find(|row| row.source_line_end >= line)
            .map_or(0.0, |row| row.visual_row_start as f32 / total)
            .clamp(0.0, 1.0)
    }

    #[must_use]
    pub fn visual_end_ratio_for_source_line(&self, source_line: usize) -> f32 {
        let total = self.visual_row_count.max(1) as f32;
        let line = source_line.min(self.source_line_count.saturating_sub(1) as usize) as u32;
        self.sampled_rows
            .iter()
            .rev()
            .find(|row| row.source_line_start <= line)
            .map_or(1.0, |row| {
                row.visual_row_end.saturating_add(1) as f32 / total
            })
            .clamp(0.0, 1.0)
    }

    #[must_use]
    pub fn source_line_for_visual_ratio(&self, ratio: f32) -> usize {
        if self.sampled_rows.is_empty() || self.source_line_count == 0 {
            return 0;
        }
        let total = self.visual_row_count.max(1);
        let target = ((total.saturating_sub(1) as f32) * ratio.clamp(0.0, 1.0)).round() as u32;
        let row = self
            .sampled_rows
            .iter()
            .find(|row| row.visual_row_end >= target)
            .unwrap_or_else(|| self.sampled_rows.last().expect("checked non-empty"));
        let visual_span = row
            .visual_row_end
            .saturating_sub(row.visual_row_start)
            .saturating_add(1);
        let source_span = row
            .source_line_end
            .saturating_sub(row.source_line_start)
            .saturating_add(1);
        if visual_span <= 1 || source_span <= 1 {
            return row.source_line_start as usize;
        }
        let local = target
            .saturating_sub(row.visual_row_start)
            .min(visual_span - 1);
        let source_offset =
            ((local as u64) * u64::from(source_span - 1) / u64::from(visual_span - 1)) as u32;
        row.source_line_start.saturating_add(source_offset) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot() -> MinimapSnapshot {
        MinimapSnapshot {
            document_id: DocumentId(1),
            revision: Revision(2),
            source_line_count: 3,
            visual_row_count: 5,
            max_columns: 83,
            sampled_rows: Arc::from([
                MinimapRow {
                    source_line_start: 0,
                    source_line_end: 0,
                    visual_row_start: 0,
                    visual_row_end: 1,
                    cells: Arc::from([]),
                },
                MinimapRow {
                    source_line_start: 1,
                    source_line_end: 1,
                    visual_row_start: 2,
                    visual_row_end: 2,
                    cells: Arc::from([]),
                },
                MinimapRow {
                    source_line_start: 2,
                    source_line_end: 2,
                    visual_row_start: 3,
                    visual_row_end: 4,
                    cells: Arc::from([]),
                },
            ]),
        }
    }

    #[test]
    fn source_and_visual_ratios_are_distinct_for_wrapped_rows() {
        let snapshot = snapshot();
        assert_eq!(snapshot.visual_start_ratio_for_source_line(1), 2.0 / 5.0);
        assert_eq!(snapshot.visual_end_ratio_for_source_line(1), 3.0 / 5.0);
        assert_eq!(snapshot.source_line_for_visual_ratio(0.0), 0);
        assert_eq!(snapshot.source_line_for_visual_ratio(0.5), 1);
        assert_eq!(snapshot.source_line_for_visual_ratio(1.0), 2);
    }
}
