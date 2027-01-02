use std::mem;

use crate::cell::{Cell, Kind};
use crate::cursor::Cursor;
use crate::erase::reads_as_empty;

// A screen's rows and those that wait above it, oldest first, while
// they are laid out again at another width: each row is as long as
// it happens to be until the end.
//
// The rules are the library's, so that a line breaks where the
// library breaks it and the cursor lands where the library's lands,
// its losses with it: the cursor is counted by how many rows are
// under it, it is never above the screen's first row, and a row
// under it may be cut to hold it in place.
pub(crate) struct Laid {
    pub(crate) rows: Vec<Vec<Cell>>,
    pub(crate) on_screen: usize,
    pub(crate) cursor: Cursor,
}

const fn edge_spare() -> Cell {
    Cell::EMPTY.of_kind(Kind::EdgeSpare)
}

fn is_clear(row: &[Cell]) -> bool {
    row.iter().copied().all(reads_as_empty)
}

fn wraps(row: &[Cell]) -> bool {
    row.last().is_some_and(|last| last.wraps())
}

const fn set_wrap(row: &mut [Cell], wraps: bool) {
    if let Some(last) = row.last_mut() {
        *last = last.wrapping(wraps);
    }
}

fn ends_in_an_edge_spare(row: &[Cell]) -> bool {
    row.last()
        .is_some_and(|last| last.kind() == Kind::EdgeSpare)
}

// How many rows are under the cursor's.
const fn under(on_screen: usize, cursor: &Cursor) -> usize {
    on_screen.saturating_sub(cursor.row + 1)
}

// A wrap owed is a cursor one past the last column while rows move.
const fn past_the_edge(cursor: &mut Cursor) {
    if cursor.wrap_owed {
        cursor.wrap_owed = false;
        cursor.column += 1;
    }
}

// The other screen is not laid out again: its rows are cut or made
// longer, and the cursor held in.
pub(crate) fn cut_or_padded(laid: &mut Laid, columns: usize) {
    for row in &mut laid.rows {
        row.resize(columns, Cell::EMPTY);
    }
    laid.cursor.column = laid.cursor.column.min(columns.saturating_sub(1));
}

// The next row's worth of a row's cells from a place on, which is
// then moved past them; and what is left past it loses the empty
// room at its end. The cells are never moved along: a long row cut
// to a narrow width is read once.
fn next_piece(rest: &mut Vec<Cell>, from: &mut usize, columns: usize) -> Vec<Cell> {
    let end = from.saturating_add(columns).min(rest.len());
    let piece = rest.get(*from..end).unwrap_or_default().to_vec();
    *from = end;
    let kept = rest
        .get(end..)
        .unwrap_or_default()
        .iter()
        .rposition(|cell| !reads_as_empty(*cell))
        .map_or(0, |last| last + 1);
    rest.truncate(end + kept);
    piece
}

pub(crate) fn narrower(laid: &mut Laid, columns: usize) {
    let on_screen = laid.on_screen;
    past_the_edge(&mut laid.cursor);
    let before = mem::take(&mut laid.rows);
    let count = before.len();
    let mut after = Vec::with_capacity(count);
    let mut carried: Option<Vec<Cell>> = None;
    for (at, mut row) in before.into_iter().enumerate() {
        let below = count - 1 - at;
        if let Some(mut cells) = carried.take() {
            if below == under(on_screen, &laid.cursor) {
                laid.cursor.column += cells.len();
            }
            cells.append(&mut row);
            row = cells;
        }
        carried = narrowed(
            row,
            below,
            (columns, on_screen),
            &mut laid.cursor,
            &mut after,
        );
    }
    let cursor_s = after.len().saturating_sub(on_screen) + laid.cursor.row;
    let edge_wraps = after.get(cursor_s).is_some_and(|row| wraps(row));
    if laid.cursor.column == columns && !edge_wraps {
        laid.cursor.wrap_owed = true;
        laid.cursor.column -= 1;
    } else {
        laid.cursor.column = laid.cursor.column.min(columns.saturating_sub(1));
    }
    laid.rows = after;
}

// One row made into as many as it takes. What is left over of a row
// that wrapped, and is shorter than a row, is given back to go at
// the front of the row after it.
fn narrowed(
    mut rest: Vec<Cell>,
    below: usize,
    (columns, on_screen): (usize, usize),
    cursor: &mut Cursor,
    after: &mut Vec<Vec<Cell>>,
) -> Option<Vec<Cell>> {
    // A row no longer than the new width, as nearly every row that
    // waits is, stays as it is.
    if rest.len() <= columns && !(below == under(on_screen, cursor) && cursor.column > columns) {
        after.push(rest);
        return None;
    }
    let mut from = 0;
    loop {
        let mut row = next_piece(&mut rest, &mut from, columns);
        // Empty room before the cursor is taken for blanks the
        // program wrote, and wraps as they would.
        let holds_the_cursor = below == under(on_screen, cursor) && cursor.column > columns;
        if rest.len() == from && !holds_the_cursor {
            after.push(row);
            return None;
        }
        // A wide character may not stand in the last column: it goes
        // to the next row and leaves a spare cell. Its place there is
        // the cell before what is left, which the row has a copy of.
        if let Some(last) = columns
            .checked_sub(1)
            .and_then(|last| row.get_mut(last))
            .filter(|last| last.kind() == Kind::Wide)
            && let Some(before) = from.checked_sub(1)
            && let Some(first) = rest.get_mut(before)
        {
            *first = mem::replace(last, edge_spare());
            from = before;
        }
        // The spare cell of the old width is no part of the line.
        if rest.len() > from && ends_in_an_edge_spare(&rest) {
            if rest.len() - from == 1 {
                set_wrap(&mut row, true);
                after.push(row);
                return None;
            }
            rest.pop();
            set_wrap(&mut rest, true);
        }
        set_wrap(&mut row, true);
        after.push(row);
        let over = rest.len() - from;
        if below >= 1 && (1..columns).contains(&over) && wraps(&rest) {
            set_wrap(&mut rest, false);
            return Some(rest.split_off(from));
        }
        // A row more: the cursor has one more under it, or goes onto
        // the new row with what was past the width.
        let under_cursor = under(on_screen, cursor);
        if (below == under_cursor && cursor.column < columns) || below < under_cursor {
            cursor.row = cursor.row.saturating_sub(1);
        }
        if below == under_cursor && cursor.column >= columns {
            cursor.column -= columns;
        }
        if over < columns {
            rest.resize(from + columns, Cell::EMPTY);
        }
    }
}

// Back so many cells from a place, onto the rows above where the
// row's start is passed, and no further than the first place.
const fn back(row: usize, column: usize, by: usize, columns: usize) -> (usize, usize) {
    let rows_up = (by + columns - 1).saturating_sub(column) / columns;
    let column = (columns + column - by % columns) % columns;
    match row.checked_sub(rows_up) {
        Some(row) => (row, column),
        None => (0, 0),
    }
}

pub(crate) fn wider(laid: &mut Laid, columns: usize) {
    let on_screen = laid.on_screen;
    past_the_edge(&mut laid.cursor);
    let before = mem::take(&mut laid.rows);
    let count = before.len();
    let mut after: Vec<Vec<Cell>> = Vec::with_capacity(count);
    // How many times the cursor went to the row above while its own
    // row stayed.
    let mut owed = 0;
    for (at, mut row) in before.into_iter().enumerate() {
        let below = count - 1 - at;
        let Some(last) = after
            .last_mut()
            .filter(|last| last.len() < columns && wraps(last))
        else {
            after.push(row);
            continue;
        };
        set_wrap(last, false);
        if ends_in_an_edge_spare(last) {
            last.pop();
        }
        let room = pulled(last, &mut row, columns);
        let clear = is_clear(&row);
        let under_cursor = under(on_screen, &laid.cursor);
        let stays = if below == under_cursor {
            let up = cursor_pulled_back(&mut laid.cursor, room, columns, clear);
            owed += usize::from(!clear) * up;
            up == 0 || !clear
        } else {
            // A row gone from under the cursor: one more comes in at
            // the screen's top.
            if clear && below < under_cursor {
                laid.cursor.row += 1;
            }
            !clear
        };
        if !stays {
            continue;
        }
        set_wrap(last, true);
        after.push(row);
    }
    laid.rows = after;
    settled(laid, owed);
}

// The cursor goes back with the cells pulled from before it, onto
// the row above where there were more of those than columns before
// it: how many rows up that is, nought or one. With nothing left on
// its row it stands at the end of what was pulled, owing a wrap.
const fn cursor_pulled_back(
    cursor: &mut Cursor,
    room: usize,
    columns: usize,
    clear: bool,
) -> usize {
    let mut to = back(cursor.row, cursor.column, room, columns);
    if to.1 == 0 && clear {
        cursor.wrap_owed = true;
        to = back(to.0, to.1, 1, columns);
    }
    cursor.column = to.1;
    cursor.row - to.0
}

// Cells from the front of a row go onto the end of the row before
// it, as many as there is room for: how much room was used. A wide
// character that would be cut in two stays, and leaves a spare cell.
fn pulled(last: &mut Vec<Cell>, row: &mut Vec<Cell>, columns: usize) -> usize {
    let room = columns - last.len();
    let most = row.len().min(room);
    let splits_a_wide_one = most
        .checked_sub(1)
        .and_then(|end| row.get(end))
        .is_some_and(|end| end.kind() == Kind::Wide);
    if splits_a_wide_one {
        last.extend(row.drain(..most - 1));
        last.push(edge_spare());
        room - 1
    } else {
        last.extend(row.drain(..most));
        room
    }
}

// The screen is filled where rows were joined away, and the cursor
// is put on its row by cutting rows at the foot. A row may be left
// shorter than the screen is wide: the room at its end is empty
// wherever the rows are put (`moved::relaid`).
fn settled(laid: &mut Laid, owed: usize) {
    let on_screen = laid.on_screen;
    let cursor = &mut laid.cursor;
    let rows = &mut laid.rows;
    if rows.len() < on_screen {
        cursor.row = cursor.row.saturating_sub(on_screen - rows.len());
        rows.resize_with(on_screen, Vec::new);
    }
    if owed != 0 {
        let available = under(on_screen, cursor).min(rows.len() - on_screen);
        let short = owed.saturating_sub(available);
        rows.truncate(rows.len() + short - owed);
        cursor.row = cursor.row.saturating_sub(short);
    }
}
