//! Pure helpers moved out of `window.rs` in iteration 68 (plan phase 2).
//!
//! Moved verbatim; `pub(super)` and the `use ui_scale::*;` in `mod.rs` keep every call site
//! unchanged.

use super::*;

/// The factor by which interface text grows for a given interface font size.
///
/// `ui_zoom` is the "make everything bigger" control, and the window's rem size already carries it
/// (`set_rem_size(px(BASE_REM_SIZE * ui_zoom))`), so a length written in `rems(..)` scales with the zoom
/// and with nothing else. Text carries a *second* factor on top of the zoom, and this is it. A box whose
/// width decides where a line of text wraps has to carry that factor too, or raising the interface font
/// size grows the text inside a box that does not grow with it.
pub(super) fn ui_text_scale(ui_font_size: f32) -> f32 {
    (ui_font_size / 13.0).clamp(0.75, 1.7)
}

pub(super) fn scaled_ui_text_px(ui_font_size: f32, base: f32) -> Pixels {
    px(base * ui_text_scale(ui_font_size))
}

pub(super) fn ui_text_px(settings: &AppSettings, base: f32) -> Pixels {
    let scaled = scaled_ui_text_px(settings.ui_font_size, base);
    px(f32::from(scaled) * settings.ui_zoom)
}

/// A length in the same unit as `ui_text_px`: `base` at the interface font size's own scale, times the
/// zoom. Use it for any box that has to grow with the text it holds — in particular a width that decides
/// where a line wraps. A plain `rems(..)` length scales with `ui_zoom` alone, so a dialog built from
/// `rems` lengths and `ui_text_px` text is one object measured in two units: raising the interface font
/// size then grows the text inside a box that stays the same size.
pub(super) fn ui_px(settings: &AppSettings, base: f32) -> Pixels {
    px(base * ui_text_scale(settings.ui_font_size) * settings.ui_zoom)
}
