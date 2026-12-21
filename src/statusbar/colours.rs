#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colour(pub u8, pub u8, pub u8);

pub const BAR: Colour = Colour(0x19, 0x21, 0x30);
pub const SURFACE: Colour = Colour(0x2A, 0x36, 0x49);
pub const FIGURE: Colour = Colour(0xF1, 0xF6, 0xFF);
pub const CLAUDE: Colour = Colour(0xEB, 0x9F, 0x7F);
pub const NEEDS_YOU: Colour = Colour(0x95, 0xD1, 0xFF);
pub const DONE: Colour = Colour(0x86, 0xDC, 0xEB);
pub const DISK: Colour = Colour(0x8F, 0xD3, 0xF8);
pub const TRACK: Colour = Colour(0x59, 0x6C, 0x86);
pub const SECONDARY: Colour = Colour(0xBD, 0xCA, 0xDE);
pub const UNAVAILABLE: Colour = Colour(0xAB, 0xBA, 0xD0);
pub const WARNING: Colour = Colour(0xFF, 0xBE, 0x67);
pub const CRITICAL: Colour = Colour(0xFF, 0x89, 0x9C);
