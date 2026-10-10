use crate::theme::{ThemeColorRole, ThemeColorToken};
use gpui::{Hsla, Rgba};

/// The violet the shell draws whenever it means "this is not going to change": `#8250DF`, the light
/// palette's emphasis violet.
///
/// One literal for the hue, because the shell now says that in two places that are **not** the same
/// state: the top bar wears it as a wash while read-only mode is on, and a locked tab's padlock is
/// drawn in it. Those are independent facts — a tab can be locked with read-only off, and read-only
/// can be on with nothing locked — so neither may borrow the other's colour and neither may be
/// gated on the other's flag. What they share is the hue, and this is where it lives.
///
/// Deliberately a fixed colour rather than a theme role. The whole point is that it is the *same*
/// unmistakable signal in every theme, so it must not be a surface a theme can repaint.
pub const LOCKED_VIOLET: Rgba = Rgba {
    r: 130.0 / 255.0,
    g: 80.0 / 255.0,
    b: 223.0 / 255.0,
    a: 1.0,
};

/// The wash the top bar takes while read-only mode is on.
///
/// The violet at 16 %, composited over the bar's own background with `Rgba::blend`, which leaves the
/// theme's surface visible underneath and keeps the cast consistent when a theme changes. It reads as
/// a purple cast over both a dark and a light bar without disturbing the glyphs or the icons drawn on
/// top of it.
pub const READ_ONLY_TOPBAR_TINT: Rgba = Rgba {
    a: 0.16,
    ..LOCKED_VIOLET
};

/// The colour a locked tab's padlock is drawn in: the violet at full strength.
///
/// The padlock is a glyph over a surface, not a surface, so it cannot take the bar's wash — 16 % over
/// a 12 px icon would be a muddy grey with a hint of purple. It says only one thing ("this tab is
/// locked"), so it carries the hue alone and nothing about the tab's ground changes. Read-only mode
/// is a different statement about a different thing and is the top bar's to make.
#[must_use]
pub fn locked_icon_color() -> Hsla {
    Hsla::from(LOCKED_VIOLET)
}

/// The surface `token` resolves to for the top bar, tinted while `read_only` is on.
///
/// One helper rather than three inline blends so the bar's three grounds (the left chrome, the
/// control strip and the bar itself) cannot drift apart: they may resolve to different tokens, but
/// they must take the *same* read-only treatment or the tint reads as a seam.
#[must_use]
pub fn topbar_surface(token: ThemeColorToken, read_only: bool) -> Hsla {
    let base = token.rgba();
    Hsla::from(if read_only {
        base.blend(READ_ONLY_TOPBAR_TINT)
    } else {
        base
    })
}

// Semantic color handles. Their values are resolved from the foreground-owned GlobalTheme at
// render time; first-party UI code keeps stable token names instead of carrying raw RGB literals.
pub const BG_ROOT: ThemeColorToken = ThemeColorToken(ThemeColorRole::Background);
pub const BG_SIDEBAR: ThemeColorToken = ThemeColorToken(ThemeColorRole::SidebarBackground);
// There is deliberately no `BG_RAIL` here. The mode rail was a vertical column with a ground of its
// own, and it is now a strip inside the bottom bar; giving it its own token was what let the strip
// paint a second colour over the bar's. `ThemeColorRole::RailBackground` still exists and still
// resolves (to the sidebar colour, see `theme::ThemeColors::color`), so a theme that names it is not
// broken — the shell simply has no surface left that reads it.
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
/// The one match the find bar is on. Distinct from [`SEARCH_MATCH_BG`] so "matches" and "the match
/// you are on" do not read as the same statement.
pub const ACTIVE_SEARCH_MATCH_BG: ThemeColorToken =
    ThemeColorToken(ThemeColorRole::ActiveSearchMatchBackground);
/// The stroke around every find-bar match. The match *set* is an outline with no fill of its own, so
/// this is what makes a match visible; only the active one is additionally filled with
/// [`ACTIVE_SEARCH_MATCH_BG`].
pub const SEARCH_MATCH_OUTLINE: ThemeColorToken =
    ThemeColorToken(ThemeColorRole::SearchMatchOutline);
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
