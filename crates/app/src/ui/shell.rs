use gpui::Rgba;

const fn rgba(hex: u32) -> Rgba {
    Rgba {
        r: ((hex >> 24) & 0xff) as f32 / 255.0,
        g: ((hex >> 16) & 0xff) as f32 / 255.0,
        b: ((hex >> 8) & 0xff) as f32 / 255.0,
        a: (hex & 0xff) as f32 / 255.0,
    }
}

pub const BG_ROOT: Rgba = rgba(0x171a1fff);
pub const BG_SIDEBAR: Rgba = rgba(0x1b1f24ff);
pub const BG_TAB: Rgba = rgba(0x20242bff);
pub const BG_SELECTED: Rgba = rgba(0x2a2f37ff);
pub const BG_HOVER: Rgba = rgba(0x252a31ff);
pub const BORDER: Rgba = rgba(0x30353dff);
pub const TEXT: Rgba = rgba(0xd7d9ddff);
pub const TEXT_MUTED: Rgba = rgba(0x9aa1aaff);
pub const ACCENT: Rgba = rgba(0xff69a6ff);
pub const LINK: Rgba = rgba(0x4399ffff);
pub const CODE: Rgba = rgba(0xf3c86bff);
