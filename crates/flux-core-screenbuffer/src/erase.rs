use std::ops::Range;

use flux_core_parser::{LineErase, ScreenErase};

use crate::cell::{Cell, Kind};
use crate::lines::scroll_up_from;
use crate::look::{Look, Marks, Underline};
use crate::modes::Modes;
use crate::paint::Paint;
use crate::screenbuffer::ScreenBuffer;

// A stretch of a row made blank in the pen's background.
pub(crate) fn blanked(buffer: &mut ScreenBuffer, row: usize, columns: Range<usize>) {
    if columns.is_empty() {
        return;
    }
    let filled = buffer.rows.fill(row, columns, buffer.blank());
    buffer.done(filled);
}

pub(crate) fn rows_blanked(buffer: &mut ScreenBuffer, rows: Range<usize>) {
    for row in rows {
        blanked(buffer, row, 0..buffer.rows.columns());
    }
}

pub(crate) fn characters(buffer: &mut ScreenBuffer, count: usize) {
    let from = buffer.cursor.column;
    let to = from.saturating_add(count).min(buffer.rows.columns());
    blanked(buffer, buffer.cursor.row, from..to);
}

pub(crate) fn line(buffer: &mut ScreenBuffer, erase: LineErase) {
    let (column, columns) = (buffer.cursor.column, buffer.rows.columns());
    let stretch = match erase {
        // The last column was written and the cursor waits to wrap:
        // there is nothing to its right.
        LineErase::Right if buffer.cursor.wrap_owed => return,
        LineErase::Right => column..columns,
        LineErase::Left => 0..column + 1,
        LineErase::All => 0..columns,
    };
    blanked(buffer, buffer.cursor.row, stretch);
}

pub(crate) fn screen(buffer: &mut ScreenBuffer, erase: ScreenErase) {
    let (row, column) = (buffer.cursor.row, buffer.cursor.column);
    let (rows, columns) = (buffer.rows.on_screen(), buffer.rows.columns());
    match erase {
        ScreenErase::Above => {
            // As the library has it: with the cursor on the second
            // row, the first is left as it was.
            if row > 1 {
                rows_blanked(buffer, 0..row);
            }
            blanked(buffer, row, 0..(column + 1).min(columns));
        }
        ScreenErase::Below => {
            blanked(buffer, row, column..columns);
            rows_blanked(buffer, row + 1..rows);
        }
        ScreenErase::All if buffer.modes.has(Modes::OTHER_SCREEN) => rows_blanked(buffer, 0..rows),
        ScreenErase::All => {
            // The rows in use go up to wait, and the screen is left
            // blank.
            let in_use = rows_in_use(buffer);
            let scrolled = buffer.rows.scroll_up(0..rows, in_use, buffer.blank(), true);
            buffer.done(scrolled);
            rows_blanked(buffer, 0..rows - in_use.min(rows));
        }
        // The rows that wait are the first screen's: with the other
        // one in front they are left.
        // The rows that wait are the first screen's: with the other
        // one in front they are left.
        ScreenErase::Saved => {
            if !buffer.modes.has(Modes::OTHER_SCREEN) {
                buffer.rows.let_go(usize::MAX);
            }
        }
    }
}

// How many rows the library sends up when the screen is cleared: as
// far as the last row with anything in it. With nothing on the
// screen and nothing waiting above it, it sends one.
fn rows_in_use(buffer: &ScreenBuffer) -> usize {
    let rows = &buffer.rows;
    let last_in_use = (0..rows.on_screen()).rev().find(|row| {
        rows.cells(*row)
            .is_some_and(|cells| !cells.iter().copied().all(reads_as_empty))
    });
    match last_in_use {
        Some(row) => row + 1,
        None => usize::from(rows.waiting() == 0),
    }
}

// What the library takes for a cell with nothing in it: a blank or a
// tab with no color, and none of the marks that show on a blank.
pub(crate) fn reads_as_empty(cell: Cell) -> bool {
    let look = cell.look();
    !cell.is_joined_to()
        && !cell.wraps()
        && matches!(cell.character(), None | Some(' ' | '\t'))
        && matches!(cell.kind(), Kind::Ordinary | Kind::Wide)
        && look.foreground == Paint::Default
        && look.background == Paint::Default
        && look.underline == Underline::None
        && !look.marks.has(Marks::INVERSE)
        && !look.marks.has(Marks::STRUCK)
}

pub(crate) fn insert_blanks(buffer: &mut ScreenBuffer, count: usize) {
    let (row, column) = (buffer.cursor.row, buffer.cursor.column);
    let count = count.min(buffer.rows.columns() - column);
    if count == 0 {
        return;
    }
    let shifted = buffer.rows.shift_right(row, column, count, buffer.blank());
    buffer.done(shifted);
}

// The cells after those deleted move left, and the row's last
// `count` cells are blanked: as the library has it, that many even
// where fewer were left to delete, so a count past the row's end
// blanks cells before the cursor too.
pub(crate) fn delete_characters(buffer: &mut ScreenBuffer, count: usize) {
    let (row, start, columns) = (
        buffer.cursor.row,
        buffer.cursor.column,
        buffer.rows.columns(),
    );
    let count = count.min(columns);
    if count == 0 {
        return;
    }
    let from = (start + count).min(columns);
    let blank = buffer.blank();
    let reworked = buffer.rows.rework(row, |cells| {
        cells.copy_within(from.., start);
        if let Some(emptied) = cells.get_mut(columns - count..) {
            emptied.fill(blank);
        }
    });
    buffer.done(reworked);
}

// The screen filled with the letter E, in no color, to line a
// display up by.
pub(crate) fn alignment_test(buffer: &mut ScreenBuffer) {
    let letter = Cell::new('E', Kind::Ordinary, Look::default());
    for row in 0..buffer.rows.on_screen() {
        let filled = buffer.rows.fill(row, 0..buffer.rows.columns(), letter);
        buffer.done(filled);
    }
}

pub(crate) fn delete_lines(buffer: &mut ScreenBuffer, count: usize) {
    let row = buffer.cursor.row;
    let count = count.min(buffer.rows.on_screen() - row);
    if count > 0 && buffer.region.contains(&row) {
        scroll_up_from(buffer, row, count);
    }
}
