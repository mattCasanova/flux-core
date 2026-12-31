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
