use core::str;

use crate::constants::{
    BITS_IN_A_BYTE_LESS_ONE, BYTE_SHIFT, C1_IN_UTF8, C1_LEAD, DELETE, EACH_BYTE, FIRST_C1,
    FIRST_LEAD, FIRST_PRINTABLE, LAST_C1, LAST_C1_BYTE, MOST_BYTES_A_START, TOP_BITS, WORD,
};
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

const fn ends_a_run(byte: u8) -> bool {
    byte < FIRST_PRINTABLE || byte == DELETE
}

// A word's eight bytes, with the top bit set in the lowest byte that
// ends a run (a control, or DEL) and maybe in bytes above that one;
// nought where none does. Each half is the known sum that marks a
// byte under a number, or a byte that is nought: both are right for
// the lowest byte they mark, and the lowest is all that is read.
const fn ends_in(word: u64) -> u64 {
    let controls = word.wrapping_sub(EACH_BYTE * 0x20) & !word;
    let deletes = word ^ (EACH_BYTE * 0x7F);
    let deletes = deletes.wrapping_sub(EACH_BYTE) & !deletes;
    (controls | deletes) & TOP_BITS
}

// How many bytes from the start can be printed, and whether any of
// them is past ASCII. Eight bytes are read as one number, so a run
// of a few bytes costs no loop and a long one an eighth of one.
#[inline]
fn scan(bytes: &[u8]) -> (usize, bool) {
    let mut rest = bytes;
    let mut seen = 0;
    while let Some((eight, after)) = rest.split_first_chunk::<WORD>() {
        let word = u64::from_le_bytes(*eight);
        let ends = ends_in(word);
        if ends != 0 {
            let bits_before = ends.trailing_zeros() & !BITS_IN_A_BYTE_LESS_ONE;
            let before = word & !(u64::MAX << bits_before);
            let within = usize::try_from(bits_before >> BYTE_SHIFT).unwrap_or(WORD);
            return (
                bytes.len() - rest.len() + within,
                ((seen | before) & TOP_BITS) != 0,
            );
        }
        seen |= word;
        rest = after;
    }
    let mut tail = 0;
    let mut last = 0;
    for byte in rest {
        if ends_a_run(*byte) {
            break;
        }
        last |= *byte;
        tail += 1;
    }
    (
        bytes.len() - rest.len() + tail,
        (seen & TOP_BITS) != 0 || !last.is_ascii(),
    )
}

// The bytes from the start of `bytes` that can be printed: none of
// them a control or DEL. What follows them is handed back.
#[inline]
pub(crate) fn printable<'a, S: Raw>(bytes: &'a [u8], kept: &mut Kept, sink: &mut S) -> &'a [u8] {
    let (ends, past_ascii) = scan(bytes);
    let (run, after) = bytes.split_at_checked(ends).unwrap_or((bytes, &[]));
    if past_ascii {
        text(run, after.is_empty(), kept, sink);
    } else {
        sink.ascii(run);
    }
    after
}

// A run with bytes past ASCII in it. What is UTF-8 is printed; each
// stretch that is not becomes one U+FFFD, or a control where it is a
// lone C1 byte; and a character the read's end cut short is kept.
fn text<S: Raw>(mut run: &[u8], read_ends_here: bool, kept: &mut Kept, sink: &mut S) {
    // A read most often ends part way through a character. That part
    // is set aside first, so that what is before it is checked once.
    if read_ends_here
        && let Some((whole, cut)) = cut_at_the_end(run)
        && let Ok(whole) = str::from_utf8(whole)
    {
        printed(whole, sink);
        kept.start(cut);
        return;
    }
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

// A C1 control in UTF-8 is its lead byte and a byte under 0xA0.
const fn is_c1_in_utf8(pair: &[u8]) -> bool {
    matches!(pair, [C1_LEAD, second] if *second <= LAST_C1_BYTE)
}

// The run without the start of a character at its end, and that
// start: one to three bytes that are well formed so far and want
// more.
fn cut_at_the_end(run: &[u8]) -> Option<(&[u8], &[u8])> {
    let near = run.len().saturating_sub(MOST_BYTES_A_START);
    let from = near
        + run
            .get(near..)?
            .iter()
            .rposition(|byte| *byte >= FIRST_LEAD)?;
    let (whole, cut) = run.split_at_checked(from)?;
    let wants_more = str::from_utf8(cut)
        .is_err_and(|wrong| wrong.valid_up_to() == 0 && wrong.error_len().is_none());
    wants_more.then_some((whole, cut))
}

// A run is handed over as ASCII if and only if every byte of it is:
// a sink may write such a run with no look at its characters.
fn printed<S: Raw>(text: &str, sink: &mut S) {
    if !text.as_bytes().contains(&C1_LEAD) {
        return run(text, sink);
    }
    let mut rest = text;
    while let Some(at) = rest.as_bytes().windows(C1_IN_UTF8).position(is_c1_in_utf8) {
        let (before, from) = rest.split_at_checked(at).unwrap_or((rest, ""));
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
