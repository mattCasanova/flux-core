use crate::constants::{MOST_OSC_BYTES, MOST_OSC_PARTS};

// An OSC as the program wrote it: its bytes with the `;` between its
// parts and every C0 control left out, and where each part lies.
#[derive(Clone, Copy, Debug)]
pub struct Osc<'a> {
    bytes: &'a [u8],
    parts: &'a [(usize, usize)],
    too_long: bool,
}

impl<'a> Osc<'a> {
    // It grew past the most kept, and its end was dropped.
    #[must_use]
    pub const fn is_too_long(&self) -> bool {
        self.too_long
    }

    #[must_use]
    pub const fn count(&self) -> usize {
        self.parts.len()
    }

    #[must_use]
    pub fn part(&self, at: usize) -> Option<&'a [u8]> {
        let (from, to) = *self.parts.get(at)?;
        self.bytes.get(from..to)
    }

    pub fn parts(&self) -> impl Iterator<Item = &'a [u8]> + use<'a> {
        let bytes = self.bytes;
        self.parts
            .iter()
            .map(move |(from, to)| bytes.get(*from..*to).unwrap_or_default())
    }
}

// The OSC being read. `vte` keeps 16 parts and no more: what follows
// the sixteenth `;` is in no part, and is lost with no word. This
// keeps to that, so that both hand on the same OSC.
#[derive(Clone, Debug, Default)]
pub(crate) struct OscSoFar {
    bytes: Vec<u8>,
    parts: [(usize, usize); MOST_OSC_PARTS],
    held: usize,
    // How many `;` came. The most counts them, as a caller that joins
    // the parts again will.
    between: usize,
    // It grew past the most kept: it is read to its end and makes no
    // call. `vte` has no most, and holds whatever a program writes.
    too_long: bool,
}

impl OscSoFar {
    pub(crate) fn clear(&mut self) {
        self.bytes.clear();
        self.held = 0;
        self.between = 0;
        self.too_long = false;
    }

    pub(crate) fn byte(&mut self, byte: u8) {
        if self.bytes.len() + self.between < MOST_OSC_BYTES {
            self.bytes.push(byte);
        } else {
            self.too_long = true;
        }
    }

    pub(crate) fn part_ends(&mut self) {
        let from = match self
            .held
            .checked_sub(1)
            .and_then(|before| self.parts.get(before))
        {
            Some((_, ended)) => *ended,
            None => 0,
        };
        if let Some(part) = self.parts.get_mut(self.held) {
            *part = (from, self.bytes.len());
            self.held += 1;
        }
    }

    // A `;`: the part before it ends, and it counts toward the most.
    pub(crate) fn between_parts(&mut self) {
        self.part_ends();
        self.between += 1;
        self.too_long |= self.bytes.len() + self.between > MOST_OSC_BYTES;
    }

    pub(crate) fn whole(&self) -> Osc<'_> {
        Osc {
            bytes: &self.bytes,
            parts: self.parts.get(..self.held).unwrap_or_default(),
            too_long: self.too_long,
        }
    }
}
