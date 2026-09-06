use gpui::Rgba;

const fn rgba(hex: u32) -> Rgba {
    Rgba {
        r: ((hex >> 24) & 0xff) as f32 / 255.0,
        g: ((hex >> 16) & 0xff) as f32 / 255.0,
        b: ((hex >> 8) & 0xff) as f32 / 255.0,
        a: (hex & 0xff) as f32 / 255.0,
    }
}

// Tokens sampled directly from docs/ui/ink-ref.png (the supplied reference).
// Keep these centralized: visual tuning should not scatter arbitrary colors through views.
pub const BG_ROOT: Rgba = rgba(0x1c2127ff); // editor surface
pub const BG_SIDEBAR: Rgba = rgba(0x181c20ff); // rail + tree surface
pub const BG_RAIL: Rgba = rgba(0x181c20ff);
pub const BG_TAB: Rgba = rgba(0x282c34ff); // title/tab strip
pub const BG_TAB_INACTIVE: Rgba = BG_TAB;
pub const BG_SELECTED: Rgba = rgba(0x272b2fff); // selected tree row
pub const BG_HOVER: Rgba = rgba(0x252a31ff);
pub const BG_CODE: Rgba = rgba(0x282c34ff); // fenced code surface
pub const MINIMAP_CODE_BG: Rgba = rgba(0x343a44ff); // elevated overview block surface
pub const SEARCH_MATCH_BG: Rgba = rgba(0x6f5d24ff); // muted yellow global-search term highlight
pub const MARKDOWN_HIGHLIGHT_BG: Rgba = rgba(0x5f5224cc); // Obsidian-like ==highlight== fill
pub const BORDER: Rgba = rgba(0x35393fff);
pub const SCROLLBAR_THUMB: Rgba = rgba(0x70778099);
pub const TEXT: Rgba = rgba(0xdadadaff);
pub const TEXT_CHROME: Rgba = rgba(0xbfc6cfff);
pub const TEXT_MUTED: Rgba = rgba(0x9aa1aaff);
pub const ACCENT: Rgba = rgba(0xff82b2ff);
pub const LINK: Rgba = rgba(0x2f80f2ff);
pub const WARNING: Rgba = rgba(0xe5b567ff);
pub const CODE: Rgba = rgba(0xd7dae0ff);
pub const SYNTAX_COMMENT: Rgba = rgba(0x7f8790ff);
pub const SYNTAX_KEYWORD: Rgba = rgba(0xc678ddff);
pub const SYNTAX_STRING: Rgba = rgba(0x98c379ff);
pub const SYNTAX_NUMBER: Rgba = rgba(0xd19a66ff);

// Default family for new/legacy settings. Users can choose installed families per surface.
pub const UI_FONT_FAMILY: &str = "Menlo";
