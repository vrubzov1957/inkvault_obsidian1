//! Block-formula presentation: one cache key, one raster size, one preview lookup (iteration 102,
//! item 9).
//!
//! The typesetting itself lives on the inline-image worker (see `InlineImageSource::Formula`), so
//! this module never parses LaTeX. It only answers the three questions the row asks every frame:
//! how large to set the formula, which cache entry it is, and what state that entry is in.

use super::*;
use crate::inline_image::{
    InlineImageCache, InlineImageOwner, InlineImageRequest, InlineImageSource, InlineImageState,
    image_state_for_owner,
};
use async_channel::Sender;
use std::cell::RefCell;

/// The scale a formula raster is drawn at.
///
/// The worker rasterizes at [`crate::inline_image::FORMULA_DPI`] (144) for a 96-dpi CSS pixel, so
/// the picture is painted at two thirds of its pixel size. That gives a 16 px editor a 16 px
/// formula with 1.5× the samples, the same trade the inline-image path makes for photos.
pub(super) const FORMULA_DISPLAY_SCALE: f32 = 96.0 / 144.0;

/// The editor's body font size in **device pixels**, at least 1.
///
/// The formula is set in the reader's reading size, not a fixed 12 pt: an editor zoomed to 22 px
/// must not draw a 16 px formula.
#[must_use]
pub(super) fn formula_raster_px(font_px: f32) -> u32 {
    font_px.round().clamp(1.0, 512.0) as u32
}

/// The glyph colour, packed for the worker.
///
/// Taken from the *body* style rather than hard-coded white: a light theme would otherwise draw a
/// white formula on white paper. Alpha is not passed because the raster is a transparent canvas
/// with opaque glyphs; a half-transparent editor colour is an edge case the theme does not produce.
#[must_use]
pub(super) fn formula_color() -> (u8, u8, u8) {
    let color = editor_block::color(inkvault_core::display_map::TextStyleId::Body);
    let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    (channel(color.r), channel(color.g), channel(color.b))
}

/// The cache state for one formula row, dispatching a worker request when the entry is absent.
///
/// The owner is the row's own document/revision/line, so a finished raster splices exactly the row
/// that was waiting — the same contract inline images use.
#[must_use]
pub(super) fn formula_preview(
    latex: &str,
    display: bool,
    font_px: u32,
    cache: &RefCell<InlineImageCache>,
    requests: &Sender<InlineImageRequest>,
    owner: InlineImageOwner,
) -> InlineImageState {
    let (source, key) = InlineImageSource::formula(latex, font_px, display, formula_color());
    image_state_for_owner(cache, requests, key, source, owner)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inline_image::InlineImageKey;

    fn key(latex: &str, font_px: u32, display: bool, color: (u8, u8, u8)) -> InlineImageKey {
        InlineImageSource::formula(latex, font_px, display, color).1
    }

    #[test]
    fn a_formula_key_names_every_input_that_changes_a_pixel() {
        let base = key("x^2", 16, false, (255, 255, 255));
        assert_eq!(base, key("x^2", 16, false, (255, 255, 255)));
        assert_ne!(base, key("x^3", 16, false, (255, 255, 255)));
        assert_ne!(base, key("x^2", 17, false, (255, 255, 255)));
        assert_ne!(base, key("x^2", 16, true, (255, 255, 255)));
        assert_ne!(base, key("x^2", 16, false, (0, 0, 0)));
    }

    #[test]
    fn raster_size_follows_the_editor_and_stays_in_a_sane_range() {
        assert_eq!(formula_raster_px(16.0), 16);
        assert_eq!(formula_raster_px(0.0), 1);
        assert_eq!(formula_raster_px(10_000.0), 512);
    }
}
