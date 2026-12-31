use std::ops::Range;

use crate::cell::Cell;
use crate::rows::{NoSuchPlace, Rows};

// The ways rows change places. No cell moves for any of them: a row
// is a number in a list, and the numbers move.

// The rows of a stretch of the screen move up by `by`. Those that
// leave its top go to wait where `keep` says so, and are given back
// to be used again where not. The rows new at its foot take `blank`.
pub(crate) fn up(
    rows: &mut Rows,
    stretch: Range<usize>,
    by: usize,
    blank: Cell,
    keep: bool,
) -> Result<(), NoSuchPlace> {
    if stretch.is_empty() || stretch.end > rows.on_screen {
        return Err(NoSuchPlace);
    }
    let by = by.min(stretch.len());
    let waiting = rows.waiting();
    for _ in 0..by {
        // The screen's first row, kept, is already where the newest
        // row that waits belongs: the screen begins one row later,
        // and nothing moves. This is every line feed at the foot of
        // a whole screen.
        if !(keep && stretch.start == 0) {
            let left = rows
                .order
                .remove(waiting + stretch.start)
                .ok_or(NoSuchPlace)?;
            if keep {
                rows.order.insert(waiting, left);
            } else {
                rows.slots.give_back([left]);
            }
        }
        let new = rows.slots.fresh(blank);
        // A row kept is one more above the screen.
        let above = waiting + usize::from(keep);
        rows.order.insert(above + stretch.end - 1, new);
    }
    rows.most_waiting = rows.most_waiting.max(rows.waiting());
    rows.all_changed = true;
    Ok(())
}

// The rows of a stretch of the screen move down by `by`. Those that
// leave its foot are given back, and the rows new at its top take
// `blank`.
pub(crate) fn down(
    rows: &mut Rows,
    stretch: Range<usize>,
    by: usize,
    blank: Cell,
) -> Result<(), NoSuchPlace> {
    if stretch.is_empty() || stretch.end > rows.on_screen {
        return Err(NoSuchPlace);
    }
    let by = by.min(stretch.len());
    let waiting = rows.waiting();
    for _ in 0..by {
        let left = rows
            .order
            .remove(waiting + stretch.end - 1)
            .ok_or(NoSuchPlace)?;
        rows.slots.give_back([left]);
        let new = rows.slots.fresh(blank);
        rows.order.insert(waiting + stretch.start, new);
    }
    rows.all_changed = true;
    Ok(())
}

// The newest rows that wait are the screen's first, once as many
// have left its foot: the screen is the last rows of the list.
pub(crate) fn brought_down(rows: &mut Rows, most: usize) -> usize {
    let coming = most.min(rows.waiting());
    let kept = rows.order.len().saturating_sub(coming);
    rows.slots.give_back(rows.order.drain(kept..));
    rows.all_changed |= coming > 0;
    coming
}

// What stays moves to the screen's top over empty rows. The line
// ends where the last row given does, though it wrapped onto one
// that stays.
pub(crate) fn taken_from_the_top<Each: FnMut(&[Cell])>(
    rows: &mut Rows,
    of_the_screen: usize,
    mut each: Each,
) -> Result<usize, NoSuchPlace> {
    let of_the_screen = of_the_screen.min(rows.on_screen);
    let going = rows.waiting() + of_the_screen;
    if let Some(last) = going.checked_sub(1).and_then(|last| rows.order.get(last)) {
        rows.slots.rework(*last, |cells| {
            if let Some(edge) = cells.last_mut() {
                *edge = edge.wrapping(false);
            }
        })?;
    }
    for slot in rows.order.iter().take(going) {
        if let Some(cells) = rows.slots.cells(*slot) {
            each(cells);
        }
    }
    rows.slots.give_back(rows.order.drain(..going));
    for _ in 0..of_the_screen {
        let new = rows.slots.take();
        rows.order.push_back(new);
    }
    rows.all_changed = true;
    Ok(going)
}
