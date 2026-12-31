use flux_core_parser::Charset;

use crate::look::Look;

// Where the next character goes and how it will look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cursor {
    pub row: usize,
    pub column: usize,
    // The look the next cell is written with.
    pub pen: Look,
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
            pen: Look::default(),
            wrap_owed: false,
            charsets: [Charset::Ascii; 4],
        }
    }
}
