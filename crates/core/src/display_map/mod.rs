pub mod builder;
pub mod cache;
pub mod hit_test;
pub mod model;

pub use builder::{
    build_display_map, build_display_map_with_cursor, build_display_map_with_source_mode,
    build_plain_display_map, build_reading_display_map, inline_reveal_spans_at,
};
pub use hit_test::visible_byte_to_source;
pub use model::{
    CodeBlockPart, DisplayMap, EmbeddedImageContentKey, MarkdownTableAlignment, MarkdownTableCell,
    MarkdownTableRow, MarkdownTableRowKind, TextStyleId, VisualBlock, VisualRun,
};
