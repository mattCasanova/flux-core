// The machine as two tables made when the crate is built: the class
// of each byte, and for each state and class the state that follows
// and what is done on the way. Ground is not in it: text has its own
// reader. The rules are `parser-spec.md`'s, section 2.

pub(crate) const GROUND: u8 = 0;
pub(crate) const ESCAPE: u8 = 1;
const ESCAPE_INTERMEDIATE: u8 = 2;
pub(crate) const CSI_ENTRY: u8 = 3;
pub(crate) const CSI_NUMBERS: u8 = 4;
const CSI_INTERMEDIATE: u8 = 5;
const CSI_IGNORED: u8 = 6;
pub(crate) const STRING_ENTRY: u8 = 7;
const STRING_NUMBERS: u8 = 8;
const STRING_INTERMEDIATE: u8 = 9;
const STRING_BYTES: u8 = 10;
const STRING_IGNORED: u8 = 11;
pub(crate) const OSC: u8 = 12;
// SOS, PM and APC: a string that is read to its end and dropped.
const SWALLOWED: u8 = 13;

const C0: u8 = 0;
const BELL: u8 = 1;
const CANCEL: u8 = 2;
const ESCAPE_BYTE: u8 = 3;
const INTERMEDIATE: u8 = 4;
const DIGIT: u8 = 5;
const COLON: u8 = 6;
const SEMICOLON: u8 = 7;
const MARK: u8 = 8;
const LAST: u8 = 9;
const LAST_OPENS_STRING: u8 = 10;
const LAST_OPENS_SWALLOWED: u8 = 11;
const LAST_OPENS_CSI: u8 = 12;
const LAST_OPENS_OSC: u8 = 13;
// Only a string of data ends at 0x9C; everywhere else it is one more
// byte past ASCII.
const STRING_END: u8 = 14;
// DEL and every byte from 0x80: dropped in a sequence, kept in an OSC.
const HIGH: u8 = 15;

pub(crate) const NOTHING: u8 = 0;
pub(crate) const CONTROL: u8 = 1;
pub(crate) const COLLECT: u8 = 2;
pub(crate) const ADD_DIGIT: u8 = 3;
pub(crate) const SUB_NUMBER: u8 = 4;
pub(crate) const NUMBER_ENDS: u8 = 5;
pub(crate) const ESCAPE_DONE: u8 = 6;
pub(crate) const CSI_DONE: u8 = 7;
pub(crate) const STRING_BEGINS: u8 = 8;
pub(crate) const STRING_BYTE: u8 = 9;
pub(crate) const STRING_ENDS: u8 = 10;
pub(crate) const STRING_ENDS_CONTROL: u8 = 11;
pub(crate) const OSC_BYTE: u8 = 12;
pub(crate) const OSC_PART: u8 = 13;
pub(crate) const OSC_ENDS: u8 = 14;
pub(crate) const OSC_ENDS_CONTROL: u8 = 15;

const SIDE: u8 = 16;
const ENTRIES: usize = 256;

const fn class_of(byte: u8) -> u8 {
    match byte {
        0x07 => BELL,
        0x18 | 0x1A => CANCEL,
        0x1B => ESCAPE_BYTE,
        0x00..=0x1F => C0,
        0x20..=0x2F => INTERMEDIATE,
        0x30..=0x39 => DIGIT,
        0x3A => COLON,
        0x3B => SEMICOLON,
        0x3C..=0x3F => MARK,
        0x50 => LAST_OPENS_STRING,
        0x58 | 0x5E | 0x5F => LAST_OPENS_SWALLOWED,
        0x5B => LAST_OPENS_CSI,
        0x5D => LAST_OPENS_OSC,
        0x40..=0x7E => LAST,
        0x9C => STRING_END,
        _ => HIGH,
    }
}

const fn entry(does: u8, next: u8) -> u8 {
    (does << 4_u32) | next
}

const fn is_last(class: u8) -> bool {
    matches!(
        class,
        LAST | LAST_OPENS_STRING | LAST_OPENS_SWALLOWED | LAST_OPENS_CSI | LAST_OPENS_OSC
    )
}

// What every state but a string does with the three bytes that end
// a sequence early, or `None` for any other byte.
const fn ends_early(class: u8) -> Option<u8> {
    match class {
        CANCEL => Some(entry(CONTROL, GROUND)),
        ESCAPE_BYTE => Some(entry(NOTHING, ESCAPE)),
        _ => None,
    }
}

const fn in_escape(state: u8, class: u8) -> u8 {
    match class {
        C0 | BELL => entry(CONTROL, state),
        INTERMEDIATE => entry(COLLECT, ESCAPE_INTERMEDIATE),
        _ if state == ESCAPE_INTERMEDIATE && (is_last(class) || in_numbers(class)) => {
            entry(ESCAPE_DONE, GROUND)
        }
        LAST_OPENS_STRING => entry(NOTHING, STRING_ENTRY),
        LAST_OPENS_SWALLOWED => entry(NOTHING, SWALLOWED),
        LAST_OPENS_CSI => entry(NOTHING, CSI_ENTRY),
        LAST_OPENS_OSC => entry(NOTHING, OSC),
        LAST | DIGIT | COLON | SEMICOLON | MARK => entry(ESCAPE_DONE, GROUND),
        _ => entry(NOTHING, state),
    }
}

const fn in_numbers(class: u8) -> bool {
    matches!(class, DIGIT | COLON | SEMICOLON | MARK)
}

// A CSI and the head of a string are read alike: numbers, marks and
// intermediates, then a last byte. They differ in what a C0 control
// does (run in a CSI, dropped in a string) and in what the last byte
// begins.
const fn in_head(state: u8, class: u8) -> u8 {
    let string = matches!(state, STRING_ENTRY | STRING_NUMBERS | STRING_INTERMEDIATE);
    let (numbers, intermediate, ignored, done) = if string {
        (
            STRING_NUMBERS,
            STRING_INTERMEDIATE,
            STRING_IGNORED,
            entry(STRING_BEGINS, STRING_BYTES),
        )
    } else {
        (
            CSI_NUMBERS,
            CSI_INTERMEDIATE,
            CSI_IGNORED,
            entry(CSI_DONE, GROUND),
        )
    };
    let entered = matches!(state, CSI_ENTRY | STRING_ENTRY);
    let after_intermediate = matches!(state, CSI_INTERMEDIATE | STRING_INTERMEDIATE);
    match class {
        C0 | BELL if string => entry(NOTHING, state),
        C0 | BELL => entry(CONTROL, state),
        INTERMEDIATE => entry(COLLECT, intermediate),
        _ if is_last(class) => done,
        _ if in_numbers(class) && after_intermediate => entry(NOTHING, ignored),
        DIGIT => entry(ADD_DIGIT, numbers),
        COLON => entry(SUB_NUMBER, numbers),
        SEMICOLON => entry(NUMBER_ENDS, numbers),
        MARK if entered => entry(COLLECT, numbers),
        MARK => entry(NOTHING, ignored),
        _ => entry(NOTHING, state),
    }
}

const fn in_string(state: u8, class: u8) -> u8 {
    match (state, class) {
        (STRING_BYTES, HIGH) | (OSC, C0) => entry(NOTHING, state),
        (STRING_BYTES, CANCEL) => entry(STRING_ENDS_CONTROL, GROUND),
        (STRING_BYTES, ESCAPE_BYTE) => entry(STRING_ENDS, ESCAPE),
        (STRING_BYTES, STRING_END) => entry(STRING_ENDS, GROUND),
        (STRING_BYTES, _) => entry(STRING_BYTE, state),
        (OSC, BELL) => entry(OSC_ENDS, GROUND),
        (OSC, CANCEL) => entry(OSC_ENDS_CONTROL, GROUND),
        (OSC, ESCAPE_BYTE) => entry(OSC_ENDS, ESCAPE),
        (OSC, SEMICOLON) => entry(OSC_PART, state),
        _ => entry(OSC_BYTE, state),
    }
}

const fn step_from(state: u8, class: u8) -> u8 {
    match state {
        STRING_BYTES | OSC => in_string(state, class),
        _ => {
            if let Some(early) = ends_early(class) {
                return early;
            }
            match state {
                ESCAPE | ESCAPE_INTERMEDIATE => in_escape(state, class),
                CSI_IGNORED if is_last(class) => entry(NOTHING, GROUND),
                CSI_IGNORED if matches!(class, C0 | BELL) => entry(CONTROL, state),
                CSI_ENTRY | CSI_NUMBERS | CSI_INTERMEDIATE | STRING_ENTRY | STRING_NUMBERS
                | STRING_INTERMEDIATE => in_head(state, class),
                _ => entry(NOTHING, state),
            }
        }
    }
}

#[expect(
    clippy::indexing_slicing,
    reason = "a table of 256 filled by a count that stops at 256, when the crate is built"
)]
const fn classes() -> [u8; ENTRIES] {
    let mut table = [HIGH; ENTRIES];
    let mut at = 0;
    let mut byte = 0_u8;
    while at < ENTRIES {
        table[at] = class_of(byte);
        at += 1;
        byte = byte.wrapping_add(1);
    }
    table
}

#[expect(
    clippy::indexing_slicing,
    reason = "a table of 256 filled by a count that stops at 256, when the crate is built"
)]
const fn steps() -> [u8; ENTRIES] {
    let mut table = [0; ENTRIES];
    let mut at = 0;
    let mut state = 0;
    while state < SIDE {
        let mut class = 0;
        while class < SIDE {
            table[at] = step_from(state, class);
            at += 1;
            class += 1;
        }
        state += 1;
    }
    table
}

static CLASSES: [u8; ENTRIES] = classes();
static STEPS: [u8; ENTRIES] = steps();

#[expect(
    clippy::indexing_slicing,
    reason = "a byte indexes a table of 256: no byte is out of it, and the machine's inner loop pays for no check"
)]
#[inline]
fn at(table: &[u8; ENTRIES], index: u8) -> u8 {
    table[usize::from(index)]
}

// What the machine does with this byte in this state, and the state
// it is in after.
#[inline]
pub(crate) fn step(state: u8, byte: u8) -> (u8, u8) {
    let found = at(&STEPS, (state << 4_u32) | at(&CLASSES, byte));
    (found >> 4_u32, found & 0x0F)
}
