use crate::cell::{Cell, Kind};
use crate::controls::line_feed;
use crate::modes::Modes;
use crate::screenbuffer::ScreenBuffer;
use crate::width::{Width, width};

// A character written the plain way, one at a time. It alone knows a
// wrap, a wide character and the set a character is drawn from; any
// quicker way of writing is held to it.
pub(crate) fn write(buffer: &mut ScreenBuffer, character: char) {
    let wide = match width(character) {
        Width::None => return,
        Width::Nought => return join(buffer),
        Width::One => false,
        Width::Two => true,
    };
    if buffer.cursor.wrap_owed {
        wrap(buffer);
    }
    if buffer.modes.has(Modes::INSERT) {
        room_made(buffer, if wide { 2 } else { 1 });
    }
    if wide {
        if buffer.cursor.column + 1 >= buffer.rows.columns() {
            if !buffer.modes.has(Modes::WRAP) {
                buffer.cursor.wrap_owed = true;
                return;
            }
            // It does not fit: the last column is left marked,
            // and the character goes to the next row.
            store(buffer, ' ', Kind::EdgeSpare);
            wrap(buffer);
        }
        if both_halves_stored(buffer, character) {
            buffer.cursor.column += 1;
        } else {
            store(buffer, character, Kind::Wide);
            buffer.cursor.column += 1;
            store(buffer, ' ', Kind::WideSpare);
        }
    } else {
        store(buffer, character, Kind::Ordinary);
    }
    if buffer.cursor.column < buffer.last_column() {
        buffer.cursor.column += 1;
    } else {
        buffer.cursor.wrap_owed = true;
    }
}

// With a program inserting, the cells from the cursor on move along
// the row to make room; where the character reaches the row's end
// there is none to make, and nothing moves. Done as the
// library does it, by swaps: the cells pushed off the row's end come
// round to the cursor, where the character is then written over
// them, and what they were decides what that write undoes.
fn room_made(buffer: &mut ScreenBuffer, width: usize) {
    let (row, column, columns) = (
        buffer.cursor.row,
        buffer.cursor.column,
        buffer.rows.columns(),
    );
    let reworked = buffer.rows.rework(row, |cells| {
        for at in (column..columns - width).rev() {
            cells.swap(at + width, at);
        }
    });
    buffer.done(reworked);
}

// A mark of no width joins the character before the cursor: the one
// under it where a wrap is owed, and the first half of a wide one
// where it would land on the spare. The mark is not kept (the
// library keeps it on the cell and Flux drops it when a row is
// read), but the cell is marked as joined to.
fn join(buffer: &mut ScreenBuffer) {
    let row = buffer.cursor.row;
    let mut column = buffer.cursor.column;
    if !buffer.cursor.wrap_owed {
        column = column.saturating_sub(1);
    }
    if buffer.rows.cell(row, column).map(Cell::kind) == Some(Kind::WideSpare) {
        column = column.saturating_sub(1);
    }
    if let Some(cell) = buffer.rows.cell(row, column) {
        let stored = buffer.rows.put(row, column, cell.joined_to(true));
        buffer.done(stored);
    }
}

pub(crate) fn wrap(buffer: &mut ScreenBuffer) {
    if !buffer.modes.has(Modes::WRAP) {
        return;
    }
    // The cell under the cursor is marked, as the library marks it.
    // That is the row's last cell, but for a cursor moved by a tab
    // stop with a wrap still owed: its mark is then seen by nothing
    // until a shift carries it to the last column.
    let under = buffer.under_the_cursor();
    let marked = buffer.rows.put(
        buffer.cursor.row,
        buffer.cursor.column,
        under.wrapping(true),
    );
    buffer.done(marked);
    if buffer.cursor.row + 1 >= buffer.region.end {
        line_feed(buffer);
    } else {
        buffer.cursor.row += 1;
    }
    buffer.cursor.column = 0;
    buffer.cursor.wrap_owed = false;
}

// A wide character's two cells stored with the row found once, where
// neither cell under them is any part of another: which is nearly
// always, and is all of a page of wide text. Nothing is stored where
// that is not so, and the plain way does it a cell at a time.
fn both_halves_stored(buffer: &mut ScreenBuffer, character: char) -> bool {
    let (row, column) = (buffer.cursor.row, buffer.cursor.column);
    let pen = buffer.cursor.pen;
    let first = pen.lettered(buffer.drawn(character)).of_kind(Kind::Wide);
    let spare = pen.lettered(' ').of_kind(Kind::WideSpare);
    let over = |cells: &mut [Cell]| match cells {
        [under, next] if under.kind_bits() | next.kind_bits() == 0 => {
            *under = first;
            *next = spare;
            2
        }
        _ => 0,
    };
    buffer.rows.write_within(row, column..column + 2, over) == Ok(2)
}

// One cell stored at the cursor, in the pen's look. A wide
// character it lands on, or on the spare half of, is undone
// first.
fn store(buffer: &mut ScreenBuffer, character: char, kind: Kind) {
    let (row, column) = (buffer.cursor.row, buffer.cursor.column);
    let cell = buffer
        .cursor
        .pen
        .lettered(buffer.drawn(character))
        .of_kind(kind);
    // The row is found once where the cell under the cursor is no
    // part of a wide character, which is nearly always.
    let over = |cells: &mut [Cell]| match cells.first_mut() {
        Some(under) if !matches!(under.kind(), Kind::Wide | Kind::WideSpare) => {
            *under = cell;
            1
        }
        _ => 0,
    };
    if buffer.rows.write_within(row, column..column + 1, over) == Ok(1) {
        return;
    }
    let under = buffer.under_the_cursor();
    if matches!(under.kind(), Kind::Wide | Kind::WideSpare) {
        undo_the_wide_one(buffer, under.kind());
    }
    let stored = buffer.rows.put(row, column, cell);
    buffer.done(stored);
}

fn undo_the_wide_one(buffer: &mut ScreenBuffer, under: Kind) {
    let (row, column) = (buffer.cursor.row, buffer.cursor.column);
    if under == Kind::Wide && column < buffer.last_column() {
        if let Some(spare) = buffer.rows.cell(row, column + 1)
            && spare.kind() == Kind::WideSpare
        {
            let stored = buffer
                .rows
                .put(row, column + 1, spare.of_kind(Kind::Ordinary));
            buffer.done(stored);
        }
    } else if let Some(before) = column.checked_sub(1)
        && let Some(first) = buffer.rows.cell(row, before)
    {
        let kind = match first.kind() {
            Kind::Wide => Kind::Ordinary,
            other => other,
        };
        let stored = buffer.rows.put(
            row,
            before,
            first.lettered(' ').of_kind(kind).joined_to(false),
        );
        buffer.done(stored);
    } else {
        // A spare half in the first column has no first half.
    }
    if column <= 1
        && let Some(edge) = buffer.rows.edge_before(row)
        && edge.kind() == Kind::EdgeSpare
    {
        let stored = buffer
            .rows
            .put_edge_before(row, edge.of_kind(Kind::Ordinary));
        buffer.done(stored);
    }
}
