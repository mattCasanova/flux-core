use std::ops::Range;

use flux_core_parser::{Charset, Parser};
use flux_core_screen::{Cell, Cursor, Rows, Screen};

use crate::constants::ROWS_KEPT;
use crate::held::{Held, SeenCell, SeenCursor, SeenRow, SeenScreen};
use crate::library::{Library, sum_of};

// The core's own screen, fed by the core's parser: what is held to
// the library's.
#[derive(Clone, Debug)]
pub struct Core {
    screen: Screen,
    parser: Parser,
}

impl Core {
    #[must_use]
    pub fn new(columns: usize, rows: usize) -> Self {
        Self {
            screen: Screen::new(columns, rows),
            parser: Parser::new(),
        }
    }

    // The same, with every character written the plain way.
    #[must_use]
    pub fn plain_only(columns: usize, rows: usize) -> Self {
        Self {
            screen: Screen::plain_only(columns, rows),
            parser: Parser::new(),
        }
    }

    pub fn read(&mut self, bytes: &[u8]) {
        self.parser.all(bytes, &mut self.screen);
        // The core's screen drops no row of its own accord: its
        // caller keeps the count down, here to what the library is
        // set to keep.
        let over = self.screen.rows().waiting().saturating_sub(ROWS_KEPT);
        self.screen.let_go(over);
    }

    #[must_use]
    pub const fn screen(&self) -> &Screen {
        &self.screen
    }

    // The same number the library's screen gives for the same
    // characters and cursor.
    #[must_use]
    pub fn sum(&self) -> u64 {
        let rows = self.screen.rows();
        let characters = (0..rows.on_screen())
            .filter_map(|row| rows.cells(row))
            .flatten()
            .map(|cell| cell.character().unwrap_or(' '));
        let cursor = self.screen.cursor();
        sum_of(
            characters,
            cursor.column,
            i32::try_from(cursor.row).unwrap_or(i32::MAX),
        )
    }

    // What the screen holds, in the same values the library's is
    // seen in. What the core does not hold yet is given as a new
    // screen has it.
    #[must_use]
    pub fn held(&self) -> Held {
        let rows = self.screen.rows();
        let new = Library::new(rows.columns(), rows.on_screen()).held();
        let last_column = rows.columns() - 1;
        Held {
            front: SeenScreen {
                rows: (0..rows.on_screen())
                    .filter_map(|row| Some(seen_row(rows.cells(row)?, rows.wraps(row)?)))
                    .collect(),
                cursor: seen_cursor(self.screen.cursor()),
                saved: seen_cursor(self.screen.saved_cursor()),
            },
            above: above(rows),
            charset_in_use: u8::try_from(self.screen.charset_in_use()).unwrap_or(u8::MAX),
            tab_stops: self
                .screen
                .tab_stops()
                .into_iter()
                .filter(|stop| *stop < last_column)
                .collect(),
            region: seen_region(self.screen.region()),
            bells: usize::try_from(self.parser.rang()).unwrap_or(usize::MAX),
            ..new
        }
    }
}

fn above(rows: &Rows) -> Vec<SeenRow> {
    (0..rows.waiting())
        .filter_map(|nth| Some(seen_row(rows.waiting_cells(nth)?, rows.waiting_wraps(nth)?)))
        .collect()
}

fn seen_row(cells: &[Cell], wraps: bool) -> SeenRow {
    SeenRow {
        cells: cells
            .iter()
            .map(|cell| SeenCell {
                character: cell.character().unwrap_or(' '),
                kind: cell.kind(),
                look: cell.look(),
                joined: Vec::new(),
                link: None,
            })
            .collect(),
        wraps,
    }
}

fn seen_cursor(cursor: Cursor) -> SeenCursor {
    SeenCursor {
        row: cursor.row,
        column: cursor.column,
        pen: cursor.pen.look(),
        wrap_owed: cursor.wrap_owed,
        line_drawing: cursor
            .charsets
            .map(|charset| charset == Charset::LineDrawing),
    }
}

// The library's region is found by where its cursor may go, and a
// region of no rows (one asked for wholly past the screen) is seen
// that way as the row before its end.
fn seen_region(region: Range<usize>) -> Range<usize> {
    if region.is_empty() {
        region.end.saturating_sub(1)..region.end
    } else {
        region
    }
}
