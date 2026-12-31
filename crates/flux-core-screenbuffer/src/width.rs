use crate::constants::{
    FIRST_PAST_ASCII, FIRST_PRINTABLE, LAST_C1, LAST_PRINTABLE, WIDTH_BITS, WIDTH_IN_BYTE,
    WIDTH_MASK, WIDTH_NONE, WIDTH_NOUGHT, WIDTH_TWO, WIDTHS_A_BYTE_SHIFT,
};
use crate::width_table::{PAGE_KINDS, PAGES};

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
    let [within, page_low, page_high, _] = number.to_le_bytes();
    let page = usize::from(u16::from_le_bytes([page_low, page_high]));
    let kind = PAGES.get(page).copied().map_or(0, usize::from);
    let four = PAGE_KINDS
        .get(kind)
        .and_then(|kind| kind.get(usize::from(within >> WIDTHS_A_BYTE_SHIFT)))
        .copied()
        .unwrap_or(0);
    match (four >> ((within & WIDTH_IN_BYTE) * WIDTH_BITS)) & WIDTH_MASK {
        WIDTH_NOUGHT => Width::Nought,
        WIDTH_TWO => Width::Two,
        WIDTH_NONE => Width::None,
        _ => Width::One,
    }
}
