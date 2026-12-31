pub(crate) const ESCAPE: u8 = 0x1B;
pub(crate) const DELETE: u8 = 0x7F;
pub(crate) const FIRST_PRINTABLE: u8 = 0x20;
// A character past ASCII that is a control (C1) is written `C2 80`
// to `C2 9F`, and a byte in that range that belongs to no character
// is taken for one too. The parser knows none of them: nothing is
// called.
pub(crate) const C1_LEAD: u8 = 0xC2;
pub(crate) const LAST_C1_BYTE: u8 = 0x9F;
pub(crate) const FIRST_C1: char = '\u{80}';
pub(crate) const LAST_C1: char = '\u{9F}';
// The most bytes one character takes, and the most of them a read
// can end having given without giving the last.
pub(crate) const MOST_BYTES_A_CHARACTER: usize = 4;
pub(crate) const BELL: u8 = 0x07;
// As `vte` has them, and a program's sequences are read alike by
// both: the numbers of one sequence with their sub-numbers, the
// intermediate bytes kept, and the parts of an OSC.
pub(crate) const MOST_NUMBERS: usize = 32;
pub(crate) const MOST_INTERMEDIATES: usize = 2;
pub(crate) const MOST_OSC_PARTS: usize = 16;
// The core's own (Matt, 2026-12-31): a program that begins an OSC
// and never ends it may not grow a pane without end. Counted with
// the `;` between its parts, as Flux counts one it is handed.
pub(crate) const MOST_OSC_BYTES: usize = 2 * 1024 * 1024;
// Where the three colors with no place in the table of 256 are kept,
// as the library numbers them.
pub(crate) const COLORS_IN_THE_TABLE: u16 = 256;
pub(crate) const FOREGROUND_COLOR: u16 = 256;
pub(crate) const BACKGROUND_COLOR: u16 = 257;
pub(crate) const CURSOR_COLOR: u16 = 258;
// `OSC 10` is the foreground; 11 and 12 follow in the order above.
pub(crate) const FIRST_DYNAMIC_COLOR: u8 = 10;
pub(crate) const ENDS_WITH_BELL: &str = "\x07";
pub(crate) const ENDS_WITH_ST: &str = "\x1b\\";
pub(crate) const LINK_ID_MARK: &[u8] = b"id=";
pub(crate) const CURSOR_SHAPE_MARK: &[u8] = b"CursorShape=";
pub(crate) const LEGACY_COLOR_MARK: &[u8] = b"#";
pub(crate) const RGB_COLOR_MARK: &[u8] = b"rgb:";
pub(crate) const HEX: u32 = 16;
pub(crate) const MOST_HEX_DIGITS_A_PART: usize = 4;
pub(crate) const LINE_FEED: u8 = 0x0A;
pub(crate) const CARRIAGE_RETURN: u8 = 0x0D;
// The three looks zsh turns off, in its order, before it erases
// below to draw its prompt.
pub(crate) const ZSH_DRAWS_AFTER: [u16; 3] = [0, 27, 24];
pub(crate) const ALTERNATE_SCREEN_MODES: [u16; 3] = [47, 1047, 1049];
pub(crate) const BATCH_MODE: u16 = 2026;
// Set or reset, the screen is cleared for it and no width changes.
pub(crate) const COLUMNS_MODE: u16 = 3;
pub(crate) const CSI_OPENS: &[u8] = b"[";
pub(crate) const PRIVATE: u8 = b'?';
pub(crate) const PRIVATE_MARK: &[u8] = b"?";
// The bytes that end a CSI.
pub(crate) const FIRST_LAST_BYTE: u8 = 0x40;
pub(crate) const LAST_LAST_BYTE: u8 = 0x7E;
// For looking at eight bytes as one number: a 1 in each byte, each
// byte's top bit, and the eight.
pub(crate) const EACH_BYTE: u64 = 0x0101_0101_0101_0101;
pub(crate) const TOP_BITS: u64 = 0x8080_8080_8080_8080;
pub(crate) const WORD: usize = 8;
pub(crate) const C1_IN_UTF8: usize = 2;
// To turn a count of bits into the whole bytes under it.
pub(crate) const BITS_IN_A_BYTE_LESS_ONE: u32 = 7;
pub(crate) const BYTE_SHIFT: u32 = 3;
// The least byte that begins a character of more than one byte.
pub(crate) const FIRST_LEAD: u8 = 0xC0;
// A character's start that wants more is three bytes at the most.
pub(crate) const MOST_BYTES_A_START: usize = 3;
