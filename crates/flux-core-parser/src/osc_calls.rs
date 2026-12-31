use core::str;

use crate::constants::{
    BACKGROUND_COLOR, COLORS_IN_THE_TABLE, CURSOR_COLOR, CURSOR_SHAPE_MARK, ENDS_WITH_BELL,
    ENDS_WITH_ST, FIRST_DYNAMIC_COLOR, FOREGROUND_COLOR, LINK_ID_MARK,
};
use crate::kinds::{CursorShape, Link};
use crate::osc::Osc;
use crate::sink::Sink;
use crate::xcolor;

const ASKS: &[u8] = b"?";

// A number as an OSC spells one: digits alone, and no more than 255.
fn number(digits: &[u8]) -> Option<u8> {
    if digits.is_empty() {
        return None;
    }
    digits.iter().try_fold(0_u8, |so_far, byte| {
        let digit = byte.checked_sub(b'0').filter(|digit| *digit < 10)?;
        so_far.checked_mul(10)?.checked_add(digit)
    })
}

// What an OSC means. One with a first part not known here makes no
// call. An answer is ended the way the question was.
pub(crate) fn osc<S: Sink>(sink: &mut S, osc: &Osc<'_>, ended_by_bell: bool) {
    let ends_with = if ended_by_bell {
        ENDS_WITH_BELL
    } else {
        ENDS_WITH_ST
    };
    let Some(first) = osc.part(0) else {
        return;
    };
    match first {
        b"0" | b"2" if osc.count() >= 2 => title(sink, osc),
        b"4" => table_colors(sink, osc, ends_with),
        b"8" if osc.count() > 2 => link(sink, osc),
        b"10" | b"11" | b"12" => dynamic_colors(sink, osc, ends_with),
        b"22" if osc.count() == 2 => {
            if let Some(name) = osc.part(1).and_then(|name| str::from_utf8(name).ok()) {
                sink.set_pointer(name);
            }
        }
        b"50" => cursor_shape(sink, osc),
        b"52" => clipboard(sink, osc, ends_with),
        b"104" => reset_colors(sink, osc),
        b"110" => sink.reset_color(FOREGROUND_COLOR),
        b"111" => sink.reset_color(BACKGROUND_COLOR),
        b"112" => sink.reset_color(CURSOR_COLOR),
        _ => {}
    }
}

// The parts after the first are one title, with the `;` that cut
// them put back. A part that is not UTF-8 is left out.
fn title<S: Sink>(sink: &mut S, osc: &Osc<'_>) {
    let mut readable = osc
        .parts()
        .skip(1)
        .filter_map(|part| str::from_utf8(part).ok());
    let first = readable.next().unwrap_or_default();
    match readable.next() {
        None => sink.set_title(Some(first.trim())),
        Some(second) => {
            let mut whole = String::from(first);
            for part in core::iter::once(second).chain(readable) {
                whole.push(';');
                whole.push_str(part);
            }
            sink.set_title(Some(whole.trim()));
        }
    }
}

// `OSC 4`: pairs of a place in the table and a color, or `?` to ask.
fn table_colors<S: Sink>(sink: &mut S, osc: &Osc<'_>, ends_with: &str) {
    if osc.count() <= 1 || osc.count().is_multiple_of(2) {
        return;
    }
    let mut parts = osc.parts().skip(1);
    while let (Some(place), Some(spelled)) = (parts.next(), parts.next()) {
        let Some(index) = number(place) else {
            continue;
        };
        if let Some(color) = xcolor::color(spelled) {
            sink.set_color(u16::from(index), color);
        } else if spelled == ASKS {
            sink.ask_color(&format!("4;{index}"), u16::from(index), ends_with);
        } else {
            // Neither a color nor a question: passed over.
        }
    }
}

// `OSC 10`, `11`, `12`: the foreground, the background, the cursor.
// Each part after the first is for the next of the three.
fn dynamic_colors<S: Sink>(sink: &mut S, osc: &Osc<'_>, ends_with: &str) {
    let Some(mut code) = osc.part(0).and_then(number) else {
        return;
    };
    for spelled in osc.parts().skip(1) {
        let Some(index) = code
            .checked_sub(FIRST_DYNAMIC_COLOR)
            .map(|past| FOREGROUND_COLOR + u16::from(past))
        else {
            return;
        };
        if index > CURSOR_COLOR {
            return;
        }
        if let Some(color) = xcolor::color(spelled) {
            sink.set_color(index, color);
        } else if spelled == ASKS {
            sink.ask_color(&format!("{code}"), index, ends_with);
        } else {
            // Neither a color nor a question: passed over, and the
            // next part is still for the next of the three.
        }
        code = code.saturating_add(1);
    }
}

fn readable(part: &[u8]) -> &str {
    str::from_utf8(part).unwrap_or_default()
}

// `OSC 8`: the parts from the third are the address, with the `;`
// that cut them put back. An empty address ends the link.
fn link<S: Sink>(sink: &mut S, osc: &Osc<'_>) {
    let id = osc
        .part(1)
        .and_then(|settings| {
            settings
                .split(|byte| *byte == b':')
                .find_map(|one| one.strip_prefix(LINK_ID_MARK))
        })
        .and_then(|id| str::from_utf8(id).ok());
    let first = osc.part(2).map_or_default(readable);
    if osc.count() == 3 {
        sink.set_link((!first.is_empty()).then_some(Link { id, uri: first }));
        return;
    }
    let mut uri = String::from(first);
    for part in osc.parts().skip(3) {
        uri.push(';');
        uri.push_str(readable(part));
    }
    sink.set_link(Some(Link { id, uri: &uri }));
}

fn cursor_shape<S: Sink>(sink: &mut S, osc: &Osc<'_>) {
    let shape = osc
        .part(1)
        .and_then(|part| part.strip_prefix(CURSOR_SHAPE_MARK))
        .and_then(<[u8]>::first);
    match shape {
        Some(b'0') => sink.set_cursor_shape(CursorShape::Block),
        Some(b'1') => sink.set_cursor_shape(CursorShape::Beam),
        Some(b'2') => sink.set_cursor_shape(CursorShape::Underline),
        _ => {}
    }
}

fn clipboard<S: Sink>(sink: &mut S, osc: &Osc<'_>, ends_with: &str) {
    let (Some(which), Some(data)) = (osc.part(1), osc.part(2)) else {
        return;
    };
    let which = which.first().copied().unwrap_or(b'c');
    if data == ASKS {
        sink.clipboard_load(which, ends_with);
    } else {
        sink.clipboard_store(which, data);
    }
}

fn reset_colors<S: Sink>(sink: &mut S, osc: &Osc<'_>) {
    if osc.part(1).is_none_or(<[u8]>::is_empty) {
        (0..COLORS_IN_THE_TABLE).for_each(|index| sink.reset_color(index));
        return;
    }
    for index in osc.parts().skip(1).filter_map(number) {
        sink.reset_color(u16::from(index));
    }
}
