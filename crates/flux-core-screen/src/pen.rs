use flux_core_parser::{Color, Look as Change, Named};

use crate::cell::Cell;
use crate::constants::{NAMED_BACKGROUND, NAMED_FOREGROUND};
use crate::look::{Marks, Underline};
use crate::paint::Paint;

// The pen after one change a program asked for. A change the screen
// keeps nothing of (a blink) leaves it as it was.
//
// The pen is a cell with no character, and a change is made in the
// cell's own bits: a program that colors each cell apart changes the
// pen as often as it writes, and packing a whole look for each
// showed in the count.
pub(crate) const fn changed(pen: Cell, change: Change) -> Cell {
    match change {
        Change::Reset => Cell::EMPTY,
        Change::Foreground(color) => pen.with_foreground(paint(color, Named::Foreground)),
        Change::Background(color) => pen.with_background(paint(color, Named::Background)),
        Change::UnderlineColor(Some(color)) => {
            pen.with_underline_color(paint(color, Named::Foreground))
        }
        Change::UnderlineColor(None) => pen.with_underline_color(Paint::Default),
        Change::Bold => pen.marked(Marks::BOLD),
        Change::Dim => pen.marked(Marks::DIM),
        Change::Italic => pen.marked(Marks::ITALIC),
        Change::Reverse => pen.marked(Marks::INVERSE),
        Change::Hidden => pen.marked(Marks::HIDDEN),
        Change::Strike => pen.marked(Marks::STRUCK),
        Change::CancelBold => pen.unmarked(Marks::BOLD),
        Change::CancelBoldDim => pen.unmarked(Marks::BOLD.with(Marks::DIM)),
        Change::CancelItalic => pen.unmarked(Marks::ITALIC),
        Change::CancelReverse => pen.unmarked(Marks::INVERSE),
        Change::CancelHidden => pen.unmarked(Marks::HIDDEN),
        Change::CancelStrike => pen.unmarked(Marks::STRUCK),
        Change::Underline => pen.with_underline(Underline::Single),
        Change::DoubleUnderline => pen.with_underline(Underline::Double),
        Change::Undercurl => pen.with_underline(Underline::Curly),
        Change::DottedUnderline => pen.with_underline(Underline::Dotted),
        Change::DashedUnderline => pen.with_underline(Underline::Dashed),
        Change::CancelUnderline => pen.with_underline(Underline::None),
        Change::BlinkSlow | Change::BlinkFast | Change::CancelBlink => pen,
    }
}

// `unasked` is the name that means this field's own default.
const fn paint(color: Color, unasked: Named) -> Paint {
    match color {
        Color::Indexed(index) => Paint::Indexed(index),
        Color::Rgb(rgb) => Paint::Rgb {
            red: rgb.red,
            green: rgb.green,
            blue: rgb.blue,
        },
        Color::Named(name) => match (name, unasked) {
            (Named::Foreground, Named::Foreground) | (Named::Background, Named::Background) => {
                Paint::Default
            }
            _ => Paint::Named(number(name)),
        },
    }
}

const fn number(name: Named) -> u8 {
    match name {
        Named::Black => 0,
        Named::Red => 1,
        Named::Green => 2,
        Named::Yellow => 3,
        Named::Blue => 4,
        Named::Magenta => 5,
        Named::Cyan => 6,
        Named::White => 7,
        Named::BrightBlack => 8,
        Named::BrightRed => 9,
        Named::BrightGreen => 10,
        Named::BrightYellow => 11,
        Named::BrightBlue => 12,
        Named::BrightMagenta => 13,
        Named::BrightCyan => 14,
        Named::BrightWhite => 15,
        Named::Foreground => NAMED_FOREGROUND,
        Named::Background => NAMED_BACKGROUND,
    }
}
