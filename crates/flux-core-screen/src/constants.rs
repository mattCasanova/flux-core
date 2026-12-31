// A cell is two words of 64 bits. In the first, from the lowest bit:
// the character, its kind, whether more code points follow, the
// foreground, the marks, the underline's kind, and the low bits of a
// link's number. In the second: the background, the underline's
// color, and the rest of the link's number. A field is a shift and
// a width in bits.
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

// Rows are cut from blocks of about this many bytes each, and a block
// holds at least one row. Sized in bytes and not in rows, so that a
// very wide screen takes no more at a line feed than a narrow one.
pub(crate) const BLOCK_BYTES: usize = 1024 * 1024;

// The printable characters of ASCII, each one cell wide, and the
// controls on either side of them.
pub(crate) const FIRST_PRINTABLE: u32 = 0x20;
pub(crate) const LAST_PRINTABLE: u32 = 0x7E;
pub(crate) const FIRST_PAST_ASCII: u32 = 0x7F;
pub(crate) const LAST_C1: u32 = 0x9F;

// A tab stop stands at every this many columns until a program says
// otherwise.
pub(crate) const TAB_EVERY: usize = 8;

// The library's least width: a wide character needs two columns.
pub(crate) const FEWEST_COLUMNS: usize = 2;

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
