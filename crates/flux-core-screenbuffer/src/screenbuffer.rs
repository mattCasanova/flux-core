use std::ops::Range;

use flux_core_parser::{Charset, CursorShape, Pushes, Rgb};

use crate::answers::Answer;
use crate::callers;
use crate::cell::Cell;
use crate::constants::{COLORS, DRAWN, FEWEST_COLUMNS, FIRST_DRAWN, WIDEST};
use crate::cursor::Cursor;
use crate::modes::Modes;
use crate::moves::tab_stops_at_first;
use crate::resize;
use crate::rows::{Changed, NoSuchPlace, Rows};

// One of the two screens a program can write to, less what the two
// share.
#[derive(Clone, Debug)]
pub struct Side {
    pub(crate) rows: Rows,
    pub(crate) cursor: Cursor,
    pub(crate) saved: Cursor,
}

impl Side {
    #[must_use]
    pub const fn rows(&self) -> &Rows {
        &self.rows
    }

    #[must_use]
    pub const fn cursor(&self) -> Cursor {
        self.cursor
    }

    #[must_use]
    pub const fn saved_cursor(&self) -> Cursor {
        self.saved
    }
}

// What a program has asked of the cursor's shape and of its
// blinking. `None` is "nothing asked": whoever draws the cursor has
// its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CursorAsked {
    pub shape: Option<CursorShape>,
    pub blinks: Option<bool>,
}

// The screen buffer: the cells of the screen a program writes to,
// held in memory, with the rows that have left its top. It draws
// nothing. It answers the parser's calls, and does for each what
// the library's does for it: the tests hold the two to each other,
// cell for cell.
#[derive(Clone, Debug)]
pub struct ScreenBuffer {
    pub(crate) rows: Rows,
    pub(crate) cursor: Cursor,
    // The cursor as a program last asked for it to be kept.
    pub(crate) saved: Cursor,
    // The screen that is not in front: the other one, or the first
    // while the other is in front. The rows that wait are the first
    // screen's.
    pub(crate) behind: Side,
    // Which of the cursor's four sets a character is drawn from.
    pub(crate) in_use: usize,
    pub(crate) tabs: Vec<bool>,
    pub(crate) region: Range<usize>,
    pub(crate) modes: Modes,
    pub(crate) cursor_asked: CursorAsked,
    pub(crate) title: Option<String>,
    pub(crate) titles_set: u64,
    // The titles put by, the oldest first.
    pub(crate) title_stack: Vec<Option<String>>,
    // The colors a program has set, by their numbers.
    pub(crate) colors: Vec<Option<Rgb>>,
    pub(crate) answers: Vec<Answer>,
    // Off, every character is written the plain way: for the tests
    // that hold the straight way of writing a run to the plain one.
    pub(crate) quick: bool,
    // How many runs were written straight.
    pub(crate) straight: u64,
    // How many times the screen found itself somewhere it cannot be:
    // a row or column it does not have. It carries on, and a test
    // holds this at nought.
    faults: u64,
}

impl ScreenBuffer {
    #[must_use]
    pub fn new(columns: usize, rows: usize) -> Self {
        let rows = Rows::new(columns.max(FEWEST_COLUMNS), rows);
        Self {
            cursor: Cursor::default(),
            saved: Cursor::default(),
            behind: Side {
                rows: Rows::new(rows.columns(), rows.on_screen()),
                cursor: Cursor::default(),
                saved: Cursor::default(),
            },
            in_use: 0,
            tabs: tab_stops_at_first(rows.columns()),
            cursor_asked: CursorAsked::default(),
            title: None,
            titles_set: 0,
            title_stack: Vec::new(),
            colors: vec![None; COLORS],
            answers: Vec::new(),
            region: 0..rows.on_screen(),
            modes: Modes::AT_FIRST,
            quick: true,
            straight: 0,
            faults: 0,
            rows,
        }
    }

    // A screen that writes every character the plain way.
    #[must_use]
    pub fn plain_only(columns: usize, rows: usize) -> Self {
        Self {
            quick: false,
            ..Self::new(columns, rows)
        }
    }

    // How many runs were written straight into cells.
    #[must_use]
    pub const fn runs_written_straight(&self) -> u64 {
        self.straight
    }

    #[must_use]
    pub const fn rows(&self) -> &Rows {
        &self.rows
    }

    #[must_use]
    pub const fn cursor(&self) -> Cursor {
        self.cursor
    }

    #[must_use]
    pub const fn saved_cursor(&self) -> Cursor {
        self.saved
    }

    #[must_use]
    pub const fn charset_in_use(&self) -> usize {
        self.in_use
    }

    // The columns a tab stops at.
    #[must_use]
    pub fn tab_stops(&self) -> Vec<usize> {
        self.tabs
            .iter()
            .enumerate()
            .filter_map(|(column, stops)| stops.then_some(column))
            .collect()
    }

    // The rows a line feed at their foot scrolls.
    #[must_use]
    pub fn region(&self) -> Range<usize> {
        self.region.clone()
    }

    // The oldest rows that wait above the first screen are let go,
    // `most` of them at the most. How many went. The caller has
    // seen to its cap, and `passed` counts from here.
    pub fn let_go(&mut self, most: usize) -> usize {
        let first = if self.modes.has(Modes::OTHER_SCREEN) {
            &mut self.behind.rows
        } else {
            &mut self.rows
        };
        let gone = first.let_go(most);
        first.counted_afresh();
        gone
    }

    const fn first_screen(&self) -> &Rows {
        if self.modes.has(Modes::OTHER_SCREEN) {
            &self.behind.rows
        } else {
            &self.rows
        }
    }

    // The buffer drops no row of its own accord. Its caller keeps a
    // cap, counted in cells, by handing it no more bytes than
    // `budget` says and making room before a stop that `may_push`.
    // These say where the buffer stands against that cap.
    //
    // The cells of the rows that wait.
    #[must_use]
    pub fn cells_waiting(&self) -> usize {
        let first = self.first_screen();
        first.waiting() * first.columns()
    }

    // How many bytes with no stop among them may be read under a cap:
    // a byte sends one row up at the most.
    #[must_use]
    pub fn budget(&self, cap: usize) -> usize {
        cap.saturating_sub(self.cells_waiting()) / self.rows.columns()
    }

    // By how many cells the rows that wait have passed a cap at any
    // time since the caller last let rows go: nought for a caller
    // that kept to it. Rows a program itself had let go since then
    // are counted: they waited. Rows taken from the top are let go,
    // and so the count starts again there; and at a new size, where
    // the rows that wait are laid out again and are other rows.
    #[must_use]
    pub const fn passed(&self, cap: usize) -> usize {
        let first = self.first_screen();
        (first.most_waiting() * first.columns()).saturating_sub(cap)
    }

    // The most rows a stop may send up, on this screen as it is.
    #[must_use]
    pub fn may_push(&self, pushes: Pushes) -> usize {
        let rows = self.rows.on_screen();
        if self.modes.has(Modes::OTHER_SCREEN) {
            return 0;
        }
        match pushes {
            Pushes::Rows(count) => rows.min(usize::from(count)),
            Pushes::Screen => rows,
            // A wide character takes two cells, and a row holds one
            // at the least.
            Pushes::Characters(count) => {
                usize::from(count) / (self.rows.columns() / WIDEST).max(1) + 1
            }
        }
    }

    // The screen is another size (`resize.rs`).
    pub fn resize(&mut self, columns: usize, rows: usize) {
        resize::resize(self, columns, rows);
    }

    // What a caller does to the screen in front with no byte read
    // (`callers.rs`). A line starts at this row of the screen.
    pub fn line_starts_at(&mut self, row: usize) {
        callers::line_starts_at(self, row);
    }

    // The cursor is here, and owes no wrap.
    pub fn put_cursor(&mut self, row: usize, column: usize) {
        callers::put_cursor(self, row, column);
    }

    pub fn cursor_to_row(&mut self, row: usize) {
        callers::cursor_to_row(self, row);
    }

    // The newest rows that wait come down onto the screen's top, and
    // as many leave its foot for good: how many came.
    pub fn bring_down(&mut self, most: usize) -> usize {
        callers::bring_down(self, most)
    }

    // Every row that waits and so many of the screen's first leave
    // for good, each given as it goes, oldest first: how many went.
    // What stays moves to the screen's top.
    pub fn take_from_the_top<Each: FnMut(&[Cell])>(
        &mut self,
        of_the_screen: usize,
        each: Each,
    ) -> usize {
        callers::take_from_the_top(self, of_the_screen, each)
    }

    pub fn leave_empty(&mut self) {
        callers::leave_empty(self);
    }

    // How many rows of the screen a program has come to.
    #[must_use]
    pub fn last_written(&self) -> usize {
        callers::last_written(self)
    }

    // What has changed on the screen in front since this was last
    // asked: for whoever draws it, to draw no more than that.
    pub fn take_changed(&mut self) -> Changed {
        self.rows.take_changed()
    }

    // The first screen, while the other one is in front of it.
    #[must_use]
    pub const fn behind(&self) -> Option<&Side> {
        if self.modes.has(Modes::OTHER_SCREEN) {
            Some(&self.behind)
        } else {
            None
        }
    }

    #[must_use]
    pub const fn modes(&self) -> Modes {
        self.modes
    }

    #[must_use]
    pub const fn cursor_asked(&self) -> CursorAsked {
        self.cursor_asked
    }

    #[must_use]
    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    // How many times a program has set the title or put one back: a
    // number that only grows, so a caller that reads it before and
    // after knows a title was set though it is the same one. A
    // reset takes the title away and is not counted.
    #[must_use]
    pub const fn titles_set(&self) -> u64 {
        self.titles_set
    }

    // The titles put by, the oldest first.
    #[must_use]
    pub fn title_stack(&self) -> &[Option<String>] {
        &self.title_stack
    }

    // A color a program has set, by its number: `None` where it set
    // none, or took its own back.
    #[must_use]
    pub fn color(&self, index: usize) -> Option<Rgb> {
        self.colors.get(index).copied().flatten()
    }

    // The answers owed to the program and not yet taken.
    #[must_use]
    pub fn answers(&self) -> &[Answer] {
        &self.answers
    }

    // The answers owed, for the caller to write back: they are owed
    // no longer.
    pub fn take_answers(&mut self) -> Vec<Answer> {
        std::mem::take(&mut self.answers)
    }

    // How many rows there is room made for, on both screens and
    // above them: what the buffer holds of memory, in rows.
    #[must_use]
    pub const fn rows_made(&self) -> usize {
        self.rows.slots.made() + self.behind.rows.slots.made()
    }

    // The room of rows no longer held, on both screens, goes back to
    // the system, and `rows_made` falls by as many: how many that
    // is. For the caller to ask once many rows have gone for good,
    // and not each time a few do, as room given back and wanted
    // again is made again.
    pub fn release_spare(&mut self) -> usize {
        self.rows.release_spare() + self.behind.rows.release_spare()
    }

    #[must_use]
    pub const fn faults(&self) -> u64 {
        self.faults
    }

    pub(crate) const fn last_column(&self) -> usize {
        self.rows.columns() - 1
    }

    pub(crate) const fn done(&mut self, result: Result<(), NoSuchPlace>) {
        if result.is_err() {
            self.faults += 1;
        }
    }

    pub(crate) fn under_the_cursor(&mut self) -> Cell {
        let found = self.rows.cell(self.cursor.row, self.cursor.column);
        if found.is_none() {
            self.faults += 1;
        }
        found.unwrap_or(Cell::EMPTY)
    }

    // What a row is filled with when a program's own doing empties
    // it: nothing, in the pen's background.
    pub(crate) const fn blank(&self) -> Cell {
        self.cursor.pen.background_alone()
    }

    pub(crate) fn drawn(&self, character: char) -> char {
        if self.cursor.charsets.get(self.in_use) != Some(&Charset::LineDrawing) {
            return character;
        }
        u32::from(character)
            .checked_sub(FIRST_DRAWN)
            .and_then(|nth| usize::try_from(nth).ok())
            .and_then(|nth| DRAWN.get(nth))
            .copied()
            .unwrap_or(character)
    }
}
