use flux_core_parser::Charset;

use crate::cell::{Cell, Kind};
use crate::constants::{FIRST_PRINTABLE, LAST_PRINTABLE};
use crate::modes::Modes;
use crate::screenbuffer::ScreenBuffer;
use crate::write::write;

// A run of printable ASCII. As much of it as can be is written
// straight into the row's cells; the rest goes the plain way, a
// character at a time, and the plain way is the judge of the
// straight one: a test holds a screen with the straight way shut to
// one with it open.
#[inline]
pub(crate) fn ascii(buffer: &mut ScreenBuffer, run: &[u8]) {
    if let [byte] = run
        && one_stored(buffer, *byte)
    {
        return;
    }
    let mut rest = run;
    while let Some((&first, after)) = rest.split_first() {
        let straight = straight(buffer, rest);
        if straight == 0 {
            write(buffer, char::from(first));
            rest = after;
            continue;
        }
        buffer.cursor.column += straight;
        buffer.straight += 1;
        rest = rest.get(straight..).unwrap_or_default();
    }
}

// One character between two moves of the cursor is most of what a
// program that draws a screen writes. It is stored with no run made
// of it, where the straight way would take it and the cell under it
// is an ordinary one: true where it was.
#[inline]
fn one_stored(buffer: &mut ScreenBuffer, byte: u8) -> bool {
    let (row, column) = (buffer.cursor.row, buffer.cursor.column);
    if !goes_straight(buffer) || column >= buffer.last_column() {
        return false;
    }
    let cell = buffer.cursor.pen.lettered_ascii(byte);
    match buffer.rows.store_over_an_ordinary_cell(row, column, cell) {
        Ok(true) => {
            buffer.cursor.column += 1;
            buffer.straight += 1;
            true
        }
        Ok(false) => false,
        Err(fault) => {
            buffer.done(Err(fault));
            false
        }
    }
}

// Whether the straight way may be taken at all: not with a wrap
// owed, under the line-drawing set, or while a program is inserting.
#[inline]
fn goes_straight(buffer: &ScreenBuffer) -> bool {
    buffer.quick
        && !buffer.cursor.wrap_owed
        && !buffer.modes.has(Modes::INSERT)
        && buffer.cursor.charsets.get(buffer.in_use) == Some(&Charset::Ascii)
}

// As many of a run's bytes as fit are written straight from the
// cursor on, and how many that was.
//
// The straight way stops before the last column, so it never wraps,
// never leaves a wrap owed and never touches a row's wrap. It is not
// taken with a wrap owed, under the line-drawing set, or while a
// program is inserting.
#[inline]
fn straight(buffer: &mut ScreenBuffer, run: &[u8]) -> usize {
    if !goes_straight(buffer) {
        return 0;
    }
    let (row, column) = (buffer.cursor.row, buffer.cursor.column);
    let most = buffer.last_column().saturating_sub(column).min(run.len());
    if most == 0 {
        return 0;
    }
    let pen = buffer.cursor.pen;
    let written = buffer
        .rows
        .write_ahead(row, column..column + most, |cells, empty| {
            let fits = if empty {
                cells.len()
            } else {
                fits(cells, column)
            };
            for (cell, byte) in cells.iter_mut().zip(run).take(fits) {
                *cell = pen.lettered_ascii(*byte);
            }
            fits
        });
    match written {
        Ok(written) => written,
        Err(fault) => {
            buffer.done(Err(fault));
            0
        }
    }
}

// A run that may hold characters past ASCII: its stretches of ASCII
// are written as runs, and the others the plain way.
pub(crate) fn text(buffer: &mut ScreenBuffer, run: &str) {
    let mut rest = run;
    while !rest.is_empty() {
        let plain = rest
            .bytes()
            .position(|byte| !printable(byte))
            .unwrap_or(rest.len());
        let (now, later) = rest.split_at_checked(plain).unwrap_or((rest, ""));
        if !now.is_empty() {
            ascii(buffer, now.as_bytes());
        }
        // What follows up to the next of ASCII, each read once.
        let mut end = later.len();
        for (at, character) in later.char_indices() {
            if u8::try_from(character).is_ok_and(printable) {
                end = at;
                break;
            }
            write(buffer, character);
        }
        rest = later.get(end..).unwrap_or_default();
    }
}

fn printable(byte: u8) -> bool {
    (FIRST_PRINTABLE..=LAST_PRINTABLE).contains(&u32::from(byte))
}

// How many of the cells from a column on may be written straight:
// none where the plain way would do more than store a cell for the
// first of them. It ends before a wide character whose spare half
// lies past the run. In the first two columns a wide character
// under the run can leave a mark on the row before, which the plain
// way takes off.
fn fits(cells: &[Cell], column: usize) -> usize {
    let most = cells.len();
    if cells.iter().fold(0, |kinds, cell| kinds | cell.kind_bits()) == 0 {
        return most;
    }
    if column <= 1
        && cells
            .iter()
            .take(2 - column)
            .any(|cell| cell.kind() != Kind::Ordinary)
    {
        return 0;
    }
    // The spare half of a wide character with its first half not
    // under the run just before it: one whose first half lies before
    // the run, or was erased. The plain way blanks the cell before
    // such a half, so the run stops short of it.
    let mut before = Kind::Ordinary;
    let lone_half = cells.iter().position(|cell| {
        let lone = cell.kind() == Kind::WideSpare && before != Kind::Wide;
        before = cell.kind();
        lone
    });
    let most = lone_half.unwrap_or(most);
    match cells.get(..most).and_then(<[Cell]>::last) {
        Some(last) if last.kind() == Kind::Wide => most - 1,
        _ => most,
    }
}
