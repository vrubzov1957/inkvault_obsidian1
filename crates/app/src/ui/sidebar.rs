// The mode rail's own geometry now lives with the bar that carries it (`STATUS_BAR_HEIGHT`,
// `RAIL_BUTTON_SIZE` and friends in `ui::window`). `RAIL_WIDTH` was the width of the vertical rail
// that used to be the sidebar's first column; with the rail horizontal there is no such width, and
// the sidebar starts at the window's left edge.
pub const TREE_ROW_HEIGHT: f32 = 28.0;
pub const SIDEBAR_TOOLBAR_HEIGHT: f32 = 38.0;
