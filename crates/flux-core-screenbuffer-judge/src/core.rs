use flux_core_parser::Parser;
use flux_core_screenbuffer::ScreenBuffer;

use crate::constants::ROWS_KEPT;
use crate::core_seen::held;
use crate::held::Held;
use crate::library::sum_of;

// The core's own screen, fed by the core's parser: what is held to
// the library's.
#[derive(Clone, Debug)]
pub struct Core {
    buffer: ScreenBuffer,
    parser: Parser,
}

impl Core {
    #[must_use]
    pub fn new(columns: usize, rows: usize) -> Self {
        Self {
            buffer: ScreenBuffer::new(columns, rows),
            parser: Parser::new(),
        }
    }

    // The same, with every character written the plain way.
    #[must_use]
    pub fn plain_only(columns: usize, rows: usize) -> Self {
        Self {
            buffer: ScreenBuffer::plain_only(columns, rows),
            parser: Parser::new(),
        }
    }

    pub fn read(&mut self, bytes: &[u8]) {
        self.parser.all(bytes, &mut self.buffer);
        // The core's screen drops no row of its own accord: its
        // caller keeps the count down, here to what the library is
        // set to keep.
        let over = self.buffer.rows().waiting().saturating_sub(ROWS_KEPT);
        self.buffer.let_go(over);
    }

    #[must_use]
    pub const fn buffer(&self) -> &ScreenBuffer {
        &self.buffer
    }

    // The same number the library's screen gives for the same
    // characters and cursor.
    #[must_use]
    pub fn sum(&self) -> u64 {
        let rows = self.buffer.rows();
        let characters = (0..rows.on_screen())
            .filter_map(|row| rows.cells(row))
            .flatten()
            .map(|cell| cell.character().unwrap_or(' '));
        let cursor = self.buffer.cursor();
        sum_of(
            characters,
            cursor.column,
            i32::try_from(cursor.row).unwrap_or(i32::MAX),
        )
    }

    // What the screen holds, in the same values the library's is
    // seen in.
    #[must_use]
    pub fn held(&self) -> Held {
        held(&self.buffer, self.parser.rang())
    }
}
