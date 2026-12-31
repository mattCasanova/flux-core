use crate::constants::{FIRST_PAST_ASCII, FIRST_PRINTABLE, LAST_C1, LAST_PRINTABLE};
use crate::width_table::{NOUGHT, TWO};

// How many cells a character takes. `None` is a control, which is
// not written at all; `Nought` is a mark that joins the character
// before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Width {
    None,
    Nought,
    One,
    Two,
}

// The widths are the ones the library's screen has, so that the two
// screens can be held to each other; a test holds this table to the
// crate the library asks, for every character.
#[must_use]
pub fn width(character: char) -> Width {
    let number = u32::from(character);
    if (FIRST_PRINTABLE..=LAST_PRINTABLE).contains(&number) {
        return Width::One;
    }
    if number < FIRST_PRINTABLE || (FIRST_PAST_ASCII..=LAST_C1).contains(&number) {
        return Width::None;
    }
    if within(&NOUGHT, number) {
        Width::Nought
    } else if within(&TWO, number) {
        Width::Two
    } else {
        Width::One
    }
}

// The table is pairs: the first and the last of each stretch, in
// order.
fn within(table: &[u32], number: u32) -> bool {
    let (stretches, _) = table.as_chunks::<2>();
    stretches
        .binary_search_by(|&[first, last]| {
            if last < number {
                std::cmp::Ordering::Less
            } else if first > number {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}
