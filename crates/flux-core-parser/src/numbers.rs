use crate::constants::MOST_NUMBERS;

// The numbers of a CSI or of a string's head: at most 32, counting
// each sub-number (`4:3` is two). A number left out is 0, and one
// past 65,535 stays there.
#[derive(Clone, Copy, Debug, Default)]
pub struct Numbers {
    values: [u16; MOST_NUMBERS],
    // Bit n is set where value n is the last of its number.
    lasts: u32,
    held: usize,
    reading: u16,
}

impl Numbers {
    pub(crate) const fn clear(&mut self) {
        self.lasts = 0;
        self.held = 0;
        self.reading = 0;
    }

    const fn is_full(&self) -> bool {
        self.held == MOST_NUMBERS
    }

    // Each returns whether there was room: where there was none, the
    // sequence is one to ignore.
    pub(crate) fn digit(&mut self, digit: u8) -> bool {
        if self.is_full() {
            return false;
        }
        self.reading = self
            .reading
            .saturating_mul(10)
            .saturating_add(u16::from(digit));
        true
    }

    pub(crate) fn sub_number(&mut self) -> bool {
        self.put(false)
    }

    pub(crate) fn number_ends(&mut self) -> bool {
        self.put(true)
    }

    fn put(&mut self, last: bool) -> bool {
        let Some(slot) = self.values.get_mut(self.held) else {
            return false;
        };
        *slot = self.reading;
        if last {
            self.lasts |= 1 << self.held;
        }
        self.held += 1;
        self.reading = 0;
        true
    }

    // The first number's first value, or 0 where there is none.
    pub(crate) fn first(&self) -> u16 {
        self.values
            .first()
            .copied()
            .filter(|_| self.held > 0)
            .unwrap_or(0)
    }

    // The value, where the whole list is one number with no
    // sub-number.
    pub(crate) fn alone(&self) -> Option<u16> {
        self.values.first().copied().filter(|_| self.held == 1)
    }

    // Each number as its first value and the sub-numbers after it.
    pub fn iter(&self) -> impl Iterator<Item = &[u16]> {
        let mut rest = self.values.get(..self.held).unwrap_or_default();
        let mut lasts = self.lasts;
        core::iter::from_fn(move || {
            if rest.is_empty() {
                return None;
            }
            let ends =
                usize::try_from(lasts.trailing_zeros()).map_or(rest.len(), |zeros| zeros + 1);
            let (number, after) = rest.split_at_checked(ends).unwrap_or((rest, &[]));
            rest = after;
            lasts = lasts
                .checked_shr(u32::try_from(ends).unwrap_or(u32::MAX))
                .unwrap_or(0);
            Some(number)
        })
    }
}
