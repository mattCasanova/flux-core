use crate::constants::{
    BROKEN, COLORS, CONTROLS, ESCAPE, ESCAPES, FINALS, KINDS, LONG_LINE, MARKS_AFTER, MARKS_BEFORE,
    MOST_NOISE, MOST_NUMBERS, MOST_PLAIN, NUMBERS, NUMBERS_PAST_THE_MOST, OSC_ENDS, OSCS,
    PRINTABLE, SEED_SPREAD, SEPARATORS, STRINGS, WORDS, WORDS_A_LINE,
};

// The same seed gives the same bytes on any machine, so a stream
// that fails a test fails it again.
struct Seeded(u64);

impl Seeded {
    const fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(SEED_SPREAD) | 1)
    }

    const fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13_u32;
        self.0 ^= self.0 >> 7_u32;
        self.0 ^= self.0 << 17_u32;
        self.0
    }

    const fn byte(&mut self) -> u8 {
        let [_, _, _, byte, ..] = self.next().to_le_bytes();
        byte
    }

    fn below(&mut self, limit: usize) -> usize {
        let [_, _, low, high, ..] = self.next().to_le_bytes();
        usize::from(u16::from_le_bytes([low, high])) % limit.max(1)
    }

    fn text(&mut self, from: &[&str], into: &mut Vec<u8>) {
        if let Some(picked) = from.get(self.below(from.len())) {
            into.extend_from_slice(picked.as_bytes());
        }
    }

    fn raw(&mut self, from: &[&[u8]], into: &mut Vec<u8>) {
        if let Some(picked) = from.get(self.below(from.len())) {
            into.extend_from_slice(picked);
        }
    }

    fn one(&mut self, from: &[u8], into: &mut Vec<u8>) {
        if let Some(picked) = from.get(self.below(from.len())) {
            into.push(*picked);
        }
    }
}

// A seeded mix of text, controls and sequences, well formed and
// broken: bytes nobody would write by hand.
#[must_use]
pub fn mix(seed: u64, pieces: usize) -> Vec<u8> {
    let mut seeded = Seeded::new(seed);
    let mut bytes = Vec::new();
    for _ in 0..pieces {
        match seeded.below(KINDS) {
            0..=3 => seeded.text(WORDS, &mut bytes),
            4 => {
                for _ in 0..seeded.below(MOST_PLAIN) {
                    bytes.push(b' ' + seeded.byte() % PRINTABLE);
                }
            }
            5 | 6 => seeded.one(CONTROLS, &mut bytes),
            7..=10 => csi(&mut seeded, &mut bytes),
            11 => {
                bytes.extend_from_slice(b"\x1b]");
                seeded.text(OSCS, &mut bytes);
                seeded.raw(OSC_ENDS, &mut bytes);
            }
            12 => {
                bytes.push(0x1B);
                seeded.text(ESCAPES, &mut bytes);
            }
            13 => seeded.raw(STRINGS, &mut bytes),
            14 => seeded.raw(BROKEN, &mut bytes),
            _ => {
                for _ in 0..seeded.below(MOST_NOISE) {
                    bytes.push(seeded.byte());
                }
            }
        }
    }
    bytes
}

fn csi(seeded: &mut Seeded, bytes: &mut Vec<u8>) {
    bytes.extend_from_slice(b"\x1b[");
    seeded.text(MARKS_BEFORE, bytes);
    let count = match seeded.below(12) {
        0 => NUMBERS_PAST_THE_MOST + seeded.below(8),
        1..=3 => 0,
        _ => seeded.below(MOST_NUMBERS),
    };
    for _ in 0..count {
        seeded.text(NUMBERS, bytes);
        seeded.text(SEPARATORS, bytes);
    }
    seeded.text(NUMBERS, bytes);
    seeded.text(MARKS_AFTER, bytes);
    seeded.one(FINALS, bytes);
}

// The same stream with every byte past ASCII left out: `vte` is the
// same at every cut of such a stream, and not of the others.
#[must_use]
pub fn within_ascii(bytes: &[u8]) -> Vec<u8> {
    bytes.iter().copied().filter(u8::is_ascii).collect()
}

// The same stream with every ESC left out: text and controls alone,
// with what were sequences left as the text they are without one.
#[must_use]
pub fn without_escapes(bytes: &[u8]) -> Vec<u8> {
    bytes
        .iter()
        .copied()
        .filter(|byte| *byte != ESCAPE)
        .collect()
}

// A file holds what a program wrote, and a terminal is fed what a PTY
// made of it: a carriage return before each line feed.
#[must_use]
pub fn as_a_pty_gives(written: &[u8]) -> Vec<u8> {
    let mut given = Vec::with_capacity(written.len() + written.len() / 8);
    for &byte in written {
        if byte == b'\n' {
            given.push(b'\r');
        }
        given.push(byte);
    }
    given
}

// Flux's three floods in small (`flux/scripts/perf-floods.sh`), as a
// PTY gives them.
#[must_use]
pub fn short_lines(lines: u32) -> Vec<u8> {
    let mut flood = String::new();
    for line in 1..=lines {
        flood.push_str(&line.to_string());
        flood.push_str("\r\n");
    }
    flood.into_bytes()
}

#[must_use]
pub fn colored(lines: u32) -> Vec<u8> {
    let mut flood = String::new();
    for line in 1..=lines {
        for word in 1..=WORDS_A_LINE {
            flood.push_str("\x1b[");
            flood.push_str(&(word % 2).to_string());
            flood.push_str(";38;5;");
            flood.push_str(&((line * 7 + word * 31) % COLORS).to_string());
            flood.push_str("mword");
            flood.push_str(&word.to_string());
            flood.push(' ');
        }
        flood.push_str("\x1b[0m\r\n");
    }
    flood.into_bytes()
}

#[must_use]
pub fn long_lines(lines: u32) -> Vec<u8> {
    let mut flood = Vec::new();
    for line in 1..=lines {
        let words = format!("{line} the quick brown fox ");
        flood.extend(words.bytes().cycle().take(LONG_LINE));
        flood.extend_from_slice(b"\r\n");
    }
    flood
}
