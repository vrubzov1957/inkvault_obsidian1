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
/// Free space below the last block, so the final line can be lifted off the bottom edge.
///
/// It was 140 px (iteration 80, item 9). That is roughly six body rows, and because the padding is
/// *content* it is part of the scroll extent: at a typical window height the thumb reached the end
/// of its track while the last line was still a sixth of a screen away, which reads as a scrollbar
/// that does not match the document and skews every position the minimap derives from the same
/// units (`minimap_bottom_padding_units`).
///
/// The value is the smallest one that still does the job: the top padding plus one body row, so the
/// caret on the last line sits about 56 px clear of the bottom edge -- a comfortable typing margin
/// and one quarter of what it was. Smaller than that and the last line hugs the edge; larger and
/// the thumb lies again.
pub const EDITOR_BOTTOM_PADDING: f32 = 56.0;
pub const EDITOR_BLANK_LINE_HEIGHT: f32 = 20.0;
pub const EDITOR_HIDDEN_LINE_HEIGHT: f32 = 1.0;

#[must_use]
pub fn readable_content_width(ch_advance: f32) -> f32 {
    EDITOR_READABLE_COLUMNS * ch_advance.max(1.0)
}
