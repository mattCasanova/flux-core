use crate::constants::{LINE_FEED, ZSH_DRAWS_AFTER};
use crate::found::Draw;
use crate::numbers::Numbers;

// How zsh begins to draw its prompt whole: up to the prompt's first
// row, three looks turned off as three sequences, and an erase of all
// below. It is a habit of zsh's line editor and nothing it promises.
// The three looks straight before the erase are what tell it: a menu
// is drawn after an erase too, with one color or none before it.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ZshDraw {
    so_far: Draw,
    // How many of the looks have come, one straight after another.
    looks: usize,
}

impl ZshDraw {
    pub(crate) fn wrote(&mut self) {
        *self = Self::default();
    }

    pub(crate) fn did(&mut self, control: u8) {
        self.wrote();
        self.so_far.under_a_line = control == LINE_FEED;
    }

    pub(crate) const fn stayed_on_its_row(&mut self) {
        self.looks = 0;
    }

    pub(crate) fn went_up(&mut self, rows: u16) {
        self.stayed_on_its_row();
        self.so_far.up = self.so_far.up.saturating_add(usize::from(rows));
    }

    // The whole list must be the one number that is next of the
    // three, with no sub-number.
    pub(crate) fn set_a_look(&mut self, looks: &Numbers) {
        let alone = looks.alone();
        let is = |place: usize| alone.is_some() && ZSH_DRAWS_AFTER.get(place).copied() == alone;
        self.looks = if is(self.looks) {
            self.looks + 1
        } else {
            usize::from(is(0))
        };
    }

    pub(crate) fn erased_below(&mut self) -> Option<Draw> {
        let draw = (self.looks == ZSH_DRAWS_AFTER.len()).then_some(self.so_far);
        self.wrote();
        draw
    }
}
