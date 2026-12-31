use std::ops::Range;

use flux_core_parser::{LineErase, ScreenErase};

use crate::cell::{Cell, Kind};
use crate::lines::scroll_up_from;
use crate::look::{Look, Marks, Underline};
use crate::modes::Modes;
use crate::paint::Paint;
use crate::screen::Screen;

// A stretch of a row made blank in the pen's background.
pub(crate) fn blanked(screen: &mut Screen, row: usize, columns: Range<usize>) {
    if columns.is_empty() {
        return;
    }
    let filled = screen.rows.fill(row, columns, screen.blank());
    screen.done(filled);
}

pub(crate) fn rows_blanked(screen: &mut Screen, rows: Range<usize>) {
    for row in rows {
        blanked(screen, row, 0..screen.rows.columns());
    }
}

pub(crate) fn characters(screen: &mut Screen, count: usize) {
    let from = screen.cursor.column;
    let to = from.saturating_add(count).min(screen.rows.columns());
    blanked(screen, screen.cursor.row, from..to);
}

pub(crate) fn line(screen: &mut Screen, erase: LineErase) {
    let (column, columns) = (screen.cursor.column, screen.rows.columns());
    let stretch = match erase {
        // The last column was written and the cursor waits to wrap:
        // there is nothing to its right.
        LineErase::Right if screen.cursor.wrap_owed => return,
        LineErase::Right => column..columns,
        LineErase::Left => 0..column + 1,
        LineErase::All => 0..columns,
    };
    blanked(screen, screen.cursor.row, stretch);
}

pub(crate) fn screen(screen: &mut Screen, erase: ScreenErase) {
    let (row, column) = (screen.cursor.row, screen.cursor.column);
    let (rows, columns) = (screen.rows.on_screen(), screen.rows.columns());
    match erase {
        ScreenErase::Above => {
            // As the library has it: with the cursor on the second
            // row, the first is left as it was.
            if row > 1 {
                rows_blanked(screen, 0..row);
            }
            blanked(screen, row, 0..(column + 1).min(columns));
        }
        ScreenErase::Below => {
            blanked(screen, row, column..columns);
            rows_blanked(screen, row + 1..rows);
        }
        ScreenErase::All if screen.modes.has(Modes::OTHER_SCREEN) => rows_blanked(screen, 0..rows),
        ScreenErase::All => {
            // The rows in use go up to wait, and the screen is left
            // blank.
            let in_use = rows_in_use(screen);
            let scrolled = screen.rows.scroll_up(0..rows, in_use, screen.blank(), true);
            screen.done(scrolled);
            rows_blanked(screen, 0..rows - in_use.min(rows));
        }
        // The rows that wait are the first screen's: with the other
        // one in front they are left.
        // The rows that wait are the first screen's: with the other
        // one in front they are left.
        ScreenErase::Saved => {
            if !screen.modes.has(Modes::OTHER_SCREEN) {
                screen.rows.let_go(usize::MAX);
            }
        }
    }
}

// How many rows the library sends up when the screen is cleared: as
// far as the last row with anything in it. With nothing on the
// screen and nothing waiting above it, it sends one.
fn rows_in_use(screen: &Screen) -> usize {
    let rows = &screen.rows;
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
fn reads_as_empty(cell: Cell) -> bool {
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

pub(crate) fn insert_blanks(screen: &mut Screen, count: usize) {
    let (row, column) = (screen.cursor.row, screen.cursor.column);
    let count = count.min(screen.rows.columns() - column);
    if count == 0 {
        return;
    }
    let shifted = screen.rows.shift_right(row, column, count, screen.blank());
    screen.done(shifted);
}

// The cells after those deleted move left, and the row's last
// `count` cells are blanked: as the library has it, that many even
// where fewer were left to delete, so a count past the row's end
// blanks cells before the cursor too.
pub(crate) fn delete_characters(screen: &mut Screen, count: usize) {
    let (row, start, columns) = (
        screen.cursor.row,
        screen.cursor.column,
        screen.rows.columns(),
    );
    let count = count.min(columns);
    if count == 0 {
        return;
    }
    let from = (start + count).min(columns);
    let blank = screen.blank();
    let reworked = screen.rows.rework(row, |cells| {
        cells.copy_within(from.., start);
        if let Some(emptied) = cells.get_mut(columns - count..) {
            emptied.fill(blank);
        }
    });
    screen.done(reworked);
}

// The screen filled with the letter E, in no color, to line a
// display up by.
pub(crate) fn alignment_test(screen: &mut Screen) {
    let letter = Cell::new('E', Kind::Ordinary, Look::default());
    for row in 0..screen.rows.on_screen() {
        let filled = screen.rows.fill(row, 0..screen.rows.columns(), letter);
        screen.done(filled);
    }
}

pub(crate) fn delete_lines(screen: &mut Screen, count: usize) {
    let row = screen.cursor.row;
    let count = count.min(screen.rows.on_screen() - row);
    if count > 0 && screen.region.contains(&row) {
        scroll_up_from(screen, row, count);
    }
}
