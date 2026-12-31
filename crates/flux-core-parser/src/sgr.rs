use crate::args::first;
use crate::look::{Color, Look, Named, Rgb};
use crate::numbers::Numbers;
use crate::sink::Sink;

const BASIC: [Named; 8] = [
    Named::Black,
    Named::Red,
    Named::Green,
    Named::Yellow,
    Named::Blue,
    Named::Magenta,
    Named::Cyan,
    Named::White,
];
const BRIGHT: [Named; 8] = [
    Named::BrightBlack,
    Named::BrightRed,
    Named::BrightGreen,
    Named::BrightYellow,
    Named::BrightBlue,
    Named::BrightMagenta,
    Named::BrightCyan,
    Named::BrightWhite,
];

fn named(set: [Named; 8], number: u16, from: u16) -> Option<Color> {
    set.get(usize::from(number.checked_sub(from)?))
        .copied()
        .map(Color::Named)
}

// A number that stands by itself, with no sub-number after it.
fn alone(number: u16) -> Option<Look> {
    Some(match number {
        0 => Look::Reset,
        1 => Look::Bold,
        2 => Look::Dim,
        3 => Look::Italic,
        5 => Look::BlinkSlow,
        6 => Look::BlinkFast,
        7 => Look::Reverse,
        8 => Look::Hidden,
        9 => Look::Strike,
        21 => Look::CancelBold,
        22 => Look::CancelBoldDim,
        23 => Look::CancelItalic,
        24 => Look::CancelUnderline,
        25 => Look::CancelBlink,
        27 => Look::CancelReverse,
        28 => Look::CancelHidden,
        29 => Look::CancelStrike,
        30..=37 => Look::Foreground(named(BASIC, number, 30)?),
        39 => Look::Foreground(Color::Named(Named::Foreground)),
        40..=47 => Look::Background(named(BASIC, number, 40)?),
        49 => Look::Background(Color::Named(Named::Background)),
        59 => Look::UnderlineColor(None),
        90..=97 => Look::Foreground(named(BRIGHT, number, 90)?),
        100..=107 => Look::Background(named(BRIGHT, number, 100)?),
        _ => return None,
    })
}

// A color spelled out: `2` and three parts, or `5` and a place in
// the table of 256. A part past 255 is no color, and what was read
// to find that out is not read again.
fn color(values: &mut impl Iterator<Item = u16>) -> Option<Color> {
    let mut part = || u8::try_from(values.next()?).ok();
    match part()? {
        2 => Some(Color::Rgb(Rgb {
            red: part()?,
            green: part()?,
            blue: part()?,
        })),
        5 => Some(Color::Indexed(part()?)),
        _ => None,
    }
}

// The same color as sub-numbers: `38:2:r:g:b`, and `38:2::r:g:b`
// with a place for a color space that nothing reads.
fn color_in_one(subs: &[u16]) -> Option<Color> {
    let skipped = if subs.len() > 4 { 2 } else { 1 };
    let rest = subs.get(skipped..).unwrap_or_default();
    color(&mut subs.first().into_iter().chain(rest).copied())
}

const fn underline(kind: &[u16]) -> Look {
    match kind {
        [0] => Look::CancelUnderline,
        [2] => Look::DoubleUnderline,
        [3] => Look::Undercurl,
        [4] => Look::DottedUnderline,
        [5] => Look::DashedUnderline,
        _ => Look::Underline,
    }
}

// `CSI … m`: a call for each number that means something, in order.
// One that means nothing is passed over, and the rest still count.
pub(crate) fn looks<S: Sink>(sink: &mut S, numbers: &Numbers) {
    let mut all = numbers.iter();
    while let Some(number) = all.next() {
        let look = match number {
            [38] => color(&mut all.by_ref().map(first)).map(Look::Foreground),
            [48] => color(&mut all.by_ref().map(first)).map(Look::Background),
            [58] => {
                color(&mut all.by_ref().map(first)).map(|color| Look::UnderlineColor(Some(color)))
            }
            [38, subs @ ..] => color_in_one(subs).map(Look::Foreground),
            [48, subs @ ..] => color_in_one(subs).map(Look::Background),
            [58, subs @ ..] => color_in_one(subs).map(|color| Look::UnderlineColor(Some(color))),
            [4, kind @ ..] => Some(underline(kind)),
            [one] => alone(*one),
            _ => None,
        };
        if let Some(look) = look {
            sink.look(look);
        }
    }
}
