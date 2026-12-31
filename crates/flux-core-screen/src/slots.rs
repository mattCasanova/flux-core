use std::ops::Range;

use crate::cell::Cell;
use crate::constants::BLOCK_BYTES;
use crate::rows::NoSuchPlace;

// What is kept of a row beside its cells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Head {
    // No cell at or past this column is anything but the empty cell.
    // It may be too large, which costs time. Too small would leave
    // old text on a row used again.
    pub(crate) written: usize,
}

// Where cells live: each row a slot of the screen's width, cut from
// large blocks, with its head beside it. A slot given back is used
// again, emptied only as far as it was written.
//
// Every store of a cell is made here, and each keeps `written` true.
// Nothing hands out a row that can be written round them.
#[derive(Clone, Debug)]
pub(crate) struct Slots {
    columns: usize,
    // A block holds a power of two of rows, so that a slot's block
    // and its place there are a shift and a mask: a row is found for
    // every run written, and a division there showed in the count.
    block_shift: u32,
    blocks: Vec<Vec<Cell>>,
    heads: Vec<Head>,
    free: Vec<usize>,
}

impl Slots {
    pub(crate) fn new(columns: usize) -> Self {
        let columns = columns.max(1);
        Self {
            columns,
            block_shift: (BLOCK_BYTES / (size_of::<Cell>() * columns)).max(1).ilog2(),
            blocks: Vec::new(),
            heads: Vec::new(),
            free: Vec::new(),
        }
    }

    pub(crate) const fn columns(&self) -> usize {
        self.columns
    }

    const fn a_block(&self) -> usize {
        1 << self.block_shift
    }

    pub(crate) fn cells(&self, slot: usize) -> Option<&[Cell]> {
        let within = (slot & (self.a_block() - 1)) * self.columns;
        self.blocks
            .get(slot >> self.block_shift)?
            .get(within..within + self.columns)
    }

    fn cells_mut(&mut self, slot: usize) -> Option<&mut [Cell]> {
        let within = (slot & (self.a_block() - 1)) * self.columns;
        self.blocks
            .get_mut(slot >> self.block_shift)?
            .get_mut(within..within + self.columns)
    }

    pub(crate) fn head(&self, slot: usize) -> Option<Head> {
        self.heads.get(slot).copied()
    }

    fn wrote_to(&mut self, slot: usize, end: usize) -> Result<(), NoSuchPlace> {
        let head = self.heads.get_mut(slot).ok_or(NoSuchPlace)?;
        head.written = head.written.max(end);
        Ok(())
    }

    // The same cell in each column of a stretch.
    pub(crate) fn fill(
        &mut self,
        slot: usize,
        columns: Range<usize>,
        cell: Cell,
    ) -> Result<(), NoSuchPlace> {
        let written = self.heads.get(slot).ok_or(NoSuchPlace)?.written;
        // Past `written` the cells are empty already.
        let stored = if cell.is_empty() {
            columns.start..columns.end.min(written).max(columns.start)
        } else {
            columns.clone()
        };
        let cells = self.cells_mut(slot).ok_or(NoSuchPlace)?;
        if columns.end > cells.len() {
            return Err(NoSuchPlace);
        }
        cells.get_mut(stored).ok_or(NoSuchPlace)?.fill(cell);
        if cell.is_empty() {
            Ok(())
        } else {
            self.wrote_to(slot, columns.end)
        }
    }

    pub(crate) fn write_run(
        &mut self,
        slot: usize,
        column: usize,
        run: &[u8],
        pen: Cell,
    ) -> Result<(), NoSuchPlace> {
        let end = column + run.len();
        let cells = self
            .cells_mut(slot)
            .and_then(|cells| cells.get_mut(column..end))
            .ok_or(NoSuchPlace)?;
        for (cell, byte) in cells.iter_mut().zip(run) {
            *cell = pen.lettered_ascii(*byte);
        }
        self.wrote_to(slot, end)
    }

    // A stretch of a row handed over to be written from its start
    // on; how many cells were written comes back. The row is found
    // once for a run, to be looked at and written both.
    pub(crate) fn write_within<Write: FnOnce(&mut [Cell]) -> usize>(
        &mut self,
        slot: usize,
        columns: Range<usize>,
        write: Write,
    ) -> Result<usize, NoSuchPlace> {
        let start = columns.start;
        let cells = self
            .cells_mut(slot)
            .and_then(|cells| cells.get_mut(columns))
            .ok_or(NoSuchPlace)?;
        let most = cells.len();
        let written = write(cells).min(most);
        self.wrote_to(slot, start + written)?;
        Ok(written)
    }

    // The row's cells handed over to be changed in any way. What was
    // under `written` may then lie anywhere, so the whole row counts
    // as written.
    pub(crate) fn rework<Change: FnOnce(&mut [Cell])>(
        &mut self,
        slot: usize,
        change: Change,
    ) -> Result<(), NoSuchPlace> {
        change(self.cells_mut(slot).ok_or(NoSuchPlace)?);
        self.wrote_to(slot, self.columns)
    }

    // An empty slot: one given back before, or one of a new block.
    // The two steps of emptying in this order: the cells before
    // `written` are zeroed, and then `written` is nothing.
    pub(crate) fn take(&mut self) -> usize {
        let slot = self.free.pop().unwrap_or_else(|| {
            let first = self.heads.len();
            let a_block = self.a_block();
            self.blocks.push(vec![Cell::EMPTY; a_block * self.columns]);
            self.heads.resize(first + a_block, Head::default());
            self.free.extend((first + 1..first + a_block).rev());
            first
        });
        let written = self.heads.get(slot).map_or(0, |head| head.written);
        if let Some(used) = self
            .cells_mut(slot)
            .and_then(|cells| cells.get_mut(..written))
        {
            used.fill(Cell::EMPTY);
        }
        if let Some(head) = self.heads.get_mut(slot) {
            *head = Head::default();
        }
        slot
    }

    // A slot taken and filled with `blank`, where that is not the
    // empty cell: a row scrolled in under a pen with a background.
    pub(crate) fn fresh(&mut self, blank: Cell) -> usize {
        let slot = self.take();
        if !blank.is_empty() {
            if let Some(cells) = self.cells_mut(slot) {
                cells.fill(blank);
            }
            if let Some(head) = self.heads.get_mut(slot) {
                head.written = self.columns;
            }
        }
        slot
    }

    pub(crate) fn give_back<Given: IntoIterator<Item = usize>>(&mut self, slots: Given) {
        self.free.extend(slots);
    }
}
