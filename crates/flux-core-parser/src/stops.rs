use crate::args::first;
use crate::constants::{ALTERNATE_SCREEN_MODES, BATCH_MODE, COLUMNS_MODE, MOST_OSC_PARTS};
use crate::draw::ZshDraw;
use crate::found::{Batch, Cleared, Found, NotWhole, OscEnd, Pushes};
use crate::numbers::Numbers;
use crate::osc::Osc;

// The table of stops: which sequences the caller must act on, and
// what is found in each. It is Flux's own reader (`finder.rs`) as it
// was at the commit this tag of the core names, and it moves when
// that does. Each also feeds the draw, whether it is a stop or not.

fn number(numbers: &Numbers) -> u16 {
    numbers.first()
}

// How many times a sequence does what it does: once where no number
// is written or nought is.
fn count(numbers: &Numbers) -> u16 {
    number(numbers).max(1)
}

pub(crate) fn escape(found: &mut Vec<Found>, draw: &mut ZshDraw, intermediates: &[u8], last: u8) {
    if last != b'\\' {
        draw.wrote();
    }
    match (last, intermediates) {
        (b'c', []) => found.push(Found::Reset),
        (b'Z', []) => found.push(Found::MayAnswer),
        _ => {}
    }
}

pub(crate) fn csi(
    found: &mut Vec<Found>,
    draw: &mut ZshDraw,
    numbers: &Numbers,
    intermediates: &[u8],
    last: u8,
) {
    // These five never clear the draw, whatever their intermediates.
    if !matches!(last, b'A' | b'm' | b'J' | b'h' | b'l') {
        draw.wrote();
    }
    match (last, intermediates) {
        (b'A', []) => {
            draw.went_up(count(numbers));
            found.push(Found::Up);
        }
        (b'm', []) => draw.set_a_look(numbers),
        (b'J', []) => match number(numbers) {
            0 => found.push(Found::ErasedBelow(draw.erased_below())),
            2 => found.extend([
                Found::Cleared(Cleared::Screen),
                Found::MayPush(Pushes::Screen),
            ]),
            3 => found.push(Found::Cleared(Cleared::Scrollback)),
            // An erase of part of the screen is no clear.
            _ => {}
        },
        (b'S' | b'M', []) => found.push(Found::MayPush(Pushes::Rows(count(numbers)))),
        // Found even where no character was ever printed.
        (b'b', []) => found.push(Found::MayPush(Pushes::Characters(count(numbers)))),
        (b'h' | b'l', b"?") => {
            draw.stayed_on_its_row();
            found.extend(
                numbers
                    .iter()
                    .filter_map(|mode| private_mode(first(mode), last == b'h')),
            );
        }
        (b'q', b">") if number(numbers) == 0 => found.push(Found::AskedItsName),
        // The screen may answer any of these, so its answer is taken
        // at this byte. `CSI 23 t` is here too: a title put back.
        (b'c' | b'n' | b'p' | b't' | b'u', _) => found.push(Found::MayAnswer),
        _ => {}
    }
}

fn private_mode(mode: u16, set: bool) -> Option<Found> {
    if ALTERNATE_SCREEN_MODES.contains(&mode) {
        Some(Found::ScreenAsked)
    } else if mode == BATCH_MODE {
        Some(Found::Batch(if set { Batch::Began } else { Batch::Ended }))
    } else if mode == COLUMNS_MODE {
        Some(Found::Cleared(Cleared::Screen))
    } else {
        None
    }
}

// Every OSC is a stop. One with as many parts as are kept may have
// lost what followed them, and is refused.
pub(crate) fn osc(found: &mut Vec<Found>, draw: &mut ZshDraw, osc: &Osc<'_>, ended_by_bell: bool) {
    draw.stayed_on_its_row();
    found.push(if osc.count() >= MOST_OSC_PARTS {
        Found::OscNotWhole(NotWhole::TooManyParts)
    } else if osc.is_too_long() {
        Found::OscNotWhole(NotWhole::TooLong)
    } else {
        Found::Osc(if ended_by_bell {
            OscEnd::Bell
        } else {
            OscEnd::St
        })
    });
}
