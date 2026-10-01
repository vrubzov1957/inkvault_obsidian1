use crate::theme::{ThemeColorRole, ThemeColorToken};

// Semantic color handles. Their values are resolved from the foreground-owned GlobalTheme at
// render time; first-party UI code keeps stable token names instead of carrying raw RGB literals.
pub const BG_ROOT: ThemeColorToken = ThemeColorToken(ThemeColorRole::Background);
pub const BG_SIDEBAR: ThemeColorToken = ThemeColorToken(ThemeColorRole::SidebarBackground);
pub const BG_RAIL: ThemeColorToken = ThemeColorToken(ThemeColorRole::RailBackground);
pub const BG_TAB: ThemeColorToken = ThemeColorToken(ThemeColorRole::SurfaceBackground);
pub const BG_TAB_BAR: ThemeColorToken = ThemeColorToken(ThemeColorRole::TabBarBackground);
pub const BG_TAB_ACTIVE: ThemeColorToken = ThemeColorToken(ThemeColorRole::TabActiveBackground);
pub const BG_TAB_INACTIVE: ThemeColorToken = ThemeColorToken(ThemeColorRole::TabInactiveBackground);
pub const BG_EDITOR: ThemeColorToken = ThemeColorToken(ThemeColorRole::EditorBackground);
pub const EDITOR_SELECTION_BG: ThemeColorToken =
    ThemeColorToken(ThemeColorRole::EditorSelectionBackground);
pub const BG_SELECTED: ThemeColorToken = ThemeColorToken(ThemeColorRole::ElementSelected);
pub const BG_HOVER: ThemeColorToken = ThemeColorToken(ThemeColorRole::ElementHover);
pub const BG_CODE: ThemeColorToken = ThemeColorToken(ThemeColorRole::CodeBlockBackground);
pub const MINIMAP_CODE_BG: ThemeColorToken =
    ThemeColorToken(ThemeColorRole::MinimapCodeBlockBackground);
pub const SEARCH_MATCH_BG: ThemeColorToken = ThemeColorToken(ThemeColorRole::SearchMatchBackground);
pub const MARKDOWN_HIGHLIGHT_BG: ThemeColorToken =
    ThemeColorToken(ThemeColorRole::MarkdownHighlightBackground);
pub const READ_ALOUD_LINE_BG: ThemeColorToken =
    ThemeColorToken(ThemeColorRole::ReadAloudLineBackground);
pub const BORDER: ThemeColorToken = ThemeColorToken(ThemeColorRole::Border);
pub const SCROLLBAR_THUMB: ThemeColorToken = ThemeColorToken(ThemeColorRole::ScrollbarThumb);
pub const TEXT: ThemeColorToken = ThemeColorToken(ThemeColorRole::Text);
pub const TEXT_CHROME: ThemeColorToken = ThemeColorToken(ThemeColorRole::TextChrome);
pub const TEXT_MUTED: ThemeColorToken = ThemeColorToken(ThemeColorRole::TextMuted);
pub const EDITOR_TEXT: ThemeColorToken = ThemeColorToken(ThemeColorRole::EditorForeground);
pub const ICON: ThemeColorToken = ThemeColorToken(ThemeColorRole::Icon);
pub const ICON_MUTED: ThemeColorToken = ThemeColorToken(ThemeColorRole::IconMuted);
pub const ACCENT: ThemeColorToken = ThemeColorToken(ThemeColorRole::Accent);
pub const LINK: ThemeColorToken = ThemeColorToken(ThemeColorRole::Link);
pub const WARNING: ThemeColorToken = ThemeColorToken(ThemeColorRole::Warning);
pub const ERROR: ThemeColorToken = ThemeColorToken(ThemeColorRole::Error);
pub const SUCCESS: ThemeColorToken = ThemeColorToken(ThemeColorRole::Success);
pub const CODE: ThemeColorToken = ThemeColorToken(ThemeColorRole::MarkdownCode);
pub const MARKDOWN_HEADING: ThemeColorToken = ThemeColorToken(ThemeColorRole::MarkdownHeading);
pub const MARKDOWN_STRONG: ThemeColorToken = ThemeColorToken(ThemeColorRole::MarkdownStrong);
pub const MARKDOWN_EMPHASIS: ThemeColorToken = ThemeColorToken(ThemeColorRole::MarkdownEmphasis);
pub const MARKDOWN_LINK: ThemeColorToken = ThemeColorToken(ThemeColorRole::MarkdownLink);
pub const MARKDOWN_BLOCKQUOTE: ThemeColorToken =
    ThemeColorToken(ThemeColorRole::MarkdownBlockquote);
pub const SYNTAX_COMMENT: ThemeColorToken = ThemeColorToken(ThemeColorRole::SyntaxComment);
pub const SYNTAX_KEYWORD: ThemeColorToken = ThemeColorToken(ThemeColorRole::SyntaxKeyword);
pub const SYNTAX_STRING: ThemeColorToken = ThemeColorToken(ThemeColorRole::SyntaxString);
pub const SYNTAX_NUMBER: ThemeColorToken = ThemeColorToken(ThemeColorRole::SyntaxNumber);

// Default family for new/legacy settings. Users can choose installed families per surface.
pub const UI_FONT_FAMILY: &str = "PT Sans";
