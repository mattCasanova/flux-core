use core::ops::RangeInclusive;
use core::str;

use crate::constants::MOST_BYTES_A_CHARACTER;

const CONTINUES: RangeInclusive<u8> = 0x80..=0xBF;

// The start of a character whose last bytes the read did not hold.
// It is always a well-formed start: a first byte and what may follow
// it, by the ranges the standard gives each first byte.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Kept {
    bytes: [u8; MOST_BYTES_A_CHARACTER],
    held: usize,
}

pub(crate) enum Next {
    Whole(char),
    Short,
    // The byte given does not go on from what is kept. It is not
    // taken: it is read again as itself.
    Broken,
}

impl Kept {
    pub(crate) const fn is_empty(&self) -> bool {
        self.held == 0
    }

    pub(crate) const fn clear(&mut self) {
        self.held = 0;
    }

    // `start` is what `str::from_utf8` called a character not yet
    // whole: one to three bytes.
    pub(crate) fn start(&mut self, start: &[u8]) {
        self.held = 0;
        for (slot, byte) in self.bytes.iter_mut().zip(start) {
            *slot = *byte;
            self.held += 1;
        }
    }

    pub(crate) fn next(&mut self, byte: u8) -> Next {
        let [first, ..] = self.bytes;
        let goes_on = if self.held == 1 {
            second_after(first).contains(&byte)
        } else {
            CONTINUES.contains(&byte)
        };
        let Some(slot) = self.bytes.get_mut(self.held) else {
            return Next::Broken;
        };
        if !goes_on {
            return Next::Broken;
        }
        *slot = byte;
        self.held += 1;
        if self.held < bytes_after(first) {
            return Next::Short;
        }
        // The ranges above let nothing through that is not one whole
        // character, so neither `None` below is reached; if one were,
        // the bytes would be shown as a character that could not be
        // read, which is what they would then be.
        let whole = self
            .bytes
            .get(..self.held)
            .and_then(|bytes| str::from_utf8(bytes).ok());
        whole
            .and_then(|text| text.chars().next())
            .map_or(Next::Broken, Next::Whole)
    }
}

const fn bytes_after(first: u8) -> usize {
    match first {
        0xF0..=0xFF => 4,
        0xE0..=0xEF => 3,
        _ => 2,
    }
}

// What the second byte of a character may be, which turns on its
// first: the ranges that keep out a character written longer than it
// needs, a half of a surrogate pair, and a number past the last
// character there is.
const fn second_after(first: u8) -> RangeInclusive<u8> {
    match first {
        0xE0 => 0xA0..=0xBF,
        0xED => 0x80..=0x9F,
        0xF0 => 0x90..=0xBF,
        0xF4 => 0x80..=0x8F,
        _ => CONTINUES,
    }
}
