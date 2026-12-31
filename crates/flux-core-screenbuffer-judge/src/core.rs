use flux_core_parser::{Found, Parser};
use flux_core_screenbuffer::ScreenBuffer;

use crate::constants::ROWS_KEPT;
use crate::core_seen::{answered, held, seen_row};
use crate::held::{Held, SeenRow};
use crate::library::sum_of;

// The core's own screen, fed by the core's parser: what is held to
// the library's.
#[derive(Clone, Debug)]
pub struct Core {
    buffer: ScreenBuffer,
    parser: Parser,
    // What was answered before a new size, said at the size it was
    // asked at.
    answered: Vec<String>,
}

impl Core {
    #[must_use]
    pub fn new(columns: usize, rows: usize) -> Self {
        Self {
            buffer: ScreenBuffer::new(columns, rows),
            parser: Parser::new(),
            answered: Vec::new(),
        }
    }

    // The same, with every character written the plain way.
    #[must_use]
    pub fn plain_only(columns: usize, rows: usize) -> Self {
        Self {
            buffer: ScreenBuffer::plain_only(columns, rows),
            parser: Parser::new(),
            answered: Vec::new(),
        }
    }

    pub fn read(&mut self, bytes: &[u8]) {
        self.parser.all(bytes, &mut self.buffer);
        // The core's screen drops no row of its own accord: its
        // caller keeps the count down, here to what the library is
        // set to keep.
        let over = self.buffer.rows().waiting().saturating_sub(ROWS_KEPT);
        if over > 0 {
            self.buffer.let_go(over);
        }
    }

    // Read as a caller that keeps a cap of cells reads: no more bytes
    // at once than the buffer's budget, and room made before a stop
    // that may send rows up. The most by which the cap was passed
    // while reading, which is nought if the rule holds.
    pub fn read_under(&mut self, cap: usize, bytes: &[u8]) -> usize {
        let mut passed = 0;
        let mut rest = bytes;
        while !rest.is_empty() {
            self.room_for(cap, 1);
            // A cap of less than one row leaves no budget, and the
            // rule cannot be kept: a byte is read all the same, and
            // the pass is told.
            let budget = self.buffer.budget(cap).max(1).min(rest.len());
            let Some(now) = rest.get(..budget) else {
                break;
            };
            let Ok(step) = self.parser.next(now, &mut self.buffer) else {
                break;
            };
            // Told before room is made: making room counts afresh.
            passed = passed.max(self.buffer.passed(cap));
            if step.stopped {
                let need = self
                    .parser
                    .found()
                    .iter()
                    .filter_map(|found| match found {
                        Found::MayPush(pushes) => Some(self.buffer.may_push(*pushes)),
                        _ => None,
                    })
                    .max();
                self.room_for(cap, need.unwrap_or(0));
                self.parser.apply(&mut self.buffer);
            }
            passed = passed.max(self.buffer.passed(cap));
            rest = rest.get(step.read..).unwrap_or_default();
        }
        passed
    }

    // The oldest rows are let go until this many more fit under the
    // cap.
    fn room_for(&mut self, cap: usize, rows: usize) {
        let columns = self.buffer.rows().columns();
        let waiting = self.buffer.cells_waiting() / columns;
        let over = (waiting + rows).saturating_sub(cap / columns);
        if over > 0 {
            self.buffer.let_go(over);
        }
    }

    pub fn resize(&mut self, columns: usize, rows: usize) {
        let asked = self.buffer.take_answers();
        let said = asked
            .iter()
            .map(|answer| answered(answer, self.buffer.rows()));
        self.answered.extend(said);
        self.buffer.resize(columns, rows);
    }

    // The caller's own edits are made through this.
    pub const fn buffer_mut(&mut self) -> &mut ScreenBuffer {
        &mut self.buffer
    }

    // The rows taken from the top, as rows to hold to the library's.
    pub fn take_from_the_top(&mut self, of_the_screen: usize) -> Vec<SeenRow> {
        let mut rows = Vec::new();
        self.buffer.take_from_the_top(of_the_screen, |cells| {
            let wraps = cells.last().is_some_and(|last| last.wraps());
            rows.push(seen_row(cells, wraps));
        });
        rows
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
        let mut held = held(&self.buffer, self.parser.rang());
        held.answered.splice(0..0, self.answered.iter().cloned());
        held
    }
}
