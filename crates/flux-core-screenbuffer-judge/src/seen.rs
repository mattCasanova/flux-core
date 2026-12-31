use alacritty_terminal::Grid;
use alacritty_terminal::grid::{Cursor, Dimensions};
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::cell::{Cell, Flags};
use alacritty_terminal::vte::ansi::{CharsetIndex, Color, NamedColor, StandardCharset};
use flux_core_screenbuffer::{Kind, Look, Marks, Paint, Underline};

use crate::constants::{BACKGROUND, FOREGROUND};
use crate::held::{SeenCell, SeenCursor, SeenRow, SeenScreen};

pub(crate) fn screen(grid: &Grid<Cell>) -> SeenScreen {
    SeenScreen {
        rows: (0..grid.screen_lines())
            .filter_map(|row| i32::try_from(row).ok())
            .map(|row| seen_row(grid, Line(row)))
            .collect(),
        cursor: cursor(&grid.cursor),
        saved: cursor(&grid.saved_cursor),
    }
}

// The rows above a screen, the oldest first.
pub(crate) fn above(grid: &Grid<Cell>) -> Vec<SeenRow> {
    let kept = i32::try_from(grid.history_size()).unwrap_or(i32::MAX);
    (1..=kept)
        .rev()
        .map(|back| seen_row(grid, Line(-back)))
        .collect()
}

pub(crate) fn seen_row(grid: &Grid<Cell>, line: Line) -> SeenRow {
    let row = &grid[line];
    let cells: Vec<SeenCell> = (0..grid.columns())
        .map(|column| seen_cell(&row[Column(column)]))
        .collect();
    SeenRow {
        wraps: row
            .last()
            .is_some_and(|cell| cell.flags.contains(Flags::WRAPLINE)),
        cells,
    }
}

fn seen_cell(cell: &Cell) -> SeenCell {
    let kind = if cell.flags.contains(Flags::WIDE_CHAR) {
        Kind::Wide
    } else if cell.flags.contains(Flags::WIDE_CHAR_SPACER) {
        Kind::WideSpare
    } else if cell.flags.contains(Flags::LEADING_WIDE_CHAR_SPACER) {
        Kind::EdgeSpare
    } else {
        Kind::Ordinary
    };
    SeenCell {
        character: cell.c,
        kind,
        look: look(cell),
        joined: cell.zerowidth().map_or_default(<[char]>::to_vec),
        link: cell.hyperlink().map(|link| link.uri().to_owned()),
    }
}

fn look(cell: &Cell) -> Look {
    let marks = [
        (Flags::BOLD, Marks::BOLD),
        (Flags::ITALIC, Marks::ITALIC),
        (Flags::DIM, Marks::DIM),
        (Flags::INVERSE, Marks::INVERSE),
        (Flags::HIDDEN, Marks::HIDDEN),
        (Flags::STRIKEOUT, Marks::STRUCK),
    ]
    .into_iter()
    .filter(|(flag, _)| cell.flags.contains(*flag))
    .fold(Marks::NONE, |marks, (_, mark)| marks.with(mark));
    let underline = [
        (Flags::UNDERLINE, Underline::Single),
        (Flags::DOUBLE_UNDERLINE, Underline::Double),
        (Flags::UNDERCURL, Underline::Curly),
        (Flags::DOTTED_UNDERLINE, Underline::Dotted),
        (Flags::DASHED_UNDERLINE, Underline::Dashed),
    ]
    .into_iter()
    .find(|(flag, _)| cell.flags.contains(*flag))
    .map_or(Underline::None, |(_, underline)| underline);
    Look {
        foreground: paint(cell.fg, FOREGROUND),
        background: paint(cell.bg, BACKGROUND),
        marks,
        underline,
        underline_color: cell
            .underline_color()
            .map_or(Paint::Default, |color| paint(color, usize::MAX)),
    }
}

// The library's color as the core's. `unasked` is the library's
// number for what this field holds when no color was asked. A name
// past the first 256 that is not that one is no color a program can
// ask for by the core's parser; it is kept apart from every color
// that is, so that a compare fails on it.
fn paint(color: Color, unasked: usize) -> Paint {
    match color {
        Color::Named(name) if number(name) == unasked => Paint::Default,
        Color::Named(name) => {
            Paint::Named(u8::try_from(number(name)).unwrap_or_else(|_| low_byte(number(name))))
        }
        Color::Indexed(index) => Paint::Indexed(index),
        Color::Spec(rgb) => Paint::Rgb {
            red: rgb.r,
            green: rgb.g,
            blue: rgb.b,
        },
    }
}

#[expect(
    clippy::as_conversions,
    reason = "the library's enum has no other way to its number"
)]
const fn number(name: NamedColor) -> usize {
    name as usize
}

fn low_byte(number: usize) -> u8 {
    number.to_le_bytes().first().copied().unwrap_or(u8::MAX)
}

fn cursor(cursor: &Cursor<Cell>) -> SeenCursor {
    SeenCursor {
        row: usize::try_from(cursor.point.line.0).unwrap_or(usize::MAX),
        column: cursor.point.column.0,
        pen: look(&cursor.template),
        wrap_owed: cursor.input_needs_wrap,
        line_drawing: [
            CharsetIndex::G0,
            CharsetIndex::G1,
            CharsetIndex::G2,
            CharsetIndex::G3,
        ]
        .map(|slot| cursor.charsets[slot] == StandardCharset::SpecialCharacterAndLineDrawing),
    }
}
