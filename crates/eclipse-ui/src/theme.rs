//! The look: flat colour, one accent, large light type. Colours are 0xRRGGBB.
pub const BACKGROUND: u32 = 0x000000;
pub const FOREGROUND: u32 = 0xFFFFFF;
pub const SUBTLE: u32 = 0x9A9A9A;

/// The accent colours a user can choose from (Metro's palette).
pub const ACCENTS: [u32; 8] = [0x0078D7, 0x008A00, 0xE51400, 0xFA6800, 0x6A00FF, 0xD80073, 0x00ABA9, 0x76608A];

/// Spacing: tiles sit on a square grid with a gutter, and a page has a margin.
pub const TILE_UNIT: i32 = 120; // a small tile is one unit square
pub const GUTTER: i32 = 8;
pub const MARGIN: i32 = 40;
/// Page titles are drawn at this scale of the bitmap font (large, light, left-aligned).
pub const TITLE_SCALE: i32 = 5;
