// The screen the benches and most tests use, as the parser's bench
// has it.
pub const COLUMNS: usize = 118;
pub const ROWS: usize = 41;

// How many rows the library keeps above the screen: far more than a
// test sends up, so that it drops none (the core's own cap is tested
// apart).
pub const ROWS_KEPT: usize = 100_000;

// A row no screen has, to find where a region ends: the library puts
// the cursor on the last row it may reach.
pub(crate) const PAST_EVERY_ROW: i32 = 1_000_000;

// What the library is told its cursor's style is when no program has
// asked for one. No program can ask for this shape, so seeing it is
// seeing that none asked.
pub(crate) const NONE_ASKED: CursorStyle = CursorStyle {
    shape: CursorShape::HollowBlock,
    blinking: false,
};

// A color and a size to answer with where a program asks for one: the
// answer's shape is what is compared.
pub(crate) const COLOR_ANSWERED: Rgb = Rgb {
    r: 0x12,
    g: 0x34,
    b: 0x56,
};
pub(crate) const CELL_WIDTH: u16 = 8;
pub(crate) const CELL_HEIGHT: u16 = 16;

// How many colors the library keeps by number.
pub(crate) const COLORS: usize = 269;

// The library's own numbers for the two colors a cell has when none
// was asked.
pub(crate) const FOREGROUND: usize = 256;
pub(crate) const BACKGROUND: usize = 257;

use alacritty_terminal::vte::ansi::{CursorShape, CursorStyle, Rgb};
