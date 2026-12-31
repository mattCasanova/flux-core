use crate::modes::Modes;
use crate::screen::Screen;

// The cursor put on a row and a column, each held to the screen: or,
// with the origin at the region's top, the row counted from there
// and held to the region.
pub(crate) fn go_to(screen: &mut Screen, row: i64, column: usize) {
    let rows = as_i64(screen.rows.on_screen());
    let (from, last) = if screen.modes.has(Modes::ORIGIN) {
        (as_i64(screen.region.start), as_i64(screen.region.end) - 1)
    } else {
        (0, rows - 1)
    };
    let row = row.saturating_add(from).min(last).max(0);
    screen.cursor.row = usize::try_from(row).unwrap_or(0);
    screen.cursor.column = column.min(screen.last_column());
    screen.cursor.wrap_owed = false;
}

fn as_i64(count: usize) -> i64 {
    i64::try_from(count).unwrap_or(i64::MAX)
}

// A move by rows goes by way of `go_to`, as the library's does: so
// with the origin at the region's top the region's first row is
// added to it a second time.
pub(crate) fn by_rows(screen: &mut Screen, rows: i64, column: Option<usize>) {
    let row = as_i64(screen.cursor.row).saturating_add(rows);
    go_to(screen, row, column.unwrap_or(screen.cursor.column));
}

pub(crate) fn to_column(screen: &mut Screen, column: usize) {
    by_rows(screen, 0, Some(column));
}

pub(crate) fn to_row(screen: &mut Screen, row: u16) {
    go_to(screen, i64::from(row), screen.cursor.column);
}

pub(crate) fn forward(screen: &mut Screen, columns: usize) {
    screen.cursor.column = screen
        .cursor
        .column
        .saturating_add(columns)
        .min(screen.last_column());
    screen.cursor.wrap_owed = false;
}

pub(crate) const fn backward(screen: &mut Screen, columns: usize) {
    screen.cursor.column = screen.cursor.column.saturating_sub(columns);
    screen.cursor.wrap_owed = false;
}

// A wrap owed is left as it was by a move to a tab stop.
pub(crate) fn forward_tabs(screen: &mut Screen, count: u16) {
    for _ in 0..count {
        if screen.cursor.column == screen.last_column() {
            break;
        }
        while screen.cursor.column < screen.last_column() {
            screen.cursor.column += 1;
            if screen.tabs.get(screen.cursor.column) == Some(&true) {
                break;
            }
        }
    }
}

pub(crate) fn backward_tabs(screen: &mut Screen, count: u16) {
    for _ in 0..count {
        let before = screen.tabs.get(..screen.cursor.column).unwrap_or_default();
        match before.iter().rposition(|stops| *stops) {
            Some(stop) => screen.cursor.column = stop,
            None => break,
        }
    }
}

// The top counts from one, as a program writes it; no bottom is the
// last row. A region that is no region is not taken.
pub(crate) fn set_region(screen: &mut Screen, top: u16, bottom: Option<u16>) {
    let rows = screen.rows.on_screen();
    let (top, bottom) = (usize::from(top), bottom.map_or(rows, usize::from));
    if top >= bottom {
        return;
    }
    screen.region = top.saturating_sub(1).min(rows)..bottom.min(rows);
    go_to(screen, 0, 0);
}
