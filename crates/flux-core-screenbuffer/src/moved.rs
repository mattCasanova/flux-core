use std::collections::VecDeque;
use std::ops::Range;

use crate::cell::{Cell, Kind};
use crate::rows::{NoSuchPlace, Rows};
use crate::slots::Slots;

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
    // A line feed at the foot of a whole screen, which is nearly
    // every scroll there is: the screen's first row is already where
    // the newest row that waits belongs, and the new row goes at the
    // list's end. Nothing else moves.
    if by == 1 && keep && stretch.start == 0 && stretch.end == rows.on_screen {
        let new = rows.slots.fresh(blank);
        rows.order.push_back(new);
        rows.most_waiting = rows.most_waiting.max(rows.waiting());
        rows.all_changed = true;
        return Ok(());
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
        // At the foot of the whole screen that is the list's end,
        // where nothing moves to make room.
        let at = above + stretch.end - 1;
        if at == rows.order.len() {
            rows.order.push_back(new);
        } else {
            rows.order.insert(at, new);
        }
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

// The screen's last rows go for good, and it is so many shorter.
pub(crate) fn cut_at_the_foot(rows: &mut Rows, by: usize) {
    let by = by.min(rows.on_screen.saturating_sub(1));
    let kept = rows.order.len().saturating_sub(by);
    rows.slots.give_back(rows.order.drain(kept..));
    rows.on_screen -= by;
    rows.all_changed = true;
}

// Every row, those that wait and the screen's, oldest first. A row
// that waits comes only as far as it was written: the room at its
// end is empty, and at twenty thousand rows to copy that room was
// most of what a new width cost. A row of the screen comes whole,
// as the cursor may stand in the room at its end.
//
// A row with no cells is a fault and is said: left out, every row
// after it would be counted one too high.
pub(crate) fn every_row(rows: &Rows) -> Result<Vec<Vec<Cell>>, NoSuchPlace> {
    let waiting = rows.waiting();
    rows.order
        .iter()
        .enumerate()
        .map(|(at, slot)| {
            let cells = rows.slots.cells(*slot).ok_or(NoSuchPlace)?;
            if at >= waiting {
                return Ok(cells.to_vec());
            }
            let written = rows.slots.head(*slot).ok_or(NoSuchPlace)?.written;
            // Two things are read off a row's last cell: that the
            // row wraps, and that a wide character has no room for
            // its second half. A cell before the row's end may be
            // left marked as wrapping by an earlier new width, and a
            // wide character's second cell may be an empty one. An
            // empty cell more keeps either from being the last.
            let read_as_the_last = written
                .checked_sub(1)
                .and_then(|last| cells.get(last))
                .is_some_and(|last| last.wraps() || last.kind() == Kind::Wide);
            let kept = (written + usize::from(read_as_the_last)).min(cells.len());
            cells.get(..kept).map(<[Cell]>::to_vec).ok_or(NoSuchPlace)
        })
        .collect()
}

// Rows of another width, from cells laid out for it: the last
// `on_screen` of them are the screen.
pub(crate) fn relaid(
    columns: usize,
    on_screen: usize,
    cells: &[Vec<Cell>],
) -> Result<Rows, NoSuchPlace> {
    let mut slots = Slots::new(columns);
    let mut order = VecDeque::with_capacity(cells.len());
    for row in cells {
        let slot = slots.take();
        let written = row
            .iter()
            .rposition(|cell| !cell.is_empty())
            .map_or(0, |last| last + 1);
        slots.write_within(slot, 0..columns, |into| {
            for (to, from) in into.iter_mut().zip(row) {
                *to = *from;
            }
            written
        })?;
        order.push_back(slot);
    }
    let most_waiting = order.len().saturating_sub(on_screen);
    Ok(Rows {
        slots,
        on_screen,
        order,
        most_waiting,
        all_changed: true,
    })
}
