pub mod builder;
pub mod cache;
pub mod hit_test;
pub mod model;
pub mod table;

pub use crate::markdown::is_thematic_break;
pub use builder::{
    build_display_map, build_display_map_with_cursor, build_display_map_with_source_mode,
    build_plain_display_map, build_reading_display_map, inline_reveal_spans_at,
};
pub use hit_test::{
    cell_visible_byte_to_source, clamp_source_to_span, visible_byte_to_source,
    visible_byte_to_source_in_span,
};
pub use model::{
    CodeBlockPart, DisplayMap, EmbeddedImageContentKey, LIST_BULLET_LABEL,
    LIST_BULLET_SUBSTITUTION, MarkdownTableAlignment, MarkdownTableCell, MarkdownTableColumn,
    MarkdownTableColumns, MarkdownTableMetricPart, MarkdownTableRow, MarkdownTableRowKind,
    TextStyleId, VisualBlock, VisualFormula, VisualRun, image_content_key,
};
pub use table::{display_width_proxy, distribute_table_column_widths, longest_unbreakable_token};
