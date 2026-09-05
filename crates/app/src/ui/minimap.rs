use crate::{
    minimap::{
        MinimapSnapshot,
        rasterizer::{MinimapPalette, rasterize},
    },
    ui::shell::{ACCENT, BG_TAB, CODE, LINK, TEXT, TEXT_MUTED},
};
use gpui::{RenderImage, Rgba, canvas, fill, prelude::*, px, size};
use std::{cell::RefCell, rc::Rc, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TextureSignature {
    document_id: inkvault_core::DocumentId,
    revision: inkvault_core::Revision,
    width: u32,
    height: u32,
    max_columns: u16,
}

#[derive(Default)]
pub struct MinimapTextureCache {
    signature: Option<TextureSignature>,
    image: Option<Arc<RenderImage>>,
}

/// Paint the projected visual snapshot as one cached image and keep the viewport highlight as a
/// separate cheap overlay. Scrolling therefore never rebuilds the minimap texture; only a document
/// revision, effective readable-column setting, resize, or DPI change does.
pub fn render(
    snapshot: Arc<MinimapSnapshot>,
    viewport_start: f32,
    viewport_end: f32,
    texture_cache: Rc<RefCell<MinimapTextureCache>>,
) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let scale_factor = window.scale_factor().max(1.0);
            let logical_width = f32::from(bounds.size.width).max(1.0);
            let logical_height = f32::from(bounds.size.height).max(1.0);
            let width = (logical_width * scale_factor).ceil().max(1.0) as u32;
            let height = (logical_height * scale_factor).ceil().max(1.0) as u32;
            let signature = TextureSignature {
                document_id: snapshot.document_id,
                revision: snapshot.revision,
                width,
                height,
                max_columns: snapshot.max_columns,
            };

            let image = {
                let mut cache = texture_cache.borrow_mut();
                if cache.signature != Some(signature) || cache.image.is_none() {
                    let bitmap = rasterize(&snapshot, width, height, palette());
                    debug_assert_eq!(bitmap.document_id, snapshot.document_id);
                    debug_assert_eq!(bitmap.revision, snapshot.revision);
                    let Some(buffer) =
                        image::RgbaImage::from_raw(bitmap.width, bitmap.height, bitmap.pixels)
                    else {
                        return;
                    };
                    let image = Arc::new(RenderImage::new(vec![image::Frame::new(buffer)]));
                    if let Some(previous) = cache.image.replace(image.clone()) {
                        let _ = window.drop_image(previous);
                    }
                    cache.signature = Some(signature);
                }
                cache.image.clone()
            };

            if let Some(image) = image {
                let _ = window.paint_image(bounds, Default::default(), image, 0, false);
            }

            // The viewport highlight is intentionally not baked into the cached bitmap. It is
            // document-position geometry, not the editor scrollbar thumb, and can occupy a
            // different y/height from the independent scrollbar at the far right.
            let start = viewport_start.clamp(0.0, 1.0);
            let end = viewport_end.clamp(start, 1.0);
            let top = (start * logical_height).clamp(0.0, logical_height);
            let mut viewport_height = ((end - start) * logical_height).max(2.0);
            if top + viewport_height > logical_height {
                viewport_height = (logical_height - top).max(1.0);
            }
            window.paint_quad(
                fill(
                    gpui::Bounds::new(
                        gpui::Point::new(bounds.origin.x, bounds.origin.y + px(top)),
                        size(bounds.size.width, px(viewport_height)),
                    ),
                    gpui::rgba(0x49515d66),
                )
                .corner_radii(px(3.0)),
            );
        },
    )
    .size_full()
}

fn palette() -> MinimapPalette {
    MinimapPalette {
        background: bgra(BG_TAB),
        text: bgra(TEXT),
        link: bgra(LINK),
        code: bgra(CODE),
        accent: bgra(ACCENT),
        muted: bgra(TEXT_MUTED),
    }
}

fn bgra(color: Rgba) -> [u8; 4] {
    let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    [
        channel(color.b),
        channel(color.g),
        channel(color.r),
        channel(color.a),
    ]
}
