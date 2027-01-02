use crate::cell::Cell;
use crate::constants::{CHARACTER_BITS, JOINED_SHIFT, KIND_BITS, KIND_SHIFT, LAST_ASCII};
use crate::paint::low_bits;

// What a stretch of cells was found to be while its text was read,
// for one who would take a row as bytes where it can be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "four things found of the same cells, each true or false whatever the others are"
)]
pub struct Told {
    // How many cells were read: as many as there was room for.
    pub taken: usize,
    pub ordinary: bool,
    // A cell with no character counts as ASCII: its byte is nought.
    pub ascii: bool,
    pub one_look: bool,
    // Some cell had a mark of no width written onto it. The mark is
    // not in the bytes.
    pub joined: bool,
}

// Each cell's character as its lowest byte, and nought for none. A
// row is most often plain ASCII in one look, and then these bytes
// are its text: so a row is read once, with no branch for each
// cell, where reading it through what a cell makes public is a
// check of each character and of each look.
pub fn low_bytes(cells: &[Cell], into: &mut [u8]) -> Told {
    let taken = cells.len().min(into.len());
    let (looks, under) = cells.first().map_or((0, 0), |first| first.words());
    let mut held = 0;
    let mut differs = 0;
    for (byte, cell) in into.iter_mut().zip(cells) {
        let (first, second) = cell.words();
        let [low, ..] = first.to_le_bytes();
        *byte = low;
        held |= first;
        differs |= ((first ^ looks) & Cell::LOOKS) | (second ^ under);
    }
    Told {
        taken,
        ordinary: held & (low_bits(KIND_BITS) << KIND_SHIFT) == 0,
        ascii: held & low_bits(CHARACTER_BITS) <= LAST_ASCII,
        one_look: differs == 0,
        joined: held & (1 << JOINED_SHIFT) != 0,
    }
}

// How many cells from the start look like the first: one run of a
// row that is not in one look.
#[must_use]
pub fn alike(cells: &[Cell]) -> usize {
    let Some(first) = cells.first() else {
        return 0;
    };
    let other = cells.iter().position(|cell| !cell.looks_like(*first));
    other.unwrap_or(cells.len())
}
