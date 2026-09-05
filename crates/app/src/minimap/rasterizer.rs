use super::model::{MinimapInkKind, MinimapSnapshot};
use inkvault_core::{DocumentId, Revision};

/// One editor visual row occupies two device pixels while the whole projected document fits.
/// This is also the base height of the tiny character pattern (upper/lower sample), close to the
/// scale-1 model used by VS Code's precomputed minimap character renderer.
const MINIMAP_VISUAL_ROW_PITCH_PX: u32 = 2;

/// Colors are stored in BGRA byte order because GPUI 0.2.2's `RenderImage` contract consumes
/// cached image bytes in BGRA format.
#[derive(Clone, Copy, Debug)]
pub struct MinimapPalette {
    pub background: [u8; 4],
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

    let total_rows = snapshot.visual_row_count.max(1);
    let packed_height = total_rows.saturating_mul(MINIMAP_VISUAL_ROW_PITCH_PX);
    let compressed = packed_height > height;
    let mut selected_rows = vec![None::<(usize, f32)>; height as usize];
    for (row_index, row) in snapshot.sampled_rows.iter().enumerate() {
        let (y, distance) = if compressed {
            let row_mid = (row.visual_row_start as f32 + row.visual_row_end as f32) * 0.5;
            let mapped = (row_mid / total_rows as f32) * height as f32;
            let y = mapped.floor().min(height.saturating_sub(1) as f32) as usize;
            let distance = (mapped - (y as f32 + 0.5)).abs();
            (y, distance)
        } else {
            let y = row
                .visual_row_start
                .saturating_mul(MINIMAP_VISUAL_ROW_PITCH_PX)
                .min(height.saturating_sub(1)) as usize;
            (y, 0.0)
        };
        match selected_rows[y] {
            Some((_, previous_distance)) if previous_distance <= distance => {}
            _ => selected_rows[y] = Some((row_index, distance)),
        }
    }

    let columns = u32::from(snapshot.max_columns.max(1));
    for (y, selected) in selected_rows.into_iter().enumerate() {
        let Some((row_index, _)) = selected else {
            continue;
        };
        let row = &snapshot.sampled_rows[row_index];
        for cell in row.cells.iter() {
            let column = u32::from(cell.column).min(columns.saturating_sub(1));
            let x0 = ((column as f32 / columns as f32) * width as f32).floor() as u32;
            let x1 =
                (((column.saturating_add(1)) as f32 / columns as f32) * width as f32).ceil() as u32;
            let x0 = x0.min(width.saturating_sub(1));
            let x1 = x1.clamp(x0.saturating_add(1), width);
            let color = palette.color(cell.kind);

            if compressed {
                if cell.pattern != 0 {
                    paint_horizontal(&mut pixels, width, height, y as u32, x0, x1, color);
                }
            } else {
                if cell.pattern & 0b01 != 0 {
                    paint_horizontal(&mut pixels, width, height, y as u32, x0, x1, color);
                }
                if cell.pattern & 0b10 != 0 {
                    let lower_y = (y as u32).saturating_add(1);
                    paint_horizontal(&mut pixels, width, height, lower_y, x0, x1, color);
                }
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
    use super::*;
    use crate::minimap::worker::build_snapshot;

    fn palette() -> MinimapPalette {
        MinimapPalette {
            background: [1, 2, 3, 255],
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
        let bitmap = rasterize(&snapshot, 90, 100, palette());
        assert_eq!(bitmap.pixels.len(), 90 * 100 * 4);
        assert_eq!(bitmap.document_id, DocumentId(1));
        assert_eq!(bitmap.revision, Revision(2));
    }

    #[test]
    fn whitespace_gaps_remain_background_pixels() {
        let snapshot = build_snapshot(DocumentId(1), Revision(2), "alpha          beta", 48);
        let bitmap = rasterize(&snapshot, 96, 2, palette());
        let background = palette().background;
        let background_pixels = bitmap
            .pixels
            .chunks_exact(4)
            .filter(|pixel| *pixel == background)
            .count();
        assert!(background_pixels > 0);
        assert!(background_pixels < 96 * 2);
    }

    #[test]
    fn short_documents_pack_visual_rows_at_the_top_without_vertical_stretch() {
        let snapshot = build_snapshot(DocumentId(1), Revision(2), "one\ntwo\nthree\nfour", 48);
        let bitmap = rasterize(&snapshot, 48, 40, palette());
        let background = palette().background;
        let row_has_ink = |y: usize| {
            bitmap.pixels[y * 48 * 4..(y + 1) * 48 * 4]
                .chunks_exact(4)
                .any(|pixel| pixel != background)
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
        let bitmap = rasterize(&snapshot, 83, 12, palette());
        let background = palette().background;
        let row_has_ink = |y: usize| {
            bitmap.pixels[y * 83 * 4..(y + 1) * 83 * 4]
                .chunks_exact(4)
                .any(|pixel| pixel != background)
        };
        assert!(row_has_ink(0) || row_has_ink(1));
        assert!(row_has_ink(2) || row_has_ink(3));
    }

    #[test]
    fn tall_documents_use_the_full_bitmap_height_when_compressed() {
        let source = (0..200)
            .map(|index| format!("line {index}"))
            .collect::<Vec<_>>()
            .join("\n");
        let snapshot = build_snapshot(DocumentId(1), Revision(2), &source, 48);
        let bitmap = rasterize(&snapshot, 48, 40, palette());
        let background = palette().background;
        let bottom_region_has_ink = bitmap.pixels[38 * 48 * 4..40 * 48 * 4]
            .chunks_exact(4)
            .any(|pixel| pixel != background);
        assert!(bottom_region_has_ink);
    }
}
