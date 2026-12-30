pub(crate) const ESCAPE: u8 = 0x1B;
pub(crate) const LINE_FEED: u8 = b'\n';
pub(crate) const CARRIAGE_RETURN: u8 = b'\r';
pub(crate) const BELL: u8 = 0x07;
pub(crate) const DELETE: u8 = 0x7F;

// Text that needs no decoding is 0x20 to 0x7E: the first of them, and
// how many there are.
pub(crate) const FIRST_OF_TEXT: u8 = 0x20;
pub(crate) const KINDS_OF_TEXT: u8 = 0x5F;
pub(crate) const FIRST_BEYOND_ASCII: u8 = 0x80;

pub(crate) const BEGINS_A_CSI: u8 = b'[';
pub(crate) const BEGINS_AN_OSC: u8 = b']';
pub(crate) const PARTS_NUMBERS: u8 = b';';
pub(crate) const FIRST_DIGIT: u8 = b'0';
pub(crate) const LAST_DIGIT: u8 = b'9';
pub(crate) const FIRST_THAT_ENDS_A_CSI: u8 = 0x40;
pub(crate) const LAST_THAT_ENDS_A_CSI: u8 = 0x7E;
pub(crate) const TEN: usize = 10;

// How many bytes are looked at together. A loop over this many with
// no way out of it is one the compiler can do with wide instructions.
pub(crate) const BYTES_TOGETHER: usize = 32;

pub(crate) const BYTE_BY_BYTE: &str = "byte-by-byte";
pub(crate) const TOGETHER: &str = "together";
pub(crate) const TWO_PASSES: &str = "two-passes";
