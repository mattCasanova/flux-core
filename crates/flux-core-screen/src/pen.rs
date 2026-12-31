use flux_core_parser::{Color, Look as Change, Named};

use crate::constants::{NAMED_BACKGROUND, NAMED_FOREGROUND};
use crate::look::{Look, Marks, Underline};
use crate::paint::Paint;

// The pen after one change a program asked for. A change the screen
// keeps nothing of (a blink) leaves it as it was.
pub(crate) const fn changed(pen: Look, change: Change) -> Look {
    match change {
        Change::Reset => Look {
            foreground: Paint::Default,
            background: Paint::Default,
            marks: Marks::NONE,
            underline: Underline::None,
            underline_color: Paint::Default,
        },
        Change::Foreground(color) => Look {
            foreground: paint(color, Named::Foreground),
            ..pen
        },
        Change::Background(color) => Look {
            background: paint(color, Named::Background),
            ..pen
        },
        Change::UnderlineColor(Some(color)) => Look {
            underline_color: paint(color, Named::Foreground),
            ..pen
        },
        Change::UnderlineColor(None) => Look {
            underline_color: Paint::Default,
            ..pen
        },
        Change::Bold => marked(pen, Marks::BOLD),
        Change::Dim => marked(pen, Marks::DIM),
        Change::Italic => marked(pen, Marks::ITALIC),
        Change::Reverse => marked(pen, Marks::INVERSE),
        Change::Hidden => marked(pen, Marks::HIDDEN),
        Change::Strike => marked(pen, Marks::STRUCK),
        Change::CancelBold => unmarked(pen, Marks::BOLD),
        Change::CancelBoldDim => unmarked(pen, Marks::BOLD.with(Marks::DIM)),
        Change::CancelItalic => unmarked(pen, Marks::ITALIC),
        Change::CancelReverse => unmarked(pen, Marks::INVERSE),
        Change::CancelHidden => unmarked(pen, Marks::HIDDEN),
        Change::CancelStrike => unmarked(pen, Marks::STRUCK),
        Change::Underline => underlined(pen, Underline::Single),
        Change::DoubleUnderline => underlined(pen, Underline::Double),
        Change::Undercurl => underlined(pen, Underline::Curly),
        Change::DottedUnderline => underlined(pen, Underline::Dotted),
        Change::DashedUnderline => underlined(pen, Underline::Dashed),
        Change::CancelUnderline => underlined(pen, Underline::None),
        Change::BlinkSlow | Change::BlinkFast | Change::CancelBlink => pen,
    }
}

const fn marked(pen: Look, marks: Marks) -> Look {
    Look {
        marks: pen.marks.with(marks),
        ..pen
    }
}

const fn unmarked(pen: Look, marks: Marks) -> Look {
    Look {
        marks: pen.marks.without(marks),
        ..pen
    }
}

const fn underlined(pen: Look, underline: Underline) -> Look {
    Look { underline, ..pen }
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
