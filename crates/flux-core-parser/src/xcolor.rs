use core::str;

use crate::constants::{HEX, LEGACY_COLOR_MARK, MOST_HEX_DIGITS_A_PART, RGB_COLOR_MARK};
use crate::look::Rgb;

// A color as X11 spells one: `rgb:r/g/b`, each part one to four hex
// digits, or the older `#rgb`, with the digits shared out in thirds.
pub(crate) fn color(spelled: &[u8]) -> Option<Rgb> {
    if let Some(digits) = spelled.strip_prefix(LEGACY_COLOR_MARK) {
        legacy(digits)
    } else {
        parts(spelled.strip_prefix(RGB_COLOR_MARK)?)
    }
}

fn parts(spelled: &[u8]) -> Option<Rgb> {
    let mut each = str::from_utf8(spelled).ok()?.split('/');
    let color = Rgb {
        red: scaled(each.next()?)?,
        green: scaled(each.next()?)?,
        blue: scaled(each.next()?)?,
    };
    each.next().is_none().then_some(color)
}

// A part is a share of the most its digits can say: `f` is as full
// as `ffff`.
fn scaled(part: &str) -> Option<u8> {
    if part.len() > MOST_HEX_DIGITS_A_PART {
        return None;
    }
    let most = HEX
        .checked_pow(u32::try_from(part.len()).ok()?)?
        .checked_sub(1)?;
    let value = u32::from_str_radix(part, HEX).ok()?;
    u8::try_from(value.checked_mul(u32::from(u8::MAX))?.checked_div(most)?).ok()
}

fn legacy(digits: &[u8]) -> Option<Rgb> {
    let third = digits.len() / 3;
    let (red, rest) = digits.split_at_checked(third)?;
    let (green, blue) = rest.split_at_checked(third)?;
    Some(Rgb {
        red: leading(red)?,
        green: leading(green)?,
        blue: leading(blue)?,
    })
}

// The first two digits of a part; one digit alone is the high one.
// `vte` shifts by four bits for each digit past the first, and past
// sixteen digits (all but the last of them noughts) that is more
// than the number holds: it stops a debug build and gives a color
// from nowhere in a release one. Here such a part is no color.
fn leading(part: &[u8]) -> Option<u8> {
    let value = usize::from_str_radix(str::from_utf8(part).ok()?, HEX).ok()?;
    let past_the_first = u32::try_from(part.len().checked_sub(1)?).ok()?;
    u8::try_from((value << 4_u32).checked_shr(past_the_first.checked_mul(4)?)?).ok()
}
