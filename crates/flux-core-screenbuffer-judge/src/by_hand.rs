use alacritty_terminal::Term;
use alacritty_terminal::grid::{Cursor, Dimensions as _, Grid};
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::term::Config;
use alacritty_terminal::term::cell::{Cell, Flags};
use alacritty_terminal::term::test::TermSize;

use crate::hears::Hears;
use crate::held::SeenRow;
use crate::lines::is_blank;
use crate::seen::seen_row;

// What Flux does today to the library's grid with its own hands,
// written down: the library has no call for any of it. The core has
// one for each, and is held to these.

fn line(row: usize) -> Line {
    Line(i32::try_from(row).unwrap_or(i32::MAX))
}

fn cursor_row(grid: &Grid<Cell>) -> usize {
    usize::try_from(grid.cursor.point.line.0).unwrap_or(0)
}

// A line starts at the cursor's row: the row above it, which may be
// one above the screen, wraps onto it no longer.
pub(crate) fn line_starts_at_the_cursor(term: &mut Term<Hears>) {
    let grid = term.grid_mut();
    let above: Line = grid.cursor.point.line - 1_i32;
    if above >= grid.topmost_line() {
        let last = Column(grid.columns() - 1);
        grid[above][last].flags.remove(Flags::WRAPLINE);
    }
}

pub(crate) fn put_cursor(term: &mut Term<Hears>, row: usize, column: usize) {
    let grid = term.grid_mut();
    grid.cursor.point = Point::new(line(row), Column(column));
    grid.cursor.input_needs_wrap = false;
}

pub(crate) fn cursor_to_row(term: &mut Term<Hears>, row: usize) {
    term.grid_mut().cursor.point.line = line(row);
}

// The newest rows above the screen, on a screen so many rows taller,
// which the library brings down for it. Then the size is what it
// was, and rows at the foot are cut. The library keeps fewer rows
// after growing a screen, so how many it keeps is said again.
pub(crate) fn bring_down<Then: FnOnce(&mut Term<Hears>)>(
    term: &mut Term<Hears>,
    config: &Config,
    rows: usize,
    then: Then,
) {
    let (columns, was) = (term.columns(), term.screen_lines());
    term.resize(TermSize::new(columns, was + rows));
    then(term);
    term.resize(TermSize::new(columns, was));
    term.set_options(config.clone());
}

// Every row above the screen and so many of its first, read where
// they are and blanked; the library lets go of those above, and
// while it keeps none its own scroll of the whole screen moves up
// what stays.
pub(crate) fn take_from_the_top(
    term: &mut Term<Hears>,
    config: &Config,
    of_the_screen: usize,
) -> Vec<SeenRow> {
    let grid = term.grid();
    let (first, waiting) = (grid.topmost_line(), grid.history_size());
    let count = waiting + of_the_screen;
    let mut rows: Vec<SeenRow> = (0..count)
        .map(|down| seen_row(grid, first + down))
        .collect();
    if let Some(last) = rows.last_mut() {
        last.wraps = false;
    }
    blank(term.grid_mut(), first, count);
    term.set_options(Config {
        scrolling_history: 0,
        ..config.clone()
    });
    let emptied = term.grid_mut();
    let end = Line(0) + emptied.screen_lines();
    emptied.scroll_up(&(Line(0)..end), of_the_screen);
    blank(emptied, end - of_the_screen, of_the_screen);
    move_up(&mut emptied.cursor, of_the_screen);
    move_up(&mut emptied.saved_cursor, of_the_screen);
    term.set_options(config.clone());
    rows
}

pub(crate) fn leave_empty(term: &mut Term<Hears>) {
    let grid = term.grid_mut();
    blank(grid, Line(0), grid.screen_lines());
    grid.cursor.point = Point::default();
    grid.cursor.input_needs_wrap = false;
}

// The lower of the cursor's row and the last with anything on it,
// as Flux reads a row: one that wraps holds something, and one that
// does not holds what is left with the room at its end taken off.
pub(crate) fn last_written(grid: &Grid<Cell>) -> usize {
    let with_anything = (0..grid.screen_lines())
        .rev()
        .find(|down| {
            let row = seen_row(grid, line(*down));
            row.wraps || row.cells.iter().any(|cell| !is_blank(cell))
        })
        .map_or(0, |last| last + 1);
    let come_to = cursor_row(grid) + usize::from(grid.cursor.point.column > Column(0));
    with_anything.max(come_to)
}

fn blank(grid: &mut Grid<Cell>, first: Line, rows: usize) {
    for down in 0..rows {
        for cell in &mut grid[first + down] {
            *cell = Cell::default();
        }
    }
}

fn move_up(cursor: &mut Cursor<Cell>, count: usize) {
    if cursor.point.line >= count {
        cursor.point.line -= count;
    } else {
        cursor.point.line = Line(0);
        cursor.input_needs_wrap = false;
    }
}
