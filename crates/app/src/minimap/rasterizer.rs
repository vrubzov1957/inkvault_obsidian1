use super::model::{MinimapRow, MinimapSegmentKind, MinimapSnapshot};
use inkvault_core::{DocumentId, Revision};

/// Colors are stored in BGRA byte order because GPUI 0.2.2's `RenderImage` contract consumes
/// cached image bytes in BGRA format.
#[derive(Clone, Copy, Debug)]
pub struct MinimapPalette {
    pub background: [u8; 4],
    pub text: [u8; 4],
    pub heading: [u8; 4],
    pub list: [u8; 4],
    pub code: [u8; 4],
    pub accent: [u8; 4],
}

#[derive(Clone, Debug)]
pub struct MinimapBitmap {
    pub document_id: DocumentId,
    pub revision: Revision,
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

#[must_use]
pub fn rasterize(
    snapshot: &MinimapSnapshot,
    width: u32,
    height: u32,
    palette: MinimapPalette,
) -> MinimapBitmap {
    let width = width.max(1);
    let height = height.max(1);
    let pixel_count = usize::try_from(width)
        .ok()
        .and_then(|width| {
            usize::try_from(height)
                .ok()
                .map(|height| width.saturating_mul(height))
        })
        .unwrap_or(0);
    let mut pixels = Vec::with_capacity(pixel_count.saturating_mul(4));
    for _ in 0..pixel_count {
        pixels.extend_from_slice(&palette.background);
    }

    let total_lines = snapshot.source_line_count.max(1) as f32;
    let mut selected_rows = vec![None::<(usize, u32)>; height as usize];
    for (row_index, row) in snapshot.sampled_rows.iter().enumerate() {
        let line_mid = (row.source_line_start as f32 + row.source_line_end as f32) * 0.5;
        let y = ((line_mid / total_lines) * height as f32).floor() as usize;
        let y = y.min(height.saturating_sub(1) as usize);
        let score = row_visual_score(row);
        match selected_rows[y] {
            Some((_, previous_score)) if previous_score >= score => {}
            _ => selected_rows[y] = Some((row_index, score)),
        }
    }

    let columns = u32::from(snapshot.max_columns.max(1));
    for (y, selected) in selected_rows.into_iter().enumerate() {
        let Some((row_index, _)) = selected else {
            continue;
        };
        let row = &snapshot.sampled_rows[row_index];
        for segment in row.segments.iter() {
            let start = u32::from(segment.start_column).min(columns);
            let end = u32::from(segment.end_column)
                .min(columns)
                .max(start.saturating_add(1));
            let x0 = ((start as f32 / columns as f32) * width as f32).floor() as u32;
            let x1 = ((end as f32 / columns as f32) * width as f32).ceil() as u32;
            let x0 = x0.min(width.saturating_sub(1));
            let x1 = x1.clamp(x0.saturating_add(1), width);
            let color = palette.color(segment.kind);
            for x in x0..x1 {
                let offset = (y * width as usize + x as usize) * 4;
                pixels[offset..offset + 4].copy_from_slice(&color);
            }
        }
    }

    MinimapBitmap {
        document_id: snapshot.document_id,
        revision: snapshot.revision,
        width,
        height,
        pixels,
    }
}

impl MinimapPalette {
    fn color(self, kind: MinimapSegmentKind) -> [u8; 4] {
        match kind {
            MinimapSegmentKind::Text => self.text,
            MinimapSegmentKind::Heading => self.heading,
            MinimapSegmentKind::List => self.list,
            MinimapSegmentKind::Code => self.code,
            MinimapSegmentKind::Accent => self.accent,
        }
    }
}

fn row_visual_score(row: &MinimapRow) -> u32 {
    row.segments.iter().fold(0_u32, |score, segment| {
        let width = u32::from(segment.end_column.saturating_sub(segment.start_column));
        score
            .saturating_add(width)
            .saturating_add(kind_priority(segment.kind) * 16)
            .saturating_add(4)
    })
}

fn kind_priority(kind: MinimapSegmentKind) -> u32 {
    match kind {
        MinimapSegmentKind::Text => 1,
        MinimapSegmentKind::Accent => 2,
        MinimapSegmentKind::List => 3,
        MinimapSegmentKind::Heading | MinimapSegmentKind::Code => 4,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::minimap::worker::build_snapshot;

    fn palette() -> MinimapPalette {
        MinimapPalette {
            background: [1, 2, 3, 255],
            text: [10, 11, 12, 255],
            heading: [20, 21, 22, 255],
            list: [30, 31, 32, 255],
            code: [40, 41, 42, 255],
            accent: [50, 51, 52, 255],
        }
    }

    #[test]
    fn raster_buffer_has_fixed_bgra_size() {
        let snapshot = build_snapshot(DocumentId(1), Revision(2), "alpha beta", 96);
        let bitmap = rasterize(&snapshot, 90, 100, palette());
        assert_eq!(bitmap.pixels.len(), 90 * 100 * 4);
        assert_eq!(bitmap.document_id, DocumentId(1));
        assert_eq!(bitmap.revision, Revision(2));
    }

    #[test]
    fn whitespace_gaps_remain_background_pixels() {
        let snapshot = build_snapshot(DocumentId(1), Revision(2), "alpha          beta", 48);
        let bitmap = rasterize(&snapshot, 96, 1, palette());
        let background = palette().background;
        let background_pixels = bitmap
            .pixels
            .chunks_exact(4)
            .filter(|pixel| *pixel == background)
            .count();
        assert!(background_pixels > 0);
        assert!(background_pixels < 96);
    }
}
