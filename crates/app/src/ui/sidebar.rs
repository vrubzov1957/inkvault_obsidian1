// The mode rail's own geometry now lives with the bar that carries it (`STATUS_BAR_HEIGHT`,
// `RAIL_BUTTON_SIZE` and friends in `ui::window`). `RAIL_WIDTH` was the width of the vertical rail
// that used to be the sidebar's first column; with the rail horizontal there is no such width, and
// the sidebar starts at the window's left edge.
pub const TREE_ROW_HEIGHT: f32 = 28.0;
pub const SIDEBAR_TOOLBAR_HEIGHT: f32 = 38.0;

/// Height of one flat-list row in two-line mode: the file name on the first line and a one-line text
/// preview under it.
///
/// Deliberately the same as the sidebar's search-result row (`search_panel::SEARCH_RESULT_HEIGHT`):
/// both are two-line rows in the same sidebar, and the two lists should read alike. A test pins the
/// equality so the pair cannot drift apart one edit at a time.
pub const FLAT_TWO_LINE_ROW_HEIGHT: f32 = 54.0;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::search_panel::SEARCH_RESULT_HEIGHT;

    #[test]
    fn the_two_line_flat_row_matches_the_search_result_row() {
        // Both are the sidebar's two-line row. If one grows, the other must be a deliberate decision
        // rather than an accident of two constants being edited apart.
        assert_eq!(FLAT_TWO_LINE_ROW_HEIGHT, SEARCH_RESULT_HEIGHT);
    }
}
