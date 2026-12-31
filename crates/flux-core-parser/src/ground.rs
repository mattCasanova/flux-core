use core::str;

use crate::constants::{C1_LEAD, DELETE, FIRST_C1, FIRST_PRINTABLE, LAST_C1, LAST_C1_BYTE};
use crate::kept::{Kept, Next};
use crate::raw::Raw;

const fn is_c1(character: char) -> bool {
    matches!(character, FIRST_C1..=LAST_C1)
}

// One character, whole. A C1 control is a character to UTF-8 and a
// control to a terminal: it is told as a control, by its low byte.
pub(crate) fn character<S: Raw>(character: char, sink: &mut S) {
    match u8::try_from(u32::from(character)) {
        Ok(byte) if is_c1(character) => sink.control(byte),
        _ => sink.character(character),
    }
}

// The bytes from the start of `bytes` that can be printed: none of
// them a control or DEL. What follows them is handed back.
pub(crate) fn printable<'a, S: Raw>(bytes: &'a [u8], kept: &mut Kept, sink: &mut S) -> &'a [u8] {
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
// stretch that is not becomes one U+FFFD, or a control where it is a
// lone C1 byte; and a character the read's end cut short is kept.
fn text<S: Raw>(mut run: &[u8], read_ends_here: bool, kept: &mut Kept, sink: &mut S) {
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
        match rest.first() {
            Some(byte) if bad == 1 && *byte <= LAST_C1_BYTE => sink.control(*byte),
            _ => sink.character(char::REPLACEMENT_CHARACTER),
        }
        run = rest.get(bad..).unwrap_or_default();
    }
}

// A run is handed over as ASCII if and only if every byte of it is:
// a sink may write such a run with no look at its characters.
fn printed<S: Raw>(text: &str, sink: &mut S) {
    if !text.as_bytes().contains(&C1_LEAD) {
        return run(text, sink);
    }
    let mut rest = text;
    while let Some(at) = rest.find(is_c1) {
        let (before, from) = rest.split_at(at);
        run(before, sink);
        let mut characters = from.chars();
        if let Some(c1) = characters.next() {
            character(c1, sink);
        }
        rest = characters.as_str();
    }
    run(rest, sink);
}

fn run<S: Raw>(text: &str, sink: &mut S) {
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
pub(crate) fn finish<'a, S: Raw>(mut bytes: &'a [u8], kept: &mut Kept, sink: &mut S) -> &'a [u8] {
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
