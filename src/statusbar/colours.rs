#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colour(pub u8, pub u8, pub u8);

pub const DISK: Colour = Colour(0x8F, 0xD3, 0xF8);
pub const TRACK: Colour = Colour(0x59, 0x6C, 0x86);
pub const SECONDARY: Colour = Colour(0xBD, 0xCA, 0xDE);
