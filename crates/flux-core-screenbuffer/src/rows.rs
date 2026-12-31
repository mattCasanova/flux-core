use std::collections::VecDeque;
use std::mem;
use std::ops::Range;

use crate::cell::Cell;
use crate::slots::Slots;

// Which row is where. A list of slot numbers: the rows that wait
// above the screen, oldest first, and then the screen's own. A
// scroll moves numbers in that list. No cell moves for one.
#[derive(Clone, Debug)]
pub struct Rows {
    slots: Slots,
    on_screen: usize,
    order: VecDeque<usize>,
    // The most rows that have waited at once since last counted
    // afresh.
    most_waiting: usize,
    // Which row is where has changed since changes were last taken:
    // every row of the screen counts as changed.
    all_changed: bool,
}

// What has changed on the screen since changes were last taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Changed {
    // Every row: rows moved, or the screen is another one.
    All,
    // These rows, each from its first changed column to past its
    // last, in order. A row not named is as it was, its wrap too.
    Rows(Vec<(usize, Range<usize>)>),
}

// A row or a column that is not there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoSuchPlace;

impl Rows {
    #[must_use]
    pub fn new(columns: usize, rows: usize) -> Self {
        let mut made = Self {
            slots: Slots::new(columns),
            on_screen: 0,
            order: VecDeque::new(),
            most_waiting: 0,
            all_changed: true,
        };
        made.taller(rows.max(1));
        made
    }

    #[must_use]
    pub const fn columns(&self) -> usize {
        self.slots.columns()
    }

    #[must_use]
    pub const fn on_screen(&self) -> usize {
        self.on_screen
    }

    // How many rows wait above the screen.
    #[must_use]
    pub fn waiting(&self) -> usize {
        self.order.len() - self.on_screen
    }

    // The most rows that have waited at once since `counted_afresh`:
    // what a caller that keeps a cap is held to, since a program can
    // send rows up and have them let go within one read.
    #[must_use]
    pub const fn most_waiting(&self) -> usize {
        self.most_waiting
    }

    // What has changed on the screen since this was last asked, and
    // from now nothing has. A change is by the screen's row: rows
    // that move are all of them changed.
    pub fn take_changed(&mut self) -> Changed {
        let mut rows = Vec::new();
        for row in 0..self.on_screen {
            let Some(slot) = self.slot_of(row) else {
                continue;
            };
            if let Some(columns) = self.slots.changed(slot) {
                rows.push((row, columns));
            }
            self.slots.changes_taken(slot);
        }
        if mem::take(&mut self.all_changed) {
            Changed::All
        } else {
            Changed::Rows(rows)
        }
    }

    // Every row of the screen counts as changed: for whoever puts
    // another screen in front, or moves rows by a way of its own.
    pub const fn all_changed(&mut self) {
        self.all_changed = true;
    }

    // The most that have waited is counted from now.
    pub fn counted_afresh(&mut self) {
        self.most_waiting = self.waiting();
    }

    fn slot_of(&self, row: usize) -> Option<usize> {
        (row < self.on_screen)
            .then(|| self.order.get(self.waiting() + row).copied())
            .flatten()
    }

    fn waiting_slot(&self, nth: usize) -> Option<usize> {
        (nth < self.waiting())
            .then(|| self.order.get(nth).copied())
            .flatten()
    }

    fn slot_before(&self, row: usize) -> Option<usize> {
        (row < self.on_screen)
            .then(|| (self.waiting() + row).checked_sub(1))
            .flatten()
            .and_then(|before| self.order.get(before).copied())
    }

    // A row's cells, all of them: those at and past `written` are
    // empty.
    #[must_use]
    pub fn cells(&self, row: usize) -> Option<&[Cell]> {
        self.slots.cells(self.slot_of(row)?)
    }

    #[must_use]
    pub fn cell(&self, row: usize, column: usize) -> Option<Cell> {
        self.cells(row)?.get(column).copied()
    }

    // A row that waits, the oldest first.
    #[must_use]
    pub fn waiting_cells(&self, nth: usize) -> Option<&[Cell]> {
        self.slots.cells(self.waiting_slot(nth)?)
    }

    #[must_use]
    pub fn waiting_wraps(&self, nth: usize) -> Option<bool> {
        self.waiting_cells(nth)?.last().copied().map(Cell::wraps)
    }

    // The last cell of the row before a row of the screen: the row
    // above it, or for the first row the newest that waits. A wide
    // character that did not fit leaves its mark there.
    #[must_use]
    pub fn edge_before(&self, row: usize) -> Option<Cell> {
        self.slots.cells(self.slot_before(row)?)?.last().copied()
    }

    // # Errors
    //
    // `NoSuchPlace` where no row comes before this one.
    pub fn put_edge_before(&mut self, row: usize, cell: Cell) -> Result<(), NoSuchPlace> {
        let slot = self.slot_before(row).ok_or(NoSuchPlace)?;
        let last = self.columns() - 1;
        self.slots.fill(slot, last..last + 1, cell)
    }

    #[must_use]
    pub fn written(&self, row: usize) -> Option<usize> {
        Some(self.slots.head(self.slot_of(row)?)?.written)
    }

    #[must_use]
    pub fn wraps(&self, row: usize) -> Option<bool> {
        self.cells(row)?.last().copied().map(Cell::wraps)
    }

    // A row's line goes on in the next row where its last cell is
    // marked so.
    //
    // # Errors
    //
    // `NoSuchPlace` where the screen has no such row.
    pub fn set_wraps(&mut self, row: usize, wraps: bool) -> Result<(), NoSuchPlace> {
        let last = self.columns() - 1;
        let cell = self.cell(row, last).ok_or(NoSuchPlace)?;
        self.put(row, last, cell.wrapping(wraps))
    }

    // # Errors
    //
    // `NoSuchPlace` where the screen has no such row or column.
    pub fn put(&mut self, row: usize, column: usize, cell: Cell) -> Result<(), NoSuchPlace> {
        self.fill(row, column..column + 1, cell)
    }

    // The same cell in each column of a stretch of one row.
    //
    // # Errors
    //
    // `NoSuchPlace` where the screen has no such row, or the stretch
    // ends past its width.
    pub fn fill(
        &mut self,
        row: usize,
        columns: Range<usize>,
        cell: Cell,
    ) -> Result<(), NoSuchPlace> {
        let slot = self.slot_of(row).ok_or(NoSuchPlace)?;
        self.slots.fill(slot, columns, cell)
    }

    // A run of ASCII, each byte a cell like `pen` but for its
    // character, from a column on.
    //
    // # Errors
    //
    // `NoSuchPlace` where the screen has no such row, or the run
    // ends past its width.
    pub fn write_run(
        &mut self,
        row: usize,
        column: usize,
        run: &[u8],
        pen: Cell,
    ) -> Result<(), NoSuchPlace> {
        let slot = self.slot_of(row).ok_or(NoSuchPlace)?;
        self.slots.write_run(slot, column, run, pen)
    }

    // A stretch of a row handed over to be written from its start
    // on. How many cells were written comes back, and must be told
    // truly: cells written past that count may be left on a row
    // used again.
    //
    // # Errors
    //
    // `NoSuchPlace` where the screen has no such row, or the stretch
    // ends past its width.
    pub fn write_within<Write: FnOnce(&mut [Cell]) -> usize>(
        &mut self,
        row: usize,
        columns: Range<usize>,
        write: Write,
    ) -> Result<usize, NoSuchPlace> {
        let slot = self.slot_of(row).ok_or(NoSuchPlace)?;
        self.slots.write_within(slot, columns, write)
    }

    // A row's cells handed over to be moved about or changed in any
    // way; the whole row then counts as written.
    //
    // # Errors
    //
    // `NoSuchPlace` where the screen has no such row.
    pub fn rework<Change: FnOnce(&mut [Cell])>(
        &mut self,
        row: usize,
        change: Change,
    ) -> Result<(), NoSuchPlace> {
        let slot = self.slot_of(row).ok_or(NoSuchPlace)?;
        self.slots.rework(slot, change)
    }

    // The cells from `at` to the row's end move `by` columns to the
    // right, those pushed past the end are lost, and the gap takes
    // `gap`.
    //
    // # Errors
    //
    // `NoSuchPlace` where the screen has no such row or column.
    pub fn shift_right(
        &mut self,
        row: usize,
        at: usize,
        by: usize,
        gap: Cell,
    ) -> Result<(), NoSuchPlace> {
        let columns = self.columns();
        if at >= columns {
            return Err(NoSuchPlace);
        }
        let by = by.min(columns - at);
        self.rework(row, |cells| {
            cells.copy_within(at..columns - by, at + by);
            if let Some(opened) = cells.get_mut(at..at + by) {
                opened.fill(gap);
            }
        })
    }

    // The cells past `at + by` move `by` columns to the left over
    // those at `at`, and the row's end takes `gap`.
    //
    // # Errors
    //
    // `NoSuchPlace` where the screen has no such row or column.
    pub fn shift_left(
        &mut self,
        row: usize,
        at: usize,
        by: usize,
        gap: Cell,
    ) -> Result<(), NoSuchPlace> {
        let columns = self.columns();
        if at >= columns {
            return Err(NoSuchPlace);
        }
        let by = by.min(columns - at);
        self.rework(row, |cells| {
            cells.copy_within(at + by..columns, at);
            if let Some(opened) = cells.get_mut(columns - by..columns) {
                opened.fill(gap);
            }
        })
    }

    // The rows of a stretch of the screen move up by `by`. Those that
    // leave its top go to wait where `keep` says so, and are given
    // back to be used again where not. The rows new at its foot take
    // `blank`.
    //
    // # Errors
    //
    // `NoSuchPlace` where the stretch is empty or ends past the
    // screen's last row.
    pub fn scroll_up(
        &mut self,
        rows: Range<usize>,
        by: usize,
        blank: Cell,
        keep: bool,
    ) -> Result<(), NoSuchPlace> {
        if rows.is_empty() || rows.end > self.on_screen {
            return Err(NoSuchPlace);
        }
        let by = by.min(rows.len());
        let waiting = self.waiting();
        for _ in 0..by {
            // The screen's first row, kept, is already where the
            // newest row that waits belongs: the screen begins one
            // row later, and nothing moves. This is every line feed
            // at the foot of a whole screen.
            if !(keep && rows.start == 0) {
                let left = self.order.remove(waiting + rows.start).ok_or(NoSuchPlace)?;
                if keep {
                    self.order.insert(waiting, left);
                } else {
                    self.slots.give_back([left]);
                }
            }
            let new = self.slots.fresh(blank);
            // A row kept is one more above the screen.
            let above = waiting + usize::from(keep);
            self.order.insert(above + rows.end - 1, new);
        }
        self.most_waiting = self.most_waiting.max(self.waiting());
        self.all_changed = true;
        Ok(())
    }

    // The rows of a stretch of the screen move down by `by`. Those
    // that leave its foot are given back, and the rows new at its
    // top take `blank`.
    //
    // # Errors
    //
    // `NoSuchPlace` where the stretch is empty or ends past the
    // screen's last row.
    pub fn scroll_down(
        &mut self,
        rows: Range<usize>,
        by: usize,
        blank: Cell,
    ) -> Result<(), NoSuchPlace> {
        if rows.is_empty() || rows.end > self.on_screen {
            return Err(NoSuchPlace);
        }
        let by = by.min(rows.len());
        let waiting = self.waiting();
        for _ in 0..by {
            let left = self
                .order
                .remove(waiting + rows.end - 1)
                .ok_or(NoSuchPlace)?;
            self.slots.give_back([left]);
            let new = self.slots.fresh(blank);
            self.order.insert(waiting + rows.start, new);
        }
        self.all_changed = true;
        Ok(())
    }

    // The oldest rows that wait go, `most` of them at the most, and
    // their slots are used again. How many went.
    pub fn let_go(&mut self, most: usize) -> usize {
        let going = most.min(self.waiting());
        self.slots.give_back(self.order.drain(..going));
        going
    }

    // The screen is `by` rows taller: the newest rows that wait come
    // down to its top, and where none wait new rows are added at its
    // foot. A row new at a resize is empty, whatever the pen.
    pub fn taller(&mut self, by: usize) {
        for _ in 0..by {
            if self.waiting() == 0 {
                let new = self.slots.take();
                self.order.push_back(new);
            }
            self.on_screen += 1;
        }
        self.all_changed = true;
    }

    // The screen is `by` rows shorter, and keeps one row at the
    // least: its top rows go to wait.
    pub fn shorter(&mut self, by: usize) {
        self.on_screen -= by.min(self.on_screen.saturating_sub(1));
        self.all_changed = true;
        self.most_waiting = self.most_waiting.max(self.waiting());
    }
}
