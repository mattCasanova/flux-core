// A cell is two words of 64 bits. In the first, from the lowest bit:
// the character, its kind, whether a mark of no width was written
// onto it, the foreground, the marks, the underline's kind, and
// whether its line wraps here. In the second: the background and the
// underline's color. The bits left over are nought, and are where a
// link's number would go. A field is a shift and a width in bits.
pub(crate) const CHARACTER_BITS: u32 = 21;
pub(crate) const KIND_SHIFT: u32 = 21;
pub(crate) const KIND_BITS: u32 = 2;
// One bit: marks of no width were written onto this cell. The marks
// themselves are not kept; that there were some is, since the
// library takes such a cell as one with something in it.
pub(crate) const JOINED_SHIFT: u32 = 23;
// One bit: the line goes on in the next row. It is the cell's and
// not the row's because the library keeps it so: a row wraps where
// its last cell is marked, and the mark moves with the cell when
// cells are shifted along the row.
pub(crate) const WRAPS_SHIFT: u32 = 59;
pub(crate) const FOREGROUND_SHIFT: u32 = 24;
pub(crate) const MARKS_SHIFT: u32 = 50;
pub(crate) const MARKS_BITS: u32 = 6;
pub(crate) const UNDERLINE_SHIFT: u32 = 56;
pub(crate) const UNDERLINE_BITS: u32 = 3;
pub(crate) const BACKGROUND_SHIFT: u32 = 0;
pub(crate) const UNDERLINE_COLOR_SHIFT: u32 = 26;

// A color is a tag of two bits over 24 more. Under the first tag,
// nought is "this field's default" and a named color is its number
// and one: the first name's own number is nought.
pub(crate) const PAINT_BITS: u32 = 26;
pub(crate) const PAINT_TAG_SHIFT: u32 = 24;
pub(crate) const PAINT_NAMED: u64 = 0;
pub(crate) const PAINT_INDEXED: u64 = 1;
pub(crate) const PAINT_RGB: u64 = 2;
pub(crate) const PAINT_VALUE_BITS: u32 = 24;
pub(crate) const GREEN_SHIFT: u32 = 8;
pub(crate) const BLUE_SHIFT: u32 = 16;

pub(crate) const BOLD: u8 = 1;
pub(crate) const ITALIC: u8 = 1 << 1;
pub(crate) const DIM: u8 = 1 << 2;
pub(crate) const INVERSE: u8 = 1 << 3;
pub(crate) const HIDDEN: u8 = 1 << 4;
pub(crate) const STRUCK: u8 = 1 << 5;
pub(crate) const EVERY_MARK: u8 = (1 << MARKS_BITS) - 1;
// The marks that show on a cell with no character to draw.
pub(crate) const SHOWS_ON_A_SPACE: u8 = INVERSE | STRUCK;

// The two characters a cell with nothing to draw may hold.
pub(crate) const SPACE: u64 = 0x20;
pub(crate) const TAB: u64 = 0x09;
pub(crate) const TAB_WRITTEN: char = '\t';
pub(crate) const BLANK_WRITTEN: char = ' ';

// Rows are cut from blocks of about this many bytes each, and a block
// holds at least one row. Sized in bytes and not in rows, so that a
// very wide screen takes no more at a line feed than a narrow one.
pub(crate) const BLOCK_BYTES: usize = 1024 * 1024;
// Said of a block, in place of how many of its rows are not in use,
// while its cells are being given back. No block holds this many.
pub(crate) const GONE: usize = usize::MAX;

// The printable characters of ASCII, each one cell wide, and the
// controls on either side of them.
pub(crate) const FIRST_PRINTABLE: u32 = 0x20;
pub(crate) const LAST_PRINTABLE: u32 = 0x7E;
pub(crate) const FIRST_PAST_ASCII: u32 = 0x7F;
// The last character of ASCII, as a cell holds it.
pub(crate) const LAST_ASCII: u64 = 0x7F;
pub(crate) const LAST_C1: u32 = 0x9F;

// The table of widths: a character's page is its number less its
// low byte; in a page four characters share a byte, two bits each.
pub(crate) const WIDTHS_A_BYTE_SHIFT: u32 = 2;
pub(crate) const WIDTH_IN_BYTE: u8 = 0b11;
pub(crate) const WIDTH_BITS: u8 = 2;
pub(crate) const WIDTH_MASK: u8 = 0b11;
pub(crate) const WIDTH_NOUGHT: u8 = 1;
pub(crate) const WIDTH_TWO: u8 = 2;
pub(crate) const WIDTH_NONE: u8 = 3;

// A tab stop stands at every this many columns until a program says
// otherwise.
pub(crate) const TAB_EVERY: usize = 8;

// The library's least width: a wide character needs two columns.
pub(crate) const FEWEST_COLUMNS: usize = 2;
// The most cells one character takes.
pub(crate) const WIDEST: usize = 2;

// The line-drawing set: what each character from `_` to `~` is drawn
// as (the VT100's special graphics).
pub(crate) const FIRST_DRAWN: u32 = 0x5F;
pub(crate) const DRAWN: [char; 32] = [
    ' ', '◆', '▒', '␉', '␌', '␍', '␊', '°', '±', '␤', '␋', '┘', '┐', '┌', '└', '┼', '⎺', '⎻', '─',
    '⎼', '⎽', '├', '┤', '┴', '┬', '│', '≤', '≥', 'π', '≠', '£', '·',
];

// The numbers of the two names that mean "what this field has when
// nothing was asked", where one is asked for in the other's field.
pub(crate) const NAMED_FOREGROUND: u8 = 16;
pub(crate) const NAMED_BACKGROUND: u8 = 17;

// A mode's bit, by how far it is shifted.
pub(crate) const SHOW_CURSOR: u32 = 0;
pub(crate) const APP_CURSOR: u32 = 1;
pub(crate) const APP_KEYPAD: u32 = 2;
pub(crate) const MOUSE_CLICKS: u32 = 3;
pub(crate) const BRACKETED_PASTE: u32 = 4;
pub(crate) const SGR_MOUSE: u32 = 5;
pub(crate) const MOUSE_MOTION: u32 = 6;
pub(crate) const WRAP: u32 = 7;
pub(crate) const LINE_FEED_NEW_LINE: u32 = 8;
pub(crate) const ORIGIN: u32 = 9;
pub(crate) const INSERT: u32 = 10;
pub(crate) const FOCUS_IN_OUT: u32 = 11;
pub(crate) const OTHER_SCREEN: u32 = 12;
pub(crate) const MOUSE_DRAG: u32 = 13;
pub(crate) const UTF8_MOUSE: u32 = 14;
pub(crate) const ALTERNATE_SCROLL: u32 = 15;
pub(crate) const URGENCY_HINTS: u32 = 16;

// The most bytes of a title that are kept, as Flux cuts it today.
pub(crate) const TITLE_BYTES: usize = 2048;

// The most titles put by: one more and the oldest goes.
pub(crate) const TITLES_KEPT: usize = 4096;

// The colors a program can set by number: the 256, and the named
// ones after them, as the library numbers them.
pub(crate) const COLORS: usize = 269;

// What a program is told it is talking to, as the library answers
// today: a VT102, and the library's own version (0.26.0) as a number.
pub(crate) const IDENTITY: &str = "\x1b[?6c";
pub(crate) const SECOND_IDENTITY: &str = "\x1b[>0;2600;1c";
pub(crate) const SECOND_IDENTITY_ASKED: char = '>';
pub(crate) const ALL_IS_WELL: &str = "\x1b[0n";
pub(crate) const STATUS_ASKED: u16 = 5;
pub(crate) const PLACE_ASKED: u16 = 6;

// What a mode is said to be, to a program that asks.
pub(crate) const MODE_UNKNOWN: u8 = 0;
pub(crate) const MODE_SET: u8 = 1;
pub(crate) const MODE_RESET: u8 = 2;
