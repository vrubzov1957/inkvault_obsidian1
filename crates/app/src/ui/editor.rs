/// Maximum readable Markdown width expressed as CSS-like `ch` columns.
///
/// The renderer resolves the configured editor font through GPUI and measures the advance of
/// `0` at the effective editor size. This keeps the readable column stable across font-size and
/// application-zoom changes instead of relying on a fixed pixel cap.
pub const EDITOR_READABLE_COLUMNS: f32 = 83.0;
/// Fallback used only when the platform text system cannot return a `ch` advance.
pub const EDITOR_FALLBACK_CH_EM: f32 = 0.60;
pub const EDITOR_HORIZONTAL_PADDING: f32 = 32.0;
pub const EDITOR_TOP_PADDING: f32 = 36.0;
pub const EDITOR_BOTTOM_PADDING: f32 = 140.0;
pub const EDITOR_BLANK_LINE_HEIGHT: f32 = 20.0;
pub const EDITOR_HIDDEN_LINE_HEIGHT: f32 = 1.0;

#[must_use]
pub fn readable_content_width(ch_advance: f32) -> f32 {
    EDITOR_READABLE_COLUMNS * ch_advance.max(1.0)
}

/// Resolve the document column against the actual editor-list viewport. The list viewport is
/// already downstream of the sidebar and upstream of the minimap sibling, so subtracting only
/// row padding here also accounts for those optional panes without duplicating shell geometry.
#[must_use]
pub fn editor_content_width(
    viewport_width: f32,
    horizontal_padding: f32,
    ui_zoom: f32,
    readable_width: f32,
    limit_width: bool,
) -> f32 {
    let available = (viewport_width - 2.0 * horizontal_padding * ui_zoom).max(1.0);
    if limit_width {
        available.min(readable_width.max(1.0))
    } else {
        available
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_width_can_switch_between_readable_and_available_columns() {
        assert_eq!(editor_content_width(1200.0, 32.0, 1.0, 700.0, true), 700.0);
        assert_eq!(
            editor_content_width(1200.0, 32.0, 1.0, 700.0, false),
            1136.0
        );
        assert_eq!(editor_content_width(500.0, 40.0, 1.0, 700.0, true), 420.0);
    }
}
