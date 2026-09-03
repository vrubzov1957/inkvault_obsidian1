use crate::ui::shell::{ACCENT, CODE, LINK, TEXT, TEXT_MUTED};
use gpui::Rgba;
use inkvault_core::display_map::TextStyleId;

#[must_use]
pub fn color(style: TextStyleId) -> Rgba {
    match style {
        TextStyleId::Code => CODE,
        TextStyleId::Link => LINK,
        TextStyleId::Dim | TextStyleId::Quote => TEXT_MUTED,
        TextStyleId::Heading1 | TextStyleId::Heading2 | TextStyleId::Heading3 | TextStyleId::Heading => TEXT,
        TextStyleId::Strong | TextStyleId::Emphasis | TextStyleId::Strike | TextStyleId::Body => TEXT,
    }
}

#[must_use]
pub fn font_px(style: TextStyleId) -> f32 {
    match style {
        TextStyleId::Heading1 => 30.0,
        TextStyleId::Heading2 => 25.0,
        TextStyleId::Heading3 | TextStyleId::Heading => 21.0,
        _ => 16.0,
    }
}

#[must_use]
pub fn accent_for_active(raw: bool) -> Rgba { if raw { ACCENT } else { TEXT } }
