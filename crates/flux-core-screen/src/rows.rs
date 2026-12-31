use std::collections::VecDeque;
use std::ops::Range;

use crate::cell::Cell;
use crate::constants::BLOCK_BYTES;

// What is kept of a row beside its cells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Head {
    // The line goes on in the next row.
    wraps: bool,
    // No cell at or past this column is anything but the empty cell.
    // It may be too large, which costs time. Too small would leave
    // old text on a row used again.
    written: usize,
}

// Where rows live. Each row is a slot of the screen's width, cut from
// large blocks; a list of slot numbers says which row is where: the
// rows that wait above the screen, oldest first, and then the
// screen's own. A scroll moves numbers in that list. No cell moves
// for one.
//
// Every store of a cell goes through `put`, `fill` or a shift, which
// keep `written` true. Nothing hands out a row that can be written
// round them.
#[derive(Clone, Debug)]
pub struct Rows {
    columns: usize,
    on_screen: usize,
    a_block: usize,
    blocks: Vec<Vec<Cell>>,
    heads: Vec<Head>,
    free: Vec<usize>,
    order: VecDeque<usize>,
}

// A row or a column that is not there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoSuchPlace;

impl Rows {
    #[must_use]
    pub fn new(columns: usize, rows: usize) -> Self {
        let columns = columns.max(1);
        let mut made = Self {
            columns,
            on_screen: 0,
            a_block: (BLOCK_BYTES / (size_of::<Cell>() * columns)).max(1),
            blocks: Vec::new(),
            heads: Vec::new(),
            free: Vec::new(),
            order: VecDeque::new(),
        };
        made.taller(rows.max(1));
        made
    }

    #[must_use]
    pub const fn columns(&self) -> usize {
        self.columns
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

    fn slot_of(&self, row: usize) -> Option<usize> {
        (row < self.on_screen)
            .then(|| self.order.get(self.waiting() + row).copied())
            .flatten()
    }

    fn cells_of(&self, slot: usize) -> Option<&[Cell]> {
        let within = (slot % self.a_block) * self.columns;
        self.blocks
            .get(slot / self.a_block)?
            .get(within..within + self.columns)
    }

    fn cells_of_mut(&mut self, slot: usize) -> Option<&mut [Cell]> {
        let within = (slot % self.a_block) * self.columns;
        self.blocks
            .get_mut(slot / self.a_block)?
            .get_mut(within..within + self.columns)
    }

    // A row's cells, all of them: those at and past `written` are
    // empty.
    #[must_use]
    pub fn cells(&self, row: usize) -> Option<&[Cell]> {
        self.cells_of(self.slot_of(row)?)
    }

    // A row that waits, the oldest first.
    #[must_use]
    pub fn waiting_cells(&self, nth: usize) -> Option<&[Cell]> {
        (nth < self.waiting())
            .then(|| self.order.get(nth).copied())
            .flatten()
            .and_then(|slot| self.cells_of(slot))
    }

    #[must_use]
    pub fn waiting_wraps(&self, nth: usize) -> Option<bool> {
        (nth < self.waiting())
            .then(|| self.order.get(nth).copied())
            .flatten()
            .and_then(|slot| self.heads.get(slot))
            .map(|head| head.wraps)
    }

    #[must_use]
    pub fn cell(&self, row: usize, column: usize) -> Option<Cell> {
        self.cells(row)?.get(column).copied()
    }

    // The last cell of the row before a row of the screen: the row
    // above it, or for the first row the newest that waits. A wide
    // character that did not fit leaves its mark there.
    #[must_use]
    pub fn edge_before(&self, row: usize) -> Option<Cell> {
        let slot = self.slot_before(row)?;
        self.cells_of(slot)?.last().copied()
    }

    // # Errors
    //
    // `NoSuchPlace` where no row comes before this one.
    pub fn put_edge_before(&mut self, row: usize, cell: Cell) -> Result<(), NoSuchPlace> {
        let slot = self.slot_before(row).ok_or(NoSuchPlace)?;
        *self
            .cells_of_mut(slot)
            .and_then(<[Cell]>::last_mut)
            .ok_or(NoSuchPlace)? = cell;
        if !cell.is_empty() {
            self.heads.get_mut(slot).ok_or(NoSuchPlace)?.written = self.columns;
        }
        Ok(())
    }

    fn slot_before(&self, row: usize) -> Option<usize> {
        (row < self.on_screen)
            .then(|| (self.waiting() + row).checked_sub(1))
            .flatten()
            .and_then(|before| self.order.get(before).copied())
    }

    #[must_use]
    pub fn written(&self, row: usize) -> Option<usize> {
        Some(self.heads.get(self.slot_of(row)?)?.written)
    }

    #[must_use]
    pub fn wraps(&self, row: usize) -> Option<bool> {
        Some(self.heads.get(self.slot_of(row)?)?.wraps)
    }

    // # Errors
    //
    // `NoSuchPlace` where the screen has no such row.
    pub fn set_wraps(&mut self, row: usize, wraps: bool) -> Result<(), NoSuchPlace> {
        let slot = self.slot_of(row).ok_or(NoSuchPlace)?;
        self.heads.get_mut(slot).ok_or(NoSuchPlace)?.wraps = wraps;
        Ok(())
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
        let written = self.heads.get(slot).ok_or(NoSuchPlace)?.written;
        // Past `written` the cells are empty already.
        let stored = if cell.is_empty() {
            columns.start..columns.end.min(written).max(columns.start)
        } else {
            columns.clone()
        };
        let cells = self.cells_of_mut(slot).ok_or(NoSuchPlace)?;
        if columns.end > cells.len() {
            return Err(NoSuchPlace);
        }
        cells.get_mut(stored).ok_or(NoSuchPlace)?.fill(cell);
        if !cell.is_empty() {
            let head = self.heads.get_mut(slot).ok_or(NoSuchPlace)?;
            head.written = head.written.max(columns.end);
        }
        Ok(())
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
        let end = column + run.len();
        let cells = self
            .cells_of_mut(slot)
            .and_then(|cells| cells.get_mut(column..end))
            .ok_or(NoSuchPlace)?;
        for (cell, byte) in cells.iter_mut().zip(run) {
            *cell = pen.lettered_ascii(*byte);
        }
        let head = self.heads.get_mut(slot).ok_or(NoSuchPlace)?;
        head.written = head.written.max(end);
        Ok(())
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
        let slot = self.slot_of(row).ok_or(NoSuchPlace)?;
        let columns = self.columns;
        let cells = self.cells_of_mut(slot).ok_or(NoSuchPlace)?;
        if at >= columns {
            return Err(NoSuchPlace);
        }
        let by = by.min(columns - at);
        cells.copy_within(at..columns - by, at + by);
        cells.get_mut(at..at + by).ok_or(NoSuchPlace)?.fill(gap);
        // Cells that were under `written` may now lie anywhere up to
        // the row's end.
        self.heads.get_mut(slot).ok_or(NoSuchPlace)?.written = columns;
        Ok(())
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
        let slot = self.slot_of(row).ok_or(NoSuchPlace)?;
        let columns = self.columns;
        let cells = self.cells_of_mut(slot).ok_or(NoSuchPlace)?;
        if at >= columns {
            return Err(NoSuchPlace);
        }
        let by = by.min(columns - at);
        cells.copy_within(at + by..columns, at);
        cells
            .get_mut(columns - by..columns)
            .ok_or(NoSuchPlace)?
            .fill(gap);
        if !gap.is_empty() {
            self.heads.get_mut(slot).ok_or(NoSuchPlace)?.written = columns;
        }
        Ok(())
    }

    // An empty slot: one given back before, emptied as far as it was
    // written and no further, or one of a new block.
    fn take(&mut self) -> usize {
        let slot = self.free.pop().unwrap_or_else(|| {
            let first = self.heads.len();
            self.blocks
                .push(vec![Cell::EMPTY; self.a_block * self.columns]);
            self.heads.resize(first + self.a_block, Head::default());
            self.free.extend((first + 1..first + self.a_block).rev());
            first
        });
        self.empty(slot);
        slot
    }

    // The two steps in this order: the cells before `written` are
    // zeroed, and then `written` is nothing.
    fn empty(&mut self, slot: usize) {
        let written = self.heads.get(slot).map_or(0, |head| head.written);
        if let Some(cells) = self.cells_of_mut(slot) {
            let written = written.min(cells.len());
            if let Some(used) = cells.get_mut(..written) {
                used.fill(Cell::EMPTY);
            }
        }
        if let Some(head) = self.heads.get_mut(slot) {
            *head = Head::default();
        }
    }

    // A row made new takes `blank` in every cell where that is not
    // the empty cell: a row scrolled in under a pen with a
    // background.
    fn fresh(&mut self, blank: Cell) -> usize {
        let slot = self.take();
        if !blank.is_empty() {
            if let Some(cells) = self.cells_of_mut(slot) {
                cells.fill(blank);
            }
            if let Some(head) = self.heads.get_mut(slot) {
                head.written = self.columns;
            }
        }
        slot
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
                    self.free.push(left);
                }
            }
            let new = self.fresh(blank);
            // A row kept is one more above the screen.
            let above = waiting + usize::from(keep);
            self.order.insert(above + rows.end - 1, new);
        }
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
            self.free.push(left);
            let new = self.fresh(blank);
            self.order.insert(waiting + rows.start, new);
        }
        Ok(())
    }

    // The oldest rows that wait go, `most` of them at the most, and
    // their slots are used again. How many went.
    pub fn let_go(&mut self, most: usize) -> usize {
        let going = most.min(self.waiting());
        self.free.extend(self.order.drain(..going));
        going
    }

    // The screen is `by` rows taller: the newest rows that wait come
    // down to its top, and where none wait new rows are added at its
    // foot. A row new at a resize is empty, whatever the pen.
    pub fn taller(&mut self, by: usize) {
        for _ in 0..by {
            if self.waiting() == 0 {
                let new = self.take();
                self.order.push_back(new);
            }
            self.on_screen += 1;
        }
    }

    // The screen is `by` rows shorter, and keeps one row at the
    // least: its top rows go to wait.
    pub fn shorter(&mut self, by: usize) {
        self.on_screen -= by.min(self.on_screen.saturating_sub(1));
    }
}
