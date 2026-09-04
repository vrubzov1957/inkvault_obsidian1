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
