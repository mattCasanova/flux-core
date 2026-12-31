use crate::cell::Cell;
use crate::cursor::Cursor;
use crate::screenbuffer::ScreenBuffer;

// What a caller does to the screen in front with no byte read: a
// shell's prompt is found, a command's output is taken away as
// lines. None of it goes by the program's region or its pen.

// A line starts at a row of the screen: the row before it, which may
// be one that waits, wraps onto it no longer.
pub(crate) fn line_starts_at(buffer: &mut ScreenBuffer, row: usize) {
    if let Some(edge) = buffer.rows.edge_before(row).filter(|edge| edge.wraps()) {
        let put = buffer.rows.put_edge_before(row, edge.wrapping(false));
        buffer.done(put);
    }
}

pub(crate) fn put_cursor(buffer: &mut ScreenBuffer, row: usize, column: usize) {
    buffer.cursor.row = row.min(buffer.rows.on_screen().saturating_sub(1));
    buffer.cursor.column = column.min(buffer.rows.columns().saturating_sub(1));
    buffer.cursor.wrap_owed = false;
}

// The cursor's row alone: its column, and a wrap it owes, stay.
pub(crate) fn cursor_to_row(buffer: &mut ScreenBuffer, row: usize) {
    buffer.cursor.row = row.min(buffer.rows.on_screen().saturating_sub(1));
}

// The cursors stay on their rows, which went down, and no lower than
// the screen's last. The region is the whole screen again, as after
// a new size: that is how these rows are brought down today.
pub(crate) fn bring_down(buffer: &mut ScreenBuffer, most: usize) -> usize {
    let came = buffer.rows.bring_down(most);
    if came > 0 {
        let rows = buffer.rows.on_screen();
        let last = rows.saturating_sub(1);
        buffer.cursor.row = (buffer.cursor.row + came).min(last);
        buffer.saved.row = (buffer.saved.row + came).min(last);
        buffer.region = 0..rows;
    }
    came
}

pub(crate) fn take_from_the_top<Each: FnMut(&[Cell])>(
    buffer: &mut ScreenBuffer,
    of_the_screen: usize,
    each: Each,
) -> usize {
    let of_the_screen = of_the_screen.min(buffer.rows.on_screen());
    let taken = buffer.rows.take_from_the_top(of_the_screen, each);
    let went = *taken.as_ref().unwrap_or(&0);
    buffer.done(taken.map(|_| ()));
    buffer.rows.counted_afresh();
    moved_up(&mut buffer.cursor, of_the_screen);
    moved_up(&mut buffer.saved, of_the_screen);
    went
}

// A cursor stays on its row. One whose row was taken is held at the
// first row, in its column, and owes no wrap: the character it stood
// after is gone.
const fn moved_up(cursor: &mut Cursor, by: usize) {
    if cursor.row >= by {
        cursor.row -= by;
    } else {
        cursor.row = 0;
        cursor.wrap_owed = false;
    }
}

// Every row empty, whatever the pen, and the cursor at the first
// place.
pub(crate) fn leave_empty(buffer: &mut ScreenBuffer) {
    let columns = buffer.rows.columns();
    for row in 0..buffer.rows.on_screen() {
        let filled = buffer.rows.fill(row, 0..columns, Cell::EMPTY);
        buffer.done(filled);
    }
    put_cursor(buffer, 0, 0);
}

// How many rows of the screen a program has come to: down to the
// lower of the cursor's row and the last with anything on it. A
// cursor at the first column of a row has only come to where the
// next thing goes.
pub(crate) fn last_written(buffer: &ScreenBuffer) -> usize {
    let rows = &buffer.rows;
    let holds = |row: &usize| {
        rows.cells(*row).is_some_and(|cells| {
            cells.last().is_some_and(|last| last.wraps())
                || cells.iter().any(|cell| !cell.is_blank())
        })
    };
    let with_anything = (0..rows.on_screen())
        .rev()
        .find(holds)
        .map_or(0, |last| last + 1);
    let come_to = buffer.cursor.row + usize::from(buffer.cursor.column > 0);
    with_anything.max(come_to)
}
