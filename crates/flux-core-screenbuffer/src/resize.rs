use std::cmp::Ordering;

use crate::constants::{FEWEST_COLUMNS, TAB_EVERY};
use crate::cursor::Cursor;
use crate::modes::Modes;
use crate::moved;
use crate::reflow::{self, Laid};
use crate::rows::{NoSuchPlace, Rows};
use crate::screenbuffer::ScreenBuffer;

// A new size, as the library takes one: the height first and then
// the width, for the screen in front and the one behind. The first
// screen's lines are laid out again at a new width, with the rows
// that wait above it; the other screen's rows are cut or made
// longer. The region is the whole screen again, and the tab stops
// are kept, with those of a new screen for the columns that are
// new.
pub(crate) fn resize(buffer: &mut ScreenBuffer, columns: usize, rows: usize) {
    let (columns, rows) = (columns.max(FEWEST_COLUMNS), rows.max(1));
    if columns == buffer.rows.columns() && rows == buffer.rows.on_screen() {
        return;
    }
    let first_in_front = !buffer.modes.has(Modes::OTHER_SCREEN);
    let front = resized(
        &mut buffer.rows,
        &mut buffer.cursor,
        &mut buffer.saved,
        (columns, rows),
        first_in_front,
    );
    buffer.done(front);
    let behind = resized(
        &mut buffer.behind.rows,
        &mut buffer.behind.cursor,
        &mut buffer.behind.saved,
        (columns, rows),
        !first_in_front,
    );
    buffer.done(behind);
    let mut next = buffer.tabs.len();
    buffer.tabs.resize_with(columns, || {
        let is_a_stop = next.is_multiple_of(TAB_EVERY);
        next += 1;
        is_a_stop
    });
    buffer.region = 0..rows;
}

fn resized(
    rows: &mut Rows,
    cursor: &mut Cursor,
    saved: &mut Cursor,
    (columns, height): (usize, usize),
    is_the_first: bool,
) -> Result<(), NoSuchPlace> {
    let was = rows.on_screen();
    match height.cmp(&was) {
        Ordering::Greater => {
            // The newest rows that wait come down, and the cursors
            // with them; where none wait the new rows are at the
            // foot.
            let came = (height - was).min(rows.waiting());
            rows.taller(height - was);
            cursor.row += came;
            saved.row += came;
        }
        Ordering::Less => {
            // Rows leave the top only as far as keeps the cursor's
            // row on the screen: the rest are cut from the foot. The
            // saved cursor is held in and not followed.
            let up = (cursor.row + 1).saturating_sub(height);
            rows.shorter(up);
            if !is_the_first {
                rows.let_go(up);
            }
            cursor.row -= up;
            saved.row = saved.row.min(height - 1);
            moved::cut_at_the_foot(rows, was - up - height);
        }
        Ordering::Equal => {}
    }
    let width = rows.columns();
    if columns != width {
        let mut laid = Laid {
            rows: moved::every_row(rows)?,
            on_screen: height,
            cursor: *cursor,
        };
        if !is_the_first {
            reflow::cut_or_padded(&mut laid, columns);
        } else if columns > width {
            reflow::wider(&mut laid, columns);
        } else {
            reflow::narrower(&mut laid, columns);
        }
        if columns < width {
            saved.column = saved.column.min(columns - 1);
        }
        *cursor = laid.cursor;
        *rows = moved::relaid(columns, height, &laid.rows)?;
    }
    rows.all_changed();
    rows.counted_afresh();
    Ok(())
}
