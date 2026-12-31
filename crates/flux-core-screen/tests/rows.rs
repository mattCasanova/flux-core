#![cfg(test)]

// The store of rows against a plain model of it: a list of rows, each
// a list of cells, moved about the slow way. After every step the two
// hold the same cells, and no cell at or past a row's `written` is
// anything but the empty cell.

use std::ops::Range;

use flux_core_screen::{Cell, Kind, Look, NoSuchPlace, Paint, Rows};

struct Seeded(u64);

impl Seeded {
    fn next(&mut self, under: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from((self.0 >> 33_u32) % u64::try_from(under).expect("a small bound"))
            .expect("under a small bound")
    }

    fn cell(&mut self) -> Cell {
        match self.next(4) {
            0 => Cell::EMPTY,
            1 => Cell::blank(Look {
                background: Paint::Indexed(u8::try_from(self.next(256)).expect("a byte")),
                ..Look::default()
            }),
            _ => Cell::new(
                char::from(b'a' + u8::try_from(self.next(26)).expect("a letter")),
                Kind::Ordinary,
                Look::default(),
            ),
        }
    }
}

struct Model {
    columns: usize,
    waiting: Vec<Vec<Cell>>,
    waiting_wraps: Vec<bool>,
    screen: Vec<Vec<Cell>>,
    wraps: Vec<bool>,
}

impl Model {
    fn new(columns: usize, rows: usize) -> Self {
        Self {
            columns,
            waiting: Vec::new(),
            waiting_wraps: Vec::new(),
            screen: vec![vec![Cell::EMPTY; columns]; rows],
            wraps: vec![false; rows],
        }
    }

    fn scroll_up(&mut self, rows: Range<usize>, by: usize, blank: Cell, keep: bool) {
        let (from, to) = (rows.start, rows.end);
        for _ in 0..by.min(to - from) {
            let left = self.screen.remove(from);
            let wrapped = self.wraps.remove(from);
            if keep {
                self.waiting.push(left);
                self.waiting_wraps.push(wrapped);
            }
            self.screen.insert(to - 1, vec![blank; self.columns]);
            self.wraps.insert(to - 1, false);
        }
    }

    fn scroll_down(&mut self, rows: Range<usize>, by: usize, blank: Cell) {
        let (from, to) = (rows.start, rows.end);
        for _ in 0..by.min(to - from) {
            self.screen.remove(to - 1);
            self.wraps.remove(to - 1);
            self.screen.insert(from, vec![blank; self.columns]);
            self.wraps.insert(from, false);
        }
    }

    fn taller(&mut self, by: usize) {
        for _ in 0..by {
            if let Some(row) = self.waiting.pop() {
                self.screen.insert(0, row);
                self.wraps
                    .insert(0, self.waiting_wraps.pop().expect("one for each row"));
            } else {
                self.screen.push(vec![Cell::EMPTY; self.columns]);
                self.wraps.push(false);
            }
        }
    }

    fn shorter(&mut self, by: usize) {
        for _ in 0..by.min(self.screen.len() - 1) {
            self.waiting.push(self.screen.remove(0));
            self.waiting_wraps.push(self.wraps.remove(0));
        }
    }
}

fn agree(rows: &Rows, model: &Model, step: &str) {
    assert_eq!(rows.on_screen(), model.screen.len(), "{step}");
    assert_eq!(rows.waiting(), model.waiting.len(), "{step}");
    for (row, wanted) in model.screen.iter().enumerate() {
        let cells = rows.cells(row).expect("a row of the screen");
        assert_eq!(cells, wanted.as_slice(), "row {row} after {step}");
        assert_eq!(
            rows.wraps(row),
            model.wraps.get(row).copied(),
            "row {row} after {step}"
        );
        let written = rows.written(row).expect("a row of the screen");
        let past = cells.get(written..).expect("no further than the width");
        assert!(
            past.iter().all(|cell| cell.is_empty()),
            "row {row} holds a cell past its `written` of {written} after {step}"
        );
    }
    for (nth, wanted) in model.waiting.iter().enumerate() {
        let cells = rows.waiting_cells(nth).expect("a row that waits");
        assert_eq!(cells, wanted.as_slice(), "waiting row {nth} after {step}");
    }
}

// A step that changes cells of one row, or its wrap.
fn in_a_row(seeded: &mut Seeded, rows: &mut Rows, model: &mut Model) -> String {
    let columns = model.columns;
    let (row, column, cell) = (
        seeded.next(model.screen.len()),
        seeded.next(columns),
        seeded.cell(),
    );
    let by = 1 + seeded.next(columns);
    let cells = model.screen.get_mut(row).expect("there");
    match seeded.next(8) {
        0 => {
            let wraps = seeded.next(2) == 0;
            rows.set_wraps(row, wraps).expect("on the screen");
            *model.wraps.get_mut(row).expect("there") = wraps;
            format!("wraps {row} {wraps}")
        }
        1 => {
            let end = column + 1 + seeded.next(columns - column);
            rows.fill(row, column..end, cell).expect("on the screen");
            cells.get_mut(column..end).expect("there").fill(cell);
            format!("fill {row} {column}..{end}")
        }
        2 => {
            rows.shift_right(row, column, by, cell)
                .expect("on the screen");
            for _ in 0..by.min(columns - column) {
                cells.pop();
                cells.insert(column, cell);
            }
            format!("shift right {row} {column} by {by}")
        }
        3 => {
            rows.shift_left(row, column, by, cell)
                .expect("on the screen");
            for _ in 0..by.min(columns - column) {
                cells.remove(column);
                cells.push(cell);
            }
            format!("shift left {row} {column} by {by}")
        }
        _ => {
            rows.put(row, column, cell).expect("on the screen");
            *cells.get_mut(column).expect("there") = cell;
            format!("put {row} {column}")
        }
    }
}

// A step that changes which row is where.
fn among_rows(seeded: &mut Seeded, rows: &mut Rows, model: &mut Model) -> String {
    let height = model.screen.len();
    let (cell, by) = (seeded.cell(), 1 + seeded.next(height + 2));
    let from = seeded.next(height);
    let to = from + 1 + seeded.next(height - from);
    match seeded.next(6) {
        0..=1 => {
            let keep = from == 0 && seeded.next(2) == 0;
            rows.scroll_up(from..to, by, cell, keep)
                .expect("on the screen");
            model.scroll_up(from..to, by, cell, keep);
            format!("scroll up {from}..{to} by {by}, kept: {keep}")
        }
        2 => {
            rows.scroll_down(from..to, by, cell).expect("on the screen");
            model.scroll_down(from..to, by, cell);
            format!("scroll down {from}..{to} by {by}")
        }
        3 => {
            let gone = rows.let_go(by);
            assert_eq!(gone, by.min(model.waiting.len()));
            model.waiting.drain(..gone);
            model.waiting_wraps.drain(..gone);
            format!("let go {by}")
        }
        4 if height < 40 => {
            rows.taller(by.min(5));
            model.taller(by.min(5));
            format!("taller by {}", by.min(5))
        }
        _ => {
            rows.shorter(by);
            model.shorter(by);
            format!("shorter by {by}")
        }
    }
}

fn one_step(seeded: &mut Seeded, rows: &mut Rows, model: &mut Model) -> String {
    if seeded.next(3) == 0 {
        among_rows(seeded, rows, model)
    } else {
        in_a_row(seeded, rows, model)
    }
}

#[test]
fn the_store_holds_what_a_plain_list_of_rows_holds_and_nothing_past_written() {
    for seed in 0..300_u64 {
        let mut seeded = Seeded(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let (columns, height) = (1 + seeded.next(12), 1 + seeded.next(8));
        let mut rows = Rows::new(columns, height);
        let mut model = Model::new(columns, height);
        agree(&rows, &model, "made");
        for _ in 0..400_u32 {
            let step = one_step(&mut seeded, &mut rows, &mut model);
            agree(&rows, &model, &format!("seed {seed}: {step}"));
        }
    }
}

// More rows than one block holds, so that slots are cut from several
// and used again across them.
#[test]
fn rows_past_one_block_are_kept_and_used_again() {
    let columns = 40_000;
    let mut rows = Rows::new(columns, 3);
    let mark = Cell::new('x', Kind::Ordinary, Look::default());
    for nth in 0..20_usize {
        rows.put(2, nth, mark).expect("on the screen");
        rows.scroll_up(0..3, 1, Cell::EMPTY, true)
            .expect("on the screen");
        if nth % 3 == 0 {
            let waited = rows.waiting();
            assert_eq!(rows.let_go(2), waited.min(2));
        }
        let foot = rows.cells(2).expect("the last row");
        assert!(
            foot.iter().all(|cell| cell.is_empty()),
            "a row used again is empty"
        );
    }
}

#[test]
fn a_place_off_the_screen_is_refused() {
    let mut rows = Rows::new(4, 2);
    let cell = Cell::new('x', Kind::Ordinary, Look::default());
    assert_eq!(rows.put(2, 0, cell), Err(NoSuchPlace));
    assert_eq!(rows.put(0, 4, cell), Err(NoSuchPlace));
    assert_eq!(rows.fill(0, 2..5, cell), Err(NoSuchPlace));
    assert_eq!(rows.scroll_up(0..3, 1, cell, false), Err(NoSuchPlace));
    assert!(rows.cells(2).is_none());
    assert_eq!(rows.put(1, 3, cell), Ok(()));
}
