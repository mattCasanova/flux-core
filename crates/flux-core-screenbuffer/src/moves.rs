use crate::constants::TAB_EVERY;
use crate::modes::Modes;
use crate::screenbuffer::ScreenBuffer;

// The cursor put on a row and a column, each held to the screen: or,
// with the origin at the region's top, the row counted from there
// and held to the region.
pub(crate) fn go_to(buffer: &mut ScreenBuffer, row: i64, column: usize) {
    let rows = as_i64(buffer.rows.on_screen());
    let (from, last) = if buffer.modes.has(Modes::ORIGIN) {
        (as_i64(buffer.region.start), as_i64(buffer.region.end) - 1)
    } else {
        (0, rows - 1)
    };
    let row = row.saturating_add(from).min(last).max(0);
    buffer.cursor.row = usize::try_from(row).unwrap_or(0);
    buffer.cursor.column = column.min(buffer.last_column());
    buffer.cursor.wrap_owed = false;
}

// The same for a row that is not counted back from anywhere, which
// is every place a program names outright: a program that draws a
// screen names one before each thing it writes.
#[inline]
pub(crate) fn placed(buffer: &mut ScreenBuffer, row: usize, column: usize) {
    let (from, last) = if buffer.modes.has(Modes::ORIGIN) {
        (buffer.region.start, buffer.region.end.saturating_sub(1))
    } else {
        (0, buffer.rows.on_screen().saturating_sub(1))
    };
    buffer.cursor.row = row.saturating_add(from).min(last);
    buffer.cursor.column = column.min(buffer.last_column());
    buffer.cursor.wrap_owed = false;
}

fn as_i64(count: usize) -> i64 {
    i64::try_from(count).unwrap_or(i64::MAX)
}

// A move by rows goes by way of `go_to`, as the library's does: so
// with the origin at the region's top the region's first row is
// added to it a second time.
pub(crate) fn by_rows(buffer: &mut ScreenBuffer, rows: i64, column: Option<usize>) {
    let row = as_i64(buffer.cursor.row).saturating_add(rows);
    go_to(buffer, row, column.unwrap_or(buffer.cursor.column));
}

pub(crate) fn to_column(buffer: &mut ScreenBuffer, column: usize) {
    by_rows(buffer, 0, Some(column));
}

pub(crate) fn to_row(buffer: &mut ScreenBuffer, row: u16) {
    go_to(buffer, i64::from(row), buffer.cursor.column);
}

pub(crate) fn forward(buffer: &mut ScreenBuffer, columns: usize) {
    buffer.cursor.column = buffer
        .cursor
        .column
        .saturating_add(columns)
        .min(buffer.last_column());
    buffer.cursor.wrap_owed = false;
}

pub(crate) const fn backward(buffer: &mut ScreenBuffer, columns: usize) {
    buffer.cursor.column = buffer.cursor.column.saturating_sub(columns);
    buffer.cursor.wrap_owed = false;
}

// A wrap owed is left as it was by a move to a tab stop.
pub(crate) fn forward_tabs(buffer: &mut ScreenBuffer, count: u16) {
    for _ in 0..count {
        if buffer.cursor.column == buffer.last_column() {
            break;
        }
        while buffer.cursor.column < buffer.last_column() {
            buffer.cursor.column += 1;
            if buffer.tabs.get(buffer.cursor.column) == Some(&true) {
                break;
            }
        }
    }
}

pub(crate) fn backward_tabs(buffer: &mut ScreenBuffer, count: u16) {
    for _ in 0..count {
        let before = buffer.tabs.get(..buffer.cursor.column).unwrap_or_default();
        match before.iter().rposition(|stops| *stops) {
            Some(stop) => buffer.cursor.column = stop,
            None => break,
        }
    }
}

// The top counts from one, as a program writes it; no bottom is the
// last row. A region that is no region is not taken.
pub(crate) fn set_region(buffer: &mut ScreenBuffer, top: u16, bottom: Option<u16>) {
    let rows = buffer.rows.on_screen();
    let (top, bottom) = (usize::from(top), bottom.map_or(rows, usize::from));
    if top >= bottom {
        return;
    }
    buffer.region = top.saturating_sub(1).min(rows)..bottom.min(rows);
    go_to(buffer, 0, 0);
}

pub(crate) fn tab_stops_at_first(columns: usize) -> Vec<bool> {
    (0..columns)
        .map(|column| column.is_multiple_of(TAB_EVERY))
        .collect()
}
