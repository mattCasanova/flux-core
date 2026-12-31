use std::ops::Range;

use flux_core_parser::{Charset, CharsetSlot};

use crate::cell::Cell;
use crate::constants::{DRAWN, FEWEST_COLUMNS, FIRST_DRAWN, TAB_EVERY};
use crate::cursor::Cursor;
use crate::modes::Modes;
use crate::rows::{NoSuchPlace, Rows};

// The screen a program writes to. It answers the parser's calls, and
// does for each what the library's screen does for it: the tests
// hold the two to each other, cell for cell.
#[derive(Clone, Debug)]
pub struct Screen {
    pub(crate) rows: Rows,
    pub(crate) cursor: Cursor,
    // The cursor as a program last asked for it to be kept.
    pub(crate) saved: Cursor,
    // Which of the cursor's four sets a character is drawn from.
    pub(crate) in_use: usize,
    pub(crate) tabs: Vec<bool>,
    pub(crate) region: Range<usize>,
    pub(crate) modes: Modes,
    // Off, every character is written the plain way: for the tests
    // that hold the straight way of writing a run to the plain one.
    pub(crate) quick: bool,
    // How many runs were written straight.
    pub(crate) straight: u64,
    // How many times the screen found itself somewhere it cannot be:
    // a row or column it does not have. It carries on, and a test
    // holds this at nought.
    faults: u64,
}

impl Screen {
    #[must_use]
    pub fn new(columns: usize, rows: usize) -> Self {
        let rows = Rows::new(columns.max(FEWEST_COLUMNS), rows);
        Self {
            cursor: Cursor::default(),
            saved: Cursor::default(),
            in_use: 0,
            tabs: (0..rows.columns())
                .map(|column| column.is_multiple_of(TAB_EVERY))
                .collect(),
            region: 0..rows.on_screen(),
            modes: Modes::AT_FIRST,
            quick: true,
            straight: 0,
            faults: 0,
            rows,
        }
    }

    // A screen that writes every character the plain way.
    #[must_use]
    pub fn plain_only(columns: usize, rows: usize) -> Self {
        Self {
            quick: false,
            ..Self::new(columns, rows)
        }
    }

    // How many runs were written straight into cells.
    #[must_use]
    pub const fn runs_written_straight(&self) -> u64 {
        self.straight
    }

    #[must_use]
    pub const fn rows(&self) -> &Rows {
        &self.rows
    }

    #[must_use]
    pub const fn cursor(&self) -> Cursor {
        self.cursor
    }

    #[must_use]
    pub const fn saved_cursor(&self) -> Cursor {
        self.saved
    }

    #[must_use]
    pub const fn charset_in_use(&self) -> usize {
        self.in_use
    }

    // The columns a tab stops at.
    #[must_use]
    pub fn tab_stops(&self) -> Vec<usize> {
        self.tabs
            .iter()
            .enumerate()
            .filter_map(|(column, stops)| stops.then_some(column))
            .collect()
    }

    // The rows a line feed at their foot scrolls.
    #[must_use]
    pub fn region(&self) -> Range<usize> {
        self.region.clone()
    }

    // The oldest rows that wait above the screen are let go, `most`
    // of them at the most. How many went.
    pub fn let_go(&mut self, most: usize) -> usize {
        self.rows.let_go(most)
    }

    #[must_use]
    pub const fn faults(&self) -> u64 {
        self.faults
    }

    pub(crate) const fn last_column(&self) -> usize {
        self.rows.columns() - 1
    }

    pub(crate) const fn done(&mut self, result: Result<(), NoSuchPlace>) {
        if result.is_err() {
            self.faults += 1;
        }
    }

    pub(crate) fn under_the_cursor(&mut self) -> Cell {
        let found = self.rows.cell(self.cursor.row, self.cursor.column);
        if found.is_none() {
            self.faults += 1;
        }
        found.unwrap_or(Cell::EMPTY)
    }

    // What a row is filled with when a program's own doing empties
    // it: nothing, in the pen's background.
    pub(crate) const fn blank(&self) -> Cell {
        self.cursor.pen.background_alone()
    }

    pub(crate) fn drawn(&self, character: char) -> char {
        if self.cursor.charsets.get(self.in_use) != Some(&Charset::LineDrawing) {
            return character;
        }
        u32::from(character)
            .checked_sub(FIRST_DRAWN)
            .and_then(|nth| usize::try_from(nth).ok())
            .and_then(|nth| DRAWN.get(nth))
            .copied()
            .unwrap_or(character)
    }
}

pub(crate) const fn slot_number(slot: CharsetSlot) -> usize {
    match slot {
        CharsetSlot::G0 => 0,
        CharsetSlot::G1 => 1,
        CharsetSlot::G2 => 2,
        CharsetSlot::G3 => 3,
    }
}
