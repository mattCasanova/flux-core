use crate::constants::{
    BYTE_BY_BYTE, BYTES_TOGETHER, CARRIAGE_RETURN, ESCAPE, FIRST_OF_TEXT, KINDS_OF_TEXT, LINE_FEED,
    TOGETHER, TWO_PASSES,
};

// How the end of a run of plain text is found. Everything else a scan
// does is the same for all three, so what differs in their time is
// this.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    ByteByByte,
    Together,
    TwoPasses,
}

impl Way {
    pub const ALL: [Self; 3] = [Self::ByteByByte, Self::Together, Self::TwoPasses];

    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|way| way.name() == name)
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::ByteByByte => BYTE_BY_BYTE,
            Self::Together => TOGETHER,
            Self::TwoPasses => TWO_PASSES,
        }
    }

    // How many of the first bytes are plain text.
    pub(crate) fn text(self, bytes: &[u8]) -> usize {
        match self {
            Self::ByteByByte => byte_by_byte(bytes),
            Self::Together => together(bytes),
            Self::TwoPasses => two_passes(bytes),
        }
    }
}

const fn is_text(byte: u8) -> bool {
    byte.wrapping_sub(FIRST_OF_TEXT) < KINDS_OF_TEXT
}

fn byte_by_byte(bytes: &[u8]) -> usize {
    bytes
        .iter()
        .position(|byte| !is_text(*byte))
        .unwrap_or(bytes.len())
}

fn together(bytes: &[u8]) -> usize {
    let (pieces, rest) = bytes.as_chunks::<BYTES_TOGETHER>();
    let mut before = 0_usize;
    for piece in pieces {
        // Every byte of the piece is looked at whatever the others
        // are: a loop that may stop early is done a byte at a time.
        let all_text = piece.iter().fold(true, |all, byte| all & is_text(*byte));
        if !all_text {
            return before + byte_by_byte(piece);
        }
        before += BYTES_TOGETHER;
    }
    before + byte_by_byte(rest)
}

// The way `vte` goes about it: the next byte that surely ends the
// run is found first, and what is before it is then checked.
fn two_passes(bytes: &[u8]) -> usize {
    let ends = memchr::memchr3(ESCAPE, LINE_FEED, CARRIAGE_RETURN, bytes).unwrap_or(bytes.len());
    let (before, _) = bytes.split_at(ends);
    together(before)
}
