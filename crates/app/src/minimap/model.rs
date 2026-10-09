use inkvault_core::{DocumentId, Revision};
use std::sync::Arc;

pub const MAX_MINIMAP_ROWS: usize = 4096;
pub const MINIMAP_VISUAL_ROW_PITCH_PX: u32 = 2;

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

/// Row-level editor surfaces that remain visible even where a row has no glyph ink.
/// Every projected row that belongs to a fenced code block keeps the editor's dedicated code
/// surface, including hidden fence-marker rows, so the minimap shows one continuous code region.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MinimapRowBackground {
    #[default]
    Plain,
    Code,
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
    pub background: MinimapRowBackground,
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
    /// Exact per-source-line visual-row prefix map. Entry `n` is the first visual row for source
    /// line `n`; the final sentinel is `visual_row_count`. Raster cells remain globally sampled,
    /// but scroll/viewport mapping does not inherit that sampling error.
    pub source_visual_starts: Arc<[u32]>,
    pub sampled_rows: Arc<[MinimapRow]>,
}

impl MinimapSnapshot {
    #[must_use]
    pub fn visual_start_row_for_source_line(&self, source_line: usize) -> f32 {
        if self.source_visual_starts.len() >= 2 {
            let line = source_line.min(self.source_visual_starts.len().saturating_sub(2));
            return self.source_visual_starts[line] as f32;
        }
        0.0
    }

    #[must_use]
    pub fn visual_end_row_for_source_line(&self, source_line: usize) -> f32 {
        if self.source_visual_starts.len() >= 2 {
            let line = source_line.min(self.source_visual_starts.len().saturating_sub(2));
            return self.source_visual_starts[line + 1] as f32;
        }
        self.visual_row_count.max(1) as f32
    }

    /// Only the minimap's tests and the worker's tests use this now: the painter and the pointer
    /// gestures are driven by `ui::minimap::minimap_scroll_geometry` instead (ADR-0071).
    #[cfg(test)]
    #[must_use]
    pub fn source_line_for_visual_row(&self, visual_row: f32) -> usize {
        if self.source_visual_starts.len() < 2 {
            return 0;
        }
        let target = visual_row
            .clamp(0.0, self.visual_row_count.saturating_sub(1).max(1) as f32)
            .floor() as u32;
        self.source_visual_starts
            .partition_point(|start| *start <= target)
            .saturating_sub(1)
            .min(self.source_visual_starts.len().saturating_sub(2))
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
            source_visual_starts: Arc::from([0, 2, 3, 5]),
            sampled_rows: Arc::from([
                MinimapRow {
                    source_line_start: 0,
                    source_line_end: 0,
                    visual_row_start: 0,
                    visual_row_end: 1,
                    background: MinimapRowBackground::Plain,
                    cells: Arc::from([]),
                },
                MinimapRow {
                    source_line_start: 1,
                    source_line_end: 1,
                    visual_row_start: 2,
                    visual_row_end: 2,
                    background: MinimapRowBackground::Plain,
                    cells: Arc::from([]),
                },
                MinimapRow {
                    source_line_start: 2,
                    source_line_end: 2,
                    visual_row_start: 3,
                    visual_row_end: 4,
                    background: MinimapRowBackground::Plain,
                    cells: Arc::from([]),
                },
            ]),
        }
    }

    #[test]
    fn source_and_visual_ratios_are_distinct_for_wrapped_rows() {
        let snapshot = snapshot();
        assert_eq!(snapshot.visual_start_row_for_source_line(1), 2.0);
        assert_eq!(snapshot.visual_end_row_for_source_line(1), 3.0);
        assert_eq!(snapshot.source_line_for_visual_row(0.0), 0);
        assert_eq!(snapshot.source_line_for_visual_row(2.5), 1);
        assert_eq!(snapshot.source_line_for_visual_row(4.0), 2);
        assert_eq!(snapshot.visual_start_row_for_source_line(2), 3.0);
        assert_eq!(snapshot.visual_end_row_for_source_line(2), 5.0);
    }
}
