use core::str;

use crate::constants::{C1_LEAD, DELETE, FIRST_C1, FIRST_PRINTABLE, LAST_C1, LAST_C1_BYTE};
use crate::kept::{Kept, Next};
use crate::kinds::CharsetSlot;
use crate::sink::Sink;

const fn is_c1(character: char) -> bool {
    matches!(character, FIRST_C1..=LAST_C1)
}

pub(crate) fn control<S: Sink>(byte: u8, sink: &mut S) {
    match byte {
        0x07 => sink.bell(),
        0x08 => sink.backspace(),
        0x09 => sink.tab(1),
        0x0A..=0x0C => sink.line_feed(),
        0x0D => sink.carriage_return(),
        0x0E => sink.shift_charset(CharsetSlot::G1),
        0x0F => sink.shift_charset(CharsetSlot::G0),
        0x1A => sink.substitute(),
        _ => {}
    }
}

// One character, whole. A C1 control is a character to UTF-8 and a
// control to a terminal: nothing is printed for it.
pub(crate) fn character<S: Sink>(character: char, sink: &mut S) {
    if !is_c1(character) {
        sink.character(character);
    }
}

// The bytes from the start of `bytes` that can be printed: none of
// them a control or DEL. What follows them is handed back.
pub(crate) fn printable<'a, S: Sink>(bytes: &'a [u8], kept: &mut Kept, sink: &mut S) -> &'a [u8] {
    let ends = bytes
        .iter()
        .position(|byte| *byte < FIRST_PRINTABLE || *byte == DELETE)
        .unwrap_or(bytes.len());
    let (run, after) = bytes.split_at(ends);
    if run.is_ascii() {
        sink.ascii(run);
    } else {
        text(run, after.is_empty(), kept, sink);
    }
    after
}

// A run with bytes past ASCII in it. What is UTF-8 is printed; each
// stretch that is not becomes one U+FFFD, or nothing where it is a
// lone C1 byte; and a character the read's end cut short is kept.
fn text<S: Sink>(mut run: &[u8], read_ends_here: bool, kept: &mut Kept, sink: &mut S) {
    loop {
        let wrong = match str::from_utf8(run) {
            Ok(whole) => return printed(whole, sink),
            Err(wrong) => wrong,
        };
        let (good, rest) = run.split_at(wrong.valid_up_to());
        if let Ok(good) = str::from_utf8(good) {
            printed(good, sink);
        }
        let Some(bad) = wrong.error_len() else {
            // A character not yet whole. If more of this read comes
            // after it, that more is no part of it.
            if read_ends_here {
                kept.start(rest);
            } else {
                sink.character(char::REPLACEMENT_CHARACTER);
            }
            return;
        };
        let lone_c1 = bad == 1 && rest.first().is_some_and(|byte| *byte <= LAST_C1_BYTE);
        if !lone_c1 {
            sink.character(char::REPLACEMENT_CHARACTER);
        }
        run = rest.get(bad..).unwrap_or_default();
    }
}

// A run is handed over as ASCII if and only if every byte of it is:
// a sink may write such a run with no look at its characters.
fn printed<S: Sink>(text: &str, sink: &mut S) {
    if !text.as_bytes().contains(&C1_LEAD) {
        return run(text, sink);
    }
    for piece in text.split(is_c1) {
        run(piece, sink);
    }
}

fn run<S: Sink>(text: &str, sink: &mut S) {
    if text.is_empty() {
        return;
    }
    if text.is_ascii() {
        sink.ascii(text.as_bytes());
    } else {
        sink.text(text);
    }
}

// The bytes that finish a character kept from the read before, or
// show that nothing will. What is left of the read is handed back.
pub(crate) fn finish<'a, S: Sink>(mut bytes: &'a [u8], kept: &mut Kept, sink: &mut S) -> &'a [u8] {
    while let Some((byte, after)) = bytes.split_first() {
        match kept.next(*byte) {
            Next::Short => bytes = after,
            Next::Whole(whole) => {
                kept.clear();
                character(whole, sink);
                return after;
            }
            Next::Broken => {
                kept.clear();
                sink.character(char::REPLACEMENT_CHARACTER);
                return bytes;
            }
        }
    }
    bytes
}
