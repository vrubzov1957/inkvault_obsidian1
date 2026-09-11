use super::model::{
    MAX_MINIMAP_ROWS, MINIMAP_VISUAL_ROW_PITCH_PX, MinimapInkKind, MinimapRow,
    MinimapRowBackground, MinimapSnapshot,
};
use inkvault_core::{DocumentId, Revision};

/// Colors are stored in BGRA byte order because GPUI 0.2.2's `RenderImage` contract consumes
/// cached image bytes in BGRA format.
#[derive(Clone, Copy, Debug)]
pub struct MinimapPalette {
    pub background: [u8; 4],
    pub code_background: [u8; 4],
    pub text: [u8; 4],
    pub link: [u8; 4],
    pub code: [u8; 4],
    pub accent: [u8; 4],
    pub muted: [u8; 4],
}

#[derive(Clone, Debug)]
pub struct MinimapBitmap {
    pub document_id: DocumentId,
    pub revision: Revision,
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

#[derive(Clone, Copy)]
struct RasterGeometry {
    columns: u32,
    text_x0: u32,
    text_x1: u32,
    text_width: u32,
}

impl RasterGeometry {
    fn new(width: u32, max_columns: u16) -> Self {
        let columns = u32::from(max_columns.max(1));
        let text_gutter = if width >= 24 { (width / 8).max(2) } else { 1 };
        let text_x0 = text_gutter.min(width.saturating_sub(1));
        let text_x1 = width
            .saturating_sub(text_gutter)
            .max(text_x0.saturating_add(1));
        let text_width = text_x1.saturating_sub(text_x0).max(1);
        Self {
            columns,
            text_x0,
            text_x1,
            text_width,
        }
    }
}

/// Build one compact content atlas for the whole accepted minimap snapshot.
///
/// `MinimapSnapshot::sampled_rows` is already bounded to `MAX_MINIMAP_ROWS` and ordered by visual
/// bucket. Storing those samples consecutively means a huge document still needs at most an
/// 8192-device-pixel-high texture (4096 samples * 2 pixels). The UI stretches that retained atlas
/// back over the document's virtual fixed-pitch height, so scroll position never becomes part of
/// the raster cache key.
#[must_use]
pub fn rasterize_sampled_atlas(
    snapshot: &MinimapSnapshot,
    width: u32,
    palette: MinimapPalette,
) -> MinimapBitmap {
    let width = width.max(1);
    let row_count = snapshot.sampled_rows.len().clamp(1, MAX_MINIMAP_ROWS);
    let height = (row_count as u32)
        .saturating_mul(MINIMAP_VISUAL_ROW_PITCH_PX)
        .max(1);
    let mut pixels = background_pixels(width, height, palette.background);
    let geometry = RasterGeometry::new(width, snapshot.max_columns);

    for (index, row) in snapshot.sampled_rows.iter().take(row_count).enumerate() {
        let y = (index as u32).saturating_mul(MINIMAP_VISUAL_ROW_PITCH_PX);
        paint_minimap_row(&mut pixels, width, height, y, row, geometry, palette);
    }

    MinimapBitmap {
        document_id: snapshot.document_id,
        revision: snapshot.revision,
        width,
        height,
        pixels,
    }
}

/// Rasterize a requested visual-row window. This remains useful for focused raster tests and for
/// any future bounded export path, but the interactive minimap no longer calls it while scrolling.
#[cfg(test)]
#[must_use]
fn rasterize(
    snapshot: &MinimapSnapshot,
    width: u32,
    height: u32,
    palette: MinimapPalette,
    window_start_visual_row: u32,
) -> MinimapBitmap {
    let width = width.max(1);
    let height = height.max(1);
    let mut pixels = background_pixels(width, height, palette.background);

    let visible_rows =
        height.saturating_add(MINIMAP_VISUAL_ROW_PITCH_PX - 1) / MINIMAP_VISUAL_ROW_PITCH_PX;
    let window_end = window_start_visual_row.saturating_add(visible_rows.max(1));
    let mut selected_rows = vec![None::<usize>; height as usize];
    // `sampled_rows` is ordered by visual-row start. A bounded window can select its intersecting
    // geometric samples without rescanning the whole (up to 4096-row) snapshot.
    let first_row = snapshot
        .sampled_rows
        .partition_point(|row| row.visual_row_end < window_start_visual_row);
    let end_row = snapshot
        .sampled_rows
        .partition_point(|row| row.visual_row_start < window_end);
    for (relative_index, row) in snapshot.sampled_rows[first_row..end_row].iter().enumerate() {
        let row_index = first_row + relative_index;
        let representative = row
            .visual_row_start
            .max(window_start_visual_row)
            .min(window_end.saturating_sub(1));
        let y = representative
            .saturating_sub(window_start_visual_row)
            .saturating_mul(MINIMAP_VISUAL_ROW_PITCH_PX)
            .min(height.saturating_sub(1)) as usize;
        selected_rows[y] = Some(row_index);
    }

    let geometry = RasterGeometry::new(width, snapshot.max_columns);
    for (y, selected) in selected_rows.into_iter().enumerate() {
        let Some(row_index) = selected else {
            continue;
        };
        paint_minimap_row(
            &mut pixels,
            width,
            height,
            y as u32,
            &snapshot.sampled_rows[row_index],
            geometry,
            palette,
        );
    }

    MinimapBitmap {
        document_id: snapshot.document_id,
        revision: snapshot.revision,
        width,
        height,
        pixels,
    }
}

fn background_pixels(width: u32, height: u32, background: [u8; 4]) -> Vec<u8> {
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
        pixels.extend_from_slice(&background);
    }
    pixels
}

fn paint_minimap_row(
    pixels: &mut [u8],
    width: u32,
    height: u32,
    y: u32,
    row: &MinimapRow,
    geometry: RasterGeometry,
    palette: MinimapPalette,
) {
    if y >= height {
        return;
    }
    if row.background == MinimapRowBackground::Code {
        let lower_y = y.saturating_add(1);
        // Keep a narrow editor-background gutter so a fenced block reads as a nested gray
        // rectangle instead of making the whole minimap row look like a different panel theme.
        let inset = if width >= 8 { (width / 32).max(1) } else { 0 };
        let code_x0 = inset.min(width.saturating_sub(1));
        let code_x1 = width.saturating_sub(inset).max(code_x0.saturating_add(1));
        paint_horizontal(
            pixels,
            width,
            height,
            y,
            code_x0,
            code_x1,
            palette.code_background,
        );
        paint_horizontal(
            pixels,
            width,
            height,
            lower_y,
            code_x0,
            code_x1,
            palette.code_background,
        );
    }

    for cell in row.cells.iter() {
        let column = u32::from(cell.column).min(geometry.columns.saturating_sub(1));
        // The editor's readable column does not occupy the whole content surface. Keep the same
        // visual proportion in the overview instead of stretching 83 columns edge-to-edge.
        let x0 = geometry.text_x0
            + ((column as f32 / geometry.columns as f32) * geometry.text_width as f32).floor()
                as u32;
        let x1 = geometry.text_x0
            + (((column.saturating_add(1)) as f32 / geometry.columns as f32)
                * geometry.text_width as f32)
                .ceil() as u32;
        let x0 = x0.min(geometry.text_x1.saturating_sub(1));
        let x1 = x1.clamp(x0.saturating_add(1), geometry.text_x1);
        let color = palette.color(cell.kind);

        if cell.pattern & 0b01 != 0 {
            paint_horizontal(pixels, width, height, y, x0, x1, color);
        }
        if cell.pattern & 0b10 != 0 {
            paint_horizontal(pixels, width, height, y.saturating_add(1), x0, x1, color);
        }
    }
}

fn paint_horizontal(
    pixels: &mut [u8],
    width: u32,
    height: u32,
    y: u32,
    x0: u32,
    x1: u32,
    color: [u8; 4],
) {
    if y >= height {
        return;
    }
    for x in x0.min(width)..x1.min(width) {
        let offset = (y as usize * width as usize + x as usize) * 4;
        if let Some(pixel) = pixels.get_mut(offset..offset.saturating_add(4)) {
            pixel.copy_from_slice(&color);
        }
    }
}

impl MinimapPalette {
    fn color(self, kind: MinimapInkKind) -> [u8; 4] {
        match kind {
            MinimapInkKind::Text => self.text,
            MinimapInkKind::Link => self.link,
            MinimapInkKind::Code => self.code,
            MinimapInkKind::Accent => self.accent,
            MinimapInkKind::Muted => self.muted,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::minimap::worker::build_snapshot;

    fn palette() -> MinimapPalette {
        MinimapPalette {
            background: [1, 2, 3, 255],
            code_background: [6, 7, 8, 255],
            text: [10, 11, 12, 255],
            link: [20, 21, 22, 255],
            code: [30, 31, 32, 255],
            accent: [40, 41, 42, 255],
            muted: [50, 51, 52, 255],
        }
    }

    #[test]
    fn raster_buffer_has_fixed_bgra_size() {
        let snapshot = build_snapshot(DocumentId(1), Revision(2), "alpha beta", 83);
        let bitmap = rasterize(&snapshot, 90, 100, palette(), 0);
        assert_eq!(bitmap.pixels.len(), 90 * 100 * 4);
        assert_eq!(bitmap.document_id, DocumentId(1));
        assert_eq!(bitmap.revision, Revision(2));
    }

    #[test]
    fn whitespace_gaps_remain_background_pixels() {
        let snapshot = build_snapshot(DocumentId(1), Revision(2), "alpha          beta", 48);
        let bitmap = rasterize(&snapshot, 96, 2, palette(), 0);
        let background = palette().background;
        let background_pixels = bitmap
            .pixels
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|pixel| **pixel == background)
            .count();
        assert!(background_pixels > 0);
        assert!(background_pixels < 96 * 2);
    }

    #[test]
    fn short_documents_pack_visual_rows_at_the_top_without_vertical_stretch() {
        let snapshot = build_snapshot(DocumentId(1), Revision(2), "one\ntwo\nthree\nfour", 48);
        let bitmap = rasterize(&snapshot, 48, 40, palette(), 0);
        let background = palette().background;
        let row_has_ink = |y: usize| {
            bitmap.pixels[y * 48 * 4..(y + 1) * 48 * 4]
                .as_chunks::<4>()
                .0
                .iter()
                .any(|pixel| *pixel != background)
        };
        assert!(row_has_ink(0) || row_has_ink(1));
        assert!(row_has_ink(2) || row_has_ink(3));
        assert!(row_has_ink(4) || row_has_ink(5));
        assert!(row_has_ink(6) || row_has_ink(7));
        assert!(!row_has_ink(39));
    }

    #[test]
    fn wrapped_single_source_line_occupies_multiple_minimap_rows() {
        let source = format!("{} {}", "a".repeat(70), "b".repeat(30));
        let snapshot = build_snapshot(DocumentId(1), Revision(2), &source, 83);
        assert_eq!(snapshot.source_line_count, 1);
        assert_eq!(snapshot.visual_row_count, 2);
        let bitmap = rasterize(&snapshot, 83, 12, palette(), 0);
        let background = palette().background;
        let row_has_ink = |y: usize| {
            bitmap.pixels[y * 83 * 4..(y + 1) * 83 * 4]
                .as_chunks::<4>()
                .0
                .iter()
                .any(|pixel| *pixel != background)
        };
        assert!(row_has_ink(0) || row_has_ink(1));
        assert!(row_has_ink(2) || row_has_ink(3));
    }

    #[test]
    fn text_texture_keeps_readable_column_gutters_instead_of_stretching_edge_to_edge() {
        let snapshot = build_snapshot(DocumentId(1), Revision(2), &"x".repeat(83), 83);
        let bitmap = rasterize(&snapshot, 48, 2, palette(), 0);
        let background = palette().background;
        let pixel = |x: usize, y: usize| -> [u8; 4] {
            let offset = (y * 48 + x) * 4;
            bitmap.pixels[offset..offset + 4].try_into().unwrap()
        };
        assert_eq!(pixel(0, 0), background);
        assert_eq!(pixel(47, 0), background);
        assert!(
            (4..44).any(|x| pixel(x, 0) != background || pixel(x, 1) != background),
            "text should still paint inside the gutters"
        );
    }

    #[test]
    fn fenced_code_rows_keep_continuous_code_surface_background() {
        let snapshot = build_snapshot(
            DocumentId(1),
            Revision(2),
            "```rust\nlet value = 1;\n```",
            83,
        );
        let bitmap = rasterize(&snapshot, 83, 6, palette(), 0);
        let pixel = |x: usize, y: usize| -> [u8; 4] {
            let offset = (y * 83 + x) * 4;
            bitmap.pixels[offset..offset + 4].try_into().unwrap()
        };
        let inside = 4;
        assert_eq!(pixel(inside, 0), palette().code_background);
        assert_eq!(pixel(inside, 1), palette().code_background);
        assert_eq!(pixel(inside, 2), palette().code_background);
        assert_eq!(pixel(inside, 3), palette().code_background);
        assert_eq!(pixel(inside, 4), palette().code_background);
        assert_eq!(pixel(inside, 5), palette().code_background);
        assert_eq!(pixel(0, 0), palette().background);
        assert_eq!(pixel(82, 5), palette().background);
    }

    #[test]
    fn sampled_atlas_keeps_late_geometric_samples_without_virtual_height_allocation() {
        let snapshot = MinimapSnapshot {
            document_id: DocumentId(1),
            revision: Revision(2),
            source_line_count: 2,
            visual_row_count: 50_000,
            max_columns: 48,
            source_visual_starts: Arc::from([0, 25_000, 50_000]),
            sampled_rows: Arc::from([
                MinimapRow {
                    source_line_start: 0,
                    source_line_end: 0,
                    visual_row_start: 0,
                    visual_row_end: 24_999,
                    background: MinimapRowBackground::Plain,
                    cells: Arc::from([]),
                },
                MinimapRow {
                    source_line_start: 1,
                    source_line_end: 1,
                    visual_row_start: 25_000,
                    visual_row_end: 49_999,
                    background: MinimapRowBackground::Code,
                    cells: Arc::from([]),
                },
            ]),
        };
        let bitmap = rasterize_sampled_atlas(&snapshot, 16, palette());
        assert_eq!(
            bitmap.height, 4,
            "atlas height follows bounded samples, not 50k virtual rows"
        );
        let pixel = |x: usize, y: usize| -> [u8; 4] {
            let offset = (y * 16 + x) * 4;
            bitmap.pixels[offset..offset + 4].try_into().unwrap()
        };
        assert_eq!(pixel(2, 0), palette().background);
        assert_eq!(pixel(2, 2), palette().code_background);
        assert_eq!(pixel(2, 3), palette().code_background);
    }

    #[test]
    fn tall_documents_render_the_requested_visual_window_without_compression() {
        let source = (0..200)
            .map(|index| format!("line {index}"))
            .collect::<Vec<_>>()
            .join("\n");
        let snapshot = build_snapshot(DocumentId(1), Revision(2), &source, 48);
        let bitmap = rasterize(&snapshot, 48, 40, palette(), 180);
        let background = palette().background;
        let any_ink = bitmap
            .pixels
            .as_chunks::<4>()
            .0
            .iter()
            .any(|pixel| *pixel != background);
        assert!(any_ink);
    }
}
