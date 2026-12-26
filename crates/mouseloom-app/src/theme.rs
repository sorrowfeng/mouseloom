//! Design tokens shared by every screen.
//!
//! The palette pairs warm paper surfaces with a deep woodland sidebar and a
//! single lime "signal" color. The look is intentionally calm: the mouse is a
//! tool, so the interface should feel like a well-made desk object.

pub mod color {
    pub const BG: u32 = 0xF4F2EB;
    pub const SURFACE: u32 = 0xFFFEFA;
    pub const SURFACE_SOFT: u32 = 0xEFEEE7;
    pub const BORDER: u32 = 0xE4E0D5;
    pub const BORDER_STRONG: u32 = 0xD2CEC1;
    pub const INK: u32 = 0x1A241E;
    pub const TEXT: u32 = 0x26332C;
    pub const MUTED: u32 = 0x68746C;
    pub const FAINT: u32 = 0x8E9992;

    pub const SIDEBAR: u32 = 0x11251D;
    pub const SIDEBAR_SURFACE: u32 = 0x1A3429;
    pub const SIDEBAR_LINE: u32 = 0x2A473A;
    pub const SIDEBAR_TEXT: u32 = 0xC5D1CA;
    pub const SIDEBAR_MUTED: u32 = 0x839B90;

    pub const CREAM: u32 = 0xF4F0E3;
    pub const LIME: u32 = 0xC8F16D;
    pub const LIME_HOVER: u32 = 0xD5F78C;
    pub const LIME_SOFT: u32 = 0xEAF7D2;
    pub const MOSS: u32 = 0x3E6035;
    pub const FOREST: u32 = 0x173B2E;
    pub const FOREST_LIGHT: u32 = 0x214B3A;
    pub const ORANGE: u32 = 0xE99A70;
    pub const ORANGE_SOFT: u32 = 0xFBEADF;

    pub const DANGER: u32 = 0xB4443B;
    pub const DANGER_SOFT: u32 = 0xFBEAE5;
    pub const DANGER_BORDER: u32 = 0xEDC8C1;
    pub const WARNING: u32 = 0x98601F;
    pub const WARNING_SOFT: u32 = 0xFBF1DF;
    pub const SWITCH_OFF: u32 = 0xCDD2CB;
}

pub const FONT_SANS: &str = "Microsoft YaHei UI";
pub const FONT_DISPLAY: &str = "Bahnschrift";
pub const FONT_MONO: &str = "Cascadia Mono";

pub const RADIUS_CARD: f32 = 18.0;
pub const RADIUS_HERO: f32 = 24.0;
