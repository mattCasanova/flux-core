use flux_core_parser::Charset;

use crate::cell::Cell;

// Where the next character goes and how it will look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cursor {
    pub row: usize,
    pub column: usize,
    // A cell with no character, in the look the next cell is
    // written with.
    pub pen: Cell,
    // The last column was written, and the next character goes to
    // the next row first.
    pub wrap_owed: bool,
    pub charsets: [Charset; 4],
}

impl Default for Cursor {
    fn default() -> Self {
        Self {
            row: 0,
            column: 0,
            pen: Cell::EMPTY,
            wrap_owed: false,
            charsets: [Charset::Ascii; 4],
        }
    }
}
