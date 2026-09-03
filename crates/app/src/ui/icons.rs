use gpui::{Rgba, Svg, prelude::*, px, svg};

pub const SEARCH: &str = "icons/search.svg";
pub const FOLDER: &str = "icons/folder.svg";
pub const CHEVRON_RIGHT: &str = "icons/chevron-right.svg";
pub const CHEVRON_DOWN: &str = "icons/chevron-down.svg";
pub const EDIT: &str = "icons/edit.svg";
pub const FOLDER_PLUS: &str = "icons/folder-plus.svg";
pub const SORT: &str = "icons/sort.svg";
pub const PANEL_LEFT: &str = "icons/panel-left.svg";
pub const BOOKMARK: &str = "icons/bookmark.svg";
pub const MORE: &str = "icons/more.svg";
pub const CLOSE: &str = "icons/x.svg";
pub const PLUS: &str = "icons/plus.svg";
pub const BOOK_OPEN: &str = "icons/book-open.svg";
pub const ARROW_LEFT: &str = "icons/arrow-left.svg";
pub const ARROW_RIGHT: &str = "icons/arrow-right.svg";
pub const COLLAPSE: &str = "icons/collapse.svg";

#[must_use]
pub fn icon(path: &'static str, size: f32, color: Rgba) -> Svg {
    svg().size(px(size)).path(path).text_color(color)
}
